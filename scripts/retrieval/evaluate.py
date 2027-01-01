#!/usr/bin/env python3
"""Score TREC run files: nDCG@10 and Recall@100, with paired bootstrap 95% intervals.

    python3 scripts/retrieval/evaluate.py --qrels qrels.jsonl --runs runs/ \
        --baseline none --compare snowball

Metrics follow trec_eval: hits are sorted by score, ties by document id in reverse order;
nDCG uses the relevance grade as the gain. Every labelled query counts; a query with no
hits scores 0. Needs numpy.
"""

import argparse
import json
import math
import os

import numpy as np

ORDER = ["none", "tr-lower", "snowball", "oz", "oz-aggressive"]


def read_qrels(path: str) -> dict[str, dict[str, int]]:
    qrels: dict[str, dict[str, int]] = {}
    with open(path, encoding="utf-8") as f:
        if path.endswith(".tsv"):
            next(f)
            rows = (line.rstrip("\n").split("\t") for line in f if line.strip())
            triples = ((q, d, int(s)) for q, d, s, *_ in rows)
        else:
            triples = (
                (str(r["query-id"]), str(r["corpus-id"]), int(r["score"]))
                for r in map(json.loads, filter(str.strip, f))
            )
        for q, d, s in triples:
            if s > 0:
                qrels.setdefault(q, {})[d] = s
    return qrels


def read_run(path: str) -> dict[str, list[str]]:
    hits: dict[str, list[tuple[float, str]]] = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            qid, _, doc, _, score, *_ = line.split()
            hits.setdefault(qid, []).append((float(score), doc))
    # trec_eval order: score descending, then document id descending.
    return {q: [d for _, d in sorted(h, reverse=True)] for q, h in hits.items()}


def ndcg_at(ranked: list[str], rel: dict[str, int], k: int) -> float:
    dcg = sum(rel.get(d, 0) / math.log2(i + 2) for i, d in enumerate(ranked[:k]))
    ideal = sorted(rel.values(), reverse=True)[:k]
    idcg = sum(g / math.log2(i + 2) for i, g in enumerate(ideal))
    return dcg / idcg if idcg > 0 else 0.0


def recall_at(ranked: list[str], rel: dict[str, int], k: int) -> float:
    return len(set(ranked[:k]) & rel.keys()) / len(rel)


def per_query(run: dict[str, list[str]], qrels, qids) -> dict[str, np.ndarray]:
    return {
        "nDCG@10": np.array([ndcg_at(run.get(q, []), qrels[q], 10) for q in qids]),
        "Recall@100": np.array([recall_at(run.get(q, []), qrels[q], 100) for q in qids]),
    }


def bootstrap(vectors: dict, resamples: int, seed: int) -> dict:
    """95% percentile interval of the mean of each vector, over resampled query sets.

    Every vector is resampled with the same query sets, so intervals of differences are paired.
    """
    keys = list(vectors)
    matrix = np.stack([vectors[k] for k in keys])  # (vectors, queries)
    n = matrix.shape[1]
    rng = np.random.default_rng(seed)
    means = []
    for start in range(0, resamples, 200):
        size = min(200, resamples - start)
        counts = rng.multinomial(n, np.full(n, 1.0 / n), size=size)  # (size, queries)
        means.append(counts @ matrix.T / n)
    means = np.concatenate(means)
    return {
        k: tuple(float(x) for x in np.percentile(means[:, i], [2.5, 97.5])) for i, k in enumerate(keys)
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--qrels", required=True)
    parser.add_argument("--runs", required=True, help="folder with <config>.run files")
    parser.add_argument("--baseline", default="none")
    parser.add_argument("--compare", default="snowball", help="second reference for oz rows")
    parser.add_argument("--resamples", type=int, default=10_000)
    parser.add_argument("--seed", type=int, default=20270101)
    parser.add_argument("--json", help="also write all numbers to this file")
    args = parser.parse_args()

    qrels = read_qrels(args.qrels)
    qids = sorted(qrels)
    names = [c for c in ORDER if os.path.exists(os.path.join(args.runs, f"{c}.run"))]
    scores = {c: per_query(read_run(os.path.join(args.runs, f"{c}.run")), qrels, qids) for c in names}

    vectors = {}
    for c in names:
        for metric, values in scores[c].items():
            vectors[(c, metric, None)] = values
            for ref in (args.baseline, args.compare):
                if ref in scores and ref != c:
                    vectors[(c, metric, ref)] = values - scores[ref][metric]
    intervals = bootstrap(vectors, args.resamples, args.seed)

    out: dict = {"queries": len(qids), "resamples": args.resamples, "seed": args.seed, "configs": {}}
    for c in names:
        entry = {}
        for metric, values in scores[c].items():
            row = {"mean": float(values.mean()), "ci95": intervals[(c, metric, None)]}
            for ref in (args.baseline, args.compare):
                key = (c, metric, ref)
                if key in vectors:
                    diff = vectors[key]
                    row[f"minus_{ref}"] = {
                        "mean": float(diff.mean()),
                        "ci95": intervals[key],
                        "better": int((diff > 0).sum()),
                        "worse": int((diff < 0).sum()),
                    }
            entry[metric] = row
        out["configs"][c] = entry

    def fmt(row) -> str:
        lo, hi = row["ci95"]
        return f"{row['mean']:.3f} [{lo:.3f}, {hi:.3f}]"

    def fmt_diff(row, ref) -> str:
        d = row.get(f"minus_{ref}")
        if d is None:
            return "–"
        lo, hi = d["ci95"]
        return f"{d['mean']:+.3f} [{lo:+.3f}, {hi:+.3f}]"

    print(f"{len(qids)} queries, {args.resamples} paired bootstrap resamples, seed {args.seed}\n")
    for metric in ("nDCG@10", "Recall@100"):
        print(f"| Analyzer | {metric} | minus {args.baseline} | minus {args.compare} |")
        print("|---|---|---|---|")
        for c in names:
            row = out["configs"][c][metric]
            print(f"| {c} | {fmt(row)} | {fmt_diff(row, args.baseline)} | {fmt_diff(row, args.compare)} |")
        print()
    if args.json:
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump(out, f, indent=2)


if __name__ == "__main__":
    main()
