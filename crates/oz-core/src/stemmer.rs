use crate::{
    harmony::{is_vowel, last_vowel, syllable_count, Roundness, VowelKind},
    mutation::devoice_stem,
    order::{may_end_word, may_precede_after},
    suffix::strip_one_where,
    types::{MorphAnalysis, StemmerConfig, Suffix},
};

/// The core stemmer. Holds configuration and optional feature handles.
pub struct Stemmer {
    pub config: StemmerConfig,
}

impl Default for Stemmer {
    /// Conservative mode: strips one suffix.
    fn default() -> Self {
        Self::new(StemmerConfig::default())
    }
}

impl Stemmer {
    pub fn new(config: StemmerConfig) -> Self {
        Self { config }
    }

    /// Stem a single word, returning the stem string.
    ///
    /// The word is trimmed and lower-cased with Turkish rules (`I` becomes `ı`, `İ` becomes `i`)
    /// before suffixes are removed. The stem never has more characters than the input.
    ///
    /// With the built-in word list (the `dict` feature, on by default), suffixes come off until a
    /// known root is reached: `kitaplardan` gives `kitap`. For a word with no known root, or
    /// without the feature, the default mode removes one suffix per call, so `stem(stem(w))` is
    /// not always `stem(w)`.
    ///
    /// ```
    /// use oz_core::Stemmer;
    ///
    /// let stemmer = Stemmer::default();
    /// assert_eq!(stemmer.stem("evler"), "ev");
    /// assert_eq!(stemmer.stem("EVLER"), "ev");
    /// assert_eq!(stemmer.stem("kitaplar"), "kitap");
    /// ```
    pub fn stem(&self, word: &str) -> String {
        self.analyze(word).stem
    }

    /// Stem a single word and return `(stem, confidence)`.
    pub fn stem_with_confidence(&self, word: &str) -> (String, f32) {
        let analysis = self.analyze(word);
        let confidence = analysis.confidence;
        (analysis.stem, confidence)
    }

    /// Full morphological analysis of a single word.
    ///
    /// ```
    /// use oz_core::Stemmer;
    ///
    /// let analysis = Stemmer::default().analyze("evler");
    /// assert_eq!(analysis.stem, "ev");
    /// assert_eq!(analysis.suffixes[0].surface, "ler");
    /// assert_eq!(analysis.suffixes[0].label, "Plural");
    /// ```
    pub fn analyze(&self, word: &str) -> MorphAnalysis {
        let word = word.trim();

        // Fast-path: too long, or no vowels → return as-is.
        if word.len() > self.config.max_word_len || syllable_count(word) == 0 {
            return MorphAnalysis {
                input: word.to_owned(),
                stem: word.to_owned(),
                suffixes: vec![],
                vowel_harmony_ok: true,
                dict_validated: false,
                confidence: 1.0,
            };
        }

        let normalized = normalize(word);

        // Irregular forms (`bana`, `onlar`, `diyor`): a listed whole word gives its lemma.
        if let Some(lemma) = crate::exceptions::lemma_of(&normalized) {
            return irregular(normalized, lemma);
        }

        // Dictionary hook: stop at a known root when one is found (see `lexicon.rs`).
        if self.config.dict_validation {
            if let Some(found) = crate::lexicon::resolve(&normalized, self.config.aggressive) {
                let confidence = compute_confidence(&found.stem, &found.suffixes);
                return MorphAnalysis {
                    input: normalized,
                    stem: found.stem,
                    suffixes: found.suffixes,
                    vowel_harmony_ok: true,
                    dict_validated: true,
                    confidence,
                };
            }
        }

        let mut current = normalized.clone();
        let mut stripped: Vec<Suffix> = vec![];

        let max_rounds = if self.config.aggressive { 8 } else { 4 };
        // Labels the last removed suffix can carry. The next suffix removed must be able
        // to stand before it (see `order`).
        let mut outer: Vec<&'static str> = vec![];

        for _ in 0..max_rounds {
            let allowed = |inner: &str| {
                if outer.is_empty() {
                    may_end_word(inner)
                } else {
                    outer.iter().any(|o| may_precede_after(inner, o, &current))
                }
            };
            let Some((stem, labels)) = strip_one_where(&current, allowed) else {
                break;
            };
            let surface = current[stem.len()..].to_owned();
            // -Iyor, and the units that end in it (-mIyor, -(y)AmIyor), narrow a root-final a or e.
            let before_iyor = surface.ends_with("yor");
            stripped.push(Suffix {
                surface,
                label: labels[0].to_owned(),
            });
            current = stem;
            outer = labels;

            // A time or place word before -ki is a word of its own: sonra+ki is sonra.
            if outer.contains(&"Rel") && crate::allomorph::takes_ki_directly(&current) {
                break;
            }

            if before_iyor {
                if self.config.aggressive && outer.contains(&"Prog") {
                    if let Some(stem) = negative_before_prog(&current) {
                        stripped.push(Suffix {
                            surface: "m".to_owned(),
                            label: "Neg".to_owned(),
                        });
                        current = stem;
                        outer = vec!["Neg"];
                    }
                }
                if let Some(stem) = restore_la_verb(&current) {
                    current = stem;
                }
            }

            if !self.config.aggressive {
                break;
            }
        }

        // Some nouns drop their last vowel before a case or possessive ending that starts
        // with a vowel (şehir → şehr+i, fikir → fikr+e). Put it back. Verb endings are left
        // out: -lA verbs before -Iyor have their own rule above.
        if let Some(last) = stripped.last() {
            let vowel_initial = last.surface.chars().next().is_some_and(is_vowel);
            let noun_ending = matches!(
                last.label.as_str(),
                "Acc"
                    | "Dat"
                    | "Gen"
                    | "Poss1sg"
                    | "Poss2sg"
                    | "Poss3sg"
                    | "Poss1pl"
                    | "Poss2pl"
                    | "NomVerb1sg"
                    | "NomVerb1pl"
                    | "Poss3Case"
            );
            if vowel_initial && noun_ending {
                if let Some(stem) = restore_dropped_vowel(&current) {
                    current = stem;
                }
            }
        }

        // Normalize the stripped stem to citation form: devoice the final consonant
        // (b→p, c→ç, d→t, ğ→k) so all surface variants of the same lemma collapse
        // to the same key.  E.g. "kitabı" → strip "ı" → "kitab" → devoice → "kitap".
        let stem = if !stripped.is_empty() {
            devoice_stem(&current)
        } else {
            current.clone()
        };

        let confidence = compute_confidence(&stem, &stripped);

        MorphAnalysis {
            input: normalized,
            stem,
            suffixes: stripped,
            vowel_harmony_ok: true, // validated per-step in strip_one
            dict_validated: false,  // will be set by oz-dict integration
            confidence,
        }
    }

