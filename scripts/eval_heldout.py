#!/usr/bin/env python3
"""Score stemmers on the held-out test set built by scripts/fetch_heldout.py.

Systems: Öz default, Öz --aggressive, Snowball Turkish (the `snowballstemmer` Python
package), and a baseline that returns every word unchanged.

Two views:
  * Lemma accuracy: the stem must equal the word's lemma in the treebank. A word that has
    several lemmas in the data counts as correct if the stem equals any of them. Each
    unique word counts once; the share of running words (each word weighted by how often
    it occurs) is given as well.
  * Search view: do inflected forms of the same lemma get the same stem, and forms of
    different lemmas get different stems? Pairwise precision and recall over all pairs
    of unique words, and the same averaged per word ("B-cubed"). This is what Snowball
    aims for; the stem does not have to be a real word.

95% intervals: words that share a lemma are not independent (`ol` alone has 194 forms in
the set), so intervals come from a bootstrap that resamples whole lemma groups. The
plain Wilson interval, which treats every word as independent, is kept in the JSON.

Usage:
    python3 scripts/fetch_heldout.py
    cargo build --release -p oz-cli
    python3 scripts/eval_heldout.py --stemmer target/release/oz --json heldout-results.json
    python3 scripts/eval_heldout.py --stemmer target/release/oz --markdown   # tables only
    python3 scripts/eval_heldout.py --stemmer target/release/oz --min-default 0.859   # CI gate

With --min-default the script fails (exit code 1) when Öz's default mode matches fewer than
that share of the words. Without it, it only reports numbers. scripts/eval_fresh.py runs the
same scoring on the fresh set.
"""

from __future__ import annotations

import argparse
import json
import math
import random
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

Z95 = 1.959963984540054
BOOTSTRAP_ROUNDS = 1000
BOOTSTRAP_SEED = 2027
SYSTEMS = ["identity", "snowball", "oz", "oz-aggressive"]
LABELS = {
    "identity": "Word unchanged (baseline)",
    "snowball": "Snowball Turkish",
    "oz": "Öz, default mode",
    "oz-aggressive": "Öz, `--aggressive`",
}
ERROR_KINDS = [
    ("changed_a_word_already_in_lemma_form", "Changed a word that was already the lemma"),
    ("shorter_than_lemma", "Stem is shorter than the lemma"),
    ("longer_than_lemma", "Stem is longer than the lemma"),
    ("other", "Other"),
]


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


def wilson(k: int, n: int) -> list[float]:
    if n == 0:
        return [float("nan"), float("nan")]
    p = k / n
    d = 1 + Z95 * Z95 / n
    c = p + Z95 * Z95 / (2 * n)
    h = Z95 * math.sqrt(p * (1 - p) / n + Z95 * Z95 / (4 * n * n))
    return [(c - h) / d, (c + h) / d]


def acc_block(flags: list[bool]) -> dict:
    k, n = sum(flags), len(flags)
    return {"correct": k, "total": n, "accuracy": k / n if n else None, "wilson_ci95": wilson(k, n)}


def percentile(sorted_vals: list[float], q: float) -> float:
    i = q * (len(sorted_vals) - 1)
    lo = math.floor(i)
    hi = min(lo + 1, len(sorted_vals) - 1)
    return sorted_vals[lo] + (sorted_vals[hi] - sorted_vals[lo]) * (i - lo)


def group_bootstrap(groups: list[int], flags: dict[str, list[bool]], tokens: list[int],
                    pairs_to_compare: list[tuple[str, str]]) -> dict:
    """95% percentile intervals from resampling whole lemma groups with replacement."""
    n_groups = max(groups) + 1
    size = [0] * n_groups
    tok = [0] * n_groups
    ok = {s: [0] * n_groups for s in flags}
    tok_ok = {s: [0] * n_groups for s in flags}
    for i, g in enumerate(groups):
        size[g] += 1
        tok[g] += tokens[i]
        for s, f in flags.items():
            if f[i]:
                ok[s][g] += 1
                tok_ok[s][g] += tokens[i]

    rng = random.Random(BOOTSTRAP_SEED)
    acc = {s: [] for s in flags}
    tacc = {s: [] for s in flags}
    diff = {f"{a} minus {b}": [] for a, b in pairs_to_compare}
    tdiff = {f"{a} minus {b}": [] for a, b in pairs_to_compare}
    for _ in range(BOOTSTRAP_ROUNDS):
        counts = Counter(rng.randrange(n_groups) for _ in range(n_groups))
        n = sum(size[g] * c for g, c in counts.items())
        t = sum(tok[g] * c for g, c in counts.items())
        round_acc, round_tacc = {}, {}
        for s in flags:
            round_acc[s] = sum(ok[s][g] * c for g, c in counts.items()) / n
            round_tacc[s] = sum(tok_ok[s][g] * c for g, c in counts.items()) / t
            acc[s].append(round_acc[s])
            tacc[s].append(round_tacc[s])
        for a, b in pairs_to_compare:
            diff[f"{a} minus {b}"].append(round_acc[a] - round_acc[b])
            tdiff[f"{a} minus {b}"].append(round_tacc[a] - round_tacc[b])

    def ci(vals):
        v = sorted(vals)
        return [percentile(v, 0.025), percentile(v, 0.975)]

    return {
        "accuracy": {s: ci(v) for s, v in acc.items()},
        "token_weighted_accuracy": {s: ci(v) for s, v in tacc.items()},
        "differences": {k: ci(v) for k, v in diff.items()},
        "token_weighted_differences": {k: ci(v) for k, v in tdiff.items()},
    }


