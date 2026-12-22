#!/usr/bin/env python3
"""The anime-only cards of a later series (ZEXAL, ARC-V, VRAINS), from Yugipedia's anime-card galleries: an inventory for
tools/engine/anime-batches.py --append (#138, docs/added-cards.md "After 5D's: how many could come").

Usage:
  anime-galleries.py SERIES [SERIES...]   fetch (or reuse) the series' gallery and its cards' pages, then write
                                          logs/anime-galleries/SERIES.csv: every gallery card the pinned unofficial
                                          database has as an anime card, with its anime passcode and its decks

SERIES is ZEXAL, ARC-V or VRAINS. The pages are cached in logs/anime-galleries/ (ignored), so a second run reads no
network; delete a series' folder to fetch it again. The gallery's Xyz, Link, Pendulum and Token sections are left out
(the client can't show those), and so are printed cards (by name in the official database: they are batches of their
own) and the database's placeholders (TBR/TBO). A card the gallery names that the database lacks is listed as `none` in
the summary only.

The CSV has the columns anime-batches.py reads: name, series, unofficial_ids, decks (` | ` between decks, the page's
order: the first is the batch's deck)."""
import sys as _sys
if _sys.argv[1:2] in (["-h"], ["--help"]) or len(_sys.argv) < 2:
    print(__doc__); raise SystemExit(0)
import collections
import csv
import json
import re
import sqlite3
import time
import unicodedata
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "logs" / "anime-galleries"
DB = ROOT / "engine" / "vendor" / "BabelCDB"
API = "https://yugipedia.com/api.php"
AGENT = {"User-Agent": "card-catalogue-research/1.0 (noncommercial; cached)"}
GALLERY = {"ZEXAL": "Gallery of Yu-Gi-Oh! ZEXAL anime cards", "ARC-V": "Gallery of Yu-Gi-Oh! ARC-V anime cards",
           "VRAINS": "Gallery of Yu-Gi-Oh! VRAINS anime cards"}
LEFT_OUT = {"Xyz Monsters", "Link Monsters", "Pendulum Monsters", "People", "Other", "Monster Tokens", "Token Monsters"}


def api(params):
    url = API + "?" + urllib.parse.urlencode({**params, "format": "json"})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=90) as r:
                return json.load(r)
        except OSError:
            if attempt == 3:
                raise
            time.sleep(3 * (attempt + 1))


def cached(path, fetch):
    if path.exists():
        return json.loads(path.read_text(encoding="utf-8"))
    data = fetch()
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data), encoding="utf-8")
    time.sleep(1)
    return data


def gallery(series):
    """(name, page title, section) per gallery entry, in the gallery's order."""
    data = cached(OUT / series / "gallery.json", lambda: api({"action": "parse", "page": GALLERY[series], "prop": "wikitext"}))
    entries, section, inside = [], "", False
    for line in data["parse"]["wikitext"]["*"].splitlines():
        if line.startswith("=="):
            section = line.strip("= ")
        if "<gallery" in line:
            inside = True
            continue
        if "</gallery" in line:
            inside = False
            continue
        if not inside or "|" not in line or line.lstrip().startswith("<!--"):
            continue
        links = re.findall(r"\[\[([^\]|]+)(?:\|([^\]]*))?\]\]", line.split("|", 1)[1])
        if links:
            title, name = links[0][0], links[0][1] or links[0][0]
            name = re.sub(r"\s*\([^)]*anime[^)]*\)\s*$", "", name, flags=re.I).strip()
            entries.append((name, title, section))
    return entries


def decks(series, titles):
    """Each page's decks (the `decks` field of its card template), fetched 50 pages a request."""
    found = {}
    for start in range(0, len(titles), 50):
        chunk = titles[start:start + 50]
        data = cached(OUT / series / f"pages-{start:04d}.json", lambda: api({
            "action": "query", "prop": "revisions", "rvprop": "content", "rvslots": "main", "redirects": 1,
            "titles": "|".join(chunk)}))
        query = data.get("query", {})
        back = {r["to"]: r["from"] for r in query.get("redirects", []) + query.get("normalized", [])}
        for page in query.get("pages", {}).values():
            text = (page.get("revisions") or [{}])[0].get("slots", {}).get("main", {}).get("*", "")
            # `| decks = Astral` on its line, or `| decks =` and a bullet list under it, up to the next field.
            m = re.search(r"^\|\s*decks\s*=([^\n]*)((?:\n\*[^\n]*)*)", text, re.M)
            raw = ([m.group(1)] if m and m.group(1).strip() else []) + (re.findall(r"^\*+\s*(.+)$", m.group(2), re.M) if m else [])
            names = [re.sub(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", r"\1", d).strip() for d in raw]
            title = page["title"]
            while title in back:
                title = back[title]
            found[title] = names
    return found


def norm(name):
    name = unicodedata.normalize("NFKC", name).casefold()
    return re.sub(r"[^a-z0-9]+", " ", re.sub(r"[\u2018\u2019\u201c\u201d\"'`]", "", name)).strip()


def base(name):
    return re.sub(r"\s*\((?:Anime|Manga|ZEXAL|ARC-V|VRAINS|VG|Dub|Video Game|Pre-Errata|Original|DM|GX|5D.s)\)\s*", "",
                  name, flags=re.I)


def inventory(series):
    official = sqlite3.connect(DB / "cards.cdb")
    printed = {norm(n) for n, in official.execute("select t.name from texts t join datas d on d.id = t.id where d.alias = 0")}
    anime = collections.defaultdict(list)
    for code, name, alias in sqlite3.connect(DB / "cards-unofficial.cdb").execute(
            "select d.id, t.name, d.alias from datas d join texts t on t.id = d.id"):
        anime[norm(base(name))].append((alias != 0, code, name))
    entries = [e for e in gallery(series) if e[2] not in LEFT_OUT]
    pages = decks(series, sorted({t for _, t, _ in entries}))
    rows, seen, count = [], set(), collections.Counter()
    for name, title, _ in entries:
        key = norm(name)
        if not key or key in seen:
            continue
        seen.add(key)
        if key in printed:
            count["printed"] += 1
            continue
        cards = sorted(c for c in anime.get(key, []) if not c[2].startswith(("TBR", "TBO")))
        if not cards:
            count["placeholder" if anime.get(key) else "none"] += 1
            continue
        count["anime"] += 1
        rows.append({"name": name, "series": series, "unofficial_ids": cards[0][1], "decks": " | ".join(pages.get(title, []))})
    path = OUT / f"{series}.csv"
    with open(path, "w", encoding="utf-8", newline="") as f:
        out = csv.DictWriter(f, ["name", "series", "unofficial_ids", "decks"])
        out.writeheader()
        out.writerows(rows)
    print(f"{series}: wrote {path.relative_to(ROOT)}: {count['anime']} anime cards; also {count['printed']} printed, "
          f"{count['placeholder']} placeholders, {count['none']} not in the database; "
          f"{sum(1 for r in rows if not r['decks'])} without a deck")
    return 0


if __name__ == "__main__":
    for s in _sys.argv[1:]:
        if s not in GALLERY:
            print(f"unknown series {s}: {', '.join(GALLERY)}")
            raise SystemExit(1)
    raise SystemExit(max(inventory(s) for s in _sys.argv[1:]))
