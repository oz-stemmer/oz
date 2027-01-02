#!/usr/bin/env python3
"""Build Öz's default root word list from Google turkish-morphology, TRmorph and Wikidata names.

Öz's other list, in crates/oz-dict/data/, is built by scripts/build_dict.py from Zemberek-NLP.
This script writes the same two files, in the same format, into crates/oz-dict/data-open/:

  roots.tsv         root<TAB>kinds   (one line per root, sorted by UTF-8 bytes)
  alternations.tsv  surface<TAB>root (stem shapes that differ from the root)
  sources.sha256    SHA-256 of every input file, in `shasum -a 256 -c` format

Kinds: N = noun, adjective or adverb; V = verb root; C = closed class (conjunction, pronoun,
number, postposition, particle, interjection, ...); P = proper noun. One more letter is a mark,
not a word class: F = the root takes front-vowel suffixes although its last vowel is back
(saat+te, hal+i, gol+ü). Both sources mark such a vowel: Google with %, {, } or [ in the
morphophonemics column (sa{t), TRmorph with ^pA and the other palatal vowels.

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
The inflection test builds the forms Turkish grammar allows (see Forms): vowel harmony, buffer
letters, d/t after voiceless letters, each verb's aorist and passive class and real voicing.

  agree-guard  (default) names in Google's NNP list and in TRmorph's proper_noun or
               location_names list, not in TRmorph's person_names list, and not readable as a
               common root plus a common inflection (Forms.reads_inflected, NAME_NOMINAL and
               NAME_VERBAL); a name that is only a verb root is left out too
  agree        the same without the last test
  guard        every name in Google's NNP list or TRmorph's proper_noun list that passes the
               last test
  all          every name in those two lists
  none         no proper nouns

Derived verbs (--derive), built with the derivation rules of Google's morphotactic model
(src/analyzer/morphotactics/model/noun.txt and verb.txt):

  las-lan  (default) noun + -lAş (güzelleş); noun + -lAn (kaynaklan), except when noun + -lA
           or noun + -l is a listed verb, because then noun + -lAn is that verb's passive
           (açıkla -> açıklan) or participle (katıl -> katılan), and when it is the passive
           participle of a listed verb (veri + -len = ver + -il + -en)
  las      noun + -lAş only
  nouns    noun + -lA, -lAn, -lAş, as Google's rules give them
  all      nouns, plus the causative and passive of every verb root, with the classes Google
           gives each verb (yap -> yaptır, yapıl; oku -> okut, okun; a standard rule for verbs
           only TRmorph lists) and Google's follow-on rules (temizle -> temizlet; güzelleş ->
           güzelleştir)
  none     no derived verbs

Well-known names from Wikidata (--wikidata-names), read from the snapshot made by
scripts/fetch_wikidata_names.py (default crates/oz-dict/data-open/wikidata-names.tsv):

  guard      (default) every name in the groups of WIKIDATA_KEEP (provinces, states, capitals,
             continents, demonyms, languages and a few regions: bursa, türkiye, türkçe); names
             in the other groups (districts, leaders' family names, rivers and mountains) only
             when they pass the same test as the names above (bağlar is bağ + -lar)
  guard-all  every group goes through the test
  all        every name, no test
  none       no Wikidata names

Inflected headwords (--inflected). The stemmer stops at any listed word, so a headword that is
an inflected form of another listed word keeps its ending (see inflected_entry):

  drop    (default) drop both kinds below
  closed  drop only pronoun forms (onun, benim, bizler)
  single  drop only verb forms that one source lists (oldu, olsa, kalma)
  keep    drop nothing

The defaults were chosen on the training splits of six Universal Dependencies Turkish
treebanks, not on the held-out test splits; crates/oz-dict/data-open/README.md gives the
numbers.

Usage:
  python3 scripts/build_dict_open.py --google DIR --trmorph DIR [--out crates/oz-dict/data-open]
                                     [--names agree-guard|agree|guard|all|none]
                                     [--derive las-lan|las|nouns|all|none]
                                     [--wikidata FILE] [--wikidata-names guard|guard-all|all|none]
                                     [--inflected drop|closed|single|keep]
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
# Capitals that read as an inflected form only by a rare reading (roma as rom + -a, pekin as
# pek + -in); they are added without the test. Not dili (Timor), which is dil + -i.
WIKIDATA_ALLOW = {"bağdat", "havana", "kahire", "pekin", "roma"}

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
# Marks for a back vowel after which suffixes take front vowels (sa{t: saate, kontr%l: kontrolü).
GOOGLE_MARK_FRONT = set("%{}[")
BACK = set("aıouâû")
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


def google_front(morph: str) -> bool:
    """True when the last vowel of a morphophonemics string carries a front-harmony mark."""
    s = re.sub(r"\*[^*]*\*", "", morph)
    for ch in reversed(s):
        if ch in GOOGLE_MARK_FRONT:
            return True
        if lower_tr(ch) in VOWELS:
            return False
    return False


def trmorph_front(tokens: list["Token"]) -> bool:
    """True when the last vowel of a TRmorph entry is a palatal vowel (^pA, ^pU, ...)."""
    for t in reversed(tokens):
        if lower_tr(t.ch) in VOWELS:
            return t.palatal
    return False


def last_vowel_back(word: str) -> bool:
    """True when the last vowel of word is a back vowel."""
    for ch in reversed(word):
        if ch in VOWELS:
            return ch in BACK
    return False


def google_verb_class(tag: str) -> tuple[str, str, str]:
    """(passive, aorist, causative) classes of a verb tag: VB-HL-AR-DHR -> ("HL", "AR", "DHR")."""
    parts = tag.split("-")
    return parts[1], parts[2], parts[3]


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


# ---------------------------------------------------------------------------------------------
# Inflected forms, used by the names test (--names ...guard, --wikidata-names guard) and by
# --inflected. A word "reads as inflected" when it is a form that Turkish grammar builds from a
# listed root: vowel harmony, the buffer letters y, n and s, d/t and c/ç after voiceless letters,
# the aorist class of each verb and the consonant voicing of the root all have to fit.

VOICELESS = set("çfhkpsşt")
VOICE = {"p": "b", "t": "d", "ç": "c", "k": "ğ"}
DEVOICE = {"b": "p", "d": "t", "c": "ç", "ğ": "k", "g": "k"}
# The one-syllable verbs whose aorist is -Ir, not -Ar.
AORIST_HR = {"al", "bil", "bul", "dur", "gel", "gör", "kal", "ol", "öl", "san", "var", "ver", "vur"}


def attach(word: str, meta: str, palatal: bool = False) -> str:
    """word + an ending written with meta letters: A (a/e) and H (ı/i/u/ü) by vowel harmony,
    D (d/t) and C (c/ç) by the letter before; (y), (n) and (s) appear only after a vowel, (H) and
    (A) only after a consonant. attach("kitap", "(y)H") is "kitapı"; voicing is not done here.
    palatal: the root takes front vowels after a back vowel (saat -> saatli)."""
    out = word
    i = 0
    while i < len(meta):
        if meta[i] == "(":
            j = meta.index(")", i)
            piece, i = meta[i + 1:j], j + 1
            after_vowel = out[-1] in VOWELS
            if piece in ("y", "n", "s"):
                out += piece if after_vowel else ""
            elif not after_vowel:
                out = attach(out, piece, palatal and not set(out[len(word):]) & VOWELS)
            continue
        ch, i = meta[i], i + 1
        front, rounded = harmony(out)
        # Only the first vowel of the ending follows the palatal root; the rest follow it.
        front = front or (palatal and not set(out[len(word):]) & VOWELS)
        if ch == "A":
            ch = "e" if front else "a"
        elif ch == "H":
            ch = ("ü" if rounded else "i") if front else ("u" if rounded else "ı")
        elif ch == "D":
            ch = "t" if out[-1] in VOICELESS else "d"
        elif ch == "C":
            ch = "ç" if out[-1] in VOICELESS else "c"
        out += ch
    return out


def voiced(word: str) -> str | None:
    """word with its last consonant voiced before a vowel (kitap -> kitab, renk -> reng)."""
    last = word[-1]
    if last not in VOICE:
        return None
    if last == "k" and len(word) > 1 and word[-2] == "n":
        return word[:-1] + "g"
    return word[:-1] + VOICE[last]


class Verb:
    """What the inflection test needs to know about a verb root."""

    def __init__(self, verb: str, passive: str, causative: str):
        self.passive = passive      # HL (-Hl), HN (-Hn) or ON (-n)
        self.causative = causative  # DHR, T, HR, HT, AR or NO
        # Aorist classes: AR (-Ar), HR (-Hr) or OR (-r after a vowel). Every class a source
        # gives is allowed, and so is the usual one: the sources differ on some verbs (san).
        self.aorists = {default_aorist(verb)}
        self.voices = False         # et -> ed-er, git -> gid-er


def default_aorist(verb: str) -> str:
    """The usual aorist class: -r after a vowel; -Ar for one syllable, except AORIST_HR; -Hr for
    longer roots."""
    if verb[-1] in VOWELS:
        return "OR"
    syllables = sum(ch in VOWELS for ch in verb)
    return "HR" if syllables > 1 or verb in AORIST_HR else "AR"


# Endings, in the meta letters of attach(). AOR, PASS, CAUS and PROG depend on the verb.
NAME_NOMINAL = ["lAr", "(y)H", "(y)A", "DA", "DAn", "(n)Hn", "(y)lA", "(s)H", "(H)m", "lH", "sHz",
                "lHk", "CH", "CA", "DHr"]
NAME_VERBAL = ["DH", "mHş", "AOR", "(y)An", "mA", "mAk", "(y)AcAk", "sA", "PROG", "DHk", "(y)Hp",
               "(y)ArAk", "(y)HncA", "PASS", "CAUS"]
# --inflected: tense, person, negative, passive, conditional, converb and verbal-noun endings.
# Not the participle -(y)An: the treebanks keep many such words whole (geçen, çalışan).
# Not the bare passive stem either: most such headwords are words of their own (ergin, eril).
INFL_VERBAL = ["DH", "mHş", "AOR", "AOR(H)m", "mA", "mAk", "(y)AcAk", "sA", "PROG", "(y)Hp",
               "(y)ArAk", "(y)HncA", "mAdH", "mAmHş", "mAz", "sHn", "(y)AlHm"]


class Forms:
    """Inflected forms of the listed roots, built on demand."""

    def __init__(self, roots: dict[str, set[str]], alternations: dict[str, str],
                 verbs: dict[str, Verb], palatal: set[str]):
        self.roots = roots
        self.alternations = alternations
        self.verbs = verbs
        self.palatal = palatal  # roots that take front vowels after a back vowel (saat)
        self.shapes: dict[str, set[str]] = {}  # root -> its stem shapes (şehir -> şehr)
        for surface, root in alternations.items():
            self.shapes.setdefault(root, set()).add(surface)
        self.cache: dict[tuple[str, bool, tuple[str, ...]], set[str]] = {}

    def verb_form(self, verb: str, meta: str) -> str | None:
        info = self.verbs.get(verb) or Verb(verb, *default_verb_class(verb))
        if meta.startswith("AOR"):
            # One form per aorist class: the caller uses verb_forms() for AOR.
            raise ValueError("use verb_forms for AOR")
        elif meta == "PASS":
            form = verb + "n" if verb[-1] in VOWELS else attach(
                verb, "Hn" if info.passive == "HN" else "Hl")
        elif meta == "CAUS":
            form = causative(verb, info.causative)
            if form is None:
                return None
        elif meta == "PROG":
            if verb[-1] in VOWELS:
                return attach(verb[:-1], "Hyor") if len(verb) > 1 else None
            form = attach(verb, "Hyor")
        else:
            form = attach(verb, meta)
        if info.voices and form[len(verb):len(verb) + 1] in VOWELS:
            form = voiced(verb) + form[len(verb):]
        return form

    def verb_forms(self, verb: str, meta: str) -> set[str]:
        """The forms of verb with one ending; the aorist has one form per aorist class."""
        if not meta.startswith("AOR"):
            f = self.verb_form(verb, meta)
            return {f} if f else set()
        info = self.verbs.get(verb) or Verb(verb, *default_verb_class(verb))
        out = set()
        for cls in info.aorists:
            if verb[-1] in VOWELS:
                form = verb + "r"
            else:
                form = attach(verb, "Hr" if cls == "HR" else "Ar")
            form = attach(form, meta[3:]) if meta[3:] else form
            if info.voices and form[len(verb):len(verb) + 1] in VOWELS:
                form = voiced(verb) + form[len(verb):]
            out.add(form)
        return out

    def of(self, root: str, verbal: bool, metas: list[str]) -> set[str]:
        """The forms of root with each ending in metas."""
        key = (root, verbal, tuple(metas))
        if key in self.cache:
            return self.cache[key]
        forms: set[str] = set()
        for meta in metas:
            if verbal:
                forms |= self.verb_forms(root, meta)
                continue
            f = attach(root, meta, root in self.palatal)
            forms.add(f)
            rest = f[len(root):]
            if rest[:1] in VOWELS:
                # Before a vowel the root may voice (kitabı) or take its stem shape (şehri).
                for shape in self.shapes.get(root, set()) | {voiced(root) or root}:
                    forms.add(shape + rest)
        self.cache[key] = forms
        return forms

    def reads_inflected(self, word: str, nominal: list[str], verbal: list[str]) -> bool:
        """True when word is a form of a listed common root of at least two letters: a noun,
        adjective or closed-class word with an ending in nominal, or a verb with one in
        verbal."""
        for i in range(2, len(word)):
            prefix = word[:i]
            candidates = {prefix, self.alternations.get(prefix, "")}
            if prefix[-1] in DEVOICE:
                candidates.add(prefix[:-1] + DEVOICE[prefix[-1]])
            if word[i:i + 4] in ("ıyor", "iyor", "uyor", "üyor"):
                # A verb that ends in a vowel loses it before -Hyor (bekle -> bekliyor).
                candidates.update({prefix + "a", prefix + "e"})
            for root in candidates:
                kinds = self.roots.get(root, set()) - {"P"}
                if len(root) < 2 or not kinds:
                    continue
                if nominal and kinds - {"V"} and word in self.of(root, False, nominal):
                    return True
                if verbal and "V" in kinds and word in self.of(root, True, verbal):
                    return True
        return False


# Genitive, first- and second-person possessive and plural endings of a pronoun (onun, benim,
# bizler).
PRONOUN_ENDINGS = ("ın in un ün nın nin nun nün ım im um üm ımız imiz umuz ümüz ınız iniz unuz "
                   "ünüz lar ler").split()


def inflected_entry(word: str, roots: dict[str, set[str]], forms: Forms,
                    listed_by: dict[str, set[str]], pronouns: set[str],
                    exempt: set[str]) -> str | None:
    """Which rule marks a headword as an inflected form of another listed word (--inflected):

    - "closed": a closed-class word (kind C only) that is a pronoun plus a genitive,
      possessive or plural ending: onun (o), benim (ben), bunun (bu), bizler (biz);
    - "single": a word that only one of the two sources lists and that is a form of a listed
      verb with one of the endings in INFL_VERBAL: oldu, olsa, olmadı (ol), kalma (kal),
      sanırım (san). Words both sources list, such as dolma and yazma, are kept: two separate
      lists agree that they are words of their own. Verbs and pronouns are kept too, and so
      are the words in exempt: numbers (altı is not al + -tı), sound words (takır) and
      compounds. Case forms are not tested: a test for them also removed loanwords such as
      sandalya (sandal + -ya), and the treebanks keep many closed-class case forms (bana,
      bundan) whole.

    None when neither rule applies.
    """
    kinds = roots[word]
    if kinds == {"C"}:
        for e in PRONOUN_ENDINGS:
            if word.endswith(e) and word[: -len(e)] in pronouns:
                return "closed"
    if "V" in kinds or len(listed_by.get(word, ())) != 1 or word in exempt or word in pronouns:
        return None
    return "single" if forms.reads_inflected(word, [], INFL_VERBAL) else None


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
    verbs: dict[str, Verb] = {}          # verb root -> its classes (see Verb)
    names: dict[str, set[str]] = {}      # proper noun -> lists it is in (G, T, L, X)
    listed_by: dict[str, set[str]] = {}  # common root -> sources that list it (G, T)
    spelled: dict[str, set[str]] = {}    # common root -> source headwords it was made from
                                         # (kakül comes from kâkül)
    pronouns: set[str] = set()           # words either source lists as a pronoun
    front: set[str] = set()              # common roots marked to take front-vowel suffixes (F)
    front_names: set[str] = set()        # proper nouns with the same mark
    exempt: set[str] = set()             # compounds, numbers, sound words (see inflected_entry)
    name_shapes: dict[str, str] = {}     # compound proper noun -> its stem without -(s)I
    checksums: list[tuple[str, str]] = []
    skipped = 0

    def both(key: str) -> set[str]:
        """key and its copy without circumflex."""
        return {key, key.translate(PLAIN)}

    def add_root(key: str, kind: str, source: str = "") -> None:
        for k in both(key):
            roots.setdefault(k, set()).add(kind)
            if source:
                listed_by.setdefault(k, set()).add(source)
                spelled.setdefault(k, set()).add(key)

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
            # The marks must spell the root (one row marks izoterm{l for izotop).
            if (compound == "FALSE" and google_front(morph) and last_vowel_back(w)
                    and google_surface(morph, drop=False, double=False) in both(w)):
                (front_names if kind == "P" else front).update(both(w))
            if kind == "P":
                names.setdefault(w, set()).add("G")
                continue
            add_root(w, kind, "G")
            if tag.startswith(("PR", "WP")):
                pronouns.update(both(w))
            if tag.startswith("CD") or tag == "DUP":
                exempt.update(both(w))  # numbers and halves of doubled sound words (takır takır)
            if kind == "V":
                # `~` after the last consonant: it is voiced before a vowel (et~: eder, edecek).
                pas, aorist, cau = google_verb_class(tag)
                v = verbs.setdefault(w, Verb(w, pas, cau))
                v.aorists.add(aorist)
                v.voices |= len(morph) > 1 and morph[-1] == "~" and morph[-2] in VOICE
                continue
            palatal = any(m in morph for m in "%{}[")
            if tag in GOOGLE_NOUN_CLASS and compound == "FALSE":
                nouns[w] = nouns.get(w, False) or palatal
            if morph == "~":
                continue
            if compound == "TRUE":
                exempt.update(both(w))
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
            if not compound and trmorph_front(tokens) and last_vowel_back(w):
                (front_names if kind == "P" else front).update(both(w))
            if kind == "P":
                names.setdefault(w, set()).add("T")
                if compound:
                    name_shapes.setdefault(w, citation)
                continue
            add_root(w, kind, "T")
            if name == "pronoun" or (name == "qwords" and "Prn" in cls):
                pronouns.update(both(w))
            if name == "onomatopoeia" or cls.startswith("Num"):
                exempt.update(both(w))
            if kind == "V":
                # TRmorph marks the -Ar aorist (V_AorAr); other consonant-final verbs take -Ir.
                v = verbs.setdefault(w, Verb(w, *default_verb_class(w)))
                v.aorists.add("OR" if w[-1] in VOWELS else ("AR" if "AorAr" in cls else "HR"))
                v.voices |= tokens[-1].voiced is not None
                continue
            if compound:
                exempt.update(both(w))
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
    # The test is made on each source spelling; a copy without circumflex goes only when every
    # headword it was made from goes (kakül stays while kâkül stays).
    palatal = {w for w, p in nouns.items() if p}
    forms = Forms(roots, alternations, verbs, palatal)
    dropped: list[str] = []
    if args.inflected != "keep":
        heads = {h for hs in spelled.values() for h in hs}
        gone = set()
        for h in sorted(heads):
            rule = inflected_entry(h, roots, forms, listed_by, pronouns, exempt)
            if rule and args.inflected in ("drop", rule):
                gone.add(h)
        dropped = sorted(k for k in roots if spelled.get(k) and spelled[k] <= gone)
        for w in dropped:
            del roots[w]
            nouns.pop(w, None)
        forms = Forms(roots, alternations, verbs, palatal)

    def guard_rejects(w: str) -> bool:
        """The names test: True when a name should not be added. A name that reads as an
        inflected form of a common root is left out (bağlar is bağ + -lar), unless it is
        already a noun or closed-class root; so is a name that is only a verb root, because
        the stemmer treats a proper noun like a noun and would let that verb take noun
        endings."""
        existing = roots.get(w, set()) - {"P"}
        if existing == {"V"}:
            return True
        return not existing and forms.reads_inflected(w, NAME_NOMINAL, NAME_VERBAL)

    # Proper nouns. Both sources list many person names that are also ordinary words or
    # inflected forms (Döndü, Güler, Yıldır), and the stemmer stops at any known word.
    kept_names = 0
    for w, where in sorted(names.items()):
        if args.names == "none":
            continue
        if args.names.startswith("agree") and not (
                "G" in where and where & {"T", "L"} and "X" not in where):
            continue
        if args.names.endswith("guard") and guard_rejects(w):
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
    before = sum("P" in k for k in roots.values())
    if args.wikidata_names != "none":
        groups: dict[str, set[str]] = {}
        for line in open(args.wikidata, encoding="utf-8").read().splitlines():
            if line.startswith("#") or not line.strip():
                continue
            group, w, _qid, _label = line.split("\t")
            groups.setdefault(w, set()).add(group)
        for w, gs in sorted(groups.items()):
            guarded = args.wikidata_names == "guard-all" or (
                args.wikidata_names == "guard" and not gs & WIKIDATA_KEEP
                and w not in WIKIDATA_ALLOW)
            if guarded and guard_rejects(w):
                continue
            if not set(w) <= LETTERS:
                continue
            add_root(w, "P")
    wikidata_added = sum("P" in k for k in roots.values()) - before  # root lines, copies too

    # Derived verbs, by the rules of Google's morphotactic model.
    derived = 0
    if args.derive != "none":
        new: set[str] = set()
        # Passive participles of listed verbs (ver -> verilen, et -> edilen), which noun + -lAn
        # can spell too (veri + -len).
        participles = {attach(forms.verb_form(verb, "PASS"), "An") for verb in verbs}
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
            for verb, info in verbs.items():
                c = causative(verb, info.causative)
                if c:
                    new.add(c)
                new.add(passive(verb, info.passive))
        for v in sorted(new):
            # A form that is already listed (aslan, kaplan) is that word, not a new verb.
            if set(v) <= LETTERS and v not in roots:
                derived += 1
                add_root(v, "V")

    # The mark goes on every listed root that either source marks, with or without circumflex
    # (TRmorph spells helak, Google helâk). A mark on a name goes only on a root that is a name
    # and nothing else: the common words malum and sebat take back-vowel suffixes.
    for k, kinds in roots.items():
        spellings = {k, k.translate(PLAIN)}
        if spellings & front or (kinds == {"P"} and spellings & front_names):
            kinds.add("F")

    # An alternation is only useful when its surface is not already a root.
    alternations = {s: r for s, r in alternations.items() if s not in roots and r in roots}

    os.makedirs(args.out, exist_ok=True)
    header = ("# Generated by scripts/build_dict_open.py from Google turkish-morphology, TRmorph "
              "and wikidata-names.tsv; see crates/oz-dict/data-open/README.md.\n")
    by_bytes = lambda kv: kv[0].encode("utf-8")
    with open(os.path.join(args.out, "roots.tsv"), "w", encoding="utf-8", newline="\n") as f:
        f.write(header)
        for k, kinds in sorted(roots.items(), key=by_bytes):
            f.write(f"{k}\t{''.join(sorted(kinds, key='NVCPF'.index))}\n")
    with open(os.path.join(args.out, "alternations.tsv"), "w", encoding="utf-8", newline="\n") as f:
        f.write(header)
        for s, r in sorted(alternations.items(), key=by_bytes):
            f.write(f"{s}\t{r}\n")
    with open(os.path.join(args.out, "sources.sha256"), "w", encoding="utf-8", newline="\n") as f:
        for rel, digest in checksums:
            top = "turkish-morphology" if rel.startswith("src/") else "TRmorph"
            f.write(f"{digest}  {top}/{rel}\n")

    counts = {k: sum(1 for v in roots.values() if k in v) for k in "NVCPF"}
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
