//! Which surface form of a suffix may follow which stem ending.
//!
//! Turkish picks one form of a suffix from the sound at the end of the stem: `ev+e` but
//! `araba+y+a`, `kitap+ta` but `ev+de`, `gel+di+m` but `ev+im`. The suffix table lists
//! every form, so without these checks the stemmer could take a split that Turkish never
//! writes, only because its form is longer (`okula` read as `oku+la` instead of `okul+a`).

use crate::harmony::{is_vowel, last_vowel, roundness_ok, syllable_count, vowel_features};

/// The voiceless consonants of Turkish: ç f h k p s ş t.
pub fn is_voiceless(c: char) -> bool {
    matches!(c, 'ç' | 'f' | 'h' | 'k' | 'p' | 's' | 'ş' | 't')
}

/// The past tense `-DI` and the conditional `-sA`, the only suffixes that the short person
/// endings `-m`, `-n` and `-k` follow (`geldim`, `gelsen`, `geldik`).
const PAST_OR_CONDITIONAL: &[&str] = &["di", "dı", "du", "dü", "ti", "tı", "tu", "tü", "se", "sa"];

/// Time and place words that take the relative `-ki` directly (`önce+ki`, `şimdi+ki`), among
/// them nouns of time (`o an+ki`, `geçen hafta+ki`, `o gün+kü`). Stems that end in a locative
/// `-DA`, or in a high vowel and n, take it too (`ev+de+ki`, `sen+in+ki`, `yarın+ki`).
const KI_WORDS: &[&str] = &[
    "akşam",
    "an",
    "ay",
    "aşağı",
    "bahar",
    "beri",
    "bugün",
    "bura",
    "dün",
    "dışarı",
    "gece",
    "geri",
    "gün",
    "hafta",
    "ileri",
    "içeri",
    "kış",
    "ora",
    "sabah",
    "sezon",
    "sonra",
    "yarın",
    "yaz",
    "yukarı",
    "yıl",
    "zaman",
    "önce",
    "öte",
    "şimdi",
    "şura",
];

/// Is `stem` one of the time and place words that take the relative `-ki` directly? Such a stem
/// is a word of its own, so nothing more is removed from it (`sonra+ki` is `sonra`).
pub(crate) fn takes_ki_directly(stem: &str) -> bool {
    KI_WORDS.contains(&stem)
}

/// Single open syllables that take the copula with a buffer y (`o+ydu`, `ne+ydi`, `su+ysa`).
/// Other stems of one open syllable before a copula in y are roots that end in y
/// (`koy+du`, `duy+du`, `say+dı`).
const COPULA_Y_SHORT: &[&str] = &["o", "bu", "şu", "ne", "su"];

/// May the suffix form `form` (from the table entry `label`) follow the stem `stem`?
///
/// This is every check below. The rules use it when no known root guides the split.
pub fn form_fits_stem(label: &str, form: &str, stem: &str) -> bool {
    sound_fits_stem(label, form, stem) && short_ending_fits(label, form, stem)
}

