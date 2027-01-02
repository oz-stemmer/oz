#!/usr/bin/env python3
"""Download and build the held-out test set (word -> lemma) from Universal Dependencies.

The set is built from the *test* split of eight Turkish treebanks in Universal
Dependencies release 2.19. Every file is pinned to a commit and checked against a
SHA-256 hash, so everyone builds the same set. The data is licensed CC BY-SA 4.0, so
it is downloaded here and not stored in this repository.

The rules (which words are kept, how lemmas are written) are described in
data/heldout/README.md. In short: lower-case every word the Turkish way, keep the
word classes a stemmer should handle, drop proper nouns, numbers, punctuation,
abbreviations, foreign words and typos, and keep one row per word and treebank.

Usage:
    python3 scripts/fetch_heldout.py                  # download, check, build
    python3 scripts/fetch_heldout.py --offline        # build from files already downloaded

Output (ignored by git):
    data/heldout/raw/*.conllu    the downloaded treebank files
    data/heldout/heldout.tsv     word, lemmas, word classes, token count, treebank
    data/heldout/build_stats.json
"""

from __future__ import annotations

import argparse
import hashlib
import http.client
import json
import sys
import time
import unicodedata
import urllib.request
from collections import Counter, defaultdict
from pathlib import Path

UD_RELEASE = "2.19"

# (treebank, file name, commit of the r2.19 tag, SHA-256 of the file)
TREEBANKS = [
    ("BOUN", "tr_boun-ud-test.conllu", "0def94a229dcbc28d32192b0138b560c075c6d87",
     "c7f234f6a7c1b7025f8cab9025239286836e971b653fb1dd3f266a84ac74dbeb"),
    ("GB", "tr_gb-ud-test.conllu", "340e6a09f4f1bc9fa3f8fc49045c60f38c3a58e3",
     "d7c9fc7c4a80efa9c9f720107ef557c8ce3824468613551712acbcd4c8afc0f0"),
    ("Kenet", "tr_kenet-ud-test.conllu", "642d945279766e7449fe32a30b398e9ba8f2ad14",
     "74eeefb83d2914b749aa85096ad038db1bd371dc75586d58afc2f78e441b6e74"),
    ("Penn", "tr_penn-ud-test.conllu", "524bb70cadf343ae1dca5ea7a67125dce6d4df48",
     "85845ebc49211199b815b5a20d46ddfa99c5bfddd42e881074b1a28ef1d43026"),
    ("Tourism", "tr_tourism-ud-test.conllu", "f33e770c6be7eac60df402a13a09c4195cc8c69f",
     "7735c10f1a9b0f58b6f2aa9fcc8880277594ec5ce5c2aef1605687e58ae16ba4"),
    ("Atis", "tr_atis-ud-test.conllu", "1196fd2525bbd0ef1f2349cec45d968f70dd49a5",
     "011de5ad556c78368712eb5aeaa67449a319e708b682a69001ca4bba17452ac5"),
    ("FrameNet", "tr_framenet-ud-test.conllu", "16a4385b9a2bbe341fbc185d387c41dfffbfe5f1",
     "0a6efc7910e3e931099e30a7a14be94dba21866b4403e9cb80e329ea20e50ec1"),
    ("TueCL", "tr_tuecl-ud-test.conllu", "4209b50c2303133c4e93b5499818c67c38e19383",
     "0a3916cecae0ecd5e2a18295e36b5ebe2c6dec90ce637ed9838fef4257466d92"),
]

URL = "https://raw.githubusercontent.com/UniversalDependencies/UD_Turkish-{tb}/{commit}/{file}"

# Word classes a stemmer is not asked to handle.
DROP_UPOS = {"PROPN", "NUM", "PUNCT", "SYM", "X"}
# Features that mark a token whose lemma is not a normal Turkish dictionary form.
DROP_FEATS = {"Abbr=Yes", "Foreign=Yes", "Typo=Yes"}
LETTERS = set("abcçdefgğhıijklmnoöpqrsştuüvwxyz")
CIRCUMFLEX = str.maketrans({"â": "a", "î": "i", "û": "u"})


def tr_lower(s: str) -> str:
    """Lower-case the Turkish way (I -> ı, İ -> i) and drop circumflex accents."""
    s = unicodedata.normalize("NFC", s)
    s = s.replace("I", "ı").replace("İ", "i").lower().replace("\u0307", "")
    return s.translate(CIRCUMFLEX)


def download(tb: str, file: str, commit: str, sha: str, raw_dir: Path, offline: bool) -> Path:
    path = raw_dir / file
    if not path.exists():
        if offline:
            sys.exit(f"ERROR: {path} is missing; run without --offline first")
        url = URL.format(tb=tb, commit=commit, file=file)
        print(f"downloading {url}", file=sys.stderr)
        for attempt in range(3):
            try:
                with urllib.request.urlopen(url, timeout=60) as resp:
                    data = resp.read()
                break
            except (OSError, http.client.HTTPException) as err:
                if attempt == 2:
                    sys.exit(f"ERROR: could not download {url}: {err}")
                time.sleep(5)
        digest = hashlib.sha256(data).hexdigest()
        if digest != sha:
            sys.exit(f"ERROR: {url} has SHA-256 {digest}, expected {sha}")
        path.write_bytes(data)
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if digest != sha:
        sys.exit(f"ERROR: {path} has SHA-256 {digest}, expected {sha}; delete it and run again")
    return path


