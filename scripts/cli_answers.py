#!/usr/bin/env python3
"""Write the stems that the oz command gives for every word of the test corpus.

The WebAssembly tests compare their own answers with this file, so the browser build and the
command line cannot drift apart.

Output: one line per corpus word, `word<TAB>default stem<TAB>aggressive stem`.

    cargo build --release -p oz-cli
    python3 scripts/cli_answers.py --stemmer target/release/oz --out target/cli-answers.tsv
"""

import argparse
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from eval_accuracy import load_corpus  # noqa: E402


def run_cli(stemmer_bin: str, words: list[str], aggressive: bool) -> list[str]:
    args = [stemmer_bin] + (["--aggressive"] if aggressive else [])
    result = subprocess.run(
        args,
        input="\n".join(words) + "\n",
        capture_output=True,
        text=True,
        check=True,
        encoding="utf-8",
    )
    stems = result.stdout.splitlines()
    if len(stems) != len(words):
        sys.exit(f"ERROR: {len(words)} words in, {len(stems)} stems out ({' '.join(args)})")
    return stems


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--corpus", default="data/test-corpus/ground-truth.tsv")
    parser.add_argument("--stemmer", required=True, help="Path to the oz binary")
    parser.add_argument("--out", required=True, help="Where to write the answers")
    args = parser.parse_args()

    words = [word for word, _ in load_corpus(args.corpus)]
    if not words:
        sys.exit("ERROR: corpus is empty")

    default = run_cli(args.stemmer, words, aggressive=False)
    aggressive = run_cli(args.stemmer, words, aggressive=True)

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w", encoding="utf-8", newline="\n") as f:
        for row in zip(words, default, aggressive):
            f.write("\t".join(row) + "\n")
    print(f"Wrote {len(words)} words to {out}")


if __name__ == "__main__":
    main()