/// Checks 1 to 4 and the plural possessive: does the form suit the sound at the end of the stem?
///
/// The search through the root list uses these, but not [`short_ending_fits`]. That search needs
/// the short `-m` and `-n` after a vowel for possession (`araba+m`, `araba+n`), which check 5
/// forbids.
pub fn sound_fits_stem(label: &str, form: &str, stem: &str) -> bool {
    let (Some(first), Some(last)) = (form.chars().next(), stem.chars().last()) else {
        return false;
    };
    let stem_ends_in_vowel = is_vowel(last);

    // 1. A suffix that starts with a vowel almost never follows a vowel. Turkish adds a
    //    buffer letter (araba+y+ı, araba+s+ı, araba+n+ın) or drops the suffix vowel
    //    (araba+m). A few Arabic loans are exceptions (cami+i, sanayi+i).
    if is_vowel(first) && stem_ends_in_vowel {
        return false;
    }

    // 2. A buffer letter comes only after a vowel: y in -(y)I, -(y)A, -(y)lA, -(y)Im,
    //    -(y)AcAk; s in the 3rd person possessive -(s)I; n in the genitive -(n)In.
    let buffered = first == 'y'
        || (first == 's' && matches!(label, "Poss3sg" | "Poss3Case"))
        || (first == 'n' && label == "Gen");
    if buffered && !stem_ends_in_vowel {
        return false;
    }

    // 3. The instrumental without its buffer, -lA, follows consonants only
    //    (kalem+le, but araba+y+la), and so does the copula -ken without its y
    //    (çocuk+ken, but evde+yken).
    if ((label == "Ins" && first == 'l') || (label == "CopKen" && first == 'k'))
        && stem_ends_in_vowel
    {
        return false;
    }

    // 4. A suffix that starts with d/t or c/ç agrees in voicing with the stem's last sound:
    //    t and ç after a voiceless consonant (kitap+ta, kitap+çık), d and c elsewhere
    //    (ev+de, araba+da, ev+cik).
    match first {
        't' | 'ç' if !is_voiceless(last) => return false,
        'd' | 'c' if is_voiceless(last) => return false,
        _ => {}
    }

    // -mIyor after a single open syllable: a Turkish verb root is never one, except de and ye,
    // so gö+müyor is göm+üyor and e+miyor is em+iyor.
    if label == "NegProg" && syllable_count(stem) == 1 && stem_ends_in_vowel {
        return matches!(stem, "de" | "ye");
    }

    // The relative -ki follows a locative, a high vowel and n (the genitive -In, yarın, bugün)
    // or a time or place word; not sanki or zaman+ki without a list. Its form kü follows ü only
    // (dün+kü, bugün+kü).
    if label == "Rel" {
        let after_case = ["da", "de", "ta", "te", "ın", "in", "un", "ün"]
            .iter()
            .any(|e| stem.ends_with(e));
        let rounded_ok = form != "kü" || stem.chars().rev().find(|&c| is_vowel(c)) == Some('ü');
        return (after_case || KI_WORDS.contains(&stem)) && rounded_ok;
    }

    // The copula in y after a single open syllable: only o, bu, şu, ne, su (o+ydu, ne+ydi).
    if matches!(label, "CopPast" | "CopEv" | "CopCond" | "CopKen")
        && first == 'y'
        && stem_ends_in_vowel
        && syllable_count(stem) == 1
    {
        return COPULA_Y_SHORT.contains(&stem);
    }

    // The 1st and 2nd person plural possessives lose their first vowel after a vowel:
    // ev+imiz but oda+mız, ev+iniz but oda+nız.
    !(matches!(label, "Poss1pl" | "Poss2pl") && matches!(first, 'm' | 'n') && !stem_ends_in_vowel)
}

