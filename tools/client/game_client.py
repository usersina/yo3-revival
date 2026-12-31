"""The real game on a private display against a scratch server of its own, for the checks that need it (card-sweep.py,
duel-rounds.py): both run before a release (tools/release/game-check.py)."""
import contextlib
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VCLIENT = ROOT / 'tools/client/vclient.sh'
SCRATCH = ROOT / 'tools/dev/scratch-server.py'
CURRENT = Path('/tmp/yo3-dev.current')


def run(*args, env=None, timeout=300):
    return subprocess.run([str(a) for a in args], capture_output=True, text=True, env=env, timeout=timeout, check=False)


@contextlib.contextmanager
def scratch_server(accounts, port, http, *extra):
    """A scratch server's folder, stopped at the end. Its files stay, for the logs."""
    current = CURRENT.read_text() if CURRENT.is_file() else None
    out = run(sys.executable, SCRATCH, 'start', '--accounts', accounts, '--port', port, '--http', http, *(['--', *extra] if extra else []))
    found = re.search(r'Scratch server (\S+)', out.stdout)
    if current:  # scratch-server.py's default folder: somebody else's server may be it
        CURRENT.write_text(current)
    if not found:
        sys.exit(out.stdout + out.stderr)
    try:
        yield found[1]
    finally:
        run(sys.executable, SCRATCH, 'stop', found[1])


def admin(folder, *args):
    out = run(sys.executable, SCRATCH, 'admin', '--dir', folder, *args)
    if out.returncode:
        sys.exit(out.stdout + out.stderr)


class Client:
    def __init__(self, folder, account):
        out = run(sys.executable, SCRATCH, 'env', folder, '--account', account).stdout
        self.env = {**os.environ, **dict(re.findall(r'^export (\w+)=(.*)$', out, re.M))}
        self.folder = Path(folder)

    def __call__(self, *args):
        return run(VCLIENT, *args, env=self.env)

    def ui(self):
        try:
            return json.loads(self('ui', '--raw').stdout)
        except ValueError:
            return {}

    def calls(self):
        return [c['call'] for c in self.ui().get('flash', [])]

    def click_until(self, x, y, there, what, seconds=90):
        """Clicks until `there` (of the UI probe's state) holds; a slow machine only takes longer."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            self('click', x, y)
            for _ in range(8):
                time.sleep(1)
                if there(self.ui()):
                    return
        raise SystemExit(f'{what} never opened')

    def log(self):
        """The game's own session log of this start: the connection DLL's lines and a crash's place."""
        logs = sorted(self.folder.glob('logs/sessions/game*.log'), key=os.path.getmtime)
        return logs[-1].read_text(errors='replace') if logs else ''

    def crash(self):
        found = re.search(r'crash: [^"\\]*', self.log())
        return found and found[0][:200]

    def start(self):
        """The game started and signed in, on the map."""
        self('stop')
        started = self('start')
        if not re.search(r'^window \d', started.stdout, re.M):  # vclient.sh start ends well without one too
            raise SystemExit("the game's window never opened: see client-wine.log in the instance's folder of logs/")
        self('login', 0)
