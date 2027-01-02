# Changelog

All notable changes to this project are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and version numbers follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0]

The first release. It is published as:

- on crates.io: `oz-core` (the library), `oz-dict` (the built-in word list), `oz-cli` (the `oz`
  command) and `oz-tantivy` (Turkish filters for the Tantivy search engine);
- on PyPI: `oz-stemmer` (`import oz_stemmer`), with ready-built packages for Linux (x86_64 and
  aarch64, with glibc: most distributions, not Alpine), macOS (arm64 and x86_64) and Windows
  (x86_64), for CPython 3.9 and newer;
- on npm: `oz-stemmer`, a native Node.js module ready-built for Linux (with glibc), macOS and
  Windows (x64 and arm64), and `oz-stemmer-wasm`, the WebAssembly build for web pages and
  Node.js;
- on the GitHub release page: the `oz` command for Linux, macOS and Windows (x86_64 and arm64).

### How well it works

The README explains each test and how to run it again.

- **The fresh test set** (the headline numbers): 5,800 different words from UD_Turkish-ULU, a
  Universal Dependencies treebank that no earlier work on Öz had used. The default mode matches
  the treebank lemma for 4,797 of them (82.7%, 95% interval 81.3% to 84.0%), `--aggressive` for
  4,752 (81.9%), and Snowball Turkish for 2,663 (45.9%). A hand check of 100 words from this
  treebank found 3 wrong lemmas, so no stemmer can reach 100%.
- **The project's own test set** (218 words): the default mode gets 200 stems right (91.7%),
  `--aggressive` 203 (93.1%). Snowball Turkish gets 117 (53.7%). The rules were written with
  this set in view, so expect lower accuracy on other text.
- **The older held-out test** (17,895 different words from eight Universal Dependencies Turkish
  treebanks, release 2.19): the default mode matches the treebank lemma for 86.4% of the words
  (95% interval 85.5% to 87.2%), Snowball Turkish for 50.7%. Its errors were read while some of
  the suffixes were chosen, so this number may flatter Öz a little. That is why the fresh set
  gives the headline numbers.

The search, speed and size numbers below were measured before the second round of fixes.

- **Search** (the Turkish part of WebFAQ: 10,000 questions and 144,846 answers, searched with
  BM25, the standard keyword scoring). nDCG@10 is a score for how high the right answer comes in
  the first 10 results (1 is best). It is 0.552 with the default mode and 0.558 with the
  aggressive mode, against 0.535 with Snowball Turkish and 0.475 with no stemming.
- **Speed:** the `oz` command stems about 494,000 words per second on one core of an Apple M1 in
  the default mode, and about 323,000 with `--aggressive`.
- **Size** (Apple M1): the `oz` program is 683,120 bytes and the WebAssembly file 355,903 bytes,
  both with the built-in word list inside.

### Added

- `oz-core`: a rule-based Turkish stemmer. Its suffix table has 60 entries in use: plural,
  possessives, noun cases, verb tenses, person endings, participles, the copula and common
  derivations. It checks vowel harmony before it removes a suffix, and it restores the final
  consonant afterwards (`kitab` becomes `kitap`).
- Two modes. The default mode removes suffixes until it reaches a known root and keeps that word;
  the aggressive mode also removes derivational suffixes (`evli` becomes `ev`). A word with no
  known root goes to the rules alone: one suffix in the default mode, up to eight in the
  aggressive mode.
- `Stemmer::analyze` returns the stem, the removed suffixes and a simple confidence score.
- `oz-cli`: the `oz` command. It reads one word per line and prints the stem, with
  `--aggressive` and `--json` options.
- `oz-dict`: the built-in word list, compiled into a compact lookup table (an FST) when Öz is
  built. The default list has 82,557 roots: words from Google turkish-morphology (Apache 2.0)
  and TRmorph (MIT), most of them verbs built by rule, and about 650 well-known names from
  Wikidata (CC0). Building with `OZ_DICT=zemberek` uses instead a list of 32,758 roots
  converted from the Zemberek-NLP lexicon (Apache 2.0). The stemmer stops at a known root, so
  `trafik` and `ankara` stay whole and `şehre` gives `şehir`.
- `oz-dict`: roots that take front-vowel suffixes (`saatte`, `hali`), most of them loanwords,
  carry the mark `F`: 546 in the default list and 538 in the Zemberek list. `kinds()` can return
  this bit, so test kinds with `&`, not `==`.
- `oz-core`: a table of 229 irregular forms, looked up before any suffix is removed: `ben`, `sen`,
  `o`, `bu`, `şu`, `kendi`, `birbiri`, the question particle `mi`, and the forms of `demek` and
  `yemek` in which e becomes i (`bana` gives `ben`, `diyor` gives `de`). It is
  `crates/oz-core/suffix-tables/irregular-forms.toml`.
- `oz-tantivy`: a Turkish lowercaser and an Öz stemming filter for Tantivy, and a ready analyzer.
- The Python package `oz-stemmer`, the Node.js module `oz-stemmer` and the WebAssembly package
  `oz-stemmer-wasm`. Their tests check that they give the same stems as the `oz` command.
- A test set of 218 word and stem pairs in `data/test-corpus/ground-truth.tsv`, and a CI check
  that accuracy on it stays at or above 90% (197 of 218).
- A fresh test set for the headline numbers: 5,800 words from the test file of UD_Turkish-ULU,
  a treebank that no earlier work on Öz had used (`scripts/fetch_fresh.py`,
  `scripts/eval_fresh.py`). It is sealed: it is scored once per round of changes, nothing is
  tuned on it, and CI does not run it. `docs/EVALUATION.md` says which test set is for what.
- The older held-out set is now a CI regression check: the default mode must match at least
  85.9% of its words.
- `oz-core`: a second round of fixes, chosen on the train and dev files of the BOUN, Kenet and
  Penn treebanks (see `docs/ERRORS.md`). A noun in `-CI` that the list does not have stays whole
  (`futbolcunun` gives `futbolcu`). A passive `-n` after a verb that ends in a vowel comes off
  (`yıkanan` gives `yıka`). The forms of `birbiri` are handled. A few words in the list that look
  like a shorter noun with `-In` give way to it (`içinde` gives `iç`, `evin` gives `ev`).
  `oz_core::suffix::strips` can return the agent noun `-CI`; `strip_one` and the rules without
  the list never remove it.
- Property tests and a fuzz target. They check that the stemmer never panics, always finishes,
  never returns a stem longer than the input, and gives the same answer every time.
- A release workflow that builds and checks every package before it uploads any, a security
  policy and this changelog.
- Every ready-built package carries `LICENSE`, `NOTICE`, `LICENSE-TRmorph` and
  `THIRD-PARTY-NOTICES.txt`. The licence of `oz-dict`, the Python package and the npm packages
  is `Apache-2.0 AND MIT`, because the word list includes data derived from TRmorph (MIT).

### Known limits

- The word list has no word frequencies, so it cannot choose between two readings: `sudan` is read
  as the country, not `su` with a suffix.
- For a word with no known root, stemming the stem again can remove more, because the default mode
  then removes one suffix per call.
- `oz-ml` and `oz-service` are placeholders. They are not published.

[Unreleased]: https://github.com/oz-stemmer/oz/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/oz-stemmer/oz/releases/tag/v0.1.0
