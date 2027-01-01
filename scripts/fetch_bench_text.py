#!/usr/bin/env python3
"""Make the Turkish word list used by the speed benchmarks.

Source: the Turkish sentences of Tatoeba (https://tatoeba.org), released under
CC BY 2.0 FR (https://creativecommons.org/licenses/by/2.0/fr/). The word list is
not stored in this repository; run this script to make it.

The script sorts the sentences by their Tatoeba number, splits them into words
(runs of letters; digits, punctuation and apostrophes split words) and writes the
first N words, one per line, keeping their case. Tatoeba changes over time, so
the script prints a SHA-256 of the result. The lists behind the speed numbers in
the README were made on 2027-01-01:

    100,000 words    540a2396ac4ec651faf5bf4d906cdcf9dabda1cb9238db090e6c90cbcfbbc107
    1,000,000 words  fe55b94eab02036de3fa0437f5f44efce35fbe311bebcc77aa262819b2b0494e

    python3 scripts/fetch_bench_text.py                  # data/bench/tatoeba-tur-100k.txt
    python3 scripts/fetch_bench_text.py --words 1000000 --out data/bench/tatoeba-tur-1m.txt
"""

import argparse
import bz2
import hashlib
import io
import os
import re
import sys
import urllib.request

URL = "https://downloads.tatoeba.org/exports/per_language/tur/tur_sentences.tsv.bz2"
WORD = re.compile(r"[^\W\d_]+")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--words", type=int, default=100_000,
                        help="number of words to write (default 100000; 0 = all)")
    parser.add_argument("--out", default="data/bench/tatoeba-tur-100k.txt")
    parser.add_argument("--source", default=URL,
                        help="URL or local path of tur_sentences.tsv.bz2")
    parser.add_argument("--distinct", action="store_true",
                        help="write each word form once (first occurrence order)")
    args = parser.parse_args()

    if "://" in args.source:
        with urllib.request.urlopen(args.source) as resp:
            raw = resp.read()
    else:
        with open(args.source, "rb") as f:
            raw = f.read()

    rows = []
    for line in io.StringIO(bz2.decompress(raw).decode("utf-8")):
        parts = line.rstrip("\n").split("\t")
        if len(parts) >= 3 and parts[0].isdigit():
            rows.append((int(parts[0]), parts[2]))
    rows.sort()

    words, seen, used = [], set(), 0
    for _, text in rows:
        used += 1
        for w in WORD.findall(text):
            if args.distinct:
                if w in seen:
                    continue
                seen.add(w)
            words.append(w)
        if args.words and len(words) >= args.words:
            break
    if args.words:
        if len(words) < args.words:
            sys.exit(f"only {len(words)} words available, {args.words} asked")
        words = words[: args.words]

    data = ("\n".join(words) + "\n").encode("utf-8")
    os.makedirs(os.path.dirname(args.out) or ".", exist_ok=True)
    with open(args.out, "wb") as f:
        f.write(data)
    print(f"{args.out}: {len(words)} words from {used} sentences, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")


if __name__ == "__main__":
    main()
