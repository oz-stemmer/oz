//! WebAssembly build of the Öz Turkish stemmer.
//!
//! Three functions are exported to JavaScript:
//!
//! - `stem(word, aggressive)` returns the stem of one word.
//! - `stemMany(words, aggressive)` returns the stems of an array of words.
//! - `version()` returns the package version.
//!
//! `aggressive` may be left out; it then means `false`. The default mode stops at the first word
//! in the built-in root list, as the `oz` command does. Aggressive mode also removes derivational
//! suffixes such as `-li`, as `oz --aggressive` does.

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
/// `aggressive` also removes derivational suffixes such as `-li`, for search. Leave it out for
/// the default mode.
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
    fn default_mode_stops_at_a_known_root() {
        assert_eq!(stem("evler", None), "ev");
        assert_eq!(stem("kitaplardan", None), "kitap");
        assert_eq!(stem("evliler", None), "evli");
        assert_eq!(stem("evliler", Some(false)), "evli");
    }

    #[test]
    fn aggressive_mode_removes_more() {
        assert_eq!(stem("kitaplardan", Some(true)), "kitap");
        assert_eq!(stem("evliler", Some(true)), "ev");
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
