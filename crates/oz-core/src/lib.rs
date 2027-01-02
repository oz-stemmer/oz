#![doc = include_str!("../README.md")]

pub mod allomorph;
mod exceptions;
pub mod harmony;
mod lexicon;
pub mod mutation;
pub mod order;
pub mod stemmer;
pub mod suffix;
pub mod types;

// The build script's table reader, compiled here only so that its tests run
// with `cargo test`.
#[cfg(test)]
#[path = "../build/suffix_tables.rs"]
mod suffix_tables;

pub use stemmer::Stemmer;
pub use types::{MorphAnalysis, StemmerConfig};
