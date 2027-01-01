#!/usr/bin/env python3
"""Download the Turkish retrieval test sets used by the oz-tantivy benchmark.

Every file is pinned to one dataset revision and checked against its SHA-256.

    python3 scripts/retrieval/fetch.py --out data/retrieval
"""

import argparse
import hashlib
import os
import sys
import urllib.request

HF = "https://huggingface.co/datasets"

SETS = {
    # WebFAQ Retrieval, Turkish test split. CC BY 4.0. Native Turkish FAQ pages.
    "webfaq-tr": {
        "base": f"{HF}/PaDaS-Lab/webfaq-retrieval/resolve/1abff20b9ea37abeec151bd8bcfa78c31a48f9fb/tur",
        "files": {
            "corpus.jsonl": "1ca2f5733ede11e65c444dc8f908452fa8debfb1e25c1a1d35fd6722d09233ca",
            "queries-test.jsonl": "d819c1daf5d5bd06d9802c3438b2ef29d22971e3891a0d95c55655a83043156c",
            "qrels-test.jsonl": "a03df09d7d3387fff5e61f1d83d2cb4556aeb023253c0b0c5b10b16d5d471976",
        },
    },
    # Turkish RAG Eval, passage level, 58 hand-written questions. CC BY-SA 4.0.
    "turkish-rag-eval": {
        "base": f"{HF}/RizgarOzan/turkish-rag-eval/resolve/d166363bd8d906154b56fbb7009787f2a8591fbe/passages",
        "files": {
            "corpus.jsonl": "82e6f9e51dda3da129873dcfc84426726f801ee07de6f28ba46b30bc22b577fc",
            "queries.jsonl": "a5658c60f9245f706a543025383dc74a30b9e3269387126a245e5d4e16716a06",
            "qrels/test.jsonl": "31e6ef0a75f28154f807f48119c857c926d4343609da9846f7cae4faeef405fc",
        },
    },
}


def sha256(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", required=True, help="folder to download into")
    parser.add_argument("--sets", default=",".join(SETS), help="comma-separated set names")
    args = parser.parse_args()

    ok = True
    for name in args.sets.split(","):
        spec = SETS[name]
        for rel, expected in spec["files"].items():
            path = os.path.join(args.out, name, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            if not (os.path.exists(path) and sha256(path) == expected):
                url = f"{spec['base']}/{rel}"
                print(f"downloading {url}", file=sys.stderr)
                urllib.request.urlretrieve(url, path)
            got = sha256(path)
            status = "ok" if got == expected else f"WRONG HASH {got}"
            ok &= got == expected
            print(f"{name}/{rel}: {status}")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