    /// Stem a slice of words. Uses Rayon when built with the `parallel` feature.
    pub fn stem_batch(&self, words: &[&str]) -> Vec<String> {
        #[cfg(feature = "parallel")]
        {
            use rayon::prelude::*;
            words.par_iter().map(|w| self.stem(w)).collect()
        }
        #[cfg(not(feature = "parallel"))]
        {
            words.iter().map(|w| self.stem(w)).collect()
        }
    }
}

/// The analysis of a listed irregular form: the lemma, and the rest of the word after the part
/// the two share as one suffix labelled `Irregular` (`bana` gives `ben` and `ana`, `onlara` gives
/// `o` and `nlara`).
fn irregular(input: String, lemma: &str) -> MorphAnalysis {
    let shared: usize = input
        .chars()
        .zip(lemma.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let rest = &input[shared..];
    let suffixes = if rest.is_empty() {
        vec![]
    } else {
        vec![Suffix {
            surface: rest.to_owned(),
            label: "Irregular".to_owned(),
        }]
    };
    let confidence = compute_confidence(lemma, &suffixes);
    MorphAnalysis {
        stem: lemma.to_owned(),
        input,
        suffixes,
        vowel_harmony_ok: true,
        dict_validated: false,
        confidence,
    }
}

/// The negative `-mA` shrinks to `-m` before `-Iyor`: `bil+me+iyor` is written
/// `bilmiyor`, `iste+me+iyor` is `istemiyor`. After `-Iyor` is removed, a final `m` is
/// usually that negative. Returns the stem without it.
///
/// A few verb roots end in m themselves (`göm`, `em`, `yum`). What is left of them (`gö`,
/// `e`, `yu`) is a single open syllable, which a Turkish verb root never is except `de`
/// and `ye`; such an `m` is kept.
fn negative_before_prog(stem: &str) -> Option<String> {
    let rest = stem.strip_suffix('m')?;
    let open_syllable = syllable_count(rest) == 1 && rest.chars().last().is_some_and(is_vowel);
    if open_syllable && !matches!(rest, "de" | "ye") {
        return None;
    }
    (syllable_count(rest) >= 1).then(|| rest.to_owned())
}

/// Every verb that ends in `a` or `e` loses it before `-Iyor` (`ara` → `arıyor`, `iste` →
/// `istiyor`). This rule covers only the verbs made with `-lA` (`başla`, `söyle`, `bekle`,
/// `dinle` → `başlıyor`, `söylüyor`): a verb root never ends in a consonant followed by `l`,
/// so a stem like `başl` gets its `a` or `e` back, chosen by vowel harmony. Other verbs
/// (`ist` for `iste`) need a dictionary.
fn restore_la_verb(stem: &str) -> Option<String> {
    let mut rev = stem.chars().rev();
    let (Some('l'), Some(before)) = (rev.next(), rev.next()) else {
        return None;
    };
    if is_vowel(before) {
        return None;
    }
    let vowel = match last_vowel(stem).kind {
        VowelKind::Back => 'a',
        VowelKind::Front => 'e',
        VowelKind::None => return None,
    };
    Some(format!("{stem}{vowel}"))
}

/// Vowel drop: `şehir`, `fikir`, `isim`, `nehir`, `metin`, `ömür` lose their last vowel
/// before a suffix that starts with a vowel (`şehri`, `fikre`, `ismi`, `nehre`, `metni`,
/// `ömrü`). A native Turkish word cannot end in a consonant followed by a more sonorous
/// r, l, n or m (hr, kr, sm, tn, mr), so when the stem ends in such a pair, the dropped
/// vowel goes back between them. It is a high vowel that follows vowel harmony.
///
/// `zm` is left alone for loanwords such as `turizm`. Known misses:
/// - Nouns that end in a vowel after such a pair lose that vowel as if it were the dative
///   and then get a wrong one: `metre`, `hücre`, `şifre`, `tekne` give `metir`, `hücür`,
///   `şifir`, `tekin` (on `main` they gave `metr`, `hücr`, `şifr`, `tekn`).
/// - `aklı`, `oğlu`, `gönlü` never get here: the longer `-lI` wins (`ak+lı`).
/// - A few Arabic loans take an unexpected vowel (`nakil`, `kabir`), and `beyin`,
///   `boyun`, `burun`, `ağız` end in pairs this rule does not cover.
fn restore_dropped_vowel(stem: &str) -> Option<String> {
    let chars: Vec<char> = stem.chars().collect();
    let n = chars.len();
    if n < 3 {
        return None;
    }
    let (c1, c2) = (chars[n - 2], chars[n - 1]);
    if is_vowel(c1) || is_vowel(c2) || !matches!(c2, 'r' | 'l' | 'n' | 'm') {
        return None;
    }
    let obstruent = !matches!(c1, 'r' | 'l' | 'n' | 'm' | 'y');
    let nasal_liquid = matches!(c1, 'n' | 'm') && matches!(c2, 'r' | 'l');
    if !(obstruent || nasal_liquid) || (c1 == 'z' && c2 == 'm') {
        return None;
    }
    let v = last_vowel(stem);
    let high = match (v.kind, v.roundness) {
        (VowelKind::Back, Roundness::Unrounded) => 'ı',
        (VowelKind::Back, _) => 'u',
        (VowelKind::Front, Roundness::Unrounded) => 'i',
        (VowelKind::Front, _) => 'ü',
        (VowelKind::None, _) => return None,
    };
    let mut out: String = chars[..n - 1].iter().collect();
    out.push(high);
    out.push(c2);
    Some(out)
}

/// NFC normalization + lowercase.
/// Handles the common case of ASCII-uppercase and composed/decomposed forms.
fn normalize(s: &str) -> String {
    // Lowercase mapping for Turkish (İ → i, I → ı).
    let mut out = String::with_capacity(s.len());
    out.extend(s.chars().map(|c| match c {
        'İ' => 'i',
        'I' => 'ı',
        other => other.to_lowercase().next().unwrap_or(other),
    }));
    out
}

/// Heuristic confidence from structural signals.
fn compute_confidence(stem: &str, suffixes: &[Suffix]) -> f32 {
    let syl = syllable_count(stem) as f32;
    let strip_depth = suffixes.len() as f32;

    // Base: one valid suffix step → 0.7; every additional layer adds 0.05.
    // No suffix stripped → word was returned as-is → high confidence (1.0).
    if suffixes.is_empty() {
        return 1.0;
    }

    let base = 0.65_f32 + (strip_depth * 0.05).min(0.2);

    // Penalize very short stems (< 2 syllables suggests over-stemming).
    let syllable_factor = if syl >= 2.0 { 1.0 } else { 0.85 };

    (base * syllable_factor).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stemmer() -> Stemmer {
        Stemmer::default()
    }

    // The rule engine alone, without the root list. The rule tests below use these, because
    // with the root list a known word never reaches the rules.
    fn rules() -> Stemmer {
        Stemmer::new(StemmerConfig {
            dict_validation: false,
            ..Default::default()
        })
    }

    fn rules_aggressive() -> Stemmer {
        Stemmer::new(StemmerConfig {
            aggressive: true,
            dict_validation: false,
            ..Default::default()
        })
    }

    fn check(s: &Stemmer, pairs: &[(&str, &str)]) {
        for (word, stem) in pairs {
            assert_eq!(s.stem(word), *stem, "{word}");
        }
    }

    // The words in the tests below are not in data/test-corpus/ground-truth.tsv.

    #[test]
    fn one_syllable_stems_keep_g_breve() {
        check(
            &rules(),
            &[
                ("bağlar", "bağ"),
                ("çağda", "çağ"),
                ("yağı", "yağ"),
                ("sağa", "sağ"),
            ],
        );
        // two or more syllables: the ğ comes from k
        check(&rules(), &[("bıçağı", "bıçak"), ("yaprağa", "yaprak")]);
    }

    #[test]
    fn suffix_form_must_fit_the_stem_ending() {
        check(
            &rules(),
            &[
                // the instrumental -lA follows consonants only, so these are dative -A
                ("yola", "yol"),
                ("dile", "dil"),
                ("bala", "bal"),
                // the buffer s of the possessive follows vowels only
                ("dersi", "ders"),
                ("kursu", "kurs"),
                // t at the start of a suffix follows voiceless consonants only
                ("hayatı", "hayat"),
                ("devleti", "devlet"),
                ("millete", "millet"),
                // a vowel-initial suffix never follows a vowel
                ("şiir", "şiir"),
                ("fiil", "fiil"),
            ],
        );
    }

    #[test]
    fn short_person_endings_only_after_past_or_conditional() {
        check(
            &rules(),
            &[
                ("bebek", "bebek"),
                ("erkek", "erkek"),
                ("kalem", "kalem"),
                ("akşam", "akşam"),
            ],
        );
        // the -DI or -sA before the ending must itself be well formed
        check(
            &rules(),
            &[
                ("insan", "insan"),
                ("pratik", "pratik"),
                ("kritik", "kritik"),
            ],
        );
        check(&rules_aggressive(), &[("geldik", "gel"), ("gelsem", "gel")]);
    }

    #[test]
    fn high_suffix_vowels_copy_roundness() {
        check(&rules(), &[("kabul", "kabul"), ("sabun", "sabun")]);
        check(
            &rules(),
            &[("gözü", "göz"), ("topu", "top"), ("kızı", "kız")],
        );
    }

    #[test]
    fn buffer_y_after_vowel_final_verbs() {
        check(
            &rules(),
            &[
                ("başlayacak", "başla"),
                ("yürüyecek", "yürü"),
                ("okuyarak", "oku"),
                ("bekleyince", "bekle"),
                ("dinleyici", "dinle"),
            ],
        );
    }

    #[test]
    fn la_verbs_get_their_vowel_back_before_iyor() {
        check(
            &rules(),
            &[
                ("başlıyor", "başla"),
                ("dinliyor", "dinle"),
                ("ağlıyor", "ağla"),
                ("hazırlıyor", "hazırla"),
            ],
        );
    }

    #[test]
    fn negative_m_before_iyor() {
        check(
            &rules_aggressive(),
            &[
                ("gelmiyor", "gel"),
                ("anlamıyor", "anla"),
                ("beklemiyor", "bekle"),
            ],
        );
        // verb roots that end in m keep it; de and ye are the only open-syllable roots
        check(
            &rules_aggressive(),
            &[
                ("gömüyor", "göm"),
                ("emiyor", "em"),
                ("yumuyor", "yum"),
                ("demiyor", "de"),
            ],
        );
    }

    #[test]
    fn relative_ki_on_a_time_word_stops_there() {
        let pairs = [
            ("şimdiki", "şimdi"),
            ("kışki", "kış"),
            ("baharki", "bahar"),
            ("sezonki", "sezon"),
        ];
        check(&rules_aggressive(), &pairs);
    }

    #[test]
    fn copula_y_after_one_open_syllable_only_for_o_bu_su_ne_su() {
        // koy+du, duy+du, say+dı: the y belongs to the root
        check(
            &rules(),
            &[("soydu", "soy"), ("duydu", "duy"), ("saydı", "say")],
        );
        check(&rules(), &[("neydi", "ne"), ("suydu", "su")]);
    }

    #[test]
    fn la_verbs_before_the_units_that_end_in_iyor() {
        // anl+amıyor is the -lA verb anla with -mIyor, not inability on "anl"
        check(
            &rules(),
            &[("anlamıyor", "anla"), ("hazırlamıyor", "hazırla")],
        );
        // a vowel before the l: real inability
        check(&rules(), &[("bulamıyor", "bul"), ("gelemiyor", "gel")]);
    }

    #[test]
    fn copula_dir_after_a_vowel() {
        check(
            &rules_aggressive(),
            &[
                ("gelmektedir", "gel"),
                ("bulunmaktadır", "bul"),
                ("evdedir", "ev"),
            ],
        );
    }

    #[test]
    fn dropped_vowel_only_after_noun_endings() {
        // -Irken is a verb ending; bekl and başl must not become bekil and başıl
        assert_ne!(rules().stem("beklerken"), "bekil");
        assert_ne!(rules().stem("başlarken"), "başıl");
    }

    #[test]
    fn cok_and_gok_change_k_to_g_breve() {
        check(&rules(), &[("çoğu", "çok"), ("göğe", "gök")]);
    }

    #[test]
    fn aggressive_mode_keeps_turkish_suffix_order() {
        check(
            &rules_aggressive(),
            &[
                ("odalar", "oda"),    // not od+a+lar: no case before the plural
                ("kasaya", "kasa"),   // not ka+sa+ya: no -sA before a case
                ("duvarda", "duvar"), // not duv+ar+da: no aorist before a case
                ("aradı", "ara"),     // not ar+a+dı: -dı after a vowel is the verb's past
                ("yakıyor", "yak"),   // not ya+k+ıyor: no person ending inside
            ],
        );
    }

    #[test]
    fn plural_possessives() {
        check(
            &rules(),
            &[
                ("hepimiz", "hep"),
                ("ülkemiz", "ülke"),
                ("evleriniz", "evler"),
            ],
        );
    }

    #[test]
    fn dropped_vowel_comes_back() {
        check(
            &rules(),
            &[
                ("fikri", "fikir"),
                ("ismi", "isim"),
                ("nehre", "nehir"),
                ("metni", "metin"),
                ("ömrü", "ömür"),
            ],
        );
        // loanwords that end in such a pair keep it
        check(&rules(), &[("filmi", "film"), ("turizmi", "turizm")]);
    }

    #[test]
    fn k_after_n_becomes_g() {
        check(&rules(), &[("dengi", "denk"), ("ahengi", "ahenk")]);
        // loanwords keep their ng
        check(&rules(), &[("mitinge", "miting"), ("holdingi", "holding")]);
    }

    #[test]
    fn stem_simple_plural() {
        assert_eq!(stemmer().stem("kitaplar"), "kitap");
        assert_eq!(stemmer().stem("evler"), "ev");
    }

    #[test]
    fn stem_locative() {
        assert_eq!(stemmer().stem("evde"), "ev");
    }

    #[test]
    #[cfg_attr(not(feature = "dict"), ignore = "needs the dictionary")]
    fn stem_with_mutation() {
        // After stripping the suffix, devoice_stem normalises to the citation form.
        // "kitabı" → strip "ı" → "kitab" → devoice b→p → "kitap"
        assert_eq!(stemmer().stem("kitabı"), "kitap");
        assert_eq!(stemmer().stem("ayağı"), "ayak");
        assert_eq!(stemmer().stem("ağacı"), "ağaç");
        // "kanadı" is left out: it is also kana+dı ("it bled"), and both readings are valid.
    }

    #[test]
    fn no_strip_non_turkish() {
        let s = stemmer().stem("stress");
        assert_eq!(s, "stress"); // foreign word, no suffix matched
    }

    #[test]
    fn stem_with_confidence_returns_float() {
        let (stem, conf) = stemmer().stem_with_confidence("evler");
        assert_eq!(stem, "ev");
        assert!((0.0..=1.0).contains(&conf));
    }

    #[test]
    fn normalize_uppercase_turkish() {
        // İstanbul → istanbul (İ → i)
        let s = stemmer().stem("İstanbul");
        assert_eq!(s, "istanbul");
    }

    #[test]
    fn analyze_structure() {
        let a = stemmer().analyze("evler");
        assert_eq!(a.input, "evler");
        assert_eq!(a.stem, "ev");
        assert!(!a.suffixes.is_empty());
        assert_eq!(a.suffixes[0].label, "Plural");
    }

    #[test]
    fn batch_matches_single() {
        let words = ["evler", "kitaplar", "evde"];
        let batch = stemmer().stem_batch(&words);
        for (w, b) in words.iter().zip(batch.iter()) {
            assert_eq!(stemmer().stem(w), *b);
        }
    }
}
