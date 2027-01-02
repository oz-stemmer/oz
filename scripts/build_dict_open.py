#!/usr/bin/env python3
"""Build Öz's open-licence root word list from Google turkish-morphology and TRmorph.

This is the alternative to scripts/build_dict.py (Zemberek-NLP). It writes the same two files,
in the same format, into crates/oz-dict/data-open/:

  roots.tsv         root<TAB>kinds   (one line per root, sorted by UTF-8 bytes)
  alternations.tsv  surface<TAB>root (stem shapes that differ from the root)
  sources.sha256    SHA-256 of every input file, in `shasum -a 256 -c` format

Kinds: N = noun, adjective or adverb; V = verb root; C = closed class (conjunction, pronoun,
number, postposition, particle, interjection, ...); P = proper noun.

Alternations cover the same three stem changes as the Zemberek list: a dropped vowel
(şehir -> şehr-), a doubled consonant (hak -> hakk-) and a compound without its last suffix
(hanımeli -> hanımel-). Final consonant voicing (kitap -> kitab-) needs no table: Öz tries it
by rule for every stem.

Sources (see crates/oz-dict/data-open/README.md for commits and licences):

  --google   a checkout of https://github.com/google-research/turkish-morphology
             (Apache-2.0); files read: src/analyzer/lexicon/base/*.tsv
  --trmorph  a checkout of https://github.com/coltekin/TRmorph (MIT); files read: the
             lexicon/ files listed in TRMORPH_FILES below

Proper nouns (--names). Both sources list thousands of person names that are also ordinary
words or inflected forms (Döndü, Güler, Yıldır), and the stemmer stops at any word in the list.

  agree-guard  (default) names in Google's NNP list and in TRmorph's proper_noun or
               location_names list, not in TRmorph's person_names list, and not readable as a
               common root plus a common inflection (see reads_inflected)
  agree        the same without the last test
  guard        every name in Google's NNP list or TRmorph's proper_noun list that passes the
               last test
  all          every name in those two lists
  none         no proper nouns

Derived verbs (--derive), built with the derivation rules of Google's morphotactic model
(src/analyzer/morphotactics/model/noun.txt and verb.txt):

  las-lan  (default) noun + -lAş (güzelleş); noun + -lAn (kaynaklan), except when noun + -lA
           or noun + -l is a listed verb, because then noun + -lAn is that verb's passive
           (açıkla -> açıklan) or participle (katıl -> katılan)
  las      noun + -lAş only
  nouns    noun + -lA, -lAn, -lAş, as Google's rules give them
  all      nouns, plus the causative and passive of every verb root, with the classes Google
           gives each verb (yap -> yaptır, yapıl; oku -> okut, okun; a standard rule for verbs
           only TRmorph lists) and Google's follow-on rules (temizle -> temizlet; güzelleş ->
           güzelleştir)
  none     no derived verbs

The defaults were chosen on the training splits of six Universal Dependencies Turkish
treebanks, not on the held-out test splits; crates/oz-dict/data-open/README.md gives the
numbers.

Usage:
  python3 scripts/build_dict_open.py --google DIR --trmorph DIR [--out crates/oz-dict/data-open]
                                     [--names agree-guard|agree|guard|all|none]
                                     [--derive las-lan|las|nouns|all|none]
"""

import argparse
import hashlib
import os
import re
import sys

LETTERS = set("abcçdefgğhıijklmnoöprsştuüvyzâîûqwx")
VOWELS = set("aeıioöuüâîû")
FRONT = set("eiöüî")
ROUNDED = set("oöuüû")
PLAIN = str.maketrans("âîû", "aiu")

# ---------------------------------------------------------------------------------------------
# Google turkish-morphology

GOOGLE_DIR = os.path.join("src", "analyzer", "lexicon", "base")

# The Wikidata snapshot made by scripts/fetch_wikidata_names.py, and its groups that are kept
# without the inflection test.
WIKIDATA_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), os.pardir, "crates",
                             "oz-dict", "data-open", "wikidata-names.tsv")
WIKIDATA_KEEP = {"province", "country", "continent", "demonym", "language", "region", "area",
                 "other"}

