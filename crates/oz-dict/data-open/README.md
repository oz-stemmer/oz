# Open-licence root word list

This is a second root list for Öz, made only from sources whose word files carry an explicit
permissive licence. It has the same format as the default list in `../data/`, so the stemmer
code is the same for both. Build with it like this:

```bash
OZ_DICT=open cargo build --release -p oz-cli
```

Without `OZ_DICT`, or with `OZ_DICT=zemberek`, the build uses `crates/oz-dict/data/`.
`RootDict::embedded().source()` tells which list a binary holds.

## Files

| File | Content |
|---|---|
| `roots.tsv` | One root per line: `root<TAB>kinds`, sorted by UTF-8 bytes. 82,449 roots. |
| `alternations.tsv` | `stem shape<TAB>root` for roots whose stem changes before a suffix. 1,326 lines. |
| `sources.sha256` | SHA-256 of each of the 81 input files, in `shasum -a 256 -c` format. |
| `LICENSE-TRmorph` | TRmorph's MIT licence, which must travel with data taken from it. |

The kinds (`N`, `V`, `C`, `P`) and the three kinds of stem change (dropped vowel, doubled
consonant, compound without its last suffix) mean the same as in `../data/README.md`. Final
consonant voicing (`kitab` for `kitap`) needs no table; the stemmer tries it for every stem.

Most of the roots are derived verbs added by rule (see below). Without them
(`--derive none`) the list has 32,327 roots.

## Sources and licences

| Source | Commit | Licence | Files read |
|---|---|---|---|
| Google turkish-morphology, <https://github.com/google-research/turkish-morphology> | `83d4b967dc09ff947d15a4b20a81dd328c2c4f81` (15 March 2022, release 1.2.5) | Apache License 2.0, "Copyright 2019 The Google Research Authors" | `src/analyzer/lexicon/base/*.tsv` (63 files) |
| TRmorph, <https://github.com/coltekin/TRmorph> | `fbceb1133fbdc51bd63693d448b7cb75672e2256` (18 December 2018) | MIT, "Copyright (c) 2011-2015 Çağrı Çöltekin" | 18 files in `lexicon/` |

Google's repository has no NOTICE file. The SHA-256 of every file read is in `sources.sha256`.
For reference, the GitHub archives of the two commits had these SHA-256 values on 2 January 2027:
`e76b1e18bebe3869efe5b87fc10f35d37a40afa6022d44b03d993d792dfa3e02` (turkish-morphology) and
`a65ea5c5221965287ca1e7d169655e9365fa43bdf52ed9121d2a982059a6b041` (TRmorph).

Both licences allow this use in an Apache 2.0 project. Apache 2.0 asks us to state our changes
(below). MIT asks us to keep its notice, which is in `LICENSE-TRmorph` and in the top-level
`NOTICE` file.

Like any full Turkish word list, both lists overlap the headword list of the Turkish Language
Association (TDK) dictionary. The difference from the default list is that their authors put a
licence on the word files themselves.

## How the list is made

`scripts/build_dict_open.py` does all of this. Only headwords and word classes are kept.
Everything is lowercased with Turkish rules. A copy without circumflex is added for words with
â, î or û. Entries with digits, spaces or punctuation are dropped.

**Google.** Each tag is mapped to a kind: nouns, adjectives and adverbs to `N`; verbs to `V`;
conjunctions, determiners, numbers, pronouns, postpositions, particles, interjections and
onomatopoeia to `C`. Abbreviations, punctuation, symbols, list markers and prefixes are left out.
The `morphophonemics` column gives the stem shapes: `?` marks a dropped vowel (`şehi?r`), `"` a
doubled consonant (`hak"`), and for a compound (`is_compound` is `TRUE`) the column holds the stem
without its last suffix (`hanımel` for `hanımeli`). A doubled consonant that is also voiced
(`ret~"`) is spelled voiced (`redd`), as it appears before a suffix. Other voicing marks are not
needed. An entry whose column does not spell its headword gives no stem shape. Three common
words have such a typo: `hemşehri`, `üzer` and `veçih`.

**TRmorph.** Each continuation class is mapped to a kind in the same way. The lexc marks are
turned into letters: `^k ^t ^p ^c ^g` (a consonant that is voiced before a vowel), `^pA` and the
other palatal vowels, silent letters and stress marks. `@DEL@` marks a dropped vowel and `@DUP@`
a doubled consonant. A compound entry (`Ncomp`, such as `masaüst`) gets its last suffix back
(`masaüstü`, and `insanoğlu` with its dropped vowel), and the bare form becomes a stem shape
(`insanoğul`, as in `insanoğulları`). Only the upper side of an `a:b` pair is used.
Files left out: `abbreviation`, `alpha`, `childes-forms`, `clitics`, `common_typos`, `emoticon`,
`part_word`, `punctuation`, `reduplication.part`, `symbol`, `tinglish`, `todo`, and the large
name lists `location_names`, `person_names` and `person_names.foreign`. The first two are read
only as filters (see below); `person_names.foreign` is not read. In `new-items`, only entries
that start with a lowercase letter are used, because most of the others are foreign names.

**Proper nouns.** Compound names (`eminönü`) go through the same test as the others. Both sources
list thousands of person names that are also ordinary words or
inflected forms, such as `Döndü`, `Güler` and `Yıldır`. The stemmer stops at any word in the list,
so `döndü` ("turned") would stay whole. A name is kept only when:

- Google's `NNP` list and TRmorph's `proper_noun` or `location_names` list both have it,
- TRmorph's `person_names` list does not have it, and
- it does not read as a common root plus a common inflection (`bursa` reads as `bur` + `-sa`).

