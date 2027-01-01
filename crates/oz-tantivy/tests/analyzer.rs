use oz_tantivy::{turkish_analyzer, OzStemmer, TurkishLowerCaser};
use tantivy::tokenizer::{TextAnalyzer, Token, WhitespaceTokenizer};

fn tokens(analyzer: &mut TextAnalyzer, text: &str) -> Vec<Token> {
    let mut stream = analyzer.token_stream(text);
    let mut out = Vec::new();
    while let Some(token) = stream.next() {
        out.push(token.clone());
    }
    out
}

fn texts(analyzer: &mut TextAnalyzer, text: &str) -> Vec<String> {
    tokens(analyzer, text).into_iter().map(|t| t.text).collect()
}

fn lowercase_only() -> TextAnalyzer {
    TextAnalyzer::builder(WhitespaceTokenizer::default())
        .filter(TurkishLowerCaser)
        .build()
}

#[test]
fn turkish_capitals_lowercase_correctly() {
    let mut analyzer = lowercase_only();
    assert_eq!(
        texts(&mut analyzer, "KADIN İZMİR Işık ılık İNSAN"),
        ["kadın", "izmir", "ışık", "ılık", "insan"]
    );
}

#[test]
fn decomposed_dotted_capital_i_becomes_plain_i() {
    // The whitespace tokenizer keeps the combining dot inside the word.
    let mut analyzer = lowercase_only();
    assert_eq!(
        texts(&mut analyzer, "I\u{0307}stanbul i\u{0307}zmir"),
        ["istanbul", "izmir"]
    );
}

#[test]
fn ascii_fast_path_still_maps_capital_i() {
    let mut analyzer = lowercase_only();
    assert_eq!(texts(&mut analyzer, "ISIK Tree"), ["ısık", "tree"]);
}

#[test]
fn capital_and_small_forms_get_the_same_stem() {
    let mut analyzer = turkish_analyzer(OzStemmer::new());
    assert_eq!(
        texts(&mut analyzer, "EVLER evler Evler"),
        ["ev", "ev", "ev"]
    );
    assert_eq!(
        texts(&mut analyzer, "KADINLAR kadınlar"),
        texts(&mut analyzer, "kadınlar kadınlar")
    );
}

#[test]
fn default_and_aggressive_modes_differ() {
    let mut default_mode = turkish_analyzer(OzStemmer::new());
    let mut aggressive = turkish_analyzer(OzStemmer::aggressive());
    // The default mode keeps the first word in the root list; aggressive also removes -li.
    assert_eq!(texts(&mut default_mode, "evliler"), ["evli"]);
    assert_eq!(texts(&mut aggressive, "EVLİLER"), ["ev"]);
    assert_eq!(texts(&mut aggressive, "KİTAPLARDAN"), ["kitap"]);
}

#[test]
fn positions_and_offsets_are_kept() {
    let mut analyzer = turkish_analyzer(OzStemmer::new());
    let got = tokens(&mut analyzer, "Evler, İzmir'de.");
    let summary: Vec<(String, usize, usize, usize)> = got
        .into_iter()
        .map(|t| (t.text, t.position, t.offset_from, t.offset_to))
        .collect();
    // "İ" takes two bytes in UTF-8, so "İzmir" spans bytes 7 to 13.
    assert_eq!(summary[0], ("ev".to_string(), 0, 0, 5));
    assert_eq!(summary[1].1, 1);
    assert_eq!((summary[1].2, summary[1].3), (7, 13));
    // The simple tokenizer splits at the apostrophe: the suffix is its own token.
    assert_eq!(summary.len(), 3);
}

#[test]
fn long_tokens_are_dropped_and_short_words_survive() {
    let mut analyzer = turkish_analyzer(OzStemmer::aggressive());
    // Tokens of 40 bytes or more are dropped; 39 bytes are kept.
    let kept = "b".repeat(39);
    let dropped = "a".repeat(40);
    let got = texts(&mut analyzer, &format!("{dropped} {kept} ve o 2024 de"));
    assert_eq!(got.len(), 5);
    assert_eq!(got[0], kept);
    assert!(got.iter().all(|t| !t.is_empty()));
    assert!(got.contains(&"2024".to_string()));
}
