# Default root word list

This is Öz's default root list. It is made only from sources whose word files carry an explicit
open licence: two Turkish analyzers, Google turkish-morphology (Apache 2.0) and TRmorph (MIT),
and a short list of well-known names from Wikidata (CC0). A plain build uses it:

```bash
cargo build --release -p oz-cli
```

`OZ_DICT=zemberek` builds with the other list, in `../data/`, taken from Zemberek-NLP.
`OZ_DICT=open` names this list explicitly. `RootDict::embedded().source()` tells which list a
binary holds (`"open"` or `"zemberek"`).

## Files

| File | Content |
|---|---|
| `roots.tsv` | One root per line: `root<TAB>kinds`, sorted by UTF-8 bytes. 82,557 roots. |
| `alternations.tsv` | `stem shape<TAB>root` for roots whose stem changes before a suffix. 1,326 lines. |
| `sources.sha256` | SHA-256 of each of the 81 input files of the two analyzers, in `shasum -a 256 -c` format. |
| `wikidata-names.tsv` | The Wikidata names: 1,683 rows (1,498 different words), downloaded on 2 January 2027. |
| `LICENSE-TRmorph` | TRmorph's MIT licence, which must travel with data taken from it. |

The kinds (`N`, `V`, `C`, `P`), the mark `F` and the three kinds of stem change (dropped vowel,
doubled consonant, compound without its last suffix) mean the same as in `../data/README.md`.
Final consonant voicing (`kitab` for `kitap`) needs no table; the stemmer tries it for every stem.

`F` marks a root that takes front-vowel suffixes although its last vowel is back (`saat+te`,
`hal+i`, `gol+ü`). Both sources mark such a vowel themselves: Google with `%`, `{`, `}` or `[` in
the `morphophonemics` column (`sa{t`, `kontr%l`, `h[l`), TRmorph with `^pA` and the other
palatal vowels. A root gets `F` when either source marks its last vowel this way, with or
without circumflex (`helak` and `helâk`). A Google mark counts only when the marked spelling is
the root itself. A mark on a name goes only on a root that is a name and nothing else, because
some names are also common words that take back-vowel suffixes (`malum`, `sebat`). 546 roots
carry it; 466 of them also carry it in the Zemberek list, which has 538.

Most of the roots are derived verbs added by rule (see below). Without them
(`--derive none`) the list has 32,830 roots.

## Sources and licences

| Source | Commit | Licence | Files read |
|---|---|---|---|
| Google turkish-morphology, <https://github.com/google-research/turkish-morphology> | `83d4b967dc09ff947d15a4b20a81dd328c2c4f81` (15 March 2022, release 1.2.5) | Apache License 2.0, "Copyright 2019 The Google Research Authors" | `src/analyzer/lexicon/base/*.tsv` (63 files) |
| TRmorph, <https://github.com/coltekin/TRmorph> | `fbceb1133fbdc51bd63693d448b7cb75672e2256` (18 December 2018) | MIT, "Copyright (c) 2011-2015 Çağrı Çöltekin" | 18 files in `lexicon/` |
| Wikidata, <https://www.wikidata.org> | snapshot of 2 January 2027 in `wikidata-names.tsv` | CC0 1.0 (public domain) | Turkish labels of the items found by 12 queries |

Google's repository has no NOTICE file. The SHA-256 of every file read is in `sources.sha256`.
For reference, the GitHub archives of the two commits had these SHA-256 values on 2 January 2027:
`e76b1e18bebe3869efe5b87fc10f35d37a40afa6022d44b03d993d792dfa3e02` (turkish-morphology) and
`a65ea5c5221965287ca1e7d169655e9365fa43bdf52ed9121d2a982059a6b041` (TRmorph).

All three licences allow this use in an Apache 2.0 project. Apache 2.0 asks us to state our
changes (below). MIT asks us to keep its notice, which is in `LICENSE-TRmorph` and in the
top-level `NOTICE` file. CC0 asks for nothing; the source is named anyway.

Like any full Turkish word list, both analyzers' lists overlap the headword list of the Turkish Language
Association (TDK) dictionary. The difference from the Zemberek list is that their authors put a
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

