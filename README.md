# Öz: a Turkish stemmer in Rust

Öz finds the stem of a Turkish word by removing its suffixes: `evler` gives `ev`. It checks vowel
harmony and restores the final consonant (`kitabı` gives `kitap`, not `kitab`).

**Status: early (version 0.1.0).** The rule engine, a built-in list of about 82,500 Turkish roots
from openly licensed sources, the command-line tool, the Python package, the Node.js module and the
WebAssembly build work.

| To use it from | Install |
|---|---|
| The command line | `cargo install oz-cli`, or download `oz` from the [releases page](https://github.com/oz-stemmer/oz/releases) |
| Rust | `cargo add oz-core` |
| Python 3.9 or newer | `pip install oz-stemmer` |
| Node.js 22 or newer | `npm install oz-stemmer` |
| Web pages (WebAssembly) | `npm install oz-stemmer-wasm` |
| Tantivy search | `cargo add oz-tantivy` |

## How well it works

**Headline numbers: the fresh test set.** 5,800 different words from real sentences, from the
test file of the Universal Dependencies treebank UD_Turkish-ULU, with the lemma (dictionary
form) of every word. No earlier work on Öz used this treebank, so no rule and no word list was
chosen with it in view. The sentences are new; about 3 in 4 of the words also occur in the text
the rules were tuned on. The set is sealed: it is scored once per round of changes, and nothing
is tuned on it. [`data/fresh/README.md`](data/fresh/README.md) gives the source, the
checks and the licence. [`docs/EVALUATION.md`](docs/EVALUATION.md) says which test set is for
what.

| Stemmer | Matches the treebank lemma | 95% interval | Running words | Search view: precision | Search view: recall |
|---|---|---|---|---|---|
| Word returned unchanged | 1,174 of 5,800 (20.2%) | 18.8% to 21.7% | 45.5% | none joined | 0.0% |
| Snowball Turkish (`snowballstemmer` 3.2.1) | 2,663 of 5,800 (45.9%) | 43.4% to 48.5% | 54.5% | 81.3% | 21.1% |
| **Öz, default mode** | **4,797 of 5,800 (82.7%)** | 81.3% to 84.0% | 89.3% | 75.6% | 83.1% |
| Öz, `--aggressive` | 4,752 of 5,800 (81.9%) | 80.5% to 83.3% | 89.0% | 73.7% | 84.0% |

- **How to read it.** "Matches the treebank lemma" counts each different word once. "Running
  words" counts every word of the text, so common words weigh more. The 95% intervals resample
  whole lemma groups, because forms of the same lemma go together. The search view asks
  whether forms of the same word get the same stem (recall) and whether words that get the same
  stem really belong together (precision). "None joined" means the baseline never gives two
  words the same stem.
- **Öz is well ahead of Snowball**: 36.8 points higher (95% interval 33.9 to 39.5).
- **Lower than on the older held-out set** (86.4%, below). That set may flatter Öz a little,
  because its errors were read while the latest suffixes were chosen. The drop may also come
  from different text or a different way of marking lemmas; this set cannot say how much each
  adds.
- **The lemmas are not perfect.** A hand check of 100 words from the same treebank found 3
  wrong lemmas, so no stemmer can reach 100%.
- Measured on the code of pull request #25 (commit `d3d77eb`). Before it, `main` at commit
  `dd190a5` got 82.0% in the default mode and 81.3% with `--aggressive`. Every score of this set
  is listed in [`docs/EVALUATION.md`](docs/EVALUATION.md#every-fresh-set-score).

Reproduce (the download is about 1.3 MB):

```bash
python3 scripts/fetch_fresh.py
pip install snowballstemmer==3.2.1
cargo build --release -p oz-cli
python3 scripts/eval_fresh.py --stemmer target/release/oz --json fresh-results.json
```

### The project's own test set

Test set: the 218 word and stem pairs in
[`data/test-corpus/ground-truth.tsv`](data/test-corpus/ground-truth.tsv).

| Stemmer | Correct stems |
|---|---|
| Snowball Turkish (`snowballstemmer` 3.2.1) | 117 of 218 (53.7%) |
| **Öz, default mode** | **200 of 218 (91.7%)** |
| Öz, `--aggressive` | 203 of 218 (93.1%) |
| Öz with the Zemberek list (`OZ_DICT=zemberek`, see [Word lists](#word-lists)), default / `--aggressive` | 199 / 203 of 218 |

- **The test set is small and belongs to this project.** The rules, and the way the word list is
  used, were written with it in view, so expect lower accuracy on other text.
- **The comparison favours Öz.** The set asks for the dictionary form of a word. Snowball only aims
  to give related words the same stem, which is enough for search.
- **The word list fixed most of the old errors.** `trafik` and `ankara` now stay whole, and
  `şehre` gives `şehir`. Most errors left are derived words that the set takes back to their root
  and Öz keeps whole (`kitapçı`, ordinals like `birinci`) and words with two readings:
  `sudan` is read as the country, not as `su` with a suffix.
- **Speed:** on one core of an Apple M1 (one million words of Turkish text, output written to a
  file, median of 5 runs on a shared machine) the command-line tool stems about 494,000 words per
  second in the default mode and 323,000 with `--aggressive`. The Zemberek list gives about the
  same speed (500,000 and 325,000). `cargo bench -p oz-core` measures
  the library; see [`crates/oz-core/benches/stem.rs`](crates/oz-core/benches/stem.rs).

Reproduce:

```bash
cargo build --release -p oz-cli
python3 scripts/eval_accuracy.py --corpus data/test-corpus/ground-truth.tsv \
  --stemmer target/release/oz --threshold 0.90
```

CI fails a pull request that gets fewer than 197 of the 218 pairs right (90%).

### Held-out test (older set, now a regression check)

Test set: 17,895 different words from real sentences, taken from the test part of eight
Universal Dependencies Turkish treebanks (release 2.19). The lemma (dictionary form) of every
word was marked by hand; in some treebanks it was converted from an older hand marking. The word
lists and the older rules were not tuned on these sentences. The suffixes added in
[`docs/ERRORS.md`](docs/ERRORS.md#suffixes-added-after-the-root-list) were not tuned on them
either, but they were chosen by a study that had also read the errors on this set. So the set is
no longer new, and the numbers below may flatter Öz a little. The headline numbers are now the
fresh set's (above). The
[second round of fixes](docs/ERRORS.md#second-round-error-groups-from-the-tuning-files) was
chosen on the train and dev files of three treebanks; this set was only scored at the end. Only
153 of the words (0.9%) also appear in the project's own set; without them Öz gets 86.3%.
[`data/heldout/README.md`](data/heldout/README.md) gives the sources, the rules and the licence.

| Stemmer | Matches the treebank lemma | 95% interval | Running words | Search view: precision | Search view: recall |
|---|---|---|---|---|---|
| Word returned unchanged | 4,044 of 17,895 (22.6%) | 21.4% to 24.0% | 49.6% | none joined | 0.0% |
| Snowball Turkish (`snowballstemmer` 3.2.1) | 9,080 of 17,895 (50.7%) | 48.5% to 53.3% | 60.2% | 79.2% | 15.2% |
| **Öz, default mode** | **15,463 of 17,895 (86.4%)** | 85.5% to 87.2% | 93.5% | 87.0% | 77.9% |
| Öz, `--aggressive` | 15,212 of 17,895 (85.0%) | 84.0% to 85.9% | 92.4% | 83.5% | 79.2% |
| Öz with the Zemberek list, default mode | 15,261 of 17,895 (85.3%) | 84.4% to 86.1% | 92.7% | 87.2% | 72.7% |
| Öz with the Zemberek list, `--aggressive` | 15,108 of 17,895 (84.4%) | 83.4% to 85.3% | 91.9% | 83.6% | 74.2% |

- **How to read it.** "Matches the treebank lemma" counts each different word once. "Running
  words" counts every word of the text, so common words weigh more. The 95% intervals allow for
  the fact that forms of the same lemma go together: they resample whole lemma groups.
- **On this set Öz is well ahead of Snowball.** It gets 86.4% against Snowball's 50.7%, which is
  35.7 points higher (95% interval 33.0 to 38.0). It is ahead in all eight treebanks, by 33.2 to
  42.3 points. Before the word list it got 33.9%, before the suffixes listed in
  [`docs/ERRORS.md`](docs/ERRORS.md#suffixes-added-after-the-root-list) were added 78.0%, and
  before the second round 85.8%.
- **On running text** Öz gets 93.5% of words right; returning every word unchanged gets 49.6%.
- **The two word lists are close.** The default list is 1.1 points ahead of the Zemberek list on
  different words (95% interval 0.7 to 1.6) and 0.6 points with `--aggressive` (0.1 to 1.0). On
  running words it is 0.8 points ahead (0.3 to 1.2), and 0.5 with `--aggressive` (0.1 to 1.0).
  It is behind on adverbs (73.6% against 79.7%), because the Zemberek list has fixed forms such
  as `hakkında` and `sayesinde` as words of their own.
- **Words that need no change are mostly left alone now.** 571 words that are already a lemma
  still lose letters (686 with `--aggressive`), against 2,538 before the word list.
- **The largest group of errors left: the stem is longer than the lemma.** This happens for
  1,044 words (1,094 before the second round, 2,485 before the suffix additions). Many of the most frequent are verb forms that
  the list also has as words of their own (`verdi`, `girdi`, `eder`), so Öz keeps the whole
  word, and fixed forms with a case ending (`genelde`, `zorunda`).
- **`--aggressive` now stops at a known root.** Its stem is shorter than the lemma for 960 words
  (976 before the second round, 855 before the suffix additions, 6,167 before the word list). It does not beat the default
  mode here, because the treebanks keep many derived words whole (`satıcı`).
- **Verbs:** Öz gets 83.0% of verbs right (83.1% with `--aggressive`), Snowball 14.5%.
- **Search view.** This asks whether forms of the same word get the same stem (recall) and
  whether words that get the same stem really belong together (precision), over every pair of
  words. Öz's default mode joins 77.9% of the pairs that belong together, and 87.0% of the pairs
  it joins are right. `--aggressive` gives 79.2% and 83.5%, Snowball 15.2% and 79.2%.
- **The treebanks are not perfect.** A hand check of 100 words found 6 wrong lemmas, so no
  stemmer can reach 100%. Treebanks also differ on derived words: BOUN keeps `güçlü` whole, Penn
  often gives `güç`.
- **The word lists may flatter these numbers.** We did not check whether the treebank lemmas were
  made with help from the tools the word lists come from (TRmorph, Google turkish-morphology,
  Zemberek). The choices for the default list were made on the training part of six of these
  treebanks, never on their test part.
- CI runs this test on every pull request and shows the numbers in the job summary. It fails
  when Öz's default mode drops below 85.9%, about half a point under today's 86.4%.

Reproduce (the download is about 6 MB):

```bash
python3 scripts/fetch_heldout.py
pip install snowballstemmer==3.2.1
cargo build --release -p oz-cli
python3 scripts/eval_heldout.py --stemmer target/release/oz --json heldout-results.json
```

## Search

[`crates/oz-tantivy`](crates/oz-tantivy) plugs Öz into the Tantivy search engine. We tested it on
the Turkish test split of WebFAQ: 10,000 questions and 144,846 answers from Turkish websites
(CC BY 4.0). The search method is BM25, the standard keyword-search scoring. nDCG@10 shows how
high the right answer appears in the first 10 results (1 is best). Recall@100 is the share of
questions whose right answer is in the first 100.

| Analyzer | nDCG@10 | Recall@100 |
|---|---|---|
| No stemming (Tantivy's default) | 0.475 | 0.820 |
| Snowball Turkish | 0.535 | 0.880 |
| Öz, default mode | 0.552 | 0.890 |
| Öz, aggressive mode | 0.558 | 0.902 |

Both Öz modes score a little above Snowball. Aggressive Öz minus Snowball is +0.023 nDCG@10
(95% interval +0.018 to +0.027); for the default mode it is +0.016 (+0.012 to +0.021). With the
Zemberek list the two Öz rows were 0.550 and 0.556. The crate's README has the method, the
intervals and a second, small test set.

## Use it

Install the `oz` command with `cargo install oz-cli`, or download it for Linux, macOS or Windows
from the [releases page](https://github.com/oz-stemmer/oz/releases).

```bash
echo "evler" | oz                      # ev
echo "kitaplardan" | oz                # kitap
echo "evliler" | oz                    # evli
echo "evliler" | oz --aggressive       # ev
echo "evler" | oz --json
# {"input":"evler","stem":"ev","confidence":0.595}
```

To build it from source instead: `git clone https://github.com/oz-stemmer/oz && cd oz`, then
`cargo build --release -p oz-cli`. The program is then `target/release/oz`.

The default mode removes suffixes until it reaches a word in the built-in list, and keeps that word
(`evliler` gives `evli`). `--aggressive` also removes derivational suffixes such as `-li` and `-lik`
while what is left is still in the list (`evli` gives `ev`). A word in the list is never cut by an
inflection: `kapı` stays `kapı`, not `kap`. For a word with no known root the rules work alone: the
default mode removes one suffix, `--aggressive` up to eight. The confidence is a simple rule based
on the number of suffixes and syllables, not a measured probability.

From Rust (`cargo add oz-core`):

```rust
use oz_core::Stemmer;

let stemmer = Stemmer::default();
assert_eq!(stemmer.stem("evler"), "ev");
```

## Word lists

The built-in list is chosen when Öz is built. Both lists have the same format and work with the
same code.

- **Default:** about 82,500 roots made from two analyzers whose word files carry an open licence,
  Google turkish-morphology (Apache 2.0) and TRmorph (MIT), and about 650 well-known names from
  Wikidata (CC0), such as `türkiye`, `bursa` and `atatürk`. Most of the roots are verbs built by
  rule (`güzelleş` from `güzel`). See
  [`crates/oz-dict/data-open/README.md`](crates/oz-dict/data-open/README.md).
- **Zemberek:** about 33,000 roots from the Zemberek-NLP lexicon (Apache 2.0). Build with
  `OZ_DICT=zemberek cargo build --release -p oz-cli`. See
  [`crates/oz-dict/data/README.md`](crates/oz-dict/data/README.md).

The default list makes the `oz` binary 683,120 bytes, against 633,584 with the Zemberek list
(Apple M1), and the WebAssembly file 355,903 bytes, against 308,168.

## Python

The Python package is in [`bindings/python`](bindings/python). It needs Python 3.9 or newer.

```bash
pip install oz-stemmer
```

There are ready-built packages for Linux (with glibc, so not Alpine), macOS and Windows. On other
systems pip builds it from source, which needs Rust (<https://rustup.rs>). To install the version in this repository:
`pip install ./bindings/python`.

```python
import oz_stemmer

oz_stemmer.stem("evler")                          # 'ev'
oz_stemmer.stem("KAPILAR")                        # 'kapı'  (Turkish casing: I becomes ı)
oz_stemmer.stem("kitaplardan", aggressive=True)   # 'kitap'
oz_stemmer.stem_many(["evler", "masada"])         # ['ev', 'masa']

stemmer = oz_stemmer.Stemmer(aggressive=True)     # one instance can be shared by threads
stemmer.stem_many(["evler", "kitaplardan"])       # ['ev', 'kitap']
```

The package gives exactly the same stems as the command-line tool. The tests check this on the test
set, in both modes.

**Speed** on one million words (the test-set words, repeated), Apple M1, one core, Python 3.13,
median of five runs, measured with the Zemberek list:

| Call | Words per second |
|---|---|
| `stem()` in a loop | 0.68 million |
| `stem_many()` | 0.71 million |
| `stem_many(aggressive=True)` | 0.46 million |

Most of the time goes to the stemming itself, not to Python, so `stem_many` is only a little faster
than a loop. These numbers include the look-ups in the built-in word list; the machine was shared
with other work. It does let other Python threads run while it works. Reproduce with
`python bindings/python/bench/bench_speed.py`.

## Node.js

The Node.js module in [`bindings/node`](bindings/node) is built with napi-rs. It gives the same
stems as the `oz` command: its tests check all 218 test words in both modes. It needs Node.js 22
or newer, and comes ready-built for Linux (with glibc, so not Alpine), macOS and Windows (x64 and
arm64).

```bash
npm install oz-stemmer
```

```js
const { stem, stemMany } = require("oz-stemmer");

stem("evler");                              // "ev"
stem("kitaplardan", { aggressive: true });  // "kitap"
stem("KAPILAR");                            // "kapı" (Turkish casing: I is ı)
stemMany(["evler", "evde"]);                // ["ev", "ev"]
```

TypeScript types come with it. [`bindings/node/README.md`](bindings/node/README.md) lists all
functions and explains how to build it from source.

Speed in million words per second: one million words (the 218 test words repeated), Node.js 24,
median of 5 runs of `npm run bench`. Every stem is kept in an array. The GitHub CI rows were
measured before the built-in word list was added; the last row includes it (the Zemberek list).

| Machine | `stem()` in a loop | `stemMany()` | `stem()`, aggressive | `stemMany()`, aggressive |
|---|---|---|---|---|
| Linux x64 (Intel Xeon Platinum 8573C) | 1.05 | 0.97 | 0.58 | 0.60 |
| Linux arm64 | 1.00 | 0.91 | 0.57 | 0.58 |
| Windows x64 (AMD EPYC 7763) | 0.67 | 0.65 | 0.39 | 0.41 |
| Windows arm64 (Cobalt 200) | 1.00 | 0.93 | 0.57 | 0.59 |
| macOS arm64 (Apple M1, virtual, busy) | 0.73 | 0.70 | 0.39 | 0.43 |
| Apple M1, local, shared machine, with the built-in word list | 0.68 | 0.68 | 0.43 | 0.44 |

`stemMany()` and `stem()` in a loop run at about the same speed. GitHub gives different
processors from run to run, so take these numbers as a rough guide.

## Layout

| Folder | State |
|---|---|
| `crates/oz-core` | The rule engine: suffix table, vowel harmony, consonant changes |
| `cli` | The `oz` command |
| `crates/oz-tantivy` | Tantivy token filters (Turkish lowercasing, Öz stemming) and a search benchmark |
| `bindings/node` | The Node.js module (napi-rs); its own Cargo workspace |
| `bindings/python` | The Python package `oz-stemmer` (import `oz_stemmer`) |
| `crates/oz-dict` | The root word list, compiled into the binary; used by default |
| `crates/oz-dict/data-open` | The default word list as text, made from Google turkish-morphology (Apache 2.0), TRmorph (MIT) and Wikidata (CC0), with how to rebuild it |
| `crates/oz-dict/data` | A second list taken from Zemberek-NLP (Apache 2.0). Build with `OZ_DICT=zemberek cargo build --release -p oz-cli` to use it |
| `wasm` | The stemmer as WebAssembly, for web pages and Node.js (`npm install oz-stemmer-wasm`); see [`wasm/README.md`](wasm/README.md) |
| `docs/demo` | A one-page demo: type Turkish words and see their stems in the browser |
| `crates/oz-ml`, `crates/oz-service` | Placeholders |
| `crates/oz-core/suffix-tables` | The suffixes as TOML, the only copy. The engine reads them when it is built; the README there explains the format |

## Next steps

1. Add word frequencies, so that Öz can choose between two readings (`verdi`, a rare noun in the
   list, or `ver` with the past tense).
2. Raise the score on the fresh set (82.7% today) by fixing errors found on the tuning files
   only (see [`docs/EVALUATION.md`](docs/EVALUATION.md)). Many errors left are verb forms that
   the list also has as words (`verdi`, `eder`), verbs in `-a` or `-e` cut to their last
   consonant when both readings are verbs (`yarıyor` gives `yar`, not `yara`), and fixed forms
   that the treebanks split in different ways (`hakkında`). See
   [`docs/ERRORS.md`](docs/ERRORS.md#second-round-error-groups-from-the-tuning-files).

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to add a test word, and
[RELEASING.md](RELEASING.md) how a release is made.

## License

Apache 2.0, see [LICENSE](LICENSE). The built-in word list is made from Google
turkish-morphology (Apache 2.0), TRmorph (MIT) and Wikidata (CC0). [NOTICE](NOTICE) gives the
details. Every ready-built package carries `NOTICE`, `LICENSE-TRmorph` and
[`THIRD-PARTY-NOTICES.txt`](docs/THIRD-PARTY-NOTICES.txt), which lists the code from other
projects inside it.
