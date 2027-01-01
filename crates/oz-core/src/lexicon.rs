//! Dictionary hook: stop stripping at a known root.
//!
//! The rule engine in `stemmer.rs` only calls [`resolve`]. When it returns `Some`, that answer
//! is used; when it returns `None` (no known root found, or the crate was built without the
//! `dict` feature), the rule engine runs as before.
//!
//! How a root is found:
//! 1. If the whole word is a known root, it is the answer (`trafik`, `ankara` stay whole).
//! 2. Otherwise every suffix that fits is tried, layer by layer, up to 4 layers (8 with
//!    `aggressive`). The first layer that reaches a known root wins. Each stem is also tried in
//!    the shapes Turkish gives it before a suffix: `kitab` as `kitap`, `şehr` as `şehir`,
//!    `okuy` as `oku`, `söyl` (from `söylüyor`) as `söyle`.
//! 3. Aggressive mode only: the root found then loses derivational suffixes while what remains
//!    is also a known root of the right class (`evli` gives `ev`, `gördür` gives `gör`). The
//!    default mode keeps the first known word, the way a dictionary lists it.
//!
//! Words in the list that look inflected, such as `kapı` (not `kap` + `-ı`) or `karar`, are never
//! cut.
//!
//! When several stems in one layer are known, the choice prefers a suffix that fits the root's
//! word class (a noun suffix on a noun, a verb suffix on a verb), then the stem as written over a
//! changed shape, then the longer suffix.

use crate::types::Suffix;

/// A stem found in the dictionary, with the suffixes removed to reach it (outermost first).
pub(crate) struct Found {
    pub stem: String,
    pub suffixes: Vec<Suffix>,
}

#[cfg(not(feature = "dict"))]
pub(crate) fn resolve(_word: &str, _aggressive: bool) -> Option<Found> {
    None
}

#[cfg(feature = "dict")]
pub(crate) fn resolve(word: &str, aggressive: bool) -> Option<Found> {
    imp::resolve(word, aggressive)
}

#[cfg(feature = "dict")]
mod imp {
    use std::borrow::Cow;

    use super::Found;
    use crate::harmony::{is_vowel, vowel_features, VowelKind};
    use crate::suffix::{strips, Strip};
    use crate::types::Suffix;
    use oz_dict::{kind, RootDict};

    /// Upper bound on stems examined per word, so that odd input cannot blow up the search.
    const MAX_NODES: usize = 64;