# Tag -> kind. Tags not listed (abbreviations, punctuation, symbols, list markers, prefixes)
# are left out.
GOOGLE_KINDS = {
    "NN": "N", "NN-TEMP": "N", "JJ": "N", "JJN": "N", "RB": "N", "RB-TEMP": "N", "WRB": "N",
    "NNP": "P",
    "CC": "C", "DT": "C", "PDT": "C", "WDT": "C", "EX": "C", "IN": "C",
    "CD": "C", "CD-DIST": "C", "CD-ORD": "C", "DUP": "C", "UH": "C",
    "PRD": "C", "PRD-PNON": "C", "PRD-PNPOSS": "C", "PRI": "C", "PRP": "C", "PRP$": "C",
    "PRP-CASE": "C", "PRP-IRR": "C", "PRR": "C", "WP": "C",
    "EP": "C", "OP": "C", "RPC": "C", "RPNEG": "C", "RPQ": "C",
}
# Tags that Google's lexicon parser cross-classifies as common nouns (NN), so that the noun
# derivations -lA, -lAn, -lAş apply to them (src/analyzer/lexicon/tags.py).
GOOGLE_NOUN_CLASS = {"NN", "JJ", "JJN", "IN", "CD", "CD-DIST", "CD-ORD"}

# Markup in Google's `morphophonemics` column (src/analyzer/lexicon/README.md): marks that
# stand for a plain letter, and marks that are dropped. `?` (vowel drop) and `"` (doubling)
# are handled separately; `*...*` encloses the pronunciation of a foreign last syllable.
GOOGLE_MARK_LETTER = {"%": "o", "{": "a", "}": "u", "[": "â", "K": "k", "Ç": "ç", "E": "e"}
GOOGLE_MARK_DROP = set("^")
GOOGLE_VOICED = {"p": "b", "t": "d", "ç": "c", "k": "ğ"}


def google_surface(morph: str, drop: bool, double: bool) -> str | None:
    """Letters of a morphophonemics string; optionally with its vowel drop or doubling applied.
    A doubled consonant marked for voicing is spelled voiced (ret~" gives redd), as it appears
    before a suffix.

    Returns None when the string holds anything else (digits, dots, unknown marks).
    """
    s = re.sub(r"\*[^*]*\*", "", morph)
    out: list[str] = []
    voiced = False  # `~` right after p, t, ç or k: that consonant is voiced before a vowel
    for ch in s:
        if ch == "?":
            if drop and out and out[-1] in VOWELS:
                out.pop()
        elif ch == '"':
            if double and out:
                if voiced:
                    out[-1] = GOOGLE_VOICED[out[-1]]
                out.append(out[-1])
        elif ch == "~":
            voiced = bool(out) and out[-1] in GOOGLE_VOICED
        elif ch in GOOGLE_MARK_DROP:
            continue
        elif ch in GOOGLE_MARK_LETTER:
            out.append(GOOGLE_MARK_LETTER[ch])
            voiced = False
        else:
            out.append(ch)
            voiced = False
    word = lower_tr("".join(out))
    return word if word and set(word) <= LETTERS else None


def google_verb_class(tag: str) -> tuple[str, str]:
    """(passive, causative) classes of a verb tag such as VB-HL-AR-DHR -> ("HL", "DHR")."""
    parts = tag.split("-")
    return parts[1], parts[3]


# ---------------------------------------------------------------------------------------------
# TRmorph

# lexicon/ files used. Left out on purpose: the large name lists person_names,
# person_names.foreign and location_names (tens of thousands of names, many of them also
# ordinary words or inflected forms; location_names and person_names are read only as filters
# by --names agree), abbreviation, alpha, childes-forms, clitics, common_typos, emoticon,
# part_word, punctuation, reduplication.part, symbol, tinglish, todo.
TRMORPH_FILES = [
    "adjective", "adverb", "circumflex", "conjunction", "determiner", "interjection", "new-items",
    "noun", "onomatopoeia", "postposition", "pronoun", "proper_noun", "qwords",
    "reduplication", "verb", "verb_la",
]


