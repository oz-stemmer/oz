#!/usr/bin/env python3
"""Score stemmers on the held-out test set built by scripts/fetch_heldout.py.

Systems: Öz default, Öz --aggressive, Snowball Turkish (the `snowballstemmer` Python
package), and a baseline that returns every word unchanged.

Two views:
  * Lemma accuracy: the stem must equal the word's lemma (its dictionary form) in the
    treebank. A word that has several lemmas in the data counts as correct if the stem
    equals any of them. Each unique word counts once. A 95% Wilson interval is given.
  * Search view: do inflected forms of the same lemma get the same stem, and forms of
    different lemmas get different stems? Pairwise precision and recall over all pairs
    of unique words. This is what Snowball aims for; the stem does not have to be a
    real word.

Usage:
    python3 scripts/fetch_heldout.py
    cargo build --release -p oz-cli
    python3 scripts/eval_heldout.py --stemmer target/release/oz --json heldout-results.json
    python3 scripts/eval_heldout.py --stemmer target/release/oz --markdown   # table only

No threshold: this script reports a number and never fails on a low score.
"""

from __future__ import annotations

import argparse
import json
import math
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

Z95 = 1.959963984540054
SYSTEMS = ["identity", "snowball", "oz", "oz-aggressive"]
LABELS = {
    "identity": "Word unchanged (baseline)",
    "snowball": "Snowball Turkish",
    "oz": "Öz, default mode",
    "oz-aggressive": "Öz, `--aggressive`",
}


def parse_counts(field: str) -> Counter:
    c: Counter = Counter()
    for part in field.split("|"):
        key, _, n = part.rpartition(":")
        c[key] += int(n)
    return c


