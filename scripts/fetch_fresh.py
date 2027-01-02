#!/usr/bin/env python3
"""Download and build the fresh test set (word -> lemma), the set for the headline numbers.

The set is the *test* file of UD_Turkish-ULU, a Turkish treebank in the Universal
Dependencies project. Nobody working on Öz had looked at it before this set was made: no
rule, suffix or word list was chosen with it in view. It shares no sentence with the
held-out set or with the treebank files used for tuning (see data/fresh/README.md).

ULU is not in a UD release yet; its data is only on the treebank's `dev` branch. The file
is pinned to a commit and checked against a SHA-256 hash, so everyone builds the same set.
The data is licensed CC BY-SA 4.0, so it is downloaded here and not stored in this
repository.

The rules (which words are kept, how lemmas are written) are the same as for the held-out
set, and the same code builds it (scripts/fetch_heldout.py).

**Keep it sealed.** Do not tune anything on this set and do not read its errors word by
word. Score it once per round of changes, when they are final (docs/EVALUATION.md).

Usage:
    python3 scripts/fetch_fresh.py                  # download, check, build
    python3 scripts/fetch_fresh.py --offline        # build from the file already downloaded

Output (ignored by git):
    data/fresh/raw/tr_ulu-ud-test.conllu
    data/fresh/fresh.tsv           word, lemmas, word classes, token count, treebank
    data/fresh/build_stats.json
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from fetch_heldout import build, download  # noqa: E402

# (treebank, file name, commit on the dev branch, SHA-256 of the file)
SOURCE = ("ULU", "tr_ulu-ud-test.conllu", "b6e35689c24bc85e6e23d9bc19ac4b89d8173098",
          "e5db92e1447033e75119f3582ab95e201654c258ec7f7c5d093e55d3da43339b")
RELEASE = "dev branch, commit b6e3568 of 9 September 2025, not in a UD release"
HEADER = [
    "Fresh test set built from the test file of UD_Turkish-ULU (dev branch, commit b6e3568).",
    "Data licence: CC BY-SA 4.0 (see data/fresh/README.md). Sealed: do not tune on it, do not read its errors.",
]


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dir", default=str(root / "data" / "fresh"), help="output folder")
    ap.add_argument("--offline", action="store_true", help="do not download; use the file already in <dir>/raw")
    args = ap.parse_args()

    out_dir = Path(args.dir)
    raw_dir = out_dir / "raw"
    raw_dir.mkdir(parents=True, exist_ok=True)
    tb, file, commit, sha = SOURCE
    raw = download(tb, file, commit, sha, raw_dir, args.offline)
    stats = build([(tb, raw)], out_dir / "fresh.tsv", out_dir / "build_stats.json",
                  release=RELEASE, header=HEADER)
    t = stats["total"]
    print(f"UD_Turkish-ULU, {RELEASE}: read {t['tokens_read']} tokens, kept {t['tokens_kept']}; "
          f"{t['unique_words']} unique words ({t['unique_words_with_more_than_one_lemma']} with more than one lemma)")
    print(f"wrote {out_dir / 'fresh.tsv'}")


if __name__ == "__main__":
    main()