def trmorph_kind(cls: str) -> str | None:
    """Kind of a TRmorph continuation class, or None to leave the entry out."""
    if cls.endswith("_abbr") or cls in ("Sym", "NPperson", "NPPart") or "Part" in cls:
        return None
    if cls == "V" or cls.startswith("V_"):
        return "V"
    if cls.startswith("NP"):
        return "P"
    if cls in ("N", "Ntime", "Nfamily", "Ncomp", "Adj", "AdjNcomp", "Adv", "AdvTime", "AdvHep"):
        return "N"
    return "C"  # pronouns, postpositions, conjunctions, determiners, question words, ...


# Classes that take the noun derivations -lA, -lAn, -lAş (nouns and adjectives, as in Google).
TRMORPH_NOUN_CLASS = {"N", "Ntime", "Nfamily", "Adj"}

TRMORPH_VOWEL = {"A": "a", "I": "ı", "O": "o", "U": "u", "Â": "â", "Î": "î", "Ô": "ô", "Û": "û"}
# ^k ^t ^p ^c ^g: a final consonant that is voiced before a vowel. (citation, before a vowel)
TRMORPH_VOICING = {"k": ("k", "ğ"), "t": ("t", "d"), "p": ("p", "b"), "c": ("ç", "c"),
                   "g": ("g", "ğ")}
TRMORPH_SILENT = ("FUV", "FRV", "BUV", "BRV", "VC", "UC")


class Token:
    """One letter of a TRmorph entry, with the marks that bear on it."""

    def __init__(self, ch: str, voiced: str | None = None, palatal: bool = False):
        self.ch = ch            # citation letter
        self.voiced = voiced    # letter before a vowel, if it changes
        self.palatal = palatal  # a palatalized vowel (^pA ...): suffixes take front vowels
        self.drop = False       # @DEL@ follows: this vowel drops before a vowel
        self.double = False     # @DUP@ precedes: this consonant doubles before a vowel


def trmorph_tokens(entry: str) -> list[Token] | None:
    """Split the upper side of a TRmorph entry into letters; None for multi-word entries."""
    out: list[Token] = []
    pending_dup = False
    i = 0
    while i < len(entry):
        c = entry[i]
        if c == "ˈ":  # stress mark
            i += 1
        elif c == "@":
            j = entry.find("@", i + 1)
            if j < 0:
                return None
            mark = entry[i + 1:j]
            if mark == "DEL" and out:
                out[-1].drop = True
            elif mark == "DUP":
                pending_dup = True
            i = j + 1
        elif c == "^":
            rest = entry[i + 1:]
            if rest[:1] == "p" and rest[1:2] in TRMORPH_VOWEL:
                out.append(Token(TRMORPH_VOWEL[rest[1]], palatal=True))
                i += 3
            elif rest[:1] == "s" and rest[1:].startswith(TRMORPH_SILENT):
                i += 2 + next(len(s) for s in TRMORPH_SILENT if rest[1:].startswith(s))
            elif rest[:1] in TRMORPH_VOICING:
                cit, voiced = TRMORPH_VOICING[rest[0]]
                out.append(Token(cit, voiced=voiced))
                i += 2
            else:
                return None
        elif c == "%":
            if entry[i + 1:i + 2] in (" ", ""):
                return None
            out.append(Token(entry[i + 1]))
            i += 2
        elif c.isspace():
            return None
        else:
            out.append(Token(c))
            i += 1
        if pending_dup and out and out[-1].ch not in VOWELS and c not in "@ˈ":
            out[-1].double = True
            pending_dup = False
    return out


def spell(tokens: list[Token], drop: bool = False, double: bool = False,
          before_vowel: bool = False) -> str:
    """Spelling of a token list. A voicing consonant is voiced inside the word (vecih) and
    plain at its end (ağaç), or voiced there too with before_vowel. With drop or double, the
    vowel drop or the doubling is applied."""
    letters = []
    last = len(tokens) - 1
    for i, t in enumerate(tokens):
        if drop and t.drop:
            continue
        ch = t.voiced if t.voiced and (i < last or before_vowel) else t.ch
        letters.append(ch * 2 if double and t.double else ch)
    return lower_tr("".join(letters))


