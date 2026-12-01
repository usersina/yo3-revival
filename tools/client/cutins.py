#!/usr/bin/env python3
"""The duel's cut-ins, checked without watching (#97's tag duels): the connection DLL's own account of every swap and
every cut-in as it starts (side, whose model, its character, the motion, the side's NPC id), time-stamped, and the
cut-in frames, each labelled with whose turn it is.

    tools/client/cutins.py [--duel] [--until TEXT] [--count N] [--after 20] [--seconds 300] [--frames 60] [--out DIR]

It answers chain questions No. It records the game window as it plays (ffmpeg's x11grab, 6 frames a second, on the instance's private display), so
no cut-in is missed; without ffmpeg it shoots the window every half second instead.

With --duel it first brings the client from the map into a tag duel (tools/client/npc-duel.py --hall --second: the
Tag Duel Hall's saved team; going second, so your partner plays turn 2 and the opposing partner turn 3). Then it ends
your turns (End Phase) and shoots the window every half second until, once the opposing partner's turn has begun,
TEXT has shown in the DLL's lines N times (default: their first cut-in), then --after seconds more, or --seconds
pass. Frames with the cut-in's sky behind them are kept as DIR/NN-<label>.png (two a second at most, the label whose
turn it was by the DLL's time-stamped swaps); DIR/sheet.png puts them on one page.

The client must be on this instance (the usual YO3_INSTANCE / YO3_AUTH_PROFILE exports) and the scratch server's
YO3_SCRATCH exported (its session logs hold the DLL's lines). Never touches the real screen (tools/client/vclient.sh).
"""
import argparse
import datetime
import json
import shutil
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VCLIENT = os.environ.get('YO3_VCLIENT', str(ROOT / 'tools/client/vclient.sh'))
END_PHASE = (795, 240)
# A chain question's No ("... is activated. Chain another card or effect?"), clicked each round: elsewhere it lands on
# the field's empty row.
CHAIN_NO = (718, 407)
DISPLAYS = {'': ':77', 'b': ':78', 'c': ':79'}


def vclient(*args):
    return subprocess.run([VCLIENT, *map(str, args)], capture_output=True, text=True, check=False)


def session_log():
    """The newest game session log of the scratch server (YO3_SCRATCH), where the DLL's lines go."""
    scratch = os.environ.get('YO3_SCRATCH')
    if not scratch:
        return None
    logs = sorted(Path(scratch, 'logs', 'sessions').glob('game-*.0000.log'), key=lambda p: p.stat().st_mtime)
    return logs[-1] if logs else None


def display():
    return os.environ.get('YO3_DISPLAY') or DISPLAYS.get(os.environ.get('YO3_INSTANCE', ''), ':80')


def window_geometry():
    """(x, y, width, height) of the game window on the private display, or None."""
    env = {**os.environ, 'DISPLAY': display()}
    win = subprocess.run(['xdotool', 'search', '--name', '^Yu-Gi-Oh! ONLINE 3'], capture_output=True, text=True, env=env)
    wid = win.stdout.split()[0] if win.stdout.split() else None
    if not wid:
        return None
    geo = subprocess.run(['xdotool', 'getwindowgeometry', '--shell', wid], capture_output=True, text=True, env=env).stdout
    v = dict(line.split('=', 1) for line in geo.split() if '=' in line)
    return int(v['X']), int(v['Y']), int(v['WIDTH']), int(v['HEIGHT'])


