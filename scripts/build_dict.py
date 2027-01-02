#!/usr/bin/env python3
"""Build Öz's root word list from the Zemberek-NLP lexicon, or from any other word list.

Reads Zemberek's text dictionaries (or a plain list given with --source) and writes two files:

  crates/oz-dict/data/roots.tsv         root<TAB>kinds   (one line per root, sorted by UTF-8 bytes)
  crates/oz-dict/data/alternations.tsv  surface<TAB>root (stem shapes that differ from the root)

Kinds: N = noun, adjective or adverb; V = verb root (infinitive minus -mak/-mek);
C = closed class (conjunction, pronoun, number, postposition, interjection, ...);
P = proper noun. One more letter is a mark, not a word class: F = the root takes front-vowel
suffixes although its last vowel is back (saat+te, hal+i, gol+ü), Zemberek's InverseHarmony.

Alternations cover three Zemberek attributes: LastVowelDrop (şehir -> şehr-),
Doubling (hak -> hakk-) and CompoundP3sg (hanımeli -> hanımel-).

Usage:
  python3 scripts/build_dict.py --zemberek DIR [--out crates/oz-dict/data]
  python3 scripts/build_dict.py --source FILE [--alternations FILE] [--out crates/oz-dict/data]

DIR is Zemberek's morphology/src/main/resources/tr folder; see crates/oz-dict/data/README.md for the
exact commit.

--source replaces the Zemberek list with your own. FILE is UTF-8 text with one root per line,
either `root` alone (a noun) or `root<TAB>kinds` with kinds made of N, V, C, P and F as above. Verbs
are given as roots (`gel`, not `gelmek`). Lines starting with # are skipped. --alternations adds
stem shapes as `surface<TAB>root` lines; without it alternations.tsv is left empty. Rebuild Öz
afterwards (cargo build); build.rs picks up the new files.
"""

import argparse
import hashlib
import os
import sys

# Files taken from Zemberek. Left out on purpose: tdk-obsolete.dict (obsolete words),
# proper-from-corpus.dict, person-names.dict and locations-tr.dict (tens of thousands of names,
# many of which are also ordinary words or inflected forms), abbreviations.dict, informal.dict.
SOURCES = ["master-dictionary.dict", "non-tdk.dict", "proper.dict"]

LETTERS = set("abcçdefgğhıijklmnoöprsştuüvyzâîûqwx")
VOWELS = set("aeıioöuüâîû")
CLOSED = {"Conj", "Postp", "Pron", "Det", "Num", "Interj", "Ques", "Dup"}
SKIP = {"Punc", "Abbrv"}
PLAIN = str.maketrans("âîû", "aiu")


def lower_tr(s: str) -> str:
    return s.replace("İ", "i").replace("I", "ı").lower()


def parse(line: str):
    """Return (word, pos set, attribute set) or None for blank/comment lines."""
    line = line.strip()
    if not line or line.startswith("##"):
        return None
    word, pos, attrs = line, set(), set()
    if "[" in line:
        word, rest = line.split("[", 1)
        rest = rest.rsplit("]", 1)[0]
        for part in rest.split(";"):
            if ":" not in part:
                continue
            key, val = part.split(":", 1)
            vals = {v.strip() for v in val.split(",") if v.strip()}
            key = key.strip()
            if key == "P":
                pos |= vals
            elif key == "A":
                attrs |= vals
    return word.strip(), pos, attrs


def drop_last_vowel(w: str) -> str | None:
    for i in range(len(w) - 1, -1, -1):
        if w[i] in VOWELS:
            return w[:i] + w[i + 1:] if i < len(w) - 1 else None
    return None


def strip_p3sg(w: str) -> str | None:
    if len(w) > 3 and w[-2] == "s" and w[-1] in "ıiuü" and w[-3] in VOWELS:
        return w[:-2]
    if len(w) > 2 and w[-1] in "ıiuü":
        return w[:-1]
    return None