def pairs(n: int) -> int:
    return n * (n - 1) // 2


def f1(p, r):
    if p is None or r is None:
        return None
    return 2 * p * r / (p + r) if p + r else 0.0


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
    """Sort the wrong stems into four kinds (checked in this order).

    'Shorter than the lemma' includes removing a derivational ending that the treebank keeps
    in the lemma (satıcı -> sat), not only cutting into the root.
    """
    c = Counter()
    for w, s, g in zip(words, preds, gold_sets):
        if s in g:
            continue
        if w in g:
            c["changed_a_word_already_in_lemma_form"] += 1
        elif any(len(s) < len(lem) and lem.startswith(s) for lem in g):
            c["shorter_than_lemma"] += 1
        elif any(len(s) > len(lem) and s.startswith(lem) for lem in g):
            c["longer_than_lemma"] += 1
        else:
            c["other"] += 1
    return {k: c.get(k, 0) for k, _ in ERROR_KINDS}


def load_dev_words(path: Path) -> set[str]:
    words = set()
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                words.add(line.split("\t")[0].strip())
    return words


def pct(x) -> str:
    return "n/a" if x is None else f"{100 * x:.1f}%"


def describe_heldout(s: dict) -> str:
    return (f"Held-out set: {s['unique_words']} unique words ({s['tokens']} running words) from the test "
            f"splits of {len(s['treebanks'])} Universal Dependencies {s['ud_release']} Turkish treebanks.")


def markdown(res: dict) -> str:
    s = res["set"]
    names = res["systems"]
    heads = " | ".join(res["results"][n]["label"] for n in names)
    lines = [s["description"], ""]
    gate = res.get("gate")
    if gate:
        verdict = "passes" if gate["passed"] else "**fails**"
        lines += [f"Regression gate: Öz's default mode must match at least {pct(gate['min_default'])} of the "
                  f"words. It matches {100 * gate['default_accuracy']:.2f}%, so the gate {verdict}.", ""]
    lines += [
        "| Stemmer | Matches the treebank lemma | 95% interval | Running words | "
        "Search view: precision | Search view: recall |",
        "|---|---|---|---|---|---|",
    ]
    for name in names:
        r = res["results"][name]
        a, g = r["accuracy"], r["search_view"]
        lo, hi = a["ci95"]
        prec = "none joined" if g["predicted_pairs"] == 0 else pct(g["precision"])
        lines.append(f"| {r['label']} | {a['correct']} of {a['total']} ({pct(a['accuracy'])}) | "
                     f"{pct(lo)} to {pct(hi)} | {pct(r['token_weighted_accuracy']['accuracy'])} | "
                     f"{prec} | {pct(g['recall'])} |")
    lines += ["", "Wrong stems by kind (number of words):", "", f"| Kind | {heads} |",
              "|---|" + "---|" * len(names)]
    for key, label in ERROR_KINDS:
        cells = [str(res["results"][n]["error_types"][key]) for n in names]
        lines.append(f"| {label} | " + " | ".join(cells) + " |")
    lines += ["", "By word class (share matching the lemma):", "", f"| Word class | Words | {heads} |",
              "|---|---|" + "---|" * len(names)]
    for pos, b in res["results"][names[0]]["by_upos"].items():
        cells = [pct(res["results"][n]["by_upos"][pos]["accuracy"]) for n in names]
        lines.append(f"| {pos} | {b['total']} | " + " | ".join(cells) + " |")
    lines += ["", "By treebank (share matching the lemma):", "", f"| Treebank | Words | {heads} |",
              "|---|---|" + "---|" * len(names)]
    for tb, b in res["results"][names[0]]["by_treebank"].items():
        cells = [pct(res["results"][n]["by_treebank"][tb]["accuracy"]) for n in names]
        lines.append(f"| {tb} | {b['total']} | " + " | ".join(cells) + " |")
    if res["paired_differences"]:
        lines += ["", "Differences (same words, 95% interval from resampling lemma groups):", ""]
        for k, v in res["paired_differences"].items():
            lo, hi = v["ci95"]
            tlo, thi = v["running_words_ci95"]
            lines.append(f"- {k}: {100 * v['difference']:+.1f} points ({100 * lo:+.1f} to {100 * hi:+.1f}); "
                         f"running words {100 * v['running_words_difference']:+.1f} "
                         f"({100 * tlo:+.1f} to {100 * thi:+.1f})")
    return "\n".join(lines)


