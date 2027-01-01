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
- Two modes: the default mode removes one suffix, the aggressive mode removes up to eight.
- `Stemmer::analyze` returns the stem, the removed suffixes and a simple confidence score.
- `oz-cli`: the `oz` command. It reads one word per line and prints the stem, with
  `--aggressive` and `--json` options.
- `oz-dict`: word list lookup built on a finite-state transducer (FST). It is not connected to the
  stemmer yet.
- A test set of 218 word and stem pairs in `data/test-corpus/ground-truth.tsv`, and a CI check
  that accuracy on it stays at or above 71%.
- Property tests and a fuzz target. They check that the stemmer never panics, always finishes,
  never returns a stem longer than the input, and gives the same answer every time.
- Package details for crates.io, a security policy and this changelog.

### Known limits

- There is no word list yet, so words that end like a suffix are cut too far (`trafik` becomes
  `trafi`).
- Stemming a stem again can remove more, because the default mode removes one suffix per call.
- `oz-ml`, `oz-service` and `oz-wasm` are placeholders.
