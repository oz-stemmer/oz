//! Irregular forms, looked up as whole words before any suffix is removed.
//!
//! A few very frequent words change their stem in ways the suffix rules do not model: the
//! pronouns `o`, `bu`, `şu` take a pronominal n (`onu`, `bunlar`), `ben` and `sen` change their
//! vowel in the dative (`bana`, `sana`), and the e of `de-` and `ye-` becomes i before y (`diyor`,
//! `yiyor`). The forms and their lemmas live in `suffix-tables/irregular-forms.toml`; `build.rs`
//! turns them into the sorted table below.

/// `(form, lemma)` pairs, sorted by form.
static EXCEPTIONS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/exceptions.rs"));

/// The lemma of `word` when it is a listed irregular form. `word` must be lower-case.
pub(crate) fn lemma_of(word: &str) -> Option<&'static str> {
    EXCEPTIONS
        .binary_search_by(|(form, _)| (*form).cmp(word))
        .ok()
        .map(|i| EXCEPTIONS[i].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted_and_lemmas_are_not_longer() {
        assert!(EXCEPTIONS.windows(2).all(|w| w[0].0 < w[1].0));
        for (form, lemma) in EXCEPTIONS {
            assert!(lemma.chars().count() <= form.chars().count(), "{form}");
        }
    }

    #[test]
    fn looks_up_whole_words_only() {
        assert_eq!(lemma_of("kendisine"), Some("kendi"));
        assert_eq!(lemma_of("kendisin"), None);
        assert_eq!(lemma_of(""), None);
    }
}
