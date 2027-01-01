//! WebAssembly build of the Öz Turkish stemmer.
//!
//! Three functions are exported to JavaScript:
//!
//! - `stem(word, aggressive)` returns the stem of one word.
//! - `stemMany(words, aggressive)` returns the stems of an array of words.
//! - `version()` returns the package version.
//!
//! `aggressive` may be left out; it then means `false`. The default mode removes one suffix, as
//! the `oz` command does. Aggressive mode removes up to eight, as `oz --aggressive` does.

use oz_core::{Stemmer, StemmerConfig};
use wasm_bindgen::prelude::*;

fn stemmer(aggressive: Option<bool>) -> Stemmer {
    Stemmer::new(StemmerConfig {
        aggressive: aggressive.unwrap_or(false),
        ..StemmerConfig::default()
    })
}

/// Return the stem of one Turkish word.
///
/// `aggressive` removes up to eight suffixes instead of one. Leave it out for the default mode.
#[wasm_bindgen]
pub fn stem(word: &str, aggressive: Option<bool>) -> String {
    stemmer(aggressive).stem(word)
}

/// Return the stem of every word in `words`, in the same order.
///
/// Faster than calling `stem` once per word, because the text crosses into WebAssembly only once.
#[wasm_bindgen(js_name = stemMany)]
pub fn stem_many(words: Vec<String>, aggressive: Option<bool>) -> Vec<String> {
    let stemmer = stemmer(aggressive);
    words.iter().map(|word| stemmer.stem(word)).collect()
}

/// Return the version of this package, for example `0.1.0`.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_mode_removes_one_suffix() {
        assert_eq!(stem("evler", None), "ev");
        assert_eq!(stem("kitaplardan", None), "kitaplar");
        assert_eq!(stem("kitaplardan", Some(false)), "kitaplar");
    }

    #[test]
    fn aggressive_mode_removes_more() {
        assert_eq!(stem("kitaplardan", Some(true)), "kitap");
    }

    #[test]
    fn stem_many_matches_stem() {
        let words = ["evler", "kitaplardan", "arabalar", "stress"];
        for aggressive in [None, Some(false), Some(true)] {
            let many = stem_many(words.iter().map(|w| w.to_string()).collect(), aggressive);
            let one: Vec<String> = words.iter().map(|w| stem(w, aggressive)).collect();
            assert_eq!(many, one);
        }
    }

    #[test]
    fn version_is_the_package_version() {
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));
    }
}
