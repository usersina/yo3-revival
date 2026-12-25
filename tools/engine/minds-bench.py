#!/usr/bin/env python3
"""The NPC minds benchmark (#117): language models playing Seto Kaiba against the duel bot, and the table of results.

    minds-bench.py run --out FILE [--duels 4] [--play guided|free|own] [--npcs "Jack Atlas:3,Joey Wheeler:3"] PROVIDER:MODEL...
    minds-bench.py table FILE...

`run` plays `--duels` self-played duels per model (crates/yo3-server/tests/npc_minds_bench.rs: the model plays Kaiba's
NPC deck through the model's brain, the duel bot the same deck on the other seat, seats alternating) and appends one
JSON line per duel to FILE. PROVIDER is one of:

    deepseek   https://api.deepseek.com, key in $DEEPSEEK_API_KEY
    anthropic  https://api.anthropic.com/v1 (asked on its own Messages API), key in $ANTHROPIC_API_KEY
    ollama     http://127.0.0.1:11434/v1, no key ($OLLAMA_URL overrides the address)

    saved      the provider in use in a copy of a server's data folder (`--data DIR`: its server.db and
               model-provider.key), its key opened in memory only; `saved:MODEL` asks that model of it

Keys come from the environment or that folder only (`set -a; . ./providers.env; set +a`) and are never printed. Models run side by
side (`--par` at a time), each with its duels side by side. Every duel costs the provider's price for about 40-90 calls
of roughly 1,000-2,500 prompt tokens.

`--npcs` plays those characters' decks and styles (Name:level) instead of Kaiba's, each deal twice with the sides
swapped. A handful of duels says nothing about skill: 64 leave about 12 points of error either way. The bot thinks
against the clock, so keep `--jobs` low and give it room (YO3_BOT_BUDGET_MS=15000) on a busy PC.

`table` reads such files and prints a Markdown table per mode: duels won and lost against the bot, calls, moves played
on the model's answer, how often that was the bot's own move, the bot's moves instead and why, each call's time (median
and 90th percentile), tokens per call, the cost of a duel at list prices (`PRICES`), and a line the model said.
"""
import argparse
import json
import os
import random
import statistics
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# List prices in US$ per million tokens, input / output, as of 2026-12-06 (Anthropic's); a model without one shows no cost.
PRICES = {
    "claude-opus-5-5": (4, 20), "claude-opus-5": (5, 25), "claude-opus-4-8": (5, 25), "claude-opus-4-7": (5, 25),
    "claude-opus-4-6": (5, 25), "claude-opus-4-5-20251101": (5, 25), "claude-sonnet-5-5": (2, 10), "claude-sonnet-5": (2, 10),
    "claude-sonnet-4-6": (3, 15), "claude-haiku-5-5": (0.10, 0.50), "claude-haiku-4-5-20251001": (1, 5),
}

PROVIDERS = {
    "deepseek": ("https://api.deepseek.com", "DEEPSEEK_API_KEY"),
    "anthropic": ("https://api.anthropic.com/v1", "ANTHROPIC_API_KEY"),
    "ollama": (os.environ.get("OLLAMA_URL", "http://127.0.0.1:11434/v1"), None),
}


def test_binary() -> str:
    """Builds the benchmark test (release) and returns its executable."""
    out = subprocess.run(
        ["cargo", "test", "--release", "-p", "yo3-server", "--test", "npc_minds_bench", "--no-run", "--message-format=json"],
        cwd=ROOT, check=True, capture_output=True, text=True).stdout
    for line in out.splitlines():
        msg = json.loads(line)
        if msg.get("reason") == "compiler-artifact" and msg.get("target", {}).get("name") == "npc_minds_bench" and msg.get("executable"):
            return msg["executable"]
    sys.exit("the benchmark test was not built")


def run_one(binary: str, spec: str, args) -> int:
    provider, _, model = spec.partition(":")
    if provider not in PROVIDERS and provider != "saved" or not model or provider == "saved" and not args.data:
        print(f"{spec}: expected PROVIDER:MODEL with PROVIDER one of {', '.join(PROVIDERS)}, or saved with --data", file=sys.stderr)
        return 2
    url, key_var = PROVIDERS.get(provider, ("", None))
    env = dict(os.environ, YO3_BENCH_URL=url, YO3_BENCH_MODEL=model, YO3_BENCH_DUELS=str(args.duels),
               YO3_BENCH_SEED=str(args.seed), YO3_BENCH_PLAY=args.play, YO3_BENCH_OUT=str(Path(args.out).resolve()),
               YO3_SLOW_ANSWER_SECS=os.environ.get("YO3_SLOW_ANSWER_SECS", "60"))
    if provider == "saved":
        env["YO3_BENCH_DATA"] = str(Path(args.data).resolve())
    for name, value in [("NPCS", args.npcs), ("JOBS", args.jobs), ("SECONDS", args.seconds), ("TURN_SECONDS", args.turn_seconds),
                        ("FORECAST", "1" if args.forecast else None)]:
        if value is not None:
            env[f"YO3_BENCH_{name}"] = str(value)
    if key_var:
        if not os.environ.get(key_var):
            print(f"{spec}: ${key_var} is empty", file=sys.stderr)
            return 2
        env["YO3_BENCH_TOKEN"] = os.environ[key_var]
    log = Path(args.out).with_suffix(f".{provider}-{model}.{args.play}.log")
    with open(log, "w") as f:
        code = subprocess.run([binary, "--exact", "a_model_plays_kaiba_against_the_duel_bot", "--nocapture"], cwd=ROOT / "crates/yo3-server",
                              env=env, stdout=f, stderr=subprocess.STDOUT).returncode
    print(f"{spec} ({args.play}): {'done' if code == 0 else f'failed, see {log}'}", file=sys.stderr)
    return code