    /// What kind of root a suffix attaches to.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Needs {
        Nominal,
        Verb,
        Any,
    }

    /// `None` for a label this module does not know (for example one added to the table later).
    fn needs(label: &str) -> Option<Needs> {
        Some(match label {
            "Plural" | "Poss3sg" | "Poss1sg" | "Poss2sg" | "Poss1pl" | "Poss2pl" | "Acc"
            | "Dat" | "Loc" | "Abl" | "Gen" | "Ins" | "NomVerb1sg" | "NomVerb2sg"
            | "NomVerb1pl" | "Dim" | "With" | "Without" | "Ness" | "Agent" | "Adv" => {
                Needs::Nominal
            }
            "Prog" | "PastDef" | "PastEv" | "AorPos" | "AorNeg" | "Fut" | "Cond" | "Nec"
            | "Inf" | "Neg" | "GerDiv" | "GerWhen" | "GerWhile" | "P1pl" | "P2pl" | "P3pl"
            | "Caus" | "Pass" | "Refl" | "Recip" | "VerbAgent" | "PartFut" | "PartPast"
            | "VerbNoun" => Needs::Verb,
            // P1sg "-m" and P2sg "-n" also mark possession after a vowel (araba-m, araba-n).
            "P1sg" | "P2sg" => Needs::Any,
            _ => return None,
        })
    }

    /// 0 = the suffix fits the root's class, 1 = unknown label, 2 = it does not fit.
    fn fit(label: &str, kinds: u8) -> u8 {
        let ok = match needs(label) {
            Some(Needs::Nominal) => kinds & (kind::NOMINAL | kind::PROPER | kind::CLOSED) != 0,
            Some(Needs::Verb) => kinds & kind::VERB != 0,
            Some(Needs::Any) => true,
            None => return 1,
        };
        if ok {
            0
        } else {
            2
        }
    }

    /// Derivational suffixes that are removed from a known root when the rest is also a known
    /// root: (label, class the word must have, class the rest must have).
    const REDUCIBLE: &[(&str, u8, u8)] = &[
        ("Ness", kind::NOMINAL, kind::NOMINAL),
        ("With", kind::NOMINAL, kind::NOMINAL),
        ("Without", kind::NOMINAL, kind::NOMINAL),
        ("Dim", kind::NOMINAL, kind::NOMINAL),
        ("VerbAgent", kind::NOMINAL, kind::VERB),
        ("Caus", kind::VERB, kind::VERB),
        ("Pass", kind::VERB, kind::VERB),
        // Not "Recip": çalış- and görüş- are verbs of their own, not çal- and gör-.
    ];

    /// One stem shape to look up, with its rank (lower is preferred).
    struct Shape<'a> {
        text: Cow<'a, str>,
        rank: u8,
    }

    /// Fill `out` with the shapes a stem can have before a suffix, most literal first.
    fn shapes<'a>(dict: &RootDict, s: &Strip<'a>, out: &mut Vec<Shape<'a>>) {
        let stem = s.stem;
        out.clear();
        out.push(Shape {
            text: Cow::Borrowed(stem),
            rank: 0,
        });
        let push = |out: &mut Vec<Shape<'a>>, text: Cow<'a, str>, rank: u8| {
            if !out.iter().any(|x| x.text == text) {
                out.push(Shape { text, rank });
            }
        };

        // Final consonant voicing: kitab -> kitap, ağac -> ağaç, kanad -> kanat, çocuğ -> çocuk,
        // reng -> renk.
        let plain = devoice(stem);
        if let Some(p) = &plain {
            push(out, Cow::Owned(p.clone()), 1);
        }
        // Dropped vowel, doubled consonant, compound without its last suffix.
        for base in [Some(stem), plain.as_deref()].into_iter().flatten() {
            if let Some(root) = dict.alternation(base) {
                push(out, Cow::Borrowed(root), 1);
            }
        }

        let first = s.form.chars().next();
        let first_is_vowel = first.is_some_and(is_vowel);
        let mut chars = stem.chars().rev();
        let last = chars.next();
        let before_last = chars.next();

        // Buffer y between a vowel-final root and a vowel-initial suffix: okuy-acak -> oku.
        if first_is_vowel && last == Some('y') && before_last.is_some_and(is_vowel) {
            push(out, Cow::Borrowed(&stem[..stem.len() - 1]), 2);
        }

        // After a vowel-final verb root the aorist is -r and the progressive -yor, so stripping
        // -ur / -uyor from okur / okuyor leaves "ok": put the vowel back.
        if matches!(s.label, "AorPos" | "Prog") && last.is_some_and(|c| !is_vowel(c)) {
            if let Some(v) = first.filter(|&c| is_vowel(c)) {
                push(out, Cow::Owned(format!("{stem}{v}")), 2);
            }
        }
        // The progressive also narrows a root-final a/e: söyle-yor -> söylüyor, başla -> başlıyor.
        if s.label == "Prog" && last.is_some_and(|c| !is_vowel(c)) {
            if let Some(v) = first {
                let ae = if vowel_features(v).kind == VowelKind::Front {
                    'e'
                } else {
                    'a'
                };
                push(out, Cow::Owned(format!("{stem}{ae}")), 2);
            }
        }
    }

    /// Citation form of a voiced final consonant, if the stem ends in one.
    fn devoice(stem: &str) -> Option<String> {
        let mut chars = stem.chars().rev();
        let last = chars.next()?;
        let plain = match last {
            'b' => 'p',
            'c' => 'ç',
            'd' => 't',
            'ğ' => 'k',
            'g' if chars.next() == Some('n') => 'k',
            _ => return None,
        };
        Some(format!("{}{plain}", &stem[..stem.len() - last.len_utf8()]))
    }

    fn suffix(s: &Strip) -> Suffix {
        Suffix {
            surface: s.form.to_owned(),
            label: s.label.to_owned(),
        }
    }

    /// Ranking of a candidate root: (class fit, shape rank, longer form first). Lower is better;
    /// ties keep table order.
    type Score = (u8, u8, usize);

    /// A known root one strip away from a stem.
    struct Step {
        root: String,
        kinds: u8,
        suffix: Suffix,
        score: Score,
    }

    /// Best known root reachable from `node` with one strip, if any.
    fn best_step(
        dict: &RootDict,
        node_strips: &[Strip],
        allow: impl Fn(&Strip, u8) -> bool,
    ) -> Option<Step> {
        let mut best: Option<Step> = None;
        let mut buf = Vec::new();
        for s in node_strips {
            shapes(dict, s, &mut buf);
            for shape in buf.drain(..) {
                // Skip the lookup when even a perfect class fit could not beat the best so far.
                let len_key = usize::MAX - s.form.len();
                if best
                    .as_ref()
                    .is_some_and(|b| (0, shape.rank, len_key) >= b.score)
                {
                    continue;
                }
                let kinds = dict.kinds(&shape.text);
                if kinds == 0 || !allow(s, kinds) {
                    continue;
                }
                let score = (fit(s.label, kinds), shape.rank, len_key);
                if best.as_ref().is_none_or(|b| score < b.score) {
                    best = Some(Step {
                        root: shape.text.into_owned(),
                        kinds,
                        suffix: suffix(s),
                        score,
                    });
                }
            }
        }
        best
    }

    pub(super) fn resolve(word: &str, aggressive: bool) -> Option<Found> {
        let dict = RootDict::embedded();
        let max_layers = if aggressive { 8 } else { 4 };

        let (mut stem, mut kinds, mut suffixes) = match dict.kinds(word) {
            0 => search(dict, word, max_layers)?,
            k => (word.to_owned(), k, vec![]),
        };

        // Aggressive mode only: remove derivational suffixes while the rest is a known root of
        // the right class. The default mode keeps the first known word (`kitaplık`, `evli`).
        let reduce_layers = if aggressive { max_layers } else { 0 };
        for _ in 0..reduce_layers {
            let here: Vec<Strip> = strips(&stem).collect();
            let step = best_step(dict, &here, |s, rest| {
                REDUCIBLE.iter().any(|&(label, word_kind, rest_kind)| {
                    s.label == label && kinds & word_kind != 0 && rest & rest_kind != 0
                })
            });
            match step {
                Some(step) => {
                    stem = step.root;
                    kinds = step.kinds;
                    suffixes.push(step.suffix);
                }
                None => break,
            }
        }

        // A stem shape adds at most one letter where at least one was removed, so this never
        // fires; it keeps the rule "a stem is never longer than its word" true by construction.
        if stem.chars().count() > word.chars().count() {
            return None;
        }
        Some(Found { stem, suffixes })
    }

    /// Breadth-first search over suffix strips; the first layer that reaches a known root wins.
    fn search(dict: &RootDict, word: &str, max_layers: usize) -> Option<(String, u8, Vec<Suffix>)> {
        let mut layer: Vec<(String, Vec<Suffix>)> = vec![(word.to_owned(), vec![])];
        let mut seen = 1;
        for _ in 0..max_layers {
            let layer_strips: Vec<Vec<Strip>> =
                layer.iter().map(|(n, _)| strips(n).collect()).collect();

            // Best step over the whole layer, with the path of the stem it was taken from.
            let mut best: Option<(Step, &Vec<Suffix>)> = None;
            for ((_, path), node_strips) in layer.iter().zip(&layer_strips) {
                if let Some(step) = best_step(dict, node_strips, |_, _| true) {
                    if best.as_ref().is_none_or(|(b, _)| step.score < b.score) {
                        best = Some((step, path));
                    }
                }
            }
            if let Some((step, path)) = best {
                let mut path = path.clone();
                path.push(step.suffix);
                return Some((step.root, step.kinds, path));
            }

            let mut next: Vec<(String, Vec<Suffix>)> = vec![];
            for ((_, path), node_strips) in layer.iter().zip(&layer_strips) {
                for s in node_strips {
                    if seen < MAX_NODES && !next.iter().any(|(n, _)| n == s.stem) {
                        let mut p = path.clone();
                        p.push(suffix(s));
                        next.push((s.stem.to_owned(), p));
                        seen += 1;
                    }
                }
            }
            if next.is_empty() {
                return None;
            }
            layer = next;
        }
        None
    }
}

