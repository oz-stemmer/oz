//! Turkish root word list for the Öz stemmer.
//!
//! [`RootDict::embedded`] gives the built-in list. By default it is the open-licence list: about
//! 82,500 roots made from Google turkish-morphology (Apache-2.0) and TRmorph (MIT), with
//! well-known names from Wikidata (CC0); see `data-open/README.md`. Building with
//! `OZ_DICT=zemberek` uses instead about 33,000 roots taken from the Zemberek-NLP lexicon
//! (Apache-2.0; see `data/README.md`). The list is compiled into an FST by `build.rs` and
//! embedded in the binary, so there is nothing to load at run time.
//!
//! [`DictValidator`] is the older, general word-set type; it is kept for callers that bring their
//! own list.

// Runs the example in README.md as a doc test.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

use std::sync::OnceLock;

use fst::{Map, Set};
use thiserror::Error;

/// Word classes a root belongs to, as a bit set returned by [`RootDict::kinds`].
pub mod kind {
    /// Noun, adjective or adverb.
    pub const NOMINAL: u8 = 1;
    /// Verb root (the infinitive without -mak/-mek: `gelmek` gives `gel`).
    pub const VERB: u8 = 2;
    /// Closed class: conjunction, pronoun, number, postposition, interjection and the like.
    pub const CLOSED: u8 = 4;
    /// Proper noun (country, city and other well-known names).
    pub const PROPER: u8 = 8;
    /// Not a word class but a mark on a root of any class: it takes front-vowel suffixes although
    /// its last vowel is back (`saat+te`, `hal+i`, `gol+ü`). Both lists carry it: the default
    /// list takes it from the marks Google turkish-morphology and TRmorph put on such a vowel,
    /// the Zemberek list from Zemberek's `InverseHarmony`.
    pub const FRONT_HARMONY: u8 = 16;
}

static ROOTS_FST: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/roots.fst"));
static ALTERNATIONS_FST: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/alternations.fst"));
include!(concat!(env!("OUT_DIR"), "/alternations.rs"));

/// The built-in root list, with the word class of each root.
pub struct RootDict {
    roots: Map<&'static [u8]>,
    alternations: Map<&'static [u8]>,
}

impl RootDict {
    /// The list compiled into this binary. The first call checks the embedded FST header; later
    /// calls are free.
    pub fn embedded() -> &'static RootDict {
        static DICT: OnceLock<RootDict> = OnceLock::new();
        DICT.get_or_init(|| RootDict {
            roots: Map::new(ROOTS_FST).expect("embedded roots.fst is valid"),
            alternations: Map::new(ALTERNATIONS_FST).expect("embedded alternations.fst is valid"),
        })
    }

    /// Word classes of `word` as [`kind`] bits, or 0 when it is not a known root.
    /// `word` must be lowercase (Turkish `i`/`ı` already mapped).
    pub fn kinds(&self, word: &str) -> u8 {
        self.roots.get(word).map_or(0, |bits| bits as u8)
    }

    /// `true` when `word` is a known root.
    pub fn contains(&self, word: &str) -> bool {
        self.roots.contains_key(word)
    }

    /// The root behind a stem shape that differs from it: a dropped vowel (`şehr` gives `şehir`),
    /// a doubled consonant (`hakk` gives `hak`) or a compound without its last suffix
    /// (`hanımel` gives `hanımeli`).
    pub fn alternation(&self, surface: &str) -> Option<&'static str> {
        self.alternations
            .get(surface)
            .map(|i| ALTERNATION_ROOTS[i as usize])
    }

    /// Number of roots in the list.
    pub fn len(&self) -> usize {
        self.roots.len()
    }

    /// `true` when the list has no roots.
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    /// Size of the two embedded FSTs (roots and stem shapes) in bytes.
    pub fn fst_bytes(&self) -> usize {
        ROOTS_FST.len() + ALTERNATIONS_FST.len()
    }

    /// Which list was built in: `"open"` (the default) or `"zemberek"` (built with
    /// `OZ_DICT=zemberek`).
    pub fn source(&self) -> &'static str {
        SOURCE
    }
}