def tokens(path: Path):
    """Yield (form, lemma, upos, feats, from_mwt) for each surface token.

    A multi-word token (for example `önemlidir` = `önemli` + `dir`) is kept as one
    word. Its lemma and word class come from its first part, which holds the root.
    """
    mwt_end = 0
    mwt_form = None
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            mwt_end = 0
            continue
        cols = line.split("\t")
        if len(cols) != 10:
            continue
        tid = cols[0]
        if "." in tid:  # empty node
            continue
        if "-" in tid:
            start, end = tid.split("-")
            mwt_end = int(end)
            mwt_form = (cols[1], int(start))
            continue
        i = int(tid)
        if mwt_end and i <= mwt_end:
            form, start = mwt_form
            if i == start:
                yield form, cols[2], cols[3], cols[5], True
            continue
        yield cols[1], cols[2], cols[3], cols[5], False


HEADER = [
    f"Held-out test set built from Universal Dependencies {UD_RELEASE} Turkish test splits.",
    "Data licence: CC BY-SA 4.0 (see data/heldout/README.md). Do not tune rules on it.",
]


def build(raw_files: list[tuple[str, Path]], out: Path, stats_out: Path,
          release: str = UD_RELEASE, header: list[str] = HEADER) -> dict:
    """Build the word -> lemma table. `release` and `header` describe the source in the output."""
    # (treebank, word) -> Counters of lemma and word class
    lemmas: dict[tuple[str, str], Counter] = defaultdict(Counter)
    upos: dict[tuple[str, str], Counter] = defaultdict(Counter)
    stats: dict = {"ud_release": release, "treebanks": {}}

    for tb, path in raw_files:
        read = kept = from_mwt = 0
        dropped: Counter = Counter()
        for form, lemma, pos, feats, is_mwt in tokens(path):
            read += 1
            if pos in DROP_UPOS:
                dropped[f"upos {pos}"] += 1
                continue
            feat_set = set(feats.split("|")) if feats != "_" else set()
            bad = sorted(feat_set & DROP_FEATS)
            if bad:
                dropped[bad[0]] += 1
                continue
            if lemma in ("_", "") or lemma == "null":
                dropped["no lemma"] += 1
                continue
            w, lem = tr_lower(form), tr_lower(lemma)
            if not w or not set(w) <= LETTERS or not lem or not set(lem) <= LETTERS:
                dropped["not only letters"] += 1
                continue
            kept += 1
            from_mwt += is_mwt
            lemmas[(tb, w)][lem] += 1
            upos[(tb, w)][pos] += 1
        words = sum(1 for (t, _) in lemmas if t == tb)
        stats["treebanks"][tb] = {
            "tokens_read": read,
            "tokens_kept": kept,
            "tokens_kept_from_multiword_tokens": from_mwt,
            "tokens_dropped": dict(sorted(dropped.items())),
            "unique_words": words,
        }

    all_words = {w for (_, w) in lemmas}
    merged: dict[str, set] = defaultdict(set)
    for (_, w), c in lemmas.items():
        merged[w].update(c)
    ambiguous = {w for w, s in merged.items() if len(s) > 1}
    stats["total"] = {
        "tokens_read": sum(t["tokens_read"] for t in stats["treebanks"].values()),
        "tokens_kept": sum(t["tokens_kept"] for t in stats["treebanks"].values()),
        "rows_word_and_treebank": len(lemmas),
        "unique_words": len(all_words),
        "unique_words_with_more_than_one_lemma": len(ambiguous),
    }

    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w", encoding="utf-8", newline="\n") as f:
        for line in header:
            f.write(f"# {line}\n")
        f.write("# word\tlemmas (lemma:count|...)\tword classes (UPOS:count|...)\ttokens\ttreebank\n")
        for (tb, w) in sorted(lemmas, key=lambda k: (k[0], k[1])):
            lc = "|".join(f"{k}:{v}" for k, v in lemmas[(tb, w)].most_common())
            pc = "|".join(f"{k}:{v}" for k, v in upos[(tb, w)].most_common())
            n = sum(lemmas[(tb, w)].values())
            f.write(f"{w}\t{lc}\t{pc}\t{n}\t{tb}\n")
    stats_out.write_text(json.dumps(stats, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return stats


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dir", default=str(root / "data" / "heldout"), help="output folder")
    ap.add_argument("--offline", action="store_true", help="do not download; use files already in <dir>/raw")
    args = ap.parse_args()

    out_dir = Path(args.dir)
    raw_dir = out_dir / "raw"
    raw_dir.mkdir(parents=True, exist_ok=True)
    raw_files = [(tb, download(tb, file, commit, sha, raw_dir, args.offline))
                 for tb, file, commit, sha in TREEBANKS]
    stats = build(raw_files, out_dir / "heldout.tsv", out_dir / "build_stats.json")
    t = stats["total"]
    print(f"UD {UD_RELEASE}: read {t['tokens_read']} tokens, kept {t['tokens_kept']}; "
          f"{t['unique_words']} unique words ({t['unique_words_with_more_than_one_lemma']} with more than one lemma)")
    for tb, s in stats["treebanks"].items():
        print(f"  {tb:9s} kept {s['tokens_kept']:6d} of {s['tokens_read']:6d} tokens, {s['unique_words']:5d} unique words")
    print(f"wrote {out_dir / 'heldout.tsv'}")


if __name__ == "__main__":
    main()