#[cfg(all(test, feature = "dict"))]
mod tests {
    use super::resolve;

    fn stem(word: &str) -> Option<String> {
        resolve(word, false).map(|f| f.stem)
    }

    /// `true` for the default (Zemberek) list; a few words are only in that one.
    fn zemberek_list() -> bool {
        oz_dict::RootDict::embedded().source() == "zemberek"
    }

    #[test]
    fn strips_lists_every_fitting_suffix() {
        let found: Vec<(&str, &str)> = crate::suffix::strips("okula")
            .map(|s| (s.stem, s.label))
            .collect();
        assert!(found.contains(&("okul", "Dat")));
        // The instrumental -la does not follow a vowel, so okula is never oku+la.
        assert!(!found.contains(&("oku", "Ins")));
        assert_eq!(crate::suffix::strip_one("okula").unwrap().0, "okul");
    }

    #[test]
    fn known_words_stay_whole() {
        for w in [
            "trafik", "ankara", "istanbul", "sistem", "kalite", "kapı", "elma",
        ] {
            assert_eq!(stem(w).as_deref(), Some(w));
        }
        if zemberek_list() {
            // Not in the open list (crates/oz-dict/data-open/README.md).
            assert_eq!(stem("türkiye").as_deref(), Some("türkiye"));
        }
    }

