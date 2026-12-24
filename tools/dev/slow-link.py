#!/usr/bin/env python3
"""A TCP relay that behaves like a home connection: delay, jitter, limited speed, stalls (what a lost packet looks like to
TCP) and connections cut off. Put it between a launcher and a scratch server to try the game over the internet at home.

    slow-link.py --to 127.0.0.1:17443 --listen 17501 --listen 17502 [--delay 80] [--jitter 40] [--stall 2] [--kbps 0]
                 [--cut-after SECS] [--seed N]
    slow-link.py --profile client-1.json --port 17501 > slow-1.json    the launcher profile pointing at the relay

--delay and --jitter are milliseconds one way (a round trip is twice that); --stall is the percentage of chunks held for
0.2 to 1.5 s more, with everything behind them, as TCP does while it sends a lost packet again. Bytes are never lost,
changed or reordered. --cut-after closes every connection older than that, as a router's restart does. Loopback only.
Standard library only.
"""
import argparse
import asyncio
import json
import random
import sys
import time


class Link:
    """One direction's timing: when a chunk read now is due at the other end. Never before the chunk ahead of it."""

    def __init__(self, delay, jitter, stall, kbps, rng):
        self.delay, self.jitter, self.stall, self.kbps, self.rng = delay / 1000, jitter / 1000, stall / 100, kbps, rng
        self.last = 0.0

    def due(self, now, size):
        at = now + self.delay + self.rng.uniform(0, self.jitter)
        if self.rng.random() < self.stall:
            at += self.rng.uniform(0.2, 1.5)
        at = max(at, self.last)
        if self.kbps:
            at += size * 8 / (self.kbps * 1000)
        self.last = at
        return at


async def pump(reader, writer, link):
    queue = asyncio.Queue(maxsize=256)

    async def send():
        while (item := await queue.get()) is not None:
            at, data = item
            await asyncio.sleep(max(0, at - time.monotonic()))
            writer.write(data)
            await writer.drain()

    async def read():
        while data := await reader.read(4096):
            await queue.put((link.due(time.monotonic(), len(data)), data))
        await queue.put(None)

    tasks = [asyncio.create_task(send()), asyncio.create_task(read())]
    try:
        await asyncio.gather(*tasks)
        if writer.can_write_eof():
            writer.write_eof()
    except OSError:
        pass
    finally:
        for t in tasks:
            t.cancel()


async def relay(reader, writer, options, rng):
    host, port = options.to.rsplit(':', 1)
    up = None
    try:
        there, up = await asyncio.open_connection(host, int(port))
        link = lambda: Link(options.delay, options.jitter, options.stall, options.kbps, random.Random(rng.random()))
        both = asyncio.gather(pump(reader, up, link()), pump(there, writer, link()))
        try:
            await asyncio.wait_for(both, options.cut_after or None)
        except asyncio.TimeoutError:
            print('cut a connection', file=sys.stderr, flush=True)
    except OSError as e:
        print(f'relay: {e}', file=sys.stderr, flush=True)
    finally:
        for w in (writer, up):
            if w:
                w.close()


async def serve(options):
    rng = random.Random(options.seed)
    servers = [await asyncio.start_server(lambda r, w: relay(r, w, options, rng), '127.0.0.1', p) for p in options.listen]
    print(f'relaying {options.listen} to {options.to}', file=sys.stderr, flush=True)
    await asyncio.gather(*(s.serve_forever() for s in servers))


def parser():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--to', default='127.0.0.1:17443')
    p.add_argument('--listen', type=int, action='append', default=[])
    for name, value in [('delay', 80), ('jitter', 40), ('stall', 2), ('kbps', 0), ('cut-after', 0)]:
        p.add_argument(f'--{name}', type=float, default=value)
    p.add_argument('--seed', type=int, default=1)
    p.add_argument('--profile')
    p.add_argument('--port', type=int)
    return p


def main():
    options = parser().parse_args()
    if options.profile:
        with open(options.profile) as f:
            profile = json.load(f)
        # The relay listens on loopback only, whatever address the profile's server has: server_name still names it.
        profile['server'] = f'127.0.0.1:{options.port}'
        json.dump(profile, sys.stdout, indent=2)
        return
    if not options.listen:
        sys.exit('give at least one --listen PORT')
    try:
        asyncio.run(serve(options))
    except KeyboardInterrupt:
        pass


if __name__ == '__main__':
    main()
