//! Words for the suffixes in `suffix-tables/late-entries.toml`, in default mode with the built-in
//! root list.
//!
//! None of these words is in the held-out test set (`data/heldout/`). Each test also has guard
//! words: words that only end like the new suffix and must stay whole.
#![cfg(feature = "dict")]

use oz_core::Stemmer;

fn check(pairs: &[(&str, &str)]) {
    let stemmer = Stemmer::default();
    let wrong: Vec<String> = pairs
        .iter()
        .filter_map(|&(word, want)| {
            let got = stemmer.stem(word);
            (got != want).then(|| format!("{word}: got {got}, want {want}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn participle_dik_before_a_vowel() {
    check(&[
        ("yazdığı", "yaz"),
        ("yaptığım", "yap"),
        ("uyandığımda", "uyan"),
        ("attığı", "at"),
        ("yaşadığımız", "yaşa"),
        ("kurduğu", "kur"),
        ("gördüğü", "gör"),
        // nouns that end in the same letters
        ("kördüğüm", "kördüğüm"),
        ("antepfıstığı", "antepfıstığı"),
    ]);
}

#[test]
fn ability_abil() {
    check(&[
        ("yapabilirsiniz", "yap"),
        ("edebilirim", "et"),
        ("kalabildi", "kal"),
        ("bulabilirsiniz", "bul"),
        ("edebilmek", "et"),
        ("okuyabilir", "oku"),
        ("olmayabilir", "ol"),
        ("yapamayabilir", "yap"),
        ("gelmeyebilir", "gel"),
        ("kabile", "kabile"),
        ("rehabilite", "rehabilite"),
    ]);
}