def trmorph_compound(tokens: list[Token]) -> str:
    """Root of a TRmorph compound (Ncomp): the stem plus -(s)I, e.g. masaüst -> masaüstü,
    insanoğul -> insanoğlu (with its vowel drop), gülsu -> gülsuyu."""
    kept = [t for t in tokens if not t.drop]
    vowels = [t for t in kept if lower_tr(t.ch) in VOWELS]
    last = vowels[-1] if vowels else None
    v = lower_tr(last.ch) if last else "e"
    front = v in FRONT or (last is not None and last.palatal)
    high = ("ü" if v in ROUNDED else "i") if front else ("u" if v in ROUNDED else "ı")
    stem = spell(tokens, drop=True, before_vowel=True)
    if stem.endswith("su"):
        return stem + "yu"
    return stem + ("s" if lower_tr(kept[-1].ch) in VOWELS else "") + high


# ---------------------------------------------------------------------------------------------
# Derivation (Google's morphotactic model)


def harmony(word: str) -> tuple[bool, bool]:
    """(front, rounded) of the last vowel of word."""
    for ch in reversed(word):
        if ch in VOWELS:
            return ch in FRONT, ch in ROUNDED
    return True, False


def suffix(word: str, meta: str, palatal: bool = False) -> str:
    """word + a meta-morpheme (A = a/e, H = ı/i/u/ü, D = d/t), with vowel harmony and D
    devoicing after a voiceless consonant. No buffer letters are needed for the suffixes
    used here: all start with a consonant or are only used after a consonant."""
    front, rounded = harmony(word)
    front = front or palatal
    out = []
    prev = word[-1]
    for ch in meta:
        if ch == "A":
            ch = "e" if front else "a"
        elif ch == "H":
            ch = ("ü" if rounded else "i") if front else ("u" if rounded else "ı")
        elif ch == "D":
            ch = "t" if prev in "çfhkpsşt" else "d"
        out.append(ch)
        prev = ch
    return word + "".join(out)


def causative(verb: str, cls: str) -> str | None:
    """Google's causative classes: DHR -DHr (yaptır), T -t (okut), HR -Hr (bitir),
    HT -Ht (korkut), AR -Ar (çıkar), NO none."""
    return {
        "DHR": lambda: suffix(verb, "DHr"),
        "T": lambda: verb + "t",
        "HR": lambda: suffix(verb, "Hr"),
        "HT": lambda: suffix(verb, "Ht"),
        "AR": lambda: suffix(verb, "Ar"),
    }.get(cls, lambda: None)()


def passive(verb: str, cls: str) -> str:
    """Google's passive classes: HL -Hl (yapıl), HN -Hn (alın), ON -n after a vowel (okun)."""
    if verb[-1] in VOWELS:
        return verb + "n"
    return suffix(verb, "Hn" if cls == "HN" else "Hl")


def default_verb_class(verb: str) -> tuple[str, str]:
    """(passive, causative) class for a verb Google does not list, by the usual rule: -t after
    a vowel or after r/l in a longer root, else -DHr; passive -n after a vowel, -Hn after l,
    else -Hl."""
    syllables = sum(ch in VOWELS for ch in verb)
    if verb[-1] in VOWELS or (verb[-1] in "rl" and syllables > 1):
        cau = "T"
    else:
        cau = "DHR"
    pas = "ON" if verb[-1] in VOWELS else ("HN" if verb[-1] == "l" else "HL")
    return pas, cau


# Endings checked by --names guard: common noun and verb inflections, with the class of root
# they attach to. A name is left out when it reads as a common root plus one of them.
GUARD_NOMINAL = ("lar ler ı i u ü yı yi yu yü a e ya ye da de ta te dan den tan ten ın in un ün "
                 "nın nin nun nün la le yla yle sı si su sü ım im um üm lı li lu lü sız siz suz "
                 "süz lık lik luk lük cı ci cu cü çı çi çu çü ca ce ça çe dır dir dur dür tır "
                 "tir tur tür").split()
GUARD_VERBAL = ("dı di du dü tı ti tu tü mış miş muş müş ar er ır ir ur ür r an en yan yen ma "
                "me mak mek acak ecek yacak yecek sa se yor ıyor iyor uyor üyor dık dik duk dük "
                "tık tik tuk tük ıp ip up üp arak erek ınca ince unca ünce ıl il ul ül").split()