**Which endings count as inflection.** Two steps below ask whether a word is an inflected form
of a listed common word. The script answers by building the forms that Turkish grammar allows
from each listed root and checking whether the word is one of them. It follows vowel harmony
(`-lAr` is `-lar` or `-ler`), the buffer letters y, n and s (`masaya`), d or t and c or ç after a
voiceless letter (`kitapta`), stem shapes (`şehri`), final-consonant voicing (`kitabı`), roots
that take front vowels after a back vowel (`saatli`), each verb's aorist class as the sources give
it (`yapar`, `gelir`, `bilir`), its passive class (`alın`, `bilin`, `okun`) and voicing only for
the verbs that voice (`eder`, `gider`, but `atar`). So `kakül` is not read as `kak` + `-ül`, and
`alanya` is not read as `alan` + `-ya`.

**Inflected headwords.** The stemmer stops at the longest listed word, so a headword that is an
inflected form of another word keeps its ending. Two kinds are dropped (`--inflected`):

- a closed-class word that is a pronoun plus a genitive, possessive or plural ending: `onun`,
  `benim`, `bunun`, `bizler`;
- a word that only one of the two sources lists and that is a form of a listed verb with a tense,
  person, negative, conditional, converb or verbal-noun ending: `oldu`, `olsa`, `olmadı`,
  `kalma`, `sanırım`.

This drops 155 lines. Kept: words both sources list (`dolma`, `yazma`: two lists agree that
they are words of their own), verbs, pronouns, numbers (`altı` is not `al` + `-tı`), sound words
(`takır`) and compounds. Case forms are not tested: such a test also removed loanwords such as
`sandalya` (`sandal` + `-ya`), and the treebanks keep many case forms of closed-class words
(`bana`, `bundan`) whole. The participle `-(y)An` and the bare passive stem are not tested
either: the treebanks keep many participles whole (`geçen`), and most passive-looking headwords
are words of their own (`ergin`, `eril`). A copy without circumflex goes only with its headword
(`kakül` stays while `kâkül` stays).

**Proper nouns from the analyzers.** Both sources list thousands of person names that are also
ordinary words or inflected forms, such as `Döndü`, `Güler` and `Yıldır`. The stemmer stops at
any word in the list, so `döndü` ("turned") would stay whole. A name is kept only when:

- Google's `NNP` list and TRmorph's `proper_noun` or `location_names` list both have it,
- TRmorph's `person_names` list does not have it, and
- it is not a form of a listed common root with a common noun or verb ending, including the
  causative (`bağlar` is `bağ` + `-lar`, `korkut` is the causative of `kork`), and it is not
  only a verb root (`tut`). A name that is already a noun or closed-class root is kept.

This keeps 2,943 of 41,457 names, such as `ankara`, `istanbul`, `izmir`, `almanya` and `avrupa`.

**Names from Wikidata.** Both analyzers miss many well-known names, or the test above drops them:
`türkiye` (TRmorph also lists it as a person name), `bursa` (it reads as `bur` + `-sa`),
`atatürk`, `anadolu`, `karadeniz`. `scripts/fetch_wikidata_names.py` downloads a short list from
Wikidata's query service, one SPARQL query per group (the queries are in the script). Each row
of `wikidata-names.tsv` has the group, the word, the Wikidata item and its Turkish label.

| Group | What it is | Rows | Name test |
|---|---|---|---|
| `province` | the 81 provinces of Turkey | 81 | no |
| `district` | districts of Turkey that still exist | 1,017 | yes |
| `country` | sovereign states that still exist | 161 | no |
| `capital` | their capitals | 164 | yes, except 5 allowed by hand |
| `continent` | continents | 7 | no |
| `demonym` | the Turkish demonyms of those states | 5 | no |
| `language` | languages with a two-letter ISO 639-1 code | 142 | no |
| `leader` | family names of Turkey's presidents and prime ministers | 30 | yes |
| `region` | the geographical regions of Turkey | 4 | no |
| `geography` | rivers, lakes and mountains in Turkey with Wikipedia articles in at least 20 languages | 57 | yes |
| `area` | 11 seas and regions around Turkey, picked by hand (`akdeniz`, `anadolu`, `balkanlar`) | 11 | no |
| `other` | 4 names the queries miss, picked by hand (`hollanda`, `kore`, `bosna`, `islam`) | 4 | no |

