#!/usr/bin/env python3
"""Measure how many words per second oz_stemmer handles from Python.

The input is one million words: the words of data/test-corpus/ground-truth.tsv,
repeated and shuffled with a fixed seed. Each measurement runs several times and
the median is reported.

    python bench/bench_speed.py                 # Python only
    python bench/bench_speed.py --cli ../../target/release/oz   # also time the CLI
"""

import argparse
import os
import platform
import random
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import oz_stemmer

CORPUS = Path(__file__).resolve().parents[3] / "data" / "test-corpus" / "ground-truth.tsv"


def load_words(n):
    base = []
    with open(CORPUS, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line and not line.startswith("#"):
                parts = line.split("\t")
                if len(parts) >= 2:
                    base.append(parts[0])
    words = (base * (n // len(base) + 1))[:n]
    random.Random(0).shuffle(words)
    return base, words


def median_seconds(fn, runs):
    times = []
    for _ in range(runs):
        t0 = time.perf_counter()
        fn()
        times.append(time.perf_counter() - t0)
    return statistics.median(times)


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--words", type=int, default=1_000_000)
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("--cli", help="path to the oz CLI, to time it on the same words")
    args = ap.parse_args()

    base, words = load_words(args.words)
    n = len(words)
    stem, stem_many = oz_stemmer.stem, oz_stemmer.stem_many
    s = oz_stemmer.Stemmer()
    s_stem = s.stem

    cases = {
        "stem() in a loop": lambda: [stem(w) for w in words],
        "Stemmer().stem in a loop": lambda: [s_stem(w) for w in words],
        "stem_many()": lambda: stem_many(words),
        "Stemmer().stem_many()": lambda: s.stem_many(words),
        "stem_many(aggressive=True)": lambda: stem_many(words, aggressive=True),
    }

    print(f"oz_stemmer {oz_stemmer.__version__}, Python {platform.python_version()}, "
          f"{platform.system()} {platform.machine()}, {platform.processor() or '?'}")
    print(f"{n:,} words ({len(base)} different), median of {args.runs} runs\n")
    print(f"{'method':32} {'seconds':>8} {'words/s':>12}")

    # Same answers, checked once before timing.
    assert stem_many(words) == [stem(w) for w in words]

    for name, fn in cases.items():
        sec = median_seconds(fn, args.runs)
        print(f"{name:32} {sec:8.3f} {n / sec:12,.0f}")

    if args.cli:
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "words.txt")
            with open(path, "w", encoding="utf-8", newline="\n") as f:
                f.write("\n".join(words) + "\n")

            def run_cli():
                with open(path, "rb") as fin:
                    subprocess.run([args.cli], stdin=fin, stdout=subprocess.DEVNULL, check=True)

            sec = median_seconds(run_cli, args.runs)
            print(f"{'oz CLI (file in, output dropped)':32} {sec:8.3f} {n / sec:12,.0f}")


if __name__ == "__main__":
    sys.exit(main())
