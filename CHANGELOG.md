# Changelog

All notable changes to this project are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and version numbers follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

The first release is planned as 0.1.0. Nothing is on crates.io yet.

### Added

- `oz-core`: a rule-based Turkish stemmer. Its table has 40 suffix groups: plural, possessives,
  noun cases, verb tenses, person endings and common derivations. It checks vowel harmony before
  it removes a suffix, and it restores the final consonant afterwards (`kitab` becomes `kitap`).
- Two modes. The default mode removes suffixes until it reaches a known root and keeps that word;
  the aggressive mode also removes derivational suffixes (`evli` becomes `ev`). A word with no
  known root goes to the rules alone: one suffix in the default mode, up to eight in the
  aggressive mode.
- `Stemmer::analyze` returns the stem, the removed suffixes and a simple confidence score.
- `oz-cli`: the `oz` command. It reads one word per line and prints the stem, with
  `--aggressive` and `--json` options.
- `oz-dict`: a list of 32,758 Turkish roots converted from the Zemberek-NLP lexicon (Apache 2.0),
  compiled into a finite-state transducer (FST) at build time. The stemmer uses a root list by
  default (`dict` feature), so `trafik` and `ankara` stay whole and `şehre` gives `şehir`.
  `scripts/build_dict.py --source` replaces it with another list.
- `oz-dict`: a second root list, now the default, made from Google turkish-morphology
  (Apache 2.0) and TRmorph (MIT), with about 650 well-known names from Wikidata (CC0). It has
  about 82,500 roots, most of them verbs built by rule. Before the suffix additions below, it got
  78.0% of the held-out words right, against 76.8% with the Zemberek list; with them it gets 85.8%,
  against 84.6%. Build with `OZ_DICT=zemberek` to use the
  Zemberek list instead.
- A test set of 218 word and stem pairs in `data/test-corpus/ground-truth.tsv`, and a CI check
  that accuracy on it stays at or above 90% (197 of 218; `main` gets 199).
- A fresh test set for the headline numbers: 5,800 words from the test file of UD_Turkish-ULU,
  which no earlier work had used (`scripts/fetch_fresh.py`, `scripts/eval_fresh.py`). It is
  sealed and not run in CI. Öz's default mode gets 82.0% on it. The held-out set is now a CI
  regression gate: the default mode must stay at or above 85.3% (`main` gets 85.8%).
  `docs/EVALUATION.md` says which set is for what.
- `oz-core`: more suffixes, each measured on the BOUN train and dev splits before it was kept
  (see `docs/ERRORS.md`): the participles `-DIk`, `-DIğ-`, `-(y)An`, the future `-(y)AcAğ-`,
  ability `-(y)Abil`, inability `-(y)AmA`, the converb `-(y)Ip`, the copula (`-(y)DI`,
  `-(y)mIş`, `-(y)sA` after a vowel, and `-(y)ken`), the relative `-ki`, the equative `-CA`, the
  optative `-(y)AlIm`, `-mIyor`, and the possessive + n + case unit (`alanında`). They are in
  `crates/oz-core/suffix-tables/late-entries.toml`.
- `oz-core`: a second round of fixes, each measured on the BOUN, Kenet and Penn train and dev
  files (see `docs/ERRORS.md`): a `-CI` noun that the list does not have stays whole
  (`futbolcunun` gives `futbolcu`), a passive `-n` after a verb that ends in a vowel comes off
  (`yıkanan` gives `yıka`), the forms of `birbiri`, and a few words in the list that look like a
  shorter noun with `-In` give way to it (`içinde` gives `iç`, `evin` gives `ev`). On the
  held-out set the default mode goes from 85.8% to 86.4%. `oz_core::suffix::strips` now also
  returns the agent noun `-CI`; `strip_one` and the rules without the list still never remove it.
  The held-out gate in CI goes up from 85.3% to 85.9%. On the fresh set the default mode goes
  from 82.0% to 82.7%.
- `oz-core`: a table of 229 irregular forms, looked up before any suffix is removed: `ben`, `sen`,
  `o`, `bu`, `şu`, `kendi`, `birbiri`, the question particle `mi`, and `demek`, `yemek` with i
  (`bana` gives `ben`, `diyor` gives `de`). It is `crates/oz-core/suffix-tables/irregular-forms.toml`.
- `oz-dict`: roots that take front-vowel suffixes (`saatte`, `hali`), most of them loanwords,
  carry the mark `F`: 546 in the default list, taken from the marks Google turkish-morphology and
  TRmorph put on these vowels, and 538 in the Zemberek list. `kinds()` can now return this bit,
  so test kinds with `&`, not `==`.
- Property tests and a fuzz target. They check that the stemmer never panics, always finishes,
  never returns a stem longer than the input, and gives the same answer every time.
- Package details for crates.io, a security policy and this changelog.

### Known limits

- The word list has no word frequencies, so it cannot choose between two readings: `sudan` is read
  as the country, not `su` with a suffix.
- For a word with no known root, stemming the stem again can remove more, because the default mode
  then removes one suffix per call.
- `oz-ml`, `oz-service` and `oz-wasm` are placeholders.
