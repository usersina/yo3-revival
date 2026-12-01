#!/usr/bin/env python3
"""The server image copies in every repository file tools/engine/engine-files.sh reads, the helper scripts it runs and
the files those read (engine/vendor comes from engine/fetch.sh inside the image). v0.1.17's image build failed on
engine/added-cards.json and v0.1.23's on tools/engine/engine-scripts.py, which only the image build itself would have
shown: this checks it in a second, without Docker. v0.1.30's failed on the tag duel's Flash movies, which yo3-data embeds
at compile time from tools/mod/flash/: every file a crate embeds from outside crates/ must be copied in before the build."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]


def copied(dockerfile):
    """The build context paths the Dockerfile's COPY lines take (not those from other stages)."""
    out = []
    for line in dockerfile.splitlines():
        words = line.split()
        if words[:1] != ['COPY'] or any(w.startswith('--from=') for w in words):
            continue
        out += [w for w in words[1:-1] if not w.startswith('--')]
    return out


def read_by_script(script):
    """The engine/ files the script reads, but the fetched ones (engine/vendor)."""
    found = re.findall(r'(?<![\w/])engine/[\w./*-]+', script)
    return sorted({p for p in found if not p.startswith('engine/vendor')})


def helpers(script):
    """The scripts beside it that the script runs (`$(dirname "$0")/NAME`), as repository paths."""
    return sorted({'tools/engine/' + n for n in re.findall(r'\$\(dirname "\$0"\)/([\w.-]+)', script)})


def image_crates(root, roots=('yo3-server', 'yo3-engine')):
    """The workspace crates the image builds: its programs' crates and the path dependencies they reach, written as
    `path = "../name"` or as `name.workspace = true` with the root's `name = { path = "crates/name" }`."""
    workspace = dict(re.findall(r'^([\w-]+)\s*=\s*\{[^}]*path\s*=\s*"crates/([\w-]+)"', (root / 'Cargo.toml').read_text(), re.M))
    seen, todo = set(), list(roots)
    while todo:
        name = todo.pop()
        if name in seen:
            continue
        seen.add(name)
        manifest = (root / 'crates' / name / 'Cargo.toml').read_text()
        todo += re.findall(r'path\s*=\s*"\.\./([\w-]+)"', manifest)
        todo += [workspace[d] for d in re.findall(r'^([\w-]+)(?:\.workspace\s*=\s*true|\s*=\s*\{[^}]*workspace\s*=\s*true)', manifest, re.M) if d in workspace]
    return sorted(seen)


def embedded_outside_crates(root):
    """The repository paths the image's crates embed (include_bytes!/include_str!) from outside crates/."""
    out = set()
    sources = [s for c in image_crates(root) for s in sorted((root / 'crates' / c / 'src').rglob('*.rs'))]
    for source in sources:
        if '/tests/' in str(source) or '/target/' in str(source):
            continue
        for rel in re.findall(r'include_(?:bytes|str)!\(\s*"([^"]+)"', source.read_text(errors='ignore')):
            path = (source.parent / rel).resolve()
            try:
                repo = path.relative_to(root).as_posix()
            except ValueError:
                continue
            if not repo.startswith('crates/'):
                out.add(repo)
    return sorted(out)


class ServerImageInputs(unittest.TestCase):
    def test_every_file_the_crates_embed_from_outside_crates_is_copied_in(self):
        sources = copied((ROOT / 'deploy/Dockerfile.server').read_text())
        needed = embedded_outside_crates(ROOT)
        self.assertIn('tools/mod/flash/tag-team.swf', needed)
        missing = [p for p in needed if not any(p == s or p.startswith(s.rstrip('/') + '/') for s in sources)]
        self.assertEqual(missing, [], 'deploy/Dockerfile.server needs a COPY for these before cargo build')

    def test_every_engine_file_the_script_reads_is_copied_in(self):
        sources = copied((ROOT / 'deploy/Dockerfile.server').read_text())
        script = (ROOT / 'tools/engine/engine-files.sh').read_text()
        runs = helpers(script)
        self.assertIn('tools/engine/engine-scripts.py', runs)
        needed = read_by_script(script) + runs
        for helper in runs:
            needed += read_by_script((ROOT / helper).read_text())
        self.assertIn('engine/added-cards.json', needed)
        self.assertIn('engine/anime/cards.tsv', needed)
        missing = [p for p in needed if not any(p == s or p.startswith(s.rstrip('/') + '/') for s in sources)]
        self.assertEqual(missing, [], 'deploy/Dockerfile.server needs a COPY for these before engine-files.sh runs')

    def test_the_parsers(self):
        self.assertEqual(copied('COPY a b dest/\nCOPY --from=x /y /z\nCOPY --chmod=755 c /d\n'), ['a', 'b', 'c'])
        self.assertEqual(read_by_script('cp engine/a.json "$e"\ncp engine/vendor/x "$e"\nsed engine/fetch.sh'), ['engine/a.json', 'engine/fetch.sh'])
        self.assertEqual(helpers('x=$(python3 "$(dirname "$0")/engine-scripts.py" --root .)'), ['tools/engine/engine-scripts.py'])

    def test_the_image_crates_follow_workspace_dependencies(self):
        crates = image_crates(ROOT)
        self.assertIn('yo3-data', crates, 'yo3-server depends on it as `yo3-data.workspace = true`')
        self.assertNotIn('yo3-desktop', crates)


if __name__ == '__main__':
    unittest.main()
