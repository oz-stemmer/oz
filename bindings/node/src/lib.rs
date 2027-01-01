//! Node.js binding for the Öz Turkish stemmer, built with napi-rs.
//!
//! The functions call `oz_core` with the same settings as the `oz` command,
//! so a word gets the same stem from Node.js and from the command line.

#![deny(clippy::all)]

use napi_derive::napi;
use oz_core::{Stemmer, StemmerConfig};

/// Options for `stem`, `stemMany` and `analyze`.
#[napi(object)]
pub struct StemOptions {
    /// Search mode, like `oz --aggressive`: also remove derivational suffixes such as `-li`.
    /// Default: `false`.
    pub aggressive: Option<bool>,
}

/// One suffix that was removed.
#[napi(object)]
pub struct RemovedSuffix {
    /// The suffix as it appears in the word, for example `ler`.
    pub surface: String,
    /// The suffix name, for example `Plural`.
    pub label: String,
}

/// The result of `analyze`.
#[napi(object)]
pub struct Analysis {
    /// The word after trimming and Turkish lower-casing.
    pub input: String,
    /// The stem, the same value `stem` returns.
    pub stem: String,
    /// The removed suffixes, the first one removed comes first.
    pub suffixes: Vec<RemovedSuffix>,
    /// A simple rule based on the number of suffixes and syllables, between
    /// 0 and 1. It is not a measured probability.
    pub confidence: f64,
}

fn stemmer(options: Option<StemOptions>) -> Stemmer {
    let aggressive = options.and_then(|o| o.aggressive).unwrap_or(false);
    Stemmer::new(StemmerConfig {
        aggressive,
        ..Default::default()
    })
}

/// Return the stem of one word: `stem("evler")` gives `"ev"`.
///
/// The word is trimmed and lower-cased with Turkish rules (`I` becomes `ı`,
/// `İ` becomes `i`). Words longer than 64 bytes are returned unchanged.
#[napi]
pub fn stem(word: String, options: Option<StemOptions>) -> String {
    stemmer(options).stem(&word)
}

/// Return the stems of many words in one call, in the same order.
/// `stemMany(words)` gives the same result as `words.map((w) => stem(w))`.
#[napi]
pub fn stem_many(words: Vec<String>, options: Option<StemOptions>) -> Vec<String> {
    let stemmer = stemmer(options);
    words.iter().map(|w| stemmer.stem(w)).collect()
}

/// Return the stem together with the removed suffixes and a confidence value,
/// the same fields as `oz --json` and a little more.
#[napi]
pub fn analyze(word: String, options: Option<StemOptions>) -> Analysis {
    let a = stemmer(options).analyze(&word);
    Analysis {
        input: a.input,
        stem: a.stem,
        suffixes: a
            .suffixes
            .into_iter()
            .map(|s| RemovedSuffix {
                surface: s.surface,
                label: s.label,
            })
            .collect(),
        // Go through the shortest decimal form, so 0.595 stays 0.595 in
        // JavaScript instead of 0.5950000286102295.
        confidence: a
            .confidence
            .to_string()
            .parse()
            .unwrap_or(f64::from(a.confidence)),
    }
}