A label becomes a word like this: the part in brackets or after a comma is removed (`Aksu
(Antalya)`), then one trailing generic word such as `ilçesi`, `Bölgesi`, `Denizi`, `Nehri`,
`Gölü` or `Dağı` (`Karadeniz Bölgesi` gives `karadeniz`). Only one-word results in Turkish
letters are kept, lowercased the Turkish way. Names from the groups marked "yes" go through the
name test above, so `bağlar`, `dili` and `olur` are left out. The groups marked "no" are names
that people expect a stemmer to keep whole, and they are short, so they skip the test; `denizli`,
`bursa` and `kore` are kept although they also read as inflected forms. Five capitals whose other
reading is rare skip the test too: `bağdat`, `havana`, `kahire`, `pekin`, `roma`. This adds 657
name lines.

Wikidata changes every day, so the list is stored as a snapshot. `build_dict_open.py` reads the
file and never goes online. The public query service may answer only one query a minute, so a
new download takes at least 13 minutes.

**Derived verbs.** Google's list has only 1,335 verb roots (38% of the Zemberek list's verb roots
are among them), because its analyzer builds verbs such as `temizle-` by rule. We add verbs with
two of Google's noun-to-verb rules:

- noun + `-lAş`: `güzel` gives `güzelleş`;
- noun + `-lAn`: `kaynak` gives `kaynaklan`. It is not added when noun + `-lA` is a listed verb,
  because then noun + `-lAn` is that verb's passive (`açıkla` gives `açıklan`), and the stemmer
  should reach `açıkla`. It is not added when noun + `-l` is a listed verb, because then it is
  that verb's participle (`katı` would give `katılan`, from `katıl`). It is not added either when
  it is the passive participle of a listed verb (`veri` would give `verilen`, from `ver`).

The rule applies to the words Google's model treats as nouns: nouns, adjectives, numbers and
postpositions (`bir` gives `birleş`). It also skips a form that is already in the list as another
word (`aslan` stays a noun). The list grows by 49,727 roots, copies without circumflex included.
Most of them are not real words; they do no harm unless a text contains them.

