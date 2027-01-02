# oz-core

A rule-based Turkish stemmer. It removes suffixes from a Turkish word and returns the stem:
`evler` (houses) gives `ev` (house).

Before it removes a suffix, it checks Turkish vowel harmony. After it removes one, it restores the
dictionary form of the last consonant, so `kitabı` can become `kitap` and not `kitab`.

```rust
use oz_core::{Stemmer, StemmerConfig};

// Default mode keeps the first word it knows.
let stemmer = Stemmer::default();
assert_eq!(stemmer.stem("evler"), "ev");
assert_eq!(stemmer.stem("evliler"), "evli");

// Aggressive mode also removes derivational suffixes such as -li.
let aggressive = Stemmer::new(StemmerConfig {
    aggressive: true,
    ..StemmerConfig::default()
});
assert_eq!(aggressive.stem("evliler"), "ev");
```

A built-in list of about 82,500 Turkish roots (from Google turkish-morphology, TRmorph and
Wikidata, in the [`oz-dict`](https://crates.io/crates/oz-dict) crate) stops the stemmer at a
known root, so words that only end like a suffix stay whole: `trafik` stays `trafik`. Building
with `OZ_DICT=zemberek` uses a list of about 33,000 roots from Zemberek-NLP instead. Without the default `dict`
feature the rules work alone: the default mode then removes one suffix, the aggressive mode up to
eight. Without the list the rules cut more nouns that only end like a suffix (`zaman` gives `zam`,
`hemen` gives `hem`), so keep the feature on when you can.

**Status: early.** Accuracy on the project's own test set and on a held-out test is in the
[main README](https://github.com/oz-stemmer/oz#how-well-it-works).

The `oz` command-line tool is in the [`oz-cli`](https://crates.io/crates/oz-cli) crate.

License: Apache 2.0. The default `dict` feature builds in the word list from `oz-dict`, which
includes data derived from TRmorph (MIT). If you ship a program built with it, include the
`NOTICE` and `data-open/LICENSE-TRmorph` files of the `oz-dict` crate.