def load(path: Path):
    """Return per-treebank rows and the merged set (one entry per unique word)."""
    rows = []  # (treebank, word, lemma Counter, upos Counter, tokens)
    with path.open(encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            word, lem, pos, n, tb = line.rstrip("\n").split("\t")
            rows.append((tb, word, parse_counts(lem), parse_counts(pos), int(n)))
    merged: dict[str, dict] = {}
    for tb, word, lem, pos, n in rows:
        m = merged.setdefault(word, {"lemmas": Counter(), "upos": Counter(), "tokens": 0, "treebanks": set()})
        m["lemmas"].update(lem)
        m["upos"].update(pos)
        m["tokens"] += n
        m["treebanks"].add(tb)
    return rows, merged


def run_oz(binary: str, words: list[str], aggressive: bool) -> list[str]:
    cmd = [binary] + (["--aggressive"] if aggressive else [])
    out = subprocess.run(cmd, input="\n".join(words) + "\n", capture_output=True,
                         text=True, encoding="utf-8", check=True).stdout.splitlines()
    if len(out) != len(words):
        sys.exit(f"ERROR: {' '.join(cmd)} returned {len(out)} lines for {len(words)} words")
    return out


def run_snowball(words: list[str]) -> tuple[list[str], str]:
    import importlib.metadata

    import snowballstemmer

    stemmer = snowballstemmer.stemmer("turkish")
    return stemmer.stemWords(words), importlib.metadata.version("snowballstemmer")


def wilson(k: int, n: int) -> tuple[float, float]:
    if n == 0:
        return (float("nan"), float("nan"))
    p = k / n
    d = 1 + Z95 * Z95 / n
    c = p + Z95 * Z95 / (2 * n)
    h = Z95 * math.sqrt(p * (1 - p) / n + Z95 * Z95 / (4 * n * n))
    return ((c - h) / d, (c + h) / d)


def acc_block(flags: list[bool]) -> dict:
    k, n = sum(flags), len(flags)
    lo, hi = wilson(k, n)
    return {"correct": k, "total": n, "accuracy": k / n if n else None, "ci95": [lo, hi]}


def paired_diff(a: list[bool], b: list[bool]) -> dict:
    """Mean of a - b over the same words, with a 95% normal interval on the paired differences."""
    n = len(a)
    d = [int(x) - int(y) for x, y in zip(a, b)]
    mean = sum(d) / n
    var = (sum(x * x for x in d) - n * mean * mean) / (n - 1)
    half = Z95 * math.sqrt(var / n)
    return {"difference": mean, "ci95": [mean - half, mean + half]}


def pairs(n: int) -> int:
    return n * (n - 1) // 2


def f1(p, r):
    return 2 * p * r / (p + r) if p and r else None


def grouping(gold: list[str], pred: list[str]) -> dict:
    """Pairwise precision / recall: a pair of words is 'together' if they share a key.

    Pair counts grow with the square of a lemma's number of forms, so a few verbs with many
    forms (ol, et, yap, ...) carry much of the weight. The per-word ("B-cubed") numbers
    average over words instead and are given as well.
    """
    gsize, psize, cells = Counter(gold), Counter(pred), Counter(zip(gold, pred))
    g = sum(pairs(v) for v in gsize.values())
    p = sum(pairs(v) for v in psize.values())
    both = sum(pairs(v) for v in cells.values())
    prec = both / p if p else None
    rec = both / g if g else None
    n = len(gold)
    b3p = sum(c * c / psize[pk] for (_, pk), c in cells.items()) / n
    b3r = sum(c * c / gsize[gk] for (gk, _), c in cells.items()) / n
    return {"precision": prec, "recall": rec, "f1": f1(prec, rec),
            "gold_pairs": g, "predicted_pairs": p, "shared_pairs": both,
            "per_word_precision": b3p, "per_word_recall": b3r, "per_word_f1": f1(b3p, b3r)}


def error_types(words: list[str], preds: list[str], gold_sets: list[set]) -> dict:
    """Sort the wrong stems into four kinds (checked in this order)."""
    c = Counter()
    for w, s, g in zip(words, preds, gold_sets):
        if s in g:
            continue
        if w in g:
            c["changed_a_word_already_in_dictionary_form"] += 1
        elif any(len(s) < len(lem) and lem.startswith(s) for lem in g):
            c["cut_too_much"] += 1
        elif any(len(s) > len(lem) and s.startswith(lem) for lem in g):
            c["cut_too_little"] += 1
        else:
            c["other"] += 1
    return dict(c)


def load_dev_words(path: Path) -> set[str]:
    words = set()
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                words.add(line.split("\t")[0].strip())
    return words


def pct(x) -> str:
    return "n/a" if x is None else f"{100 * x:.1f}%"


def markdown(res: dict) -> str:
    s = res["set"]
    lines = [
        f"Held-out set: {s['unique_words']} unique words ({s['tokens']} running words) from the test "
        f"splits of {len(s['treebanks'])} Universal Dependencies {s['ud_release']} Turkish treebanks.",
        "",
        "| Stemmer | Correct lemma | 95% interval | Search view: precision | Search view: recall |",
        "|---|---|---|---|---|",
    ]
    for name in res["systems"]:
        r = res["results"][name]
        a, g = r["accuracy"], r["search_view"]
        lo, hi = a["ci95"]
        lines.append(f"| {r['label']} | {a['correct']} of {a['total']} ({pct(a['accuracy'])}) | "
                     f"{pct(lo)} to {pct(hi)} | {pct(g['precision'])} | {pct(g['recall'])} |")
    kinds = [("changed_a_word_already_in_dictionary_form", "Changed a word already in dictionary form"),
             ("cut_too_much", "Cut too much"), ("cut_too_little", "Cut too little"), ("other", "Other")]
    lines += ["", "Wrong stems by kind (number of words):", "",
              "| Kind | " + " | ".join(res["results"][n]["label"] for n in res["systems"]) + " |",
              "|---|" + "---|" * len(res["systems"])]
    for key, label in kinds:
        cells = [str(res["results"][n]["error_types"].get(key, 0)) for n in res["systems"]]
        lines.append(f"| {label} | " + " | ".join(cells) + " |")
    lines += ["", "By word class (share with the correct lemma):", "",
              "| Word class | Words | " + " | ".join(res["results"][n]["label"] for n in res["systems"]) + " |",
              "|---|---|" + "---|" * len(res["systems"])]
    first = res["systems"][0]
    for pos, b in res["results"][first]["by_upos"].items():
        cells = [pct(res["results"][n]["by_upos"][pos]["accuracy"]) for n in res["systems"]]
        lines.append(f"| {pos} | {b['total']} | " + " | ".join(cells) + " |")
    lines += ["", "By treebank (share with the correct lemma):", "",
              "| Treebank | Words | " + " | ".join(res["results"][n]["label"] for n in res["systems"]) + " |",
              "|---|---|" + "---|" * len(res["systems"])]
    for tb, b in res["results"][first]["by_treebank"].items():
        cells = [pct(res["results"][n]["by_treebank"][tb]["accuracy"]) for n in res["systems"]]
        lines.append(f"| {tb} | {b['total']} | " + " | ".join(cells) + " |")
    return "\n".join(lines)


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data", default=str(root / "data" / "heldout" / "heldout.tsv"))
    ap.add_argument("--stemmer", required=True, help="path to the oz command-line tool")
    ap.add_argument("--json", help="write full results to this JSON file")
    ap.add_argument("--markdown", action="store_true", help="print only the Markdown tables")
    ap.add_argument("--no-snowball", action="store_true", help="skip Snowball")
    ap.add_argument("--dev-set", default=str(root / "data" / "test-corpus" / "ground-truth.tsv"),
                    help="the project's own test set, to report overlap with it")
    args = ap.parse_args()

    data = Path(args.data)
    if not data.exists():
        sys.exit(f"ERROR: {data} not found; run scripts/fetch_heldout.py first")
    rows, merged = load(data)
    words = sorted(merged)

    preds: dict[str, list[str]] = {"identity": list(words)}
    versions = {}
    if not args.no_snowball:
        try:
            preds["snowball"], versions["snowballstemmer"] = run_snowball(words)
        except ImportError:
            print("note: snowballstemmer is not installed; skipping Snowball (pip install snowballstemmer)",
                  file=sys.stderr)
    preds["oz"] = run_oz(args.stemmer, words, aggressive=False)
    preds["oz-aggressive"] = run_oz(args.stemmer, words, aggressive=True)
    systems = [s for s in SYSTEMS if s in preds]

    index = {w: i for i, w in enumerate(words)}
    gold_sets = [set(merged[w]["lemmas"]) for w in words]
    gold_main = [merged[w]["lemmas"].most_common(1)[0][0] for w in words]
    upos_main = [merged[w]["upos"].most_common(1)[0][0] for w in words]
    tokens = [merged[w]["tokens"] for w in words]
    dev_words = load_dev_words(Path(args.dev_set))
    not_in_dev = [w not in dev_words for w in words]

    results = {}
    flags_by_system = {}
    for name in systems:
        p = preds[name]
        flags = [p[i] in gold_sets[i] for i in range(len(words))]
        flags_by_system[name] = flags

        by_upos = defaultdict(list)
        for f, pos in zip(flags, upos_main):
            by_upos[pos].append(f)
        by_upos_out = {pos: acc_block(v) for pos, v in sorted(by_upos.items(), key=lambda kv: -len(kv[1]))}

        by_tb = defaultdict(list)
        for tb, w, lem, _pos, _n in rows:
            by_tb[tb].append(p[index[w]] in lem)
        by_tb_out = {tb: acc_block(v) for tb, v in sorted(by_tb.items(), key=lambda kv: -len(kv[1]))}

        tok_ok = sum(t for f, t in zip(flags, tokens) if f)
        errors = sorted(((tokens[i], words[i], p[i], gold_main[i]) for i in range(len(words)) if not flags[i]),
                        reverse=True)[:40]
        results[name] = {
            "label": LABELS[name],
            "accuracy": acc_block(flags),
            "token_weighted_accuracy": tok_ok / sum(tokens),
            "accuracy_without_words_in_project_test_set": acc_block([f for f, k in zip(flags, not_in_dev) if k]),
            "search_view": grouping(gold_main, p),
            "error_types": error_types(words, p, gold_sets),
            "by_upos": by_upos_out,
            "by_treebank": by_tb_out,
            "most_frequent_errors": [{"word": w, "stem": s, "lemma": g, "tokens": t} for t, w, s, g in errors],
        }

    comparisons = {}
    for a in ("oz", "oz-aggressive"):
        for b in ("snowball", "identity"):
            if a in flags_by_system and b in flags_by_system:
                comparisons[f"{a} minus {b}"] = paired_diff(flags_by_system[a], flags_by_system[b])

    stats_path = data.with_name("build_stats.json")
    build_stats = json.loads(stats_path.read_text(encoding="utf-8")) if stats_path.exists() else {}
    res = {
        "set": {
            "ud_release": build_stats.get("ud_release"),
            "treebanks": sorted({r[0] for r in rows}),
            "unique_words": len(words),
            "tokens": sum(tokens),
            "words_with_more_than_one_lemma": sum(len(s) > 1 for s in gold_sets),
            "words_also_in_project_test_set": sum(not k for k in not_in_dev),
            "build": build_stats,
        },
        "versions": versions,
        "systems": systems,
        "results": results,
        "paired_differences": comparisons,
    }

    if args.json:
        Path(args.json).write_text(json.dumps(res, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    if args.markdown:
        print(markdown(res))
        return

    s = res["set"]
    print(f"Held-out set: {s['unique_words']} unique words, {s['tokens']} running words, "
          f"{s['words_with_more_than_one_lemma']} words with more than one lemma, "
          f"{s['words_also_in_project_test_set']} words also in the project's own test set")
    print("lemma accuracy counts each unique word once; 'tokens' weights it by how often it occurs.")
    print("search P/R: pairs of words; per-word P/R: averaged over words (B-cubed).")
    print(f"{'system':28s} {'lemma accuracy':>26s} {'95% interval':>18s} {'tokens':>8s} "
          f"{'search P':>9s} {'search R':>9s} {'word P':>7s} {'word R':>7s}")
    for name in systems:
        r = results[name]
        a, g = r["accuracy"], r["search_view"]
        lo, hi = a["ci95"]
        print(f"{r['label']:28s} {a['correct']:7d} of {a['total']:6d} = {pct(a['accuracy']):>6s} "
              f"{pct(lo):>8s} to {pct(hi):>6s} {pct(r['token_weighted_accuracy']):>8s} "
              f"{pct(g['precision']):>9s} {pct(g['recall']):>9s} "
              f"{pct(g['per_word_precision']):>7s} {pct(g['per_word_recall']):>7s}")
    for name in systems:
        et = results[name]["error_types"]
        print(f"  {results[name]['label']} wrong stems: " + ", ".join(f"{k.replace('_', ' ')} {v}" for k, v in et.items()))
    for k, v in comparisons.items():
        lo, hi = v["ci95"]
        print(f"  {k}: {100 * v['difference']:+.1f} points (95% interval {100 * lo:+.1f} to {100 * hi:+.1f})")
    if args.json:
        print(f"wrote {args.json}")


if __name__ == "__main__":
    main()
