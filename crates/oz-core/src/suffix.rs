use crate::allomorph::{short_ending_fits, sound_fits_stem};
use crate::harmony::{last_vowel, roundness_ok, vowel_features, HarmonyReq, VowelKind};

/// Broad morphological class of a suffix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuffixClass {
    NounInflection,
    VerbInflection,
    NominalVerb, // copular / evidential suffixes
    Derivational,
}

/// Buffer consonant inserted between a vowel-final stem and a vowel-initial suffix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Buffer {
    None,
    Y, // araba+y+a
    N, // araba+sı+n+ı
    S, // araba+s+ı
}

/// One entry in the suffix table — describes a single suffix allomorph group.
#[derive(Debug, Clone)]
pub struct SuffixDef {
    pub label: &'static str,
    pub class: SuffixClass,
    pub harmony: HarmonyReq,
    pub buffer: Buffer,
    /// All surface allomorphs, longest first.
    pub forms: &'static [&'static str],
    /// Minimum syllable count the stem must have after stripping.
    pub min_stem_syllables: usize,
}

/// Same result as `word.ends_with(form)`, but faster here: it compares bytes from the
/// end, so for most forms it stops after one byte instead of calling `memcmp`.
#[inline]
fn ends_with(word: &str, form: &str) -> bool {
    let (word, form) = (word.as_bytes(), form.as_bytes());
    let mut pairs = word.iter().rev().zip(form.iter().rev());
    word.len() >= form.len() && pairs.all(|(a, b)| a == b)
}

#[cfg(test)]
#[test]
fn ends_with_matches_std() {
    let words = ["", "a", "ı", "lar", "evler", "ağacı", "evlerden"];
    for word in words {
        for form in ["", "r", "ı", "ler", "lar", "acı", "ğacı", "den", "evlerden"] {
            let same = ends_with(word, form) == word.ends_with(form);
            assert!(same, "{word:?} {form:?}");
        }
    }
}

/// Built-in suffix table, covering the most frequent Turkish inflectional suffixes.
///
/// It is generated at build time from the TOML files in
/// `crates/oz-core/suffix-tables/` (see the README there), so the suffixes live
/// in one place and cost nothing to load at run time.
///
/// The FSM walker tries each suffix and keeps the longest match that satisfies
/// harmony and minimum-syllable constraints. When two entries match with forms
/// of the same length, the entry that comes first in the table wins.
pub static SUFFIX_TABLE: &[SuffixDef] = include!(concat!(env!("OUT_DIR"), "/suffix_table.rs"));

/// Labels that only the root-list search removes, never the rules alone. `Agent` (`-CI`) ends
/// too many words that are not agent nouns (`ilacı`, `genci`); with the list, the search checks
/// that what is left is a known root.
pub(crate) const SEARCH_ONLY: &[&str] = &["Agent"];

/// One way to remove a suffix from the end of a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strip<'a> {
    /// What is left of the word.
    pub stem: &'a str,
    /// Label of the suffix table entry.
    pub label: &'static str,
    /// The surface form that was removed.
    pub form: &'static str,
}

/// Every suffix that can be removed from the end of `word`, in table order: each form that ends
/// the word, leaves a non-empty stem with enough syllables, satisfies vowel harmony and suits the
/// sound at the end of the stem (`fits_by_sound`).
///
/// The dictionary search (`lexicon.rs`) uses these and checks each stem against the root list.
/// The rules alone ([`strip_one_where`]) also limit the short person endings `-m`, `-n`, `-k`.
pub fn strips(word: &str) -> impl Iterator<Item = Strip<'_>> + '_ {
    strips_and_front_harmony(word).filter_map(|(strip, front)| (!front).then_some(strip))
}

/// Every suffix that [`strips`] rejects only because a front suffix vowel follows a back stem
/// vowel, and that fits otherwise: `saat+te`, `hal+i`, `gol+ü`. A few loanwords take front-vowel
/// suffixes in this way; the root list marks them (`oz_dict::kind::FRONT_HARMONY`), and the
/// root-list search keeps these strips only when the stem is such a root.
#[cfg(test)]
pub(crate) fn front_harmony_strips(word: &str) -> impl Iterator<Item = Strip<'_>> + '_ {
    strips_and_front_harmony(word).filter_map(|(strip, front)| front.then_some(strip))
}

