#!/usr/bin/env python3
"""Score stemmers on the fresh test set built by scripts/fetch_fresh.py (the headline numbers).

The scoring is the same as for the held-out set (scripts/eval_heldout.py): Öz default,
Öz --aggressive, Snowball Turkish and a baseline that returns every word unchanged; lemma
accuracy with 95% intervals that resample whole lemma groups; the share of running words;
and the search view.

The set is sealed, so this script reports totals and counts per word class and kind of
error, but never lists single words. It is not run in CI. Score the set once per round of changes, when the changes are final,
and write the result in docs/EVALUATION.md with the commit it was measured on. If a rule is
changed because of a result on this set, the set is no longer fresh.

Usage:
    python3 scripts/fetch_fresh.py
    cargo build --release -p oz-cli
    python3 scripts/eval_fresh.py --stemmer target/release/oz --json fresh-results.json
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import eval_heldout  # noqa: E402


def describe(s: dict) -> str:
    return (f"Fresh set: {s['unique_words']} unique words ({s['tokens']} running words) from the test "
            f"file of UD_Turkish-ULU ({s['ud_release']}).")


if __name__ == "__main__":
    eval_heldout.main(set_name="Fresh set", data_file="data/fresh/fresh.tsv",
                      fetch_script="scripts/fetch_fresh.py", describe=describe,
                      word_lists=False, doc=__doc__)