def run(args) -> int:
    binary = test_binary()
    with ThreadPoolExecutor(args.par) as pool:
        codes = list(pool.map(lambda spec: run_one(binary, spec, args), args.models))
    return max(codes, default=0)


def percentile(values, p):
    if not values:
        return None
    values = sorted(values)
    return values[min(len(values) - 1, int(round(p / 100 * (len(values) - 1))))]


def table(args) -> int:
    rows = [json.loads(line) for name in args.files for line in open(name) if line.strip()]
    by_mode: dict[str, dict[str, list]] = {}
    for r in rows:
        by_mode.setdefault(r.get("play_mode", "guided"), {}).setdefault(r["model"], []).append(r)
    order = {m: i for i, m in enumerate(dict.fromkeys(r["model"] for r in rows))}
    pick = random.Random(1)
    for mode, models in by_mode.items():
        print(f"\n**{mode}**\n")
        print("| Model | Won–lost vs bot | Calls | On the model's answer | The bot's own move | Bot instead (why) | Call s, median / p90 | Tokens per call, in / out | $ per duel | A line it said |")
        print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
        for model, duels in sorted(models.items(), key=lambda kv: order[kv[0]]):
            won = sum(1 for d in duels if d.get("winner") is not None and d["winner"] == d["team"])
            lost = sum(1 for d in duels if d.get("winner") is not None and d["winner"] != d["team"])
            failed = sum(1 for d in duels if "error" in d)
            other = len(duels) - won - lost
            plays = [d["play"] for d in duels]
            calls = sum(p["calls"] for p in plays)
            chosen = sum(p["chosen"] for p in plays)
            agreed = sum(p["agreed"] for p in plays)
            fallbacks: dict[str, int] = {}
            for p in plays:
                for why, n in p["fallbacks"].items():
                    fallbacks[why] = fallbacks.get(why, 0) + n
            times = [t / 1000 for p in plays for t in p["times"]]
            prompt, completion = sum(p["prompt"] for p in plays), sum(p["completion"] for p in plays)
            says = [s for d in duels for s in d.get("says", [])]
            result = f"{won}–{lost}" + (f" ({other} unfinished)" if other else "") + (f", {failed} failed" if failed else "")
            bot = sum(fallbacks.values())
            why = ", ".join(f"{n} {w}" for w, n in sorted(fallbacks.items(), key=lambda kv: -kv[1]))
            timing = f"{statistics.median(times):.1f} / {percentile(times, 90):.1f}" if times else "–"
            tokens = f"{prompt // max(len(times), 1):,} / {completion // max(len(times), 1):,}" if times else "–"
            line = pick.choice(says).replace("|", "/") if says else "–"
            price = PRICES.get(model)
            cost = f"{(prompt * price[0] + completion * price[1]) / 1e6 / len(duels):.2f}" if price else "–"
            share = lambda n, of: f"{n} ({100 * n // of}%)" if of else str(n)
            print(f"| {model} | {result} | {calls} | {share(chosen, chosen + bot)} | {share(agreed, chosen)} | {bot}{f' ({why})' if why else ''} | {timing} | {tokens} | {cost} | “{line}” |")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    r = sub.add_parser("run", help="play the duels")
    r.add_argument("--out", required=True, help="JSON lines file, one line per duel (appended)")
    r.add_argument("--duels", type=int, default=4)
    r.add_argument("--seed", type=int, default=0)
    r.add_argument("--play", choices=["guided", "free", "own"], default="guided")
    r.add_argument("--par", type=int, default=13, help="models at a time")
    r.add_argument("--npcs", help="Name:level,... to play instead of Kaiba's deck")
    r.add_argument("--jobs", type=int, help="duels at a time per model (all)")
    r.add_argument("--seconds", type=int, help="the limit of one move (20)")
    r.add_argument("--turn-seconds", type=int, help="the limit of one turn (90)")
    r.add_argument("--forecast", action="store_true", help="with --play own: show the model the bot's look-ahead values")
    r.add_argument("--data", help="the data folder of the saved provider")
    r.add_argument("models", nargs="+", metavar="PROVIDER:MODEL")
    t = sub.add_parser("table", help="the Markdown table of results")
    t.add_argument("files", nargs="+")
    args = parser.parse_args()
    return run(args) if args.command == "run" else table(args)


if __name__ == "__main__":
    sys.exit(main())