/// [`strips`] and [`front_harmony_strips`] in one pass over the table, in table order; the flag
/// is `true` for a front-harmony strip.
pub(crate) fn strips_and_front_harmony(word: &str) -> impl Iterator<Item = (Strip<'_>, bool)> + '_ {
    SUFFIX_TABLE.iter().flat_map(move |def| {
        def.forms
            .iter()
            .filter_map(move |&form| accept_any(word, def, form))
            .filter(move |(strip, _)| fits_by_sound(def, strip))
    })
}

fn accept<'a>(word: &'a str, def: &SuffixDef, form: &'static str) -> Option<Strip<'a>> {
    accept_any(word, def, form).and_then(|(strip, front)| (!front).then_some(strip))
}

/// The checks of [`accept`], and of front harmony: the flag is `true` when the form fails vowel
/// harmony only because its first vowel is front and the stem's last vowel is back.
fn accept_any<'a>(word: &'a str, def: &SuffixDef, form: &'static str) -> Option<(Strip<'a>, bool)> {
    if !ends_with(word, form) {
        return None;
    }

    let candidate = &word[..word.len() - form.len()];
    if candidate.is_empty() {
        return None;
    }

    if crate::harmony::syllable_count(candidate) < def.min_stem_syllables {
        return None;
    }

    // Vowel harmony check: compare last vowel of candidate vs first vowel of suffix.
    // Voicing-assimilated locative/ablative (te/ta/de/da) are separate allomorphs in the table.
    let stem_last_v = last_vowel(candidate);
    let mut front = false;
    if let Some(sv) = form.chars().find(|&c| crate::harmony::is_vowel(c)) {
        let suffix_v = vowel_features(sv);
        if !crate::harmony::harmony_ok(stem_last_v, suffix_v, def.harmony) {
            front = def.harmony != HarmonyReq::Any
                && stem_last_v.kind == VowelKind::Back
                && suffix_v.kind == VowelKind::Front;
            if !front {
                return None;
            }
        }
    }

    Some((
        Strip {
            stem: candidate,
            label: def.label,
            form,
        },
        front,
    ))
}

/// The checks that [`strips`] adds, for the root-list search and the rules alike: rounding
/// harmony for high suffix vowels, and the form Turkish uses after the sound at the end of the
/// stem (see `allomorph.rs`).
fn fits_by_sound(def: &SuffixDef, strip: &Strip) -> bool {
    if let Some(sv) = strip.form.chars().find(|&c| crate::harmony::is_vowel(c)) {
        if def.harmony != HarmonyReq::Any && !roundness_ok(last_vowel(strip.stem), sv) {
            return false;
        }
    }
    sound_fits_stem(def.label, strip.form, strip.stem)
}

/// Every check, for the rules when no known root guides the split: [`fits_by_sound`] and the
/// limit on the short person endings `-m`, `-n`, `-k`.
fn follows_suffix_rules(def: &SuffixDef, strip: &Strip) -> bool {
    fits_by_sound(def, strip) && short_ending_fits(def.label, strip.form, strip.stem)
}

/// Try to strip one suffix layer from `word`.
///
/// Returns `Some((candidate_stem, suffix_label))` for the longest matching
/// suffix that satisfies harmony and the suffix rules in `allomorph.rs`, or `None`
/// if no suffix applies.
pub fn strip_one(word: &str) -> Option<(String, &'static str)> {
    strip_one_where(word, |_| true).map(|(stem, labels)| (stem, labels[0]))
}

