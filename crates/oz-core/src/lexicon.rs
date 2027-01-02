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
//!
//! Loanwords marked in the list as taking front-vowel suffixes (`saat`, `hal`, `gol`) also accept
//! a front suffix vowel after their back last vowel: `saatte` gives `saat`, `haline` gives `hal`.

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
    use crate::order::may_end_word;
    use crate::suffix::{strips_and_front_harmony, Strip};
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
        /// Fits any root, but ranks below a suffix that fits its root's class (see `fit`).
        RankedBelow,
    }

    /// `None` for a label this module does not know (for example one added to the table later).
    fn needs(label: &str) -> Option<Needs> {
        Some(match label {
            "Plural" | "Poss3sg" | "Poss1sg" | "Poss2sg" | "Poss1pl" | "Poss2pl" | "Acc"
            | "Dat" | "Loc" | "Abl" | "Gen" | "Ins" | "NomVerb1sg" | "NomVerb2sg"
            | "NomVerb1pl" | "Dim" | "With" | "Without" | "Ness" => Needs::Nominal,
            "Prog" | "PastDef" | "PastEv" | "AorPos" | "AorNeg" | "Fut" | "Cond" | "Nec"
            | "Inf" | "Neg" | "GerDiv" | "GerWhen" | "GerWhile" | "P1pl" | "P2pl" | "P3pl"
            | "Caus" | "Pass" | "Refl" | "Recip" | "VerbAgent" | "PartFut" | "PartPast"
            | "VerbNoun" => Needs::Verb,
            // The entries of late-entries.toml.
            "Rel" | "CopPast" | "CopCond" | "CopEv" => Needs::Nominal,
            "PartDIk" | "Abil" | "ConvIp" | "PartAn" | "Impot" | "ImpotProg" | "NegProg"
            | "Opt1pl" => Needs::Verb,
            // P1sg "-m" and P2sg "-n" also mark possession after a vowel (araba-m, araba-n).
            "P1sg" | "P2sg" | "CopKen" => Needs::Any,
            // Long units that would otherwise cut a root ending in the same letters: a plain case
            // ending that fits the root wins over them (oyun+da, not oy+unda). The agent noun -CI
            // too: genc+i is genç, not gen+ci.
            "Poss3Case" | "Equ" | "Agent" => Needs::RankedBelow,
            _ => return None,
        })
    }

    /// 0 = the suffix fits the root's class, 1 = ranked below or unknown label, 2 = it does not
    /// fit.
    fn fit(label: &str, kinds: u8) -> u8 {
        let ok = match needs(label) {
            Some(Needs::Nominal) => kinds & (kind::NOMINAL | kind::PROPER | kind::CLOSED) != 0,
            Some(Needs::Verb) => kinds & kind::VERB != 0,
            Some(Needs::Any) => true,
            Some(Needs::RankedBelow) | None => return 1,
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

    /// Words in the list that end like a possessive or genitive `-In` of a shorter noun, and
    /// that are much rarer than that reading when another suffix follows: `içinde` is iç+i+n+de,
    /// not için+de; `altında` is alt+ı+n+da, not altın+da; `evine` is ev+i+n+e. With a suffix on
    /// them they rank like a suffix that does not fit the root, so the other reading wins when
    /// there is one. On their own they stay whole (`için`, `altın`), except the ones in
    /// `GENITIVE_FIRST`. Picked from the BOUN, Kenet and Penn train and dev files.
    const DEMOTED: &[&str] = &[
        "altın", "aşkın", "ayın", "belin", "evin", "için", "peşin", "üstün",
    ];

    /// Words in the list that, even on their own, are nearly always a shorter noun with the
    /// genitive or possessive `-In` in running text: `evin` is ev+in far more often than the old
    /// word evin ("core"), `yerin` is yer+in more often than the verb yerin- ("to regret"). They go
    /// through the search like a word that is not in the list. Picked from the same files, where
    /// these words on their own have the shorter noun as their lemma 108 times out of 109.
    const GENITIVE_FIRST: &[&str] = &["ayın", "evin", "taşın", "yerin", "yükün"];

    /// Voice suffixes: causative, passive, reflexive, reciprocal.
    const VOICE: &[&str] = &["Caus", "Pass", "Refl", "Recip"];

    /// Derivations that make a noun from a noun: kept on a -CI noun that is not in the list.
    const NOUN_DERIVATION: &[&str] = &["Agent", "Ness", "With", "Without", "Dim"];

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

        // Passive or reflexive -n after a vowel-final verb root: yıka+n+an, ata+n+dı, incele+n+di.
        // The table has no -n entry (a bare n would cut too many words), so a verb stem that ends in
        // a vowel and n, and is not a word of its own (sorun, kazan), is also tried without the n
        // when what is left is a verb. It comes after the shapes above, so that dene+r and
        // dene+yor win over de+n+er and de+n+iyor. A voice suffix before it is left out: sol+un+un
        // is not solu+n+un. So is the person ending -lAr, which is also the plural: atanlar is
        // at+an+lar (those who throw), not ata+n+lar.
        if needs(s.label) == Some(Needs::Verb)
            && !VOICE.contains(&s.label)
            && s.label != "P3pl"
            && last == Some('n')
            && before_last.is_some_and(is_vowel)
            && dict.kinds(stem) == 0
        {
            let root = &stem[..stem.len() - 1];
            if dict.kinds(root) & kind::VERB != 0 {
                push(out, Cow::Borrowed(root), 2);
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

    /// The strips of one stem: those that pass vowel harmony, then those that pass it only when
    /// the stem is a root marked [`kind::FRONT_HARMONY`] (`saat+te`, `hal+i`).
    struct NodeStrips<'a> {
        plain: Vec<Strip<'a>>,
        front: Vec<Strip<'a>>,
    }

    /// `whole_word`: `word` is the whole word, so only a suffix that may end a word can be removed
    /// from it (see [`may_end_word`]).
    fn node_strips<'a>(dict: &RootDict, word: &'a str, whole_word: bool) -> NodeStrips<'a> {
        let mut node = NodeStrips {
            plain: vec![],
            front: vec![],
        };
        for (s, front) in strips_and_front_harmony(word) {
            if whole_word && !may_end_word(s.label) {
                continue;
            }
            if front {
                node.front.push(s);
            } else if !y_belongs_to_root(dict, &s) {
                node.plain.push(s);
            }
        }
        node
    }

    /// Copula endings that take a buffer y after a vowel: `hasta+ydı`, `hasta+ymış`,
    /// `hasta+ysa`, `hasta+yken`.
    const COPULA_Y: &[&str] = &["CopPast", "CopEv", "CopCond", "CopKen"];

    /// `true` when the y of a copula form belongs to the root: `kolay+dı`, not `kola+ydı`; `şey+di`,
    /// not `şe+ydi`. The y is a buffer only if the stem with y is not a root itself. Closed-class
    /// words keep the copula reading (`o+ydu`, `ne+ydi`; `oy` and `ney` are roots too).
    fn y_belongs_to_root(dict: &RootDict, s: &Strip) -> bool {
        if !COPULA_Y.contains(&s.label) || !s.form.starts_with('y') {
            return false;
        }
        let with_y = dict.kinds(&format!("{}y", s.stem));
        with_y != 0 && dict.kinds(s.stem) & kind::CLOSED == 0
    }

    /// Best known root reachable from `node` with one strip, if any.
    fn best_step(
        dict: &RootDict,
        node: &NodeStrips,
        allow: impl Fn(&Strip, u8) -> bool,
    ) -> Option<Step> {
        let mut best: Option<Step> = None;
        let mut buf = Vec::new();
        let all = node.plain.iter().map(|s| (s, false));
        for (s, front) in all.chain(node.front.iter().map(|s| (s, true))) {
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
                if kinds == 0 || (front && kinds & kind::FRONT_HARMONY == 0) || !allow(s, kinds) {
                    continue;
                }
                let class_fit = if DEMOTED.contains(&shape.text.as_ref()) {
                    2
                } else {
                    fit(s.label, kinds)
                };
                let score = (class_fit, shape.rank, len_key);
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
            k if GENITIVE_FIRST.contains(&word) => {
                search(dict, word, max_layers).unwrap_or_else(|| (word.to_owned(), k, vec![]))
            }
            k => (word.to_owned(), k, vec![]),
        };

        // A -CI noun that is not in the list (futbolcu): the search went past it to its root
        // (futbol). Keep the -CI noun, as for a derived word the list has (oyuncu), with what is
        // inside it (planla+ma+cı) and the noun derivations on it (deniz+ci+lik).
        if let Some(agent) = suffixes.iter().position(|s| s.label == "Agent") {
            let mut keep = agent;
            while keep > 0 && NOUN_DERIVATION.contains(&suffixes[keep - 1].label.as_str()) {
                keep -= 1;
            }
            suffixes.truncate(keep);
            let outer: usize = suffixes.iter().map(|s| s.surface.len()).sum();
            stem = word[..word.len() - outer].to_owned();
            kinds = kind::NOMINAL;
        }

        // Aggressive mode only: remove derivational suffixes while the rest is a known root of
        // the right class. The default mode keeps the first known word (`kitaplık`, `evli`).
        let reduce_layers = if aggressive { max_layers } else { 0 };
        for _ in 0..reduce_layers {
            let here = node_strips(dict, &stem, suffixes.is_empty());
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
        for depth in 0..max_layers {
            let layer_strips: Vec<NodeStrips> = layer
                .iter()
                .map(|(n, _)| node_strips(dict, n, depth == 0))
                .collect();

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

            // A front-harmony strip always ends on a known root, so it never leads further.
            let mut next: Vec<(String, Vec<Suffix>)> = vec![];
            for ((_, path), node) in layer.iter().zip(&layer_strips) {
                for s in &node.plain {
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

    /// `true` for the Zemberek list (`OZ_DICT=zemberek`); a few words are only in that one.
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
            "trafik", "ankara", "istanbul", "türkiye", "sistem", "kalite", "kapı", "elma",
        ] {
            assert_eq!(stem(w).as_deref(), Some(w));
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
    fn front_harmony_loans_take_front_suffixes() {
        assert_eq!(stem("saatte").as_deref(), Some("saat"));
        assert_eq!(stem("golü").as_deref(), Some("gol"));
        // only on marked roots: kitap takes back suffixes only
        assert_ne!(stem("kitapte").as_deref(), Some("kitap"));
    }

    #[test]
    fn copula_y_is_part_of_a_root_that_ends_in_y() {
        // kolay, şey and saray end in y; kola, şe and sara are roots too
        assert_eq!(stem("saraydı").as_deref(), Some("saray"));
        assert_eq!(stem("kolaysa").as_deref(), Some("kolay"));
        // closed-class words keep the copula reading although oy and ney are roots
        assert_eq!(stem("oydu").as_deref(), Some("o"));
        assert_eq!(stem("neydi").as_deref(), Some("ne"));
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
