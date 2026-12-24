#!/usr/bin/env python3
"""The slow relay: every byte arrives, in order, and late."""
import asyncio
import importlib.util
import json
from pathlib import Path
import random
import subprocess
import sys
import tempfile
import time
import unittest

spec = importlib.util.spec_from_file_location('slow_link', Path(__file__).with_name('slow-link.py'))
slow = importlib.util.module_from_spec(spec)
spec.loader.exec_module(slow)


class SlowLink(unittest.TestCase):
    def test_a_profile_for_a_server_elsewhere_points_at_the_relay_on_this_pc(self):
        with tempfile.TemporaryDirectory() as d:
            profile = Path(d) / 'client.json'
            profile.write_text(json.dumps({'server': '192.168.122.1:1214', 'server_name': '192.168.122.1'}))
            out = subprocess.run([sys.executable, str(Path(__file__).with_name('slow-link.py')), '--profile', str(profile), '--port', '17501'],
                                 capture_output=True, text=True, check=True).stdout
        self.assertEqual(json.loads(out), {'server': '127.0.0.1:17501', 'server_name': '192.168.122.1'})

    def test_a_chunk_is_never_due_before_the_one_ahead_of_it(self):
        link = slow.Link(50, 80, 20, 0, random.Random(3))
        due = [link.due(i * 0.001, 10) for i in range(500)]
        self.assertEqual(due, sorted(due))
        self.assertGreaterEqual(due[0], 0.05)

    def test_the_bytes_arrive_whole_and_late_and_a_cut_closes_the_connection(self):
        async def run():
            async def echo(r, w):
                while d := await r.read(1000):
                    w.write(d)
                w.close()
            server = await asyncio.start_server(echo, '127.0.0.1', 0)
            port = server.sockets[0].getsockname()[1]

            async def through(*extra):
                o = slow.parser().parse_args(['--to', f'127.0.0.1:{port}', '--delay', '30', '--jitter', '20', '--stall', '0', *extra])
                front = await asyncio.start_server(lambda r, w: slow.relay(r, w, o, random.Random(1)), '127.0.0.1', 0)
                return front, await asyncio.open_connection('127.0.0.1', front.sockets[0].getsockname()[1])
            sent = random.Random(2).randbytes(50_000)
            front, (r, w) = await through()
            start = time.monotonic()
            w.write(sent)
            w.write_eof()
            self.assertEqual(await asyncio.wait_for(r.read(), 20), sent)
            self.assertGreaterEqual(time.monotonic() - start, 0.06)
            w.close()
            cut, (r2, w2) = await through('--cut-after', '0.2')
            self.assertEqual(await asyncio.wait_for(r2.read(), 5), b'')
            w2.close()
            for s in (front, cut, server):
                s.close()
        asyncio.run(run())


if __name__ == '__main__':
    unittest.main()