#[derive(Debug, Error)]
pub enum DictError {
    #[error("FST error: {0}")]
    Fst(#[from] fst::Error),
    #[error("Dictionary data not found or corrupted")]
    NotFound,
}

/// A compiled FST word list for validating stemmer output.
pub struct DictValidator {
    set: Set<Vec<u8>>,
}

impl DictValidator {
    /// Load from raw FST bytes (e.g., `include_bytes!("../data/lexicon.fst")`).
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, DictError> {
        let set = Set::new(bytes)?;
        Ok(Self { set })
    }

    /// Build from a sorted iterator of UTF-8 words (for testing / offline build).
    pub fn build_from_iter<I>(words: I) -> Result<Vec<u8>, DictError>
    where
        I: IntoIterator<Item = String>,
    {
        let mut builder = fst::SetBuilder::memory();
        for w in words {
            builder.insert(w)?;
        }
        Ok(builder.into_inner()?)
    }

    /// Returns `true` if `word` is present in the dictionary.
    pub fn contains(&self, word: &str) -> bool {
        self.set.contains(word)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(words: &[&str]) -> DictValidator {
        let mut sorted: Vec<String> = words.iter().map(|s| s.to_string()).collect();
        sorted.sort();
        let bytes = DictValidator::build_from_iter(sorted).unwrap();
        DictValidator::from_bytes(bytes).unwrap()
    }

    #[test]
    fn contains_inserted_word() {
        let d = build(&["araba", "ev", "kitap"]);
        assert!(d.contains("araba"));
        assert!(d.contains("ev"));
        assert!(!d.contains("xyz"));
    }

    #[test]
    fn empty_dict() {
        let d = build(&[]);
        assert!(!d.contains("ev"));
    }

    #[test]
    fn embedded_list_has_common_roots() {
        let d = RootDict::embedded();
        assert!(d.len() > 30_000, "only {} roots", d.len());
        for w in ["ev", "kitap", "trafik", "şehir", "ankara", "istanbul"] {
            assert!(d.contains(w), "{w} missing");
        }
        for w in ["türkiye", "bursa", "atatürk", "anadolu", "karadeniz"] {
            assert_ne!(d.kinds(w) & kind::PROPER, 0, "{w} is not a proper noun");
        }
        assert!(!d.contains("trafi"));
        assert!(!d.contains("ankar"));
    }

    #[test]
    fn embedded_list_knows_word_classes() {
        let d = RootDict::embedded();
        assert_eq!(d.kinds("kitap"), kind::NOMINAL);
        assert_eq!(d.kinds("gel"), kind::VERB);
        assert_ne!(d.kinds("kap") & kind::NOMINAL, 0);
        assert_ne!(d.kinds("kap") & kind::VERB, 0);
        assert_ne!(d.kinds("ve") & kind::CLOSED, 0);
        assert_ne!(d.kinds("ankara") & kind::PROPER, 0);
        assert_eq!(
            d.kinds("gelmek"),
            0,
            "verbs are stored as roots, not infinitives"
        );
        assert_eq!(d.kinds("xyz"), 0);
    }

    #[test]
    fn embedded_list_marks_front_harmony_loans() {
        let d = RootDict::embedded();
        for w in ["saat", "hal", "gol", "dikkat", "kontrol"] {
            assert_ne!(d.kinds(w) & kind::FRONT_HARMONY, 0, "{w}");
            assert_ne!(d.kinds(w) & kind::NOMINAL, 0, "{w}");
        }
        assert_eq!(d.kinds("salon") & kind::FRONT_HARMONY, 0);
        assert_eq!(d.kinds("kitap") & kind::FRONT_HARMONY, 0);
    }

    #[test]
    fn source_names_the_list() {
        assert!(["open", "zemberek"].contains(&RootDict::embedded().source()));
    }

    #[test]
    fn embedded_alternations() {
        let d = RootDict::embedded();
        assert_eq!(d.alternation("şehr"), Some("şehir"));
        assert_eq!(d.alternation("burn"), Some("burun"));
        assert_eq!(d.alternation("hakk"), Some("hak"));
        assert_eq!(d.alternation("hanımel"), Some("hanımeli"));
        assert_eq!(d.alternation("şehir"), None);
    }
}
