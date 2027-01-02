//! Suffix order, used when the stemmer removes more than one suffix.
//!
//! Turkish suffixes come in a fixed order. A noun takes derivation, then plural, then
//! possessive, then case (`ev+ler+im+de`). A verb takes voice, then negative, then tense
//! or mood (`yap+tır+ma+dı`). The person ending closes the word. When the stemmer peels
//! suffixes off from the right, the next one it removes must be able to stand before the
//! one it has just removed. This stops `arabalar` from becoming `arab+a+lar` (a case
//! ending before the plural) and `bakıyor` from becoming `ba+k+ıyor`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    /// Case endings: accusative, dative, locative, ablative, genitive, instrumental.
    Case,
    /// Possessive endings.
    Poss,
    /// `-lAr`: the plural of nouns and the 3rd person plural of verbs.
    Plural,
    /// Person endings other than `-lAr`. They close the word.
    Person,
    /// Noun-to-noun and noun-to-adjective derivation: `-CIk`, `-lI`, `-sIz`, `-lIk`.
    NounDerivation,
    /// `-DI`, `-mIş` and `-sA`: tense or mood on a verb, but also the copula on a noun
    /// (`ev+di`, `ev+miş`, `ev+se`), so anything may stand before them.
    Copula,
    /// Voice: causative, passive, reflexive, reciprocal.
    Voice,
    /// The negative `-mA`, which is also the verbal noun (`okuma`).
    Negative,
    /// The ability suffix `-(y)Abil`: after voice and the negative, before tense
    /// (`ol+ma+yabil+ir`), and before the negative of a verbal noun (`yap+abil+me+mek`).
    Ability,
    /// Tense, mood and the other verb-only endings: `-Iyor`, `-Ir`, `-mAz`, `-mAlI`,
    /// `-ArAk`, `-IncA`, `-Irken`. As verb endings they take no case or possessive ending.
    /// Words such as `gelir`, `yazar`, `çıkmaz` that do are nouns of their own; telling
    /// them apart needs a dictionary.
    Tense,
    /// The infinitive `-mAk` and the future `-AcAk`, which also work as nouns and
    /// adjectives and so can take case and possessive endings (`gel+mek+ten`).
    Participle,
    /// The agent noun `-(y)IcI`, made from a verb.
    VerbToNoun,
    /// The relative `-ki`, after a locative or genitive (`ev+de+ki`, `sen+in+ki`). The word is a
    /// noun again after it (`ev+de+ki+ler`).
    Relative,
    /// The equative `-CA`, after a noun, a plural, a possessive or the participle `-DIk`
    /// (`kısa+ca`, `yıl+lar+ca`, `kendi+n+ce`, `aç+tık+ça`).
    Equative,
}

/// The places a suffix can take in the word. Most labels have one; `Caus` has two,
/// because the table's `-DIr` is both the causative (`öl+dür`) and the copula
/// (`gel+miş+tir`, `önemli+dir`).
fn slots(label: &str) -> &'static [Slot] {
    use Slot::*;
    match label {
        // Poss3Case is the possessive, the pronominal n and a case ending in one (yan+ı+n+da).
        "Acc" | "Dat" | "Loc" | "Abl" | "Gen" | "Ins" | "Poss3Case" => &[Case],
        "Poss1sg" | "Poss2sg" | "Poss3sg" | "Poss1pl" | "Poss2pl" => &[Poss],
        "Plural" | "P3pl" => &[Plural],
        "NomVerb1sg" | "NomVerb2sg" | "NomVerb1pl" | "P1sg" | "P2sg" | "P1pl" | "P2pl" => &[Person],
        "Dim" | "With" | "Without" | "Ness" | "Agent" => &[NounDerivation],
        "PastDef" | "PastEv" | "Cond" => &[Copula],
        "Caus" => &[Voice, Copula],
        "Pass" | "Refl" | "Recip" => &[Voice],
        "Neg" => &[Negative],
        "Abil" => &[Ability],
        "VerbAgent" => &[VerbToNoun],
        "Rel" => &[Relative],
        "Equ" => &[Equative],
        "Inf" | "Fut" | "PartDIk" => &[Participle],
        "ConvIp" => &[Tense],
        "CopPast" => &[Copula],
        "PartAn" => &[Participle],
        "CopKen" => &[Copula],
        "CopCond" => &[Copula],
        "Impot" => &[Negative],
        "ImpotProg" => &[Tense],
        "NegProg" => &[Tense],
        "Opt1pl" => &[Tense],
        "CopEv" => &[Copula],
        // Prog, AorPos, AorNeg, Nec, GerDiv, GerWhen, GerWhile and any label added
        // later: treat as a verb-only ending.
        _ => &[Tense],
    }
}

