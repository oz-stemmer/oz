//! Fuzz target: the stemmer must not panic, loop or grow a word on any input.
//!
//! Run with `cargo +nightly fuzz run stem -- -max_total_time=120` from the repository root.

#![no_main]

use libfuzzer_sys::fuzz_target;
use oz_core::{Stemmer, StemmerConfig};

fuzz_target!(|data: &[u8]| {
    // Invalid UTF-8 is replaced, so every byte string becomes some text.
    let text = String::from_utf8_lossy(data);
    let input_chars = text.chars().count();

    for aggressive in [false, true] {
        for max_word_len in [64, usize::MAX] {
            let stemmer = Stemmer::new(StemmerConfig {
                aggressive,
                max_word_len,
                ..StemmerConfig::default()
            });
            let analysis = stemmer.analyze(&text);
            assert!(analysis.stem.chars().count() <= input_chars);
            assert!((0.0..=1.0).contains(&analysis.confidence));
            assert_eq!(stemmer.stem(&text), analysis.stem);
        }
    }
});