    #[test]
    fn stops_at_the_first_known_root() {
        assert_eq!(stem("evlerin").as_deref(), Some("ev"));
        assert_eq!(stem("kitaplardan").as_deref(), Some("kitap"));
        assert_eq!(stem("ankarada").as_deref(), Some("ankara"));
        assert_eq!(stem("trafiği").as_deref(), Some("trafik"));
    }

    #[test]
    fn restores_the_root_shape() {
        assert_eq!(stem("kitabı").as_deref(), Some("kitap"));
        assert_eq!(stem("dağı").as_deref(), Some("dağ"));
        assert_eq!(stem("şehre").as_deref(), Some("şehir"));
        assert_eq!(stem("rengi").as_deref(), Some("renk"));
        assert_eq!(stem("okuyacak").as_deref(), Some("oku"));
        assert_eq!(stem("söylüyor").as_deref(), Some("söyle"));
        assert_eq!(stem("gidiyor").as_deref(), Some("git"));
    }

    #[test]
    fn prefers_a_suffix_that_fits_the_root() {
        // oku+la would put a noun suffix on a verb; okul+a is a noun plus the dative.
        assert_eq!(stem("okula").as_deref(), Some("okul"));
        // masal+ar would put the aorist on a noun.
        assert_eq!(stem("masalar").as_deref(), Some("masa"));
        // köy+e beats kö+ye: "kö" is not a root.
        assert_eq!(stem("köye").as_deref(), Some("köy"));
        // Not tested: "kanadı" is kanat+ı (its wing) but also kana+dı (it bled); both are valid.
    }

    #[test]
    fn derivation_is_removed_only_in_aggressive_mode() {
        let aggressive = |w: &str| resolve(w, true).map(|f| f.stem);
        // Known words: the default mode keeps them, aggressive goes down to the root.
        assert_eq!(stem("evli").as_deref(), Some("evli"));
        assert_eq!(aggressive("evli").as_deref(), Some("ev"));
        if zemberek_list() {
            // The open list has no causatives, so both modes give `gör`.
            assert_eq!(stem("gördür").as_deref(), Some("gördür"));
        }
        assert_eq!(aggressive("gördür").as_deref(), Some("gör"));
        assert_eq!(stem("evliler").as_deref(), Some("evli"));
        assert_eq!(aggressive("evliler").as_deref(), Some("ev"));
        // Not in the list: both modes strip to the first known root.
        assert_eq!(stem("kitaplık").as_deref(), Some("kitap"));
        assert_eq!(stem("yaptır").as_deref(), Some("yap"));
        // Never cut: the rest would need an inflection, not a derivation.
        assert_eq!(aggressive("kapı").as_deref(), Some("kapı"));
        assert_eq!(aggressive("karar").as_deref(), Some("karar"));
    }

    #[test]
    fn stemmer_uses_the_dictionary_and_can_switch_it_off() {
        use crate::{Stemmer, StemmerConfig};
        let on = Stemmer::default();
        let a = on.analyze("trafik");
        assert_eq!(a.stem, "trafik");
        assert!(a.dict_validated);
        assert_eq!(on.stem("Ankara"), "ankara");
        let off = Stemmer::new(StemmerConfig {
            dict_validation: false,
            ..Default::default()
        });
        let b = off.analyze("kapı");
        assert_eq!(b.stem, "kap", "rules alone take the ı for a suffix");
        assert!(!b.dict_validated);
    }

    #[test]
    fn aggressive_mode_also_stops_at_known_roots() {
        assert_eq!(resolve("ankara", true).unwrap().stem, "ankara");
        assert_eq!(resolve("kitaplarımızdan", true).unwrap().stem, "kitap");
    }

    #[test]
    fn unknown_words_are_left_to_the_rules() {
        assert!(stem("xyzler").is_none());
        assert!(stem("qwrtp").is_none());
    }
}