/// Check 5 alone, for the rules: the short person endings `-m`, `-n`, `-k`.
pub fn short_ending_fits(label: &str, form: &str, stem: &str) -> bool {
    // 5. The short person endings -m, -n, -k follow only the past -DI or the conditional -sA,
    //    and that -DI or -sA must itself fit the stem before it by harmony and voicing
    //    (geldi+k, gelse+m; but insan is not insa+n, pratik is not prati+k).
    if matches!(label, "P1sg" | "P2sg" | "P1pl") && form.chars().count() == 1 {
        return PAST_OR_CONDITIONAL.iter().any(|s| {
            stem.strip_suffix(s).is_some_and(|rest| {
                let inner = if s.starts_with('s') {
                    "Cond"
                } else {
                    "PastDef"
                };
                let vowel = s.chars().last().unwrap_or('i');
                let before = last_vowel(rest);
                syllable_count(rest) >= 1
                    && before.kind == vowel_features(vowel).kind
                    && roundness_ok(before, vowel)
                    && form_fits_stem(inner, s, rest)
            })
        });
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vowel_initial_suffix_needs_a_consonant_before_it() {
        assert!(form_fits_stem("Dat", "a", "okul")); // okul+a
        assert!(!form_fits_stem("Dat", "a", "oda")); // oda+y+a, never oda+a
        assert!(!form_fits_stem("Acc", "ı", "araba")); // araba+y+ı, never araba+ı
        assert!(!form_fits_stem("Gen", "in", "kedi")); // kedi+n+in, never kedi+in
    }

    #[test]
    fn buffer_letter_needs_a_vowel_before_it() {
        assert!(form_fits_stem("Dat", "ya", "araba")); // araba+y+a
        assert!(!form_fits_stem("Poss3sg", "si", "der")); // ders+i, not der+si
        assert!(!form_fits_stem("Gen", "nin", "zemin")); // consonant before n: no
        assert!(form_fits_stem("Gen", "nın", "araba")); // araba+n+ın
        assert!(form_fits_stem("Fut", "yacak", "oku")); // oku+y+acak
        assert!(!form_fits_stem("Fut", "yacak", "kal")); // kal+acak
    }

    #[test]
    fn instrumental_without_buffer_needs_a_consonant() {
        assert!(form_fits_stem("Ins", "le", "kalem")); // kalem+le
        assert!(!form_fits_stem("Ins", "la", "oku")); // okul+a, not oku+la
        assert!(!form_fits_stem("Ins", "le", "gö")); // göl+e, not gö+le
    }

    #[test]
    fn copula_ken_without_y_needs_a_consonant() {
        assert!(form_fits_stem("CopKen", "ken", "çocuk")); // çocuk+ken
        assert!(form_fits_stem("CopKen", "yken", "evde")); // evde+yken
        assert!(!form_fits_stem("CopKen", "ken", "evde"));
        assert!(!form_fits_stem("CopKen", "yken", "çocuk"));
    }

    #[test]
    fn d_t_and_c_ç_agree_in_voicing() {
        assert!(form_fits_stem("Loc", "ta", "kitap"));
        assert!(!form_fits_stem("Loc", "da", "kitap"));
        assert!(form_fits_stem("Loc", "de", "ev"));
        assert!(!form_fits_stem("PastDef", "ti", "ken")); // kent+i, not ken+ti
        assert!(!form_fits_stem("Loc", "ta", "oda")); // oda+da, never oda+ta
        assert!(form_fits_stem("Dim", "çık", "kitap"));
        assert!(!form_fits_stem("Dim", "cık", "kitap"));
    }

    #[test]
    fn short_person_endings_follow_past_or_conditional_only() {
        assert!(form_fits_stem("P1pl", "k", "geldi")); // geldi+k
        assert!(form_fits_stem("P1sg", "m", "gelse")); // gelse+m
        assert!(!form_fits_stem("P1pl", "k", "bebe")); // bebek is one word
        assert!(!form_fits_stem("P1sg", "m", "kale")); // kalem is one word
        assert!(!form_fits_stem("P2sg", "n", "zama")); // zaman is one word
        assert!(form_fits_stem("P1sg", "yım", "hasta")); // the long forms are not limited
                                                         // the -DI or -sA before the ending must itself be well formed
        assert!(!form_fits_stem("P2sg", "n", "insa")); // in+sa breaks harmony
        assert!(!form_fits_stem("P1pl", "k", "prati")); // no t after a vowel: pratik
        assert!(form_fits_stem("P1pl", "k", "yaptı")); // yap+tı+k
    }

    #[test]
    fn negative_progressive_after_one_open_syllable_only_for_de_and_ye() {
        assert!(form_fits_stem("NegProg", "miyor", "iste")); // iste+miyor
        assert!(form_fits_stem("NegProg", "miyor", "de")); // de+miyor
        assert!(!form_fits_stem("NegProg", "müyor", "gö")); // göm+üyor
        assert!(!form_fits_stem("NegProg", "miyor", "e")); // em+iyor
    }

    #[test]
    fn relative_ku_follows_u_only() {
        assert!(form_fits_stem("Rel", "kü", "dün"));
        assert!(!form_fits_stem("Rel", "kü", "evin")); // evin+ki, not evin+kü
        assert!(!form_fits_stem("Rel", "ki", "san")); // san+ki: no high vowel before n
    }

    #[test]
    fn relative_ki_after_a_case_or_a_time_word() {
        assert!(form_fits_stem("Rel", "ki", "evde")); // ev+de+ki
        assert!(form_fits_stem("Rel", "ki", "senin")); // sen+in+ki
        assert!(form_fits_stem("Rel", "ki", "önce")); // önce+ki
        assert!(form_fits_stem("Rel", "kü", "bugün")); // bugün+kü
        assert!(!form_fits_stem("Rel", "ki", "et")); // etki is one word
        assert!(!form_fits_stem("Rel", "ki", "mesle")); // mesleki is one word
        assert!(!form_fits_stem("Rel", "kü", "tür")); // türkü is one word
        assert!(!form_fits_stem("Rel", "kü", "evde"));
    }

    #[test]
    fn root_search_keeps_short_possessives_after_a_vowel() {
        // araba+m "my car" and araba+n "your car": check 5 is for the rules only.
        assert!(sound_fits_stem("P1sg", "m", "araba"));
        assert!(sound_fits_stem("P2sg", "n", "araba"));
        assert!(!form_fits_stem("P1sg", "m", "araba"));
        assert!(!form_fits_stem("P2sg", "n", "araba"));
        // The sound checks still apply: okul+a, never oku+la.
        assert!(!sound_fits_stem("Ins", "la", "oku"));
    }
}