/// `verbal` is true when `outer` can only be the verb ending, not the copula: the copula
/// `-(y)DI`, `-(y)mIş`, `-(y)sA` takes a buffer y after a vowel (`araba+y+dı`, `araba+y+mış`), so `-dI`, `-mIş` or `-sA`
/// right after a vowel belongs to a verb (`oku+du`, `söyle+miş`).
fn slot_may_precede(inner: Slot, outer: Slot, verbal: bool) -> bool {
    use Slot::*;
    if inner == Person {
        return false;
    }
    match outer {
        Copula if verbal => matches!(inner, Voice | Negative),
        Person | Copula => true,
        // A case or possessive ending needs a noun before it: a bare verb stem or a
        // finite verb ending (`-Iyor`, `-DI`, `-sA` ...) cannot stand there.
        Case => !matches!(inner, Case | Voice | Ability | Tense | Copula),
        Poss => !matches!(inner, Case | Poss | Voice | Ability | Tense | Copula),
        Plural => !matches!(inner, Case | Poss | Plural | Voice | Ability),
        NounDerivation => matches!(inner, NounDerivation | VerbToNoun),
        VerbToNoun | Tense | Participle => matches!(inner, Voice | Negative | Ability),
        Negative => matches!(inner, Voice | Ability),
        Ability => matches!(inner, Voice | Negative),
        Relative => inner == Case,
        Equative => matches!(
            inner,
            Plural | Poss | NounDerivation | VerbToNoun | Participle
        ),
        Voice => inner == Voice,
    }
}

/// May a suffix labelled `inner` stand directly before a suffix labelled `outer`?
pub fn may_precede(inner: &str, outer: &str) -> bool {
    may_precede_after(inner, outer, "")
}

/// Like [`may_precede`], where `stem` is what is left of the word once `outer` is removed.
/// It decides whether `-DI`, `-mIş` and `-sA` can be the copula (see `slot_may_precede`).
/// The copula `-DIr` takes no buffer y (`hasta+dır`, `gelmekte+dir`), so it is not affected.
pub fn may_precede_after(inner: &str, outer: &str, stem: &str) -> bool {
    let verbal = matches!(outer, "PastDef" | "PastEv" | "Cond")
        && stem.chars().last().is_some_and(crate::harmony::is_vowel);
    slots(inner)
        .iter()
        .any(|&i| slots(outer).iter().any(|&o| slot_may_precede(i, o, verbal)))
}