/// Like [`strip_one`], but tries only suffixes whose label passes `allowed`.
///
/// Returns the stem and every label the removed form can carry, in table order
/// (`-ler` is both `Plural` and `P3pl`; `-in` is `Poss2sg`, `Gen` and `Refl`).
pub fn strip_one_where(
    word: &str,
    allowed: impl Fn(&str) -> bool,
) -> Option<(String, Vec<&'static str>)> {
    let mut best_len = 0;
    let mut labels: Vec<&'static str> = vec![];

    for def in SUFFIX_TABLE {
        if !allowed(def.label) || SEARCH_ONLY.contains(&def.label) {
            continue;
        }
        for &form in def.forms {
            let Some(strip) = accept(word, def, form) else {
                continue;
            };
            if !follows_suffix_rules(def, &strip) {
                continue;
            }

            let form_len = form.len();
            if form_len > best_len {
                best_len = form_len;
                labels.clear();
            }
            if form_len == best_len && !labels.contains(&def.label) {
                labels.push(def.label);
            }
        }
    }

    if labels.is_empty() {
        return None;
    }
    Some((word[..word.len() - best_len].to_owned(), labels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_harmony_strips_are_only_the_turned_ones() {
        let turned: Vec<(&str, &str)> = front_harmony_strips("saatte")
            .map(|s| (s.stem, s.form))
            .collect();
        assert!(turned.contains(&("saat", "te")));
        assert!(!strips("saatte").any(|s| s.stem == "saat"));
        // a back suffix after a back stem is a normal strip, not a turned one
        assert!(!front_harmony_strips("saatta").any(|s| s.stem == "saat"));
        // rounding and the sound rules still apply: gol+ü, never gol+i
        assert!(front_harmony_strips("golü").any(|s| s.stem == "gol"));
        assert!(!front_harmony_strips("goli").any(|s| s.stem == "gol"));
    }

    #[test]
    fn rules_alone_never_remove_agent_ci() {
        // -CI is only for the root-list search (SEARCH_ONLY): ilac+ı is ilaç, not ila+cı.
        for word in ["futbolcu", "ilacı", "genci", "kitapçı"] {
            if let Some((_, labels)) = strip_one_where(word, |_| true) {
                assert!(!labels.contains(&"Agent"), "{word}: {labels:?}");
            }
        }
        // the search does see it
        assert!(strips("futbolcu").any(|s| s.label == "Agent" && s.stem == "futbol"));
    }

    #[test]
    fn strip_plural_lar() {
        let (stem, label) = strip_one("kitaplar").unwrap();
        assert_eq!(stem, "kitap");
        assert_eq!(label, "Plural");
    }

    #[test]
    fn strip_plural_ler() {
        let (stem, label) = strip_one("evler").unwrap();
        assert_eq!(stem, "ev");
        assert_eq!(label, "Plural");
    }

    #[test]
    fn harmony_guard_blocks_wrong_allomorph() {
        // "kitap" + "-ler" would fail harmony (back stem needs -lar).
        // strip_one should return the correct allomorph or nothing.
        let result = strip_one("kitaplar");
        assert!(result.is_some());
        // "kitapler" is not real Turkish but let's ensure no false match from -ler:
        // "kitapler" ends with "ler" but "kitap" is a back-vowel stem → harmony fails.
        let bad = strip_one("kitapler");
        // Could still strip -er (aorist) — just verify no "Plural" from -ler
        if let Some((_, label)) = bad {
            assert_ne!(label, "Plural");
        }
    }

    #[test]
    fn strip_locative() {
        let (stem, label) = strip_one("evde").unwrap();
        assert_eq!(stem, "ev");
        assert_eq!(label, "Loc");
    }

    #[test]
    fn strip_ablative() {
        let (stem, label) = strip_one("evden").unwrap();
        assert_eq!(stem, "ev");
        assert_eq!(label, "Abl");
    }

    #[test]
    fn no_strip_on_single_vowel_word() {
        let result = strip_one("el");
        if let Some((stem, _)) = result {
            assert!(!stem.is_empty());
            assert!(crate::harmony::syllable_count(&stem) >= 1);
        }
    }

    // ── Verb tense tests ──────────────────────────────────────────────────────

    #[test]
    fn strip_progressive() {
        let (stem, label) = strip_one("gidiyor").unwrap();
        assert_eq!(stem, "gid");
        assert_eq!(label, "Prog");
    }

    #[test]
    fn strip_past_definite() {
        let (stem, label) = strip_one("gitti").unwrap();
        // "gitti" ends with "ti" (devoiced -di after t-final stem)
        assert_eq!(label, "PastDef");
        assert!(!stem.is_empty());
    }

    #[test]
    fn strip_evidential_past() {
        let (stem, label) = strip_one("gelmiş").unwrap();
        assert_eq!(stem, "gel");
        assert_eq!(label, "PastEv");
    }

    #[test]
    fn strip_future() {
        let (stem, label) = strip_one("gelecek").unwrap();
        assert_eq!(stem, "gel");
        assert_eq!(label, "Fut");
    }

    #[test]
    fn strip_infinitive() {
        let (stem, label) = strip_one("gelmek").unwrap();
        assert_eq!(stem, "gel");
        assert_eq!(label, "Inf");
    }

    #[test]
    fn strip_necessitative() {
        let (stem, label) = strip_one("gelmeli").unwrap();
        assert_eq!(stem, "gel");
        assert_eq!(label, "Nec");
    }

    #[test]
    fn strip_gerund_arak() {
        let (stem, label) = strip_one("gelerek").unwrap();
        assert_eq!(stem, "gel");
        assert_eq!(label, "GerDiv");
    }

    #[test]
    fn strip_causative() {
        let (stem, label) = strip_one("yaptır").unwrap();
        assert_eq!(stem, "yap");
        assert_eq!(label, "Caus");
    }

    #[test]
    fn strip_passive() {
        let (stem, label) = strip_one("yapıl").unwrap();
        assert_eq!(stem, "yap");
        assert_eq!(label, "Pass");
    }

    #[test]
    fn strip_agent_noun() {
        let (stem, label) = strip_one("yazıcı").unwrap();
        assert_eq!(stem, "yaz");
        assert_eq!(label, "VerbAgent");
    }

    #[test]
    fn strip_one_where_returns_every_label_of_the_form() {
        let (stem, labels) = strip_one_where("evler", |_| true).unwrap();
        assert_eq!(stem, "ev");
        assert_eq!(labels, vec!["Plural", "P3pl"]);
        // with the plural ruled out, -ler is still the 3rd person plural
        let (_, labels) = strip_one_where("evler", |l| l != "Plural").unwrap();
        assert_eq!(labels, vec!["P3pl"]);
        assert!(strip_one_where("evler", |_| false).is_none());
    }

    #[test]
    fn strip_p2pl() {
        let (stem, label) = strip_one("geliyorsunuz").unwrap();
        assert_eq!(label, "P2pl");
        assert!(!stem.is_empty());
    }
}