def reads_inflected(word: str, roots: dict[str, set[str]], alternations: dict[str, str],
                    nominal: list[str] = GUARD_NOMINAL, verbal: list[str] = GUARD_VERBAL) -> bool:
    """True when word is a listed common root (at least two letters) plus one common
    inflection."""
    def common(stem: str, is_verb: bool) -> bool:
        shapes = {stem, alternations.get(stem, "")}
        if stem and stem[-1] in "bcdğg":
            shapes.add(stem[:-1] + {"b": "p", "c": "ç", "d": "t", "ğ": "k", "g": "k"}[stem[-1]])
        for s in shapes:
            kinds = roots.get(s, set()) - {"P"}
            if len(s) >= 2 and (("V" in kinds) if is_verb else (kinds - {"V"})):
                return True
        return False

    for is_verb, endings in ((False, nominal), (True, verbal)):
        for e in endings:
            if word.endswith(e) and common(word[: -len(e)], is_verb):
                return True
    return False


# Verb endings checked by --inflected (see inflected_entry): tense, person, negative, passive,
# conditional, converb and verbal-noun endings. Not the participle -(y)An: the treebanks keep
# many such words whole (geçen, çalışan).
INFL_VERBAL = ("dı di du dü tı ti tu tü mış miş muş müş ar er ır ir ur ür r ma me mak mek acak "
               "ecek yacak yecek sa se yor ıyor iyor uyor üyor ıp ip up üp arak erek ınca ince "
               "unca ünce ıl il ul ül madı medi mamış memiş maz mez sın sin sun sün ırım irim "
               "urum ürüm rım rim alım elim").split()
# Genitive, first- and second-person possessive and plural endings of a pronoun (onun, benim,
# bizler).
PRONOUN_ENDINGS = ("ın in un ün nın nin nun nün ım im um üm ımız imiz umuz ümüz ınız iniz unuz "
                   "ünüz lar ler").split()


def inflected_entry(word: str, roots: dict[str, set[str]], alternations: dict[str, str],
                    listed_by: dict[str, set[str]], pronouns: set[str],
                    exempt: set[str]) -> str | None:
    """Which rule marks a headword as an inflected form of another listed word (--inflected):

    - "closed": a closed-class word (kind C only) that is a pronoun plus a genitive,
      possessive or plural ending: onun (o), benim (ben), bunun (bu), bizler (biz);
    - "single": a word that only one of the two sources lists and that reads as a listed verb
      plus one verb ending (INFL_VERBAL): oldu, olsa, olmadı (ol), kalma (kal), sanırım (san).
      Words both sources list, such as dolma and yazma, are kept: two separate lists agree that
      they are words of their own. Verbs and pronouns are kept too, and so are the words in
      exempt: numbers (altı is not al + -tı), sound words (takır) and compounds.
      Case forms are not tested: a test for them also removed loanwords such as sandalya
      (sandal + -ya), and the treebanks keep many closed-class case forms (bana, bundan) whole.

    None when neither rule applies.
    """
    kinds = roots[word]
    if kinds == {"C"}:
        for e in PRONOUN_ENDINGS:
            if word.endswith(e) and word[: -len(e)] in pronouns:
                return "closed"
    if "V" in kinds or len(listed_by.get(word, ())) != 1 or word in exempt or word in pronouns:
        return None
    return "single" if reads_inflected(word, roots, alternations, [], INFL_VERBAL) else None


# ---------------------------------------------------------------------------------------------