/// May a suffix labelled `label` be the last suffix of a word? Inability `-(y)AmA` may not:
/// another suffix always follows it (`yap+ama+dı`, `yap+ama+z`), so a word that ends in `-ama`
/// or `-eme` is a verbal noun or a noun (`ara+ma`, `kanama`).
pub fn may_end_word(label: &str) -> bool {
    label != "Impot"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inability_never_ends_a_word() {
        assert!(!may_end_word("Impot"));
        assert!(may_end_word("ImpotProg")); // bul+amıyor
        assert!(may_end_word("PastDef"));
    }

    #[test]
    fn noun_order_plural_possessive_case() {
        assert!(may_precede("Plural", "Poss1sg")); // ev+ler+im
        assert!(may_precede("Poss1sg", "Loc")); // ev+im+de
        assert!(may_precede("Plural", "Abl")); // ev+ler+den
        assert!(!may_precede("Dat", "Plural")); // no case before the plural
        assert!(!may_precede("Loc", "Abl")); // no two cases in a row
        assert!(!may_precede("Abl", "Poss3sg")); // no case before a possessive
    }

    #[test]
    fn verb_order_voice_negative_tense() {
        assert!(may_precede("Caus", "Pass")); // yap+tır+ıl
        assert!(may_precede("Neg", "Prog")); // gel+m+iyor
        assert!(may_precede("Pass", "Fut")); // yap+ıl+acak
        assert!(!may_precede("Dat", "Prog")); // no case inside a verb
        assert!(!may_precede("P1pl", "Prog")); // ba+k+ıyor is not a word
        assert!(!may_precede("Prog", "Fut")); // no two tenses in a row
    }

    #[test]
    fn copula_and_plural_accept_tenses() {
        assert!(may_precede("Prog", "PastDef")); // gel+iyor+du
        assert!(may_precede("PastEv", "PastDef")); // gel+miş+ti
        assert!(may_precede("Abl", "PastDef")); // ev+den+di (a noun with the copula)
        assert!(may_precede("Fut", "Plural")); // gel+ecek+ler
    }

    #[test]
    fn person_endings_close_the_word() {
        assert!(may_precede("Prog", "NomVerb1sg")); // gel+iyor+um
        assert!(!may_precede("P1sg", "PastDef"));
        assert!(!may_precede("NomVerb1pl", "Plural"));
    }

    #[test]
    fn case_and_possessive_need_a_noun_before_them() {
        assert!(may_precede("Inf", "Abl")); // gel+mek+ten
        assert!(may_precede("Fut", "Poss3sg")); // gel+eceğ+i
        assert!(!may_precede("Pass", "Loc")); // not ok+ul+da: okul+da
        assert!(!may_precede("AorPos", "Loc")); // not şeh+ir+de: şehir+de
        assert!(!may_precede("Prog", "Dat"));
        assert!(!may_precede("Cond", "Dat")); // not ma+sa+ya: masa+ya
        assert!(!may_precede("PastDef", "Acc"));
    }

    #[test]
    fn past_after_a_vowel_is_the_verb_not_the_copula() {
        // ev+den+di: after a consonant the copula may follow a case ending
        assert!(may_precede_after("Abl", "PastDef", "evden"));
        // oku+du: after a vowel the copula would be -ydu, so this -du is the verb's past
        assert!(!may_precede_after("Acc", "PastDef", "oku"));
        assert!(may_precede_after("Neg", "PastDef", "gelme")); // gel+me+di
        assert!(may_precede_after("Pass", "PastEv", "yapıl")); // yap+ıl+mış
    }

    #[test]
    fn ability_sits_between_negative_and_tense() {
        assert!(may_precede("Neg", "Abil")); // ol+ma+yabil+ir
        assert!(may_precede("Abil", "AorPos")); // yap+abil+ir
        assert!(may_precede("Abil", "Neg")); // yap+abil+me+mek
        assert!(may_precede("Pass", "Abil")); // yap+ıl+abil+ir
        assert!(!may_precede("Abil", "Loc")); // no case right after -(y)Abil
        assert!(!may_precede("Loc", "Abil"));
    }

    #[test]
    fn relative_ki_follows_a_case_and_takes_noun_endings() {
        assert!(may_precede("Loc", "Rel")); // ev+de+ki
        assert!(may_precede("Gen", "Rel")); // sen+in+ki
        assert!(!may_precede("Plural", "Rel"));
        assert!(may_precede("Rel", "Plural")); // ev+de+ki+ler
        assert!(!may_precede("Rel", "Rel"));
    }

    #[test]
    fn equative_follows_nouns_plurals_and_the_participle() {
        assert!(may_precede("Plural", "Equ")); // yıl+lar+ca
        assert!(may_precede("PartDIk", "Equ")); // aç+tık+ça
        assert!(!may_precede("Loc", "Equ"));
        assert!(!may_precede("Prog", "Equ"));
    }

    #[test]
    fn dir_is_causative_and_copula() {
        assert!(may_precede("Caus", "Pass")); // yap+tır+ıl (causative)
        assert!(may_precede("PastEv", "Caus")); // gel+miş+tir (copula)
                                                // the copula -DIr takes no buffer y, so it may follow a vowel-final case form
        assert!(may_precede_after("Loc", "Caus", "evde")); // ev+de+dir
        assert!(may_precede_after("Loc", "Caus", "gelmekte")); // gel+mek+te+dir
    }
}