def read_custom(path, alt_path, add_root, add_alt, checksums) -> int:
    """Read a plain list given with --source (and --alternations). Returns lines skipped."""
    skipped = 0
    for name, is_alt in [(path, False), (alt_path, True)]:
        if not name:
            continue
        data = open(name, "rb").read()
        checksums.append((os.path.basename(name), hashlib.sha256(data).hexdigest()))
        for n, raw in enumerate(data.decode("utf-8").splitlines(), 1):
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            fields = [f.strip() for f in line.split("\t")]
            word = lower_tr(fields[0])
            if is_alt:
                if len(fields) != 2:
                    sys.exit(f"{name}:{n}: expected surface<TAB>root")
                add_alt(word, lower_tr(fields[1]))
                continue
            kinds = fields[1] if len(fields) > 1 and fields[1] else "N"
            if len(fields) > 2 or not set(kinds) <= set("NVCPF") or not set(kinds) - {"F"}:
                sys.exit(f"{name}:{n}: expected root or root<TAB>kinds (kinds from N, V, C, P, F)")
            if any(c not in LETTERS for c in word):
                skipped += 1
                continue
            for k in kinds:
                add_root(word, k)
    return skipped


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    src = ap.add_mutually_exclusive_group(required=True)
    src.add_argument("--zemberek", help="Zemberek resources/tr folder")
    src.add_argument("--source", help="your own list: root or root<TAB>kinds per line")
    ap.add_argument("--alternations", help="with --source: surface<TAB>root per line")
    ap.add_argument("--out", default="crates/oz-dict/data", help="output folder (default crates/oz-dict/data)")
    args = ap.parse_args()
    if args.alternations and not args.source:
        ap.error("--alternations only goes with --source")

    roots: dict[str, set[str]] = {}
    alternations: dict[str, str] = {}
    skipped = 0

    def add_root(key: str, kind: str) -> None:
        for k in {key, key.translate(PLAIN)}:
            roots.setdefault(k, set()).add(kind)

    def add_alt(surface: str, root: str) -> None:
        for s, r in {(surface, root), (surface.translate(PLAIN), root.translate(PLAIN))}:
            alternations.setdefault(s, r)

    checksums = []
    if args.source:
        skipped = read_custom(args.source, args.alternations, add_root, add_alt, checksums)
    for name in SOURCES if args.zemberek else []:
        path = os.path.join(args.zemberek, name)
        data = open(path, "rb").read()
        checksums.append((name, hashlib.sha256(data).hexdigest()))
        for raw in data.decode("utf-8").splitlines():
            entry = parse(raw)
            if entry is None:
                continue
            word, pos, attrs = entry
            if pos & SKIP:
                skipped += 1
                continue
            w = lower_tr(word)
            if len(w) < 1 or any(c not in LETTERS for c in w):
                skipped += 1
                continue
            is_verb = (not pos or "Verb" in pos) and len(w) > 3 and w[-3:] in ("mak", "mek")
            if is_verb:
                add_root(w[:-3], "V")
                continue
            if "Prop" in pos or word[:1].isupper():
                add_root(w, "P")
            elif pos & CLOSED:
                add_root(w, "C")
            else:
                add_root(w, "N")
            if "InverseHarmony" in attrs:
                add_root(w, "F")
            if "LastVowelDrop" in attrs:
                s = drop_last_vowel(w)
                if s:
                    add_alt(s, w)
            if "Doubling" in attrs:
                add_alt(w + w[-1], w)
            if "CompoundP3sg" in attrs:
                s = strip_p3sg(w)
                if s:
                    add_alt(s, w)

    # An alternation is only useful when its surface is not already a root.
    alternations = {s: r for s, r in alternations.items() if s not in roots and r in roots}

    os.makedirs(args.out, exist_ok=True)
    if args.zemberek:
        header = "# Generated by scripts/build_dict.py from Zemberek-NLP; see crates/oz-dict/data/README.md.\n"
    else:
        header = f"# Generated by scripts/build_dict.py from {os.path.basename(args.source)}.\n"
    by_bytes = lambda kv: kv[0].encode("utf-8")
    with open(os.path.join(args.out, "roots.tsv"), "w", encoding="utf-8", newline="\n") as f:
        f.write(header)
        for k, kinds in sorted(roots.items(), key=by_bytes):
            f.write(f"{k}\t{''.join(sorted(kinds, key='NVCPF'.index))}\n")
    with open(os.path.join(args.out, "alternations.tsv"), "w", encoding="utf-8", newline="\n") as f:
        f.write(header)
        for s, r in sorted(alternations.items(), key=by_bytes):
            f.write(f"{s}\t{r}\n")

    counts = {k: sum(1 for v in roots.values() if k in v) for k in "NVCPF"}
    print(f"roots: {len(roots)} ({', '.join(f'{k}={v}' for k, v in counts.items())})")
    print(f"alternations: {len(alternations)}; skipped entries: {skipped}")
    for name, digest in checksums:
        print(f"sha256 {name} {digest}")


if __name__ == "__main__":
    sys.exit(main())
