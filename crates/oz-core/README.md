# oz-core

A rule-based Turkish stemmer. It removes suffixes from a Turkish word and returns the stem:
`evler` (houses) gives `ev` (house).

Before it removes a suffix, it checks Turkish vowel harmony. After it removes one, it restores the
dictionary form of the last consonant, so `kitabı` can become `kitap` and not `kitab`.

```rust
use oz_core::{Stemmer, StemmerConfig};

// Default mode removes one suffix.
let stemmer = Stemmer::default();
assert_eq!(stemmer.stem("evler"), "ev");
assert_eq!(stemmer.stem("kitaplardan"), "kitaplar");

// Aggressive mode removes up to eight suffixes.
let aggressive = Stemmer::new(StemmerConfig {
    aggressive: true,
    ..StemmerConfig::default()
});
assert_eq!(aggressive.stem("kitaplardan"), "kitap");
```

**Status: early.** There is no word list yet, so words that end like a suffix are cut too far
(`trafik` becomes `trafi`). Accuracy on the project's own small test set is in the
[main README](https://github.com/oz-stemmer/oz#how-well-it-works).

The `oz` command-line tool is in the [`oz-cli`](https://crates.io/crates/oz-cli) crate.

License: Apache 2.0.