def lower_tr(s: str) -> str:
    return s.replace("İ", "i").replace("I", "ı").lower()


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--google", required=True, help="turkish-morphology checkout")
    ap.add_argument("--trmorph", required=True, help="TRmorph checkout")
    ap.add_argument("--out", default="crates/oz-dict/data-open",
                    help="output folder (default crates/oz-dict/data-open)")
    ap.add_argument("--derive", choices=["none", "las", "las-lan", "nouns", "all"],
                    default="las-lan", help="derived verbs to add (default las-lan)")
    ap.add_argument("--names", choices=["agree-guard", "agree", "guard", "all", "none"],
                    default="agree-guard", help="proper nouns to keep (default agree-guard)")
    ap.add_argument("--wikidata", default=WIKIDATA_FILE,
                    help="Wikidata name list (default crates/oz-dict/data-open/wikidata-names.tsv)")
    ap.add_argument("--wikidata-names", choices=["guard", "guard-all", "all", "none"],
                    default="guard", help="Wikidata names to add (default guard)")
    ap.add_argument("--inflected", choices=["drop", "closed", "single", "keep"], default="drop",
                    help="headwords that are inflected forms of another word (default drop)")
    args = ap.parse_args()

    roots: dict[str, set[str]] = {}
    alternations: dict[str, str] = {}
    nouns: dict[str, bool] = {}          # noun-class roots for -lA/-lAn/-lAş -> palatal?
    verbs: dict[str, tuple[str, str]] = {}  # verb root -> (passive, causative) class
    names: dict[str, set[str]] = {}      # proper noun -> lists it is in (G, T, L, X)
    listed_by: dict[str, set[str]] = {}  # common root -> sources that list it (G, T)
    pronouns: set[str] = set()           # words either source lists as a pronoun
    exempt: set[str] = set()             # compounds, numbers, sound words (see inflected_entry)
    name_shapes: dict[str, str] = {}     # compound proper noun -> its stem without -(s)I
    checksums: list[tuple[str, str]] = []
    skipped = 0

    def add_root(key: str, kind: str, source: str = "") -> None:
        for k in {key, key.translate(PLAIN)}:
            roots.setdefault(k, set()).add(kind)
            if source:
                listed_by.setdefault(k, set()).add(source)

    def add_alt(surface: str, root: str) -> None:
        for s, r in {(surface, root), (surface.translate(PLAIN), root.translate(PLAIN))}:
            if s != r:
                alternations.setdefault(s, r)

    def read(base: str, rel: str) -> str:
        data = open(os.path.join(base, rel), "rb").read()
        checksums.append((rel, hashlib.sha256(data).hexdigest()))
        return data.decode("utf-8")

    # Google: one TSV per tag group; columns tag, root, morphophonemics, features, is_compound.
    gdir = os.path.join(args.google, GOOGLE_DIR)
    for name in sorted(os.listdir(gdir)):
        if not name.endswith(".tsv"):
            continue
        rel = os.path.join(GOOGLE_DIR, name).replace(os.sep, "/")
        lines = read(args.google, rel).splitlines()
        for line in lines[1:]:
            if not line.strip():
                continue
            tag, root, morph, _features, compound = line.split("\t")
            kind = "V" if tag.startswith("VB-") else GOOGLE_KINDS.get(tag)
            w = lower_tr(root)
            if kind is None or not w or not set(w) <= LETTERS:
                skipped += 1
                continue
            if kind == "P":
                names.setdefault(w, set()).add("G")
                continue
            add_root(w, kind, "G")
            if tag.startswith(("PR", "WP")):
                pronouns.add(w)
            if tag.startswith("CD") or tag == "DUP":
                exempt.add(w)  # numbers and the halves of doubled sound words (takır takır)
            if kind == "V":
                verbs.setdefault(w, google_verb_class(tag))
                continue
            palatal = any(m in morph for m in "%{}[")
            if tag in GOOGLE_NOUN_CLASS and compound == "FALSE":
                nouns[w] = nouns.get(w, False) or palatal
            if morph == "~":
                continue
            if compound == "TRUE":
                exempt.update({w, w.translate(PLAIN)})
                base = google_surface(morph, drop=False, double=False)
                if base:
                    add_alt(base, w)
                continue
            if google_surface(morph, drop=False, double=False) != w:
                continue  # the marks do not spell the root: do not guess its stem shape
            if "?" in morph:
                s = google_surface(morph, drop=True, double=False)
                if s:
                    add_alt(s, w)
            if '"' in morph:
                s = google_surface(morph, drop=False, double=True)
                if s:
                    add_alt(s, w)

    # TRmorph: lexc lines `entry<spaces>Class;` with `!` comments.
    name_lists = ({"location_names": "L", "person_names": "X"} if args.names.startswith("agree")
                  else {})
    for name in TRMORPH_FILES + list(name_lists):
        rel = f"lexicon/{name}"
        for raw in read(args.trmorph, rel).splitlines():
            line = re.split(r"(?<!%)!", raw, maxsplit=1)[0].strip()
            if not line:
                continue
            m = re.match(r"^(.*?)\s+([^\s;]+)\s*;$", line)
            if not m:
                skipped += 1
                continue
            entry, cls = m.groups()
            kind = trmorph_kind(cls)
            upper = re.split(r"(?<!%):", entry, maxsplit=1)[0]
            tokens = trmorph_tokens(upper)
            if name in name_lists:
                if tokens:
                    names.setdefault(spell(tokens), set()).add(name_lists[name])
                continue
            if kind is None or not tokens:
                skipped += 1
                continue
            if name == "new-items" and (kind == "P" or upper[:1].isupper()):
                # new-items adds thousands of foreign names and abbreviations, some of them
                # tagged as nouns or adjectives; keep only its lowercase common words.
                skipped += 1
                continue
            citation = spell(tokens)
            compound = cls.endswith("comp")
            w = trmorph_compound(tokens) if compound else citation
            if not set(w) <= LETTERS or not set(citation) <= LETTERS:
                skipped += 1
                continue
            if kind == "P":
                names.setdefault(w, set()).add("T")
                if compound:
                    name_shapes.setdefault(w, citation)
                continue
            add_root(w, kind, "T")
            if name == "pronoun" or (name == "qwords" and "Prn" in cls):
                pronouns.add(w)
            if name == "onomatopoeia" or cls.startswith("Num"):
                exempt.update({w, w.translate(PLAIN)})
            if kind == "V":
                verbs.setdefault(w, default_verb_class(w))
                continue
            if compound:
                exempt.update({w, w.translate(PLAIN)})
                add_alt(citation, w)
                continue
            if cls in TRMORPH_NOUN_CLASS:
                nouns[w] = nouns.get(w, False) or any(t.palatal for t in tokens)
            if any(t.drop for t in tokens):
                s = spell(tokens, drop=True)
                if set(s) <= LETTERS:
                    add_alt(s, w)
            if any(t.double for t in tokens):
                s = spell(tokens, double=True, before_vowel=True)
                if set(s) <= LETTERS:
                    add_alt(s, w)

    # Headwords that are inflected forms of another listed word (onun, oldu, kalma): the
    # stemmer stops at any listed word, so they would keep the inflection (see inflected_entry).
    dropped: list[str] = []
    if args.inflected != "keep":
        for w in sorted(roots):
            rule = inflected_entry(w, roots, alternations, listed_by, pronouns, exempt)
            if rule and args.inflected in ("drop", rule):
                dropped.append(w)
        for w in dropped:
            del roots[w]
            nouns.pop(w, None)

    # Proper nouns. Both sources list many person names that are also ordinary words or
    # inflected forms (Döndü, Güler, Yıldır), and the stemmer stops at any known word.
    kept_names = 0
    for w, where in sorted(names.items()):
        if args.names == "none":
            continue
        if args.names.startswith("agree") and not (
                "G" in where and where & {"T", "L"} and "X" not in where):
            continue
        if args.names.endswith("guard") and w not in roots and reads_inflected(w, roots, alternations):
            continue
        if not set(w) <= LETTERS:
            continue
        kept_names += 1
        add_root(w, "P")
        if w in name_shapes:
            add_alt(name_shapes[w], w)

    # Well-known names from Wikidata (CC0): provinces, districts, states, capitals, languages
    # and the other groups in scripts/fetch_wikidata_names.py. The groups in WIKIDATA_KEEP are
    # kept as they are (bursa, asya, türkçe); the others, and with guard-all every group, go
    # through the same inflection test as the names above (bağlar is bağ + -lar).
    wikidata_added = 0
    if args.wikidata_names != "none":
        groups: dict[str, set[str]] = {}
        for line in open(args.wikidata, encoding="utf-8").read().splitlines():
            if line.startswith("#") or not line.strip():
                continue
            group, w, _qid, _label = line.split("\t")
            groups.setdefault(w, set()).add(group)
        for w, gs in sorted(groups.items()):
            guarded = args.wikidata_names == "guard-all" or (
                args.wikidata_names == "guard" and not gs & WIKIDATA_KEEP)
            if guarded and w not in roots and reads_inflected(w, roots, alternations):
                continue
            if not set(w) <= LETTERS:
                continue
            if "P" not in roots.get(w, ()):
                wikidata_added += 1
            add_root(w, "P")

    # Derived verbs, by the rules of Google's morphotactic model.
    derived = 0
    if args.derive != "none":
        new: set[str] = set()
        # Passive participles of listed verbs (ver -> verilen, et -> edilen), which noun + -lAn
        # can spell too (veri + -len).
        participles: set[str] = set()
        for verb in verbs:
            shapes = {verb}
            if verb[-1] in GOOGLE_VOICED:
                shapes.add(verb[:-1] + GOOGLE_VOICED[verb[-1]])
            for v in shapes:
                for p in {suffix(v, "Hl"), suffix(v, "Hn")} | ({v + "n"} if v[-1] in VOWELS else set()):
                    participles.add(suffix(p, "An"))
        for noun, palatal in nouns.items():
            if len(noun) < 2:
                continue
            la = suffix(noun, "lA", palatal)
            new.add(suffix(noun, "lAş", palatal))
            if args.derive == "las":
                continue
            if args.derive == "las-lan":
                # noun + -lAn can also be the passive of the verb noun + -lA (açıkla ->
                # açıklan), the participle of the verb noun + -l (katıl -> katılan) or the
                # passive participle of another verb (veri + -len = ver + -il + -en). When that
                # verb is listed, the stemmer should reach it, so -lAn is not added.
                lan = suffix(noun, "lAn", palatal)
                if ("V" not in roots.get(la, ()) and "V" not in roots.get(la[:-1], ())
                        and lan not in participles):
                    new.add(lan)
                continue
            new.update({la, suffix(noun, "lAn", palatal)})
            if args.derive == "all":
                # -lA verbs take the -t causative and the -n passive; -lAn and -lAş verbs
                # take -DHr (DER-NOUN-VB-* in model/noun.txt).
                new.update({la + "t", suffix(noun, "lAnDHr", palatal),
                            suffix(noun, "lAşDHr", palatal)})
        if args.derive == "all":
            for verb, (pas, cau) in verbs.items():
                c = causative(verb, cau)
                if c:
                    new.add(c)
                new.add(passive(verb, pas))
        for v in sorted(new):
            # A form that is already listed (aslan, kaplan) is that word, not a new verb.
            if set(v) <= LETTERS and v not in roots:
                derived += 1
                add_root(v, "V")

    # An alternation is only useful when its surface is not already a root.
    alternations = {s: r for s, r in alternations.items() if s not in roots and r in roots}

    os.makedirs(args.out, exist_ok=True)
    header = ("# Generated by scripts/build_dict_open.py from Google turkish-morphology and "
              "TRmorph; see crates/oz-dict/data-open/README.md.\n")
    by_bytes = lambda kv: kv[0].encode("utf-8")
    with open(os.path.join(args.out, "roots.tsv"), "w", encoding="utf-8", newline="\n") as f:
        f.write(header)
        for k, kinds in sorted(roots.items(), key=by_bytes):
            f.write(f"{k}\t{''.join(sorted(kinds, key='NVCP'.index))}\n")
    with open(os.path.join(args.out, "alternations.tsv"), "w", encoding="utf-8", newline="\n") as f:
        f.write(header)
        for s, r in sorted(alternations.items(), key=by_bytes):
            f.write(f"{s}\t{r}\n")
    with open(os.path.join(args.out, "sources.sha256"), "w", encoding="utf-8", newline="\n") as f:
        for rel, digest in checksums:
            top = "turkish-morphology" if rel.startswith("src/") else "TRmorph"
            f.write(f"{digest}  {top}/{rel}\n")

    counts = {k: sum(1 for v in roots.values() if k in v) for k in "NVCP"}
    print(f"roots: {len(roots)} ({', '.join(f'{k}={v}' for k, v in counts.items())})")
    print(f"proper nouns: {kept_names} of {len(names)} ({args.names}); "
          f"added from Wikidata: {wikidata_added} ({args.wikidata_names})")
    print(f"inflected headwords dropped: {len(dropped)} ({args.inflected})")
    print(f"alternations: {len(alternations)}; derived verbs added: {derived}; "
          f"skipped entries: {skipped}")
    print(f"input files: {len(checksums)}; SHA-256 of sources.sha256: "
          f"{hashlib.sha256(open(os.path.join(args.out, 'sources.sha256'), 'rb').read()).hexdigest()}")


if __name__ == "__main__":
    sys.exit(main())