def main(set_name: str = "Held-out set", data_file: str = "data/heldout/heldout.tsv",
         fetch_script: str = "scripts/fetch_heldout.py", describe=describe_heldout,
         word_lists: bool = True, doc: str = __doc__) -> None:
    """Score the stemmers on one set.

    `word_lists=False` leaves out the list of the most frequent wrong words, for a sealed set
    whose errors must not be read one by one.
    """
    root = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser(description=doc.split("\n")[0])
    ap.add_argument("--data", default=str(root / data_file))
    ap.add_argument("--stemmer", required=True, help="path to the oz command-line tool")
    ap.add_argument("--json", help="write full results to this JSON file")
    ap.add_argument("--markdown", action="store_true", help="print only the Markdown tables")
    ap.add_argument("--markdown-file", help="also append the Markdown tables to this file")
    ap.add_argument("--no-snowball", action="store_true", help="skip Snowball")
    ap.add_argument("--dev-set", default=str(root / "data" / "test-corpus" / "ground-truth.tsv"),
                    help="the project's own test set, to report overlap with it")
    ap.add_argument("--min-default", type=float,
                    help="fail if Öz's default mode matches fewer than this share of the words (e.g. 0.859)")
    args = ap.parse_args()

    data = Path(args.data)
    if not data.exists():
        sys.exit(f"ERROR: {data} not found; run {fetch_script} first")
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
    group_id = {lem: i for i, lem in enumerate(sorted(set(gold_main)))}
    groups = [group_id[g] for g in gold_main]

    flags_by_system = {name: [preds[name][i] in gold_sets[i] for i in range(len(words))] for name in systems}
    compare = [(a, b) for a in ("oz", "oz-aggressive") for b in ("snowball", "identity")
               if a in flags_by_system and b in flags_by_system]
    boot = group_bootstrap(groups, flags_by_system, tokens, compare)

    results = {}
    for name in systems:
        p, flags = preds[name], flags_by_system[name]

        by_upos = defaultdict(list)
        for f, pos in zip(flags, upos_main):
            by_upos[pos].append(f)
        by_upos_out = {pos: acc_block(v) for pos, v in sorted(by_upos.items(), key=lambda kv: -len(kv[1]))}

        by_tb = defaultdict(list)
        for tb, w, lem, _pos, _n in rows:
            by_tb[tb].append(p[index[w]] in lem)
        by_tb_out = {tb: acc_block(v) for tb, v in sorted(by_tb.items(), key=lambda kv: -len(kv[1]))}

        tok_ok = sum(t for f, t in zip(flags, tokens) if f)
        accuracy = acc_block(flags)
        accuracy["ci95"] = boot["accuracy"][name]
        results[name] = {
            "label": LABELS[name],
            "accuracy": accuracy,
            "token_weighted_accuracy": {"accuracy": tok_ok / sum(tokens),
                                        "ci95": boot["token_weighted_accuracy"][name]},
            "accuracy_without_words_in_project_test_set": acc_block([f for f, k in zip(flags, not_in_dev) if k]),
            "search_view": grouping(gold_main, p),
            "error_types": error_types(words, p, gold_sets),
            "by_upos": by_upos_out,
            "by_treebank": by_tb_out,
        }
        if word_lists:
            errors = sorted(((tokens[i], words[i], p[i], gold_main[i]) for i in range(len(words)) if not flags[i]),
                            reverse=True)[:40]
            results[name]["most_frequent_errors"] = [{"word": w, "stem": s, "lemma": g, "tokens": t}
                                                     for t, w, s, g in errors]

    comparisons = {}
    for a, b in compare:
        key = f"{a} minus {b}"
        d = (sum(flags_by_system[a]) - sum(flags_by_system[b])) / len(words)
        td = results[a]["token_weighted_accuracy"]["accuracy"] - results[b]["token_weighted_accuracy"]["accuracy"]
        comparisons[key] = {"difference": d, "ci95": boot["differences"][key],
                            "running_words_difference": td, "running_words_ci95": boot["token_weighted_differences"][key]}

    stats_path = data.with_name("build_stats.json")
    build_stats = json.loads(stats_path.read_text(encoding="utf-8")) if stats_path.exists() else {}
    res = {
        "set": {
            "name": set_name,
            "ud_release": build_stats.get("ud_release"),
            "treebanks": sorted({r[0] for r in rows}),
            "unique_words": len(words),
            "lemma_groups": len(group_id),
            "tokens": sum(tokens),
            "words_with_more_than_one_lemma": sum(len(s) > 1 for s in gold_sets),
            "words_also_in_project_test_set": sum(not k for k in not_in_dev),
            "build": build_stats,
        },
        "intervals": (f"ci95: percentile bootstrap over lemma groups, {BOOTSTRAP_ROUNDS} rounds, "
                      f"seed {BOOTSTRAP_SEED}; wilson_ci95: treats every word as independent"),
        "versions": versions,
        "systems": systems,
        "results": results,
        "paired_differences": comparisons,
    }
    res["set"]["description"] = describe(res["set"])

    gate = None
    if args.min_default is not None:
        got = results["oz"]["accuracy"]["accuracy"]
        gate = {"min_default": args.min_default, "default_accuracy": got, "passed": got >= args.min_default}
        res["gate"] = gate

    if args.json:
        Path(args.json).write_text(json.dumps(res, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    md = markdown(res)
    if args.markdown_file:
        with open(args.markdown_file, "a", encoding="utf-8") as f:
            f.write(md + "\n")
    if args.markdown:
        print(md)
        finish_gate(gate)
        return

    s = res["set"]
    print(f"{set_name}: {s['unique_words']} unique words in {s['lemma_groups']} lemma groups, "
          f"{s['tokens']} running words, {s['words_with_more_than_one_lemma']} words with more than one "
          f"lemma, {s['words_also_in_project_test_set']} words also in the project's own test set")
    print("'words' counts each unique word once; 'running' weights it by how often it occurs.")
    print("Intervals resample whole lemma groups. Search P/R: pairs of words; word P/R: per word (B-cubed).")
    print(f"{'system':28s} {'matches lemma':>25s} {'95% interval':>18s} {'running':>8s} "
          f"{'search P':>9s} {'search R':>9s} {'word P':>7s} {'word R':>7s}")
    for name in systems:
        r = results[name]
        a, g = r["accuracy"], r["search_view"]
        lo, hi = a["ci95"]
        print(f"{r['label']:28s} {a['correct']:7d} of {a['total']:6d} = {pct(a['accuracy']):>6s} "
              f"{pct(lo):>8s} to {pct(hi):>6s} {pct(r['token_weighted_accuracy']['accuracy']):>8s} "
              f"{pct(g['precision']):>9s} {pct(g['recall']):>9s} "
              f"{pct(g['per_word_precision']):>7s} {pct(g['per_word_recall']):>7s}")
    for name in systems:
        et = results[name]["error_types"]
        print(f"  {results[name]['label']} wrong stems: " + ", ".join(f"{k.replace('_', ' ')} {v}" for k, v in et.items()))
    for k, v in comparisons.items():
        lo, hi = v["ci95"]
        tlo, thi = v["running_words_ci95"]
        print(f"  {k}: {100 * v['difference']:+.1f} points (95% interval {100 * lo:+.1f} to {100 * hi:+.1f}); "
              f"running words {100 * v['running_words_difference']:+.1f} ({100 * tlo:+.1f} to {100 * thi:+.1f})")
    if args.json:
        print(f"wrote {args.json}")
    finish_gate(gate)


def finish_gate(gate: dict | None) -> None:
    if gate is None:
        return
    got, floor = 100 * gate["default_accuracy"], 100 * gate["min_default"]
    if not gate["passed"]:
        sys.exit(f"FAIL: Öz default mode matches {got:.2f}% of the words, below the floor of {floor:.2f}%")
    print(f"PASS: Öz default mode matches {got:.2f}% of the words (floor {floor:.2f}%)")


if __name__ == "__main__":
    main()