class Recorder:
    """ffmpeg recording the game window to numbered PNGs, with the wall-clock time of the first frame."""
    FPS = 6

    def __init__(self, folder):
        self.folder, self.proc = folder, None
        geo = window_geometry()
        if not shutil.which('ffmpeg') or not geo:
            return
        x, y, w, h = geo
        folder.mkdir(parents=True, exist_ok=True)
        self.start = time.time()
        self.proc = subprocess.Popen(['ffmpeg', '-loglevel', 'error', '-f', 'x11grab', '-framerate', str(self.FPS),
                                      '-video_size', f'{w}x{h}', '-i', f'{display()}+{x},{y}',
                                      # Constant frames a second, so a frame's number is its time.
                                      '-vf', f'fps={self.FPS}', str(folder / '%05d.png')],
                                     stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def stop(self):
        if self.proc:
            self.proc.communicate(b'q', timeout=30)

    def frames(self):
        """(wall time, path) of each recorded frame."""
        return [(self.start + (int(f.stem) - 1) / self.FPS, f) for f in sorted(self.folder.glob('*.png'))]


class Lines:
    """The DLL's `tag:` lines appended to a session log since it was opened."""

    def __init__(self, log):
        self.log, self.at = log, log.stat().st_size if log else 0
        self.sides, self.timeline = {}, []

    def new(self):
        if not self.log:
            return []
        with open(self.log, 'rb') as f:
            f.seek(self.at)
            data = f.read()
        end = data.rfind(b'\n') + 1
        self.at += end
        out = []
        for raw in data[:end].decode(errors='replace').splitlines():
            try:
                entry = json.loads(raw)
            except ValueError:
                continue
            msg = entry.get('msg', '').replace('[YO3 MOD] ', '').strip()
            if not msg.startswith('tag: ') or msg.startswith('tag: strip'):
                continue
            m = re.match(r"tag: side (\d) cut-in the (\w+)'s \(npc (-?\d+)", msg)
            if m:
                self.sides[m.group(1)] = f'{m.group(2)}{m.group(3)}'
            out.append((entry.get('ts', '')[11:23], msg))
            self.timeline.append((stamp(entry.get('ts', '')), dict(self.sides)))
        return out

    def label_at(self, when):
        """Whose turn it was at wall time `when`, by the swaps logged before it."""
        sides = {}
        for at, state in self.timeline:
            if at is not None and at <= when:
                sides = state
        return '-'.join(f's{k}{v}' for k, v in sorted(sides.items())) or 'turn'

    def label(self):
        return '-'.join(f's{k}{v}' for k, v in sorted(self.sides.items())) or 'turn'


def stamp(ts):
    """A log line's ISO time (UTC) as epoch seconds."""
    try:
        return datetime.datetime.fromisoformat(ts.replace('Z', '+00:00')).timestamp()
    except ValueError:
        return None


def is_cutin(png):
    """A cut-in's background at the top middle: bright, green above red (Kaiba's pale blue, Joey's green...), where the
    duel field is dark red-brown wood (and the janken screen dark blue)."""
    from PIL import Image
    r, g, b = Image.open(png).convert('RGB').getpixel((512, 60))
    return g > 100 and g > r


def sheet(frames, out):
    from PIL import Image, ImageDraw
    if not frames:
        return None
    w, h, cols = 256, 192, 6
    page = Image.new('RGB', (w * cols, (h + 14) * ((len(frames) + cols - 1) // cols)), 'black')
    draw = ImageDraw.Draw(page)
    for i, f in enumerate(frames):
        x, y = w * (i % cols), (h + 14) * (i // cols)
        page.paste(Image.open(f).convert('RGB').resize((w, h)), (x, y + 14))
        draw.text((x + 2, y + 1), f.stem, fill='white')
    path = out / 'sheet.png'
    page.save(path)
    return path


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--duel', action='store_true', help='first go from the map into a tag duel from the hall, second')
    p.add_argument('--until', default="cut-in side 1 the computer's model", help='stop on this DLL line…')
    p.add_argument('--count', type=int, default=1, help="…once it has shown this many times in the opposing partner's "
                   'turn or after (default 1)')
    p.add_argument('--after', type=float, default=20, help='seconds to go on after that (default 20)')
    p.add_argument('--seconds', type=float, default=300, help='at most this long (default 300)')
    p.add_argument('--frames', type=int, default=60, help='keep at most this many cut-in frames (default 60)')
    p.add_argument('--out', type=Path, default=ROOT / 'logs' / os.environ.get('YO3_INSTANCE', 'a') / 'cutins')
    args = p.parse_args(argv)
    if args.duel:
        duel = subprocess.run([sys.executable, str(ROOT / 'tools/client/npc-duel.py'), '--hall', '--second'], check=False)
        if duel.returncode:
            return duel.returncode
    args.out.mkdir(parents=True, exist_ok=True)
    for old in args.out.glob('*.png'):
        old.unlink()
    shutil.rmtree(args.out / 'rec', ignore_errors=True)
    lines, kept = Lines(session_log()), []
    recorder = Recorder(args.out / 'rec')
    if recorder.proc is None:
        print('cutins.py: no ffmpeg or no window: shooting every half second instead', file=sys.stderr)
    deadline, stop_at, partner_turn, seen = time.monotonic() + args.seconds, None, False, 0
    while time.monotonic() < deadline and (stop_at is None or time.monotonic() < stop_at):
        vclient('click', *CHAIN_NO)
        if vclient('click', *END_PHASE).returncode != 0:
            print('cutins.py: no game window (did the game crash?)', file=sys.stderr)
            break
        for ts, msg in lines.new():
            print(ts, msg, flush=True)
            partner_turn = partner_turn or "side 1 cut-in the partner's" in msg
            if partner_turn and args.until in msg:
                seen += 1
        if stop_at is None and partner_turn and seen >= args.count:
            stop_at = time.monotonic() + args.after
        if recorder.proc is None:
            taken = vclient('shot', 'cutins-now')
            src = Path(taken.stdout.strip())
            if src.is_file() and is_cutin(src) and len(kept) < args.frames:
                dest = args.out / f'{len(kept) + 1:02d}-{lines.label()}.png'
                dest.write_bytes(src.read_bytes())
                kept.append(dest)
        time.sleep(0.3 if recorder.proc is None else 1.0)
    recorder.stop()
    for ts, msg in lines.new():
        print(ts, msg)
    last = None
    for when, frame in (recorder.frames() if recorder.proc else []):
        if len(kept) >= args.frames:
            break
        if (last is None or when - last >= 0.5) and is_cutin(frame):
            dest = args.out / f'{len(kept) + 1:02d}-{lines.label_at(when)}.png'
            dest.write_bytes(frame.read_bytes())
            kept.append(dest)
            last = when
    if recorder.proc:
        shutil.rmtree(args.out / 'rec', ignore_errors=True)
    print(f'{len(kept)} cut-in frame(s) in {args.out}; sheet: {sheet(kept, args.out)}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