Not added: noun + `-lA`, because it has the same form as the instrumental case (`telefonla`, "by
phone", would stay whole), and causatives and passives of verbs, because the treebanks give
`yap` as the lemma of `yaptırdı` and `yapıldı`.

No stem shapes are added for verbs, the same as in the Zemberek list.

## How the choices were made

Every choice was made on the training splits of six Universal Dependencies 2.19 Turkish
treebanks (BOUN, Kenet, Penn, Tourism, Atis, FrameNet; 69,252 different words), built with the
same rules as the held-out set. The held-out test splits were used only once, at the end, to
compare the finished list with the Zemberek list. "Words" counts each different word once;
"running" counts every word of the text. The training set leaves out proper nouns, so a second
check uses the proper nouns of the same training splits with the apostrophe removed
(`Türkiye'nin` gives `türkiyenin`, lemma `türkiye`; 7,259 different words).

| List | Default mode: words / running | `--aggressive`: words / running | Proper nouns: words / running |
|---|---|---|---|
| Zemberek list | 75.35% / 88.4% | 75.56% / 88.0% | 78.5% / 84.9% |
| Sources only: no proper nouns, no derived verbs | 75.05% / 87.8% | 74.96% / 87.2% | 76.6% / 83.1% |
| All proper nouns of both sources | 73.77% / 86.6% | 73.67% / 86.0% | 81.9% / 89.0% |
| Tested proper nouns | 75.00% / 87.8% | 74.94% / 87.2% | 77.6% / 84.3% |
| and `-lAş` verbs | 75.24% / 87.9% | 75.02% / 87.2% | 77.6% / 84.3% |
| and `-lAn` verbs | 75.42% / 87.9% | 75.12% / 87.2% | 77.6% / 84.3% |
| or instead `-lA`, `-lAn`, `-lAş` as in Google's model | 74.33% / 87.4% | 74.02% / 86.7% | 77.6% / 84.3% |
| or instead all of Google's rules (also causatives and passives) | 73.10% / 86.6% | 73.80% / 86.5% | 77.6% / 84.3% |
| `-lAş` and `-lAn`, without the pronoun forms (`onun`) | 75.45% / 88.2% | 75.15% / 87.5% | 77.6% / 84.3% |
| and without the verb forms (`oldu`) | 75.70% / 88.7% | 75.43% / 88.0% | 77.6% / 84.3% |
| and every Wikidata name, with no test | 75.65% / 88.7% | 75.39% / 88.0% | 78.7% / 85.1% |
| or instead every Wikidata name through the test | 75.73% / 88.8% | 75.47% / 88.1% | 78.1% / 84.7% |
| **or instead the Wikidata groups as above (this list)** | **75.74% / 88.7%** | **75.48% / 88.1%** | **78.6% / 85.1%** |

All rows were measured with the same stemmer code. Keeping every proper noun of both sources
is best for proper nouns but costs 1.3 points on the other words, because so many names are also
common words. The Wikidata groups add back the well-known names at almost no cost.

## Results

On the held-out test (17,895 different words from the UD test splits, see
`data/heldout/README.md`), with the same stemmer code, from before the suffix additions
described in `docs/ERRORS.md`:

| | Zemberek list | This list | Difference (95% interval) |
|---|---|---|---|
| Default mode, words | 76.8% (75.6 to 78.1) | 78.0% (76.7 to 79.2) | +1.15 (+0.70 to +1.65) |
| Default mode, running words | 86.6% | 87.1% | +0.47 (−0.12 to +1.05) |
| `--aggressive`, words | 76.6% (75.4 to 77.9) | 77.3% (76.1 to 78.4) | +0.63 (+0.19 to +1.08) |
| `--aggressive`, running words | 86.1% | 86.4% | +0.23 (−0.35 to +0.79) |
| Proper nouns of the test splits (1,202 words), default mode | 80.2% | 80.6% | |
| Project set, 218 pairs, default / `--aggressive` | 196 / 200 | 198 / 201 | |

The differences are paired: both lists are scored on the same resampled lemma groups.

By word class (default mode, words): nouns 85.9% and 86.8%, verbs 65.7% and 67.6%, adjectives
69.4% and 70.0%, pronouns 67.3% and 69.8%, adverbs 78.0% and 71.2%, first the Zemberek list.

## Known gaps

- **Fixed forms with a case ending.** The Zemberek list has many adverbs and postpositions with a
  case ending as words of their own (`içinde`, `hakkında`, `nedeniyle`, `yerine`, `üstüne`); these
  sources do not, so Öz cuts them (`hakkında` gives `hak`). This is most of the loss on adverbs.
  `-CA` words such as `yıllarca` and `yüzlerce` are cut wrongly too (`yıllarç`).
- **Pronoun forms.** `birbirine` gives `birbir` and `bence` gives `benç`; `hepimiz` stays whole.
- **Verbal nouns listed by both sources** stay, so a negative verb such as `dolmadı` still gives
  `dolma`. Verbal nouns listed by only one source are dropped, so a few real nouns go too: on
  the training splits `araştırma` gives `araştır` and `sözleşme` gives `sözleş`.
- **Some rare words catch common forms:** `gelen` gives `gele` (both sources list `gele` as a
  noun).
- **Names.** Of the 2,003 proper nouns in the Zemberek list, 567 are not in this list. Districts
  whose names are also inflected forms (`bağlar`, `avcılar`) are left out on purpose.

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

The script reads `wikidata-names.tsv` from this folder. To refresh that snapshot (it changes the
list; check the difference before committing):

```bash
python3 scripts/fetch_wikidata_names.py --cache /tmp/wikidata-cache
```

The script rewrites `roots.tsv`, `alternations.tsv` and `sources.sha256` byte for byte (checked
with Python 3.12 and 3.14 and with several hash seeds). `--names`, `--derive`, `--inflected` and
`--wikidata-names` rebuild the other variants in the table above.