This keeps 2,857 of 41,457 names, such as `ankara`, `istanbul`, `izmir`, `almanya` and `avrupa`.

**Derived verbs.** Google's list has only 1,335 verb roots (38% of the default list's verb roots
are among them), because its analyzer builds verbs such as `temizle-` by rule. We add verbs with
two of Google's noun-to-verb rules:

- noun + `-lAş`: `güzel` gives `güzelleş`;
- noun + `-lAn`: `kaynak` gives `kaynaklan`. It is not added when noun + `-lA` is a listed verb,
  because then noun + `-lAn` is that verb's passive (`açıkla` gives `açıklan`), and the stemmer
  should reach `açıkla`. It is not added either when noun + `-l` is a listed verb, because then it
  is that verb's participle (`katı` would give `katılan`, from `katıl`).

The rule applies to the words Google's model treats as nouns: nouns, adjectives, numbers and
postpositions (`bir` gives `birleş`). It also skips a form that is already in the list as another
word (`aslan` stays a noun). The list grows by 50,122 roots, copies without circumflex included.
Most of them are not real words; they do no harm unless a text contains them.

Not added: noun + `-lA`, because it has the same form as the instrumental case (`telefonla`, "by
phone", would stay whole), and causatives and passives of verbs, because the treebanks give
`yap` as the lemma of `yaptırdı` and `yapıldı`.

No stem shapes are added for verbs, the same as in the default list.

## How the choices were made

The name filter and the derived-verb rule were chosen on the training splits of six Universal
Dependencies 2.19 Turkish treebanks (BOUN, Kenet, Penn, Tourism, Atis, FrameNet; 69,252 unique
words), built with the same rules as the held-out set. The held-out test splits were not used
for any choice. Share of unique words whose stem equals the treebank lemma:

| List | Default mode | `--aggressive` |
|---|---|---|
| Default list (Zemberek) | 74.6% | 74.3% |
| Open, no proper nouns, no derived verbs | 74.2% | 73.6% |
| Open, all proper nouns of both sources, no derived verbs | 73.0% | 72.4% |
| Open, filtered names, no derived verbs | 74.1% | 73.5% |
| Open, filtered names, `-lAş` only | 74.3% | 73.5% |
| Open, filtered names, `-lAş` and `-lAn` (this list) | **74.5%** | **73.6%** |
| Open, filtered names, `-lA`, `-lAn`, `-lAş` as in Google's model | 73.6% | 72.7% |
| Open, filtered names, all of Google's rules (also causatives and passives) | 72.3% | 72.5% |

The training splits hold no proper nouns, so they can only show what names cost. Names were kept
anyway, because a stemmer should keep `ankara` whole.

## Results

The pull request that added this list has the full comparison. In short, on the held-out set
(17,895 words from the UD test splits, see `data/heldout/README.md`):

| | Default list | This list |
|---|---|---|
| Default mode (95% interval) | 76.0% (74.7 to 77.3) | 76.2% (74.5 to 77.7) |
| `--aggressive` | 75.6% (74.2 to 76.9) | 75.1% (73.5 to 76.6) |
| Project set, 218 pairs, default / `--aggressive` | 195 / 199 | 194 / 197 |

## Known gaps

- **Names.** The filter drops some well-known names: `türkiye` (TRmorph also lists it as a person
  name, and it reads as `türki` + dative), `bursa`, `atatürk`, `anadolu`, `akdeniz`, `karadeniz`,
  `asya`. Of the 2,003 proper nouns in the default list, 771 are not in this list at all. A short
  list of country, city and region names from an open source would fix most of this.
- **Words the default list has as headwords** but these sources do not: adverbs and
  postpositions with a case ending (`içinde`, `hakkında`, `yerine`, `bence`), `-CA` adverbs
  (`yıllarca`) and lexicalized causatives (`doldur`, `düşür`, `öldür`). On the training splits,
  56 adverbs are right with the default list and wrong with this one: 30 end in a case ending
  (`içinde`, `zorlukla`), 23 in `-CA` or `-CAsInA` (`yıllarca`, `budalacasına`), and 3 in `-lI`
  or `-sIz` (`edepli`).
- **Inflected forms listed as words** in the sources, which the stemmer keeps whole: `onun`,
  `benim` (Google's possessive pronouns), `bizler`, `hepimiz`, `bunun`, `olsa`, `olmadı` (Google's conjunctions), `oldu`
  (a TRmorph interjection), and verbal nouns such as `yapma` and `bekleme`, which catch negative
  verbs (`yapmadı` gives `yapma`). On the training splits, 32 of the 49 pronouns that this list
  gets wrong and the default list gets right end at such a form (`bununla` gives `bunun`).

## Rebuild

```bash
git clone https://github.com/google-research/turkish-morphology
git -C turkish-morphology checkout 83d4b967dc09ff947d15a4b20a81dd328c2c4f81
git clone https://github.com/coltekin/TRmorph
git -C TRmorph checkout fbceb1133fbdc51bd63693d448b7cb75672e2256
shasum -a 256 -c path/to/oz/crates/oz-dict/data-open/sources.sha256   # next to both checkouts

python3 scripts/build_dict_open.py --google path/to/turkish-morphology \
  --trmorph path/to/TRmorph --out crates/oz-dict/data-open
```

The script rewrites `roots.tsv`, `alternations.tsv` and `sources.sha256` byte for byte (checked
with Python 3.12 and 3.14). `--names` and `--derive` rebuild the other variants in the table
above.
