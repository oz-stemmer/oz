//! Property tests for the stemmer.
//!
//! These tests feed the stemmer random text and check rules that must hold for every input:
//!
//! * it never panics and always finishes (each test runs under a time limit);
//! * the stem never has more characters than the input;
//! * the result is the same every time (same stemmer, or a new one with the same settings);
//! * `stem`, `stem_with_confidence` and `analyze` agree, and the confidence is in `0.0..=1.0`;
//! * upper and lower case give the same stem for ordinary Turkish words.
//!
//! Run more cases with `PROPTEST_CASES=100000 cargo test -p oz-core --test properties --release`.
//!
//! `cargo test -p oz-core --test properties -- --ignored --nocapture` prints a report of rules
//! that do *not* hold today, such as "stemming the stem again gives the same stem". Those are
//! measured and reported, not enforced.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use oz_core::{Stemmer, StemmerConfig};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestError, TestRunner};

/// A test that has not finished after this long is treated as an endless loop.
const TIME_LIMIT: Duration = Duration::from_secs(120);

/// Suffix forms taken from the suffix table, so that random words look like real Turkish.
const SUFFIXES: &[&str] = &[
    "lar", "ler", "si", "sı", "su", "sü", "i", "ı", "u", "ü", "im", "ım", "um", "üm", "in", "ın",
    "un", "ün", "yi", "yı", "yu", "yü", "ye", "ya", "e", "a", "de", "da", "te", "ta", "den", "dan",
    "ten", "tan", "nin", "nın", "nun", "nün", "yle", "yla", "le", "la", "yim", "yım", "yum", "yüm",
    "sin", "sın", "sun", "sün", "yiz", "yız", "iz", "ız", "cik", "cık", "çik", "çuk", "li", "lı",
    "lu", "lü", "siz", "sız", "lik", "lık", "luk", "lük", "iyor", "ıyor", "uyor", "üyor", "di",
    "dı", "du", "dü", "ti", "tı", "tu", "tü", "miş", "mış", "muş", "müş", "er", "ar", "ir", "ır",
    "ur", "ür", "mez", "maz", "acak", "ecek", "sa", "se", "malı", "meli", "mek", "mak", "me", "ma",
    "arak", "erek", "ınca", "ince", "unca", "ünce", "ırken", "irken", "arken", "erken", "m", "n",
    "k", "siniz", "sınız", "sunuz", "sünüz", "dır", "dir", "dur", "dür", "tır", "tir", "ıl", "il",
    "ul", "ül", "ış", "iş", "uş", "üş", "ıcı", "ici", "ucu", "ücü",
];

/// Word starts, including an empty one so that words made only of endings are tried.
const ROOTS: &[&str] = &[
    "", "ev", "el", "su", "göz", "kitap", "kitab", "araba", "ayak", "ayağ", "ağaç", "ağac", "gel",
    "git", "gid", "yap", "yaz", "kanat", "trafik", "ankara", "istanbul", "çocuk", "güzel", "okul",
];

/// Characters that stress case rules, combining marks, spaces and other scripts.
const TRICKY: &str = "iıIİaeouöüÖÜâîûÂçÇğĞşŞlrkdtysnmbcp\u{307}\u{308}\u{301} \t\n\r\u{a0}\u{2009}\
    \u{3000}\u{200b}\u{200d}\u{feff}\u{0}\u{7f}\u{fffd}\u{10ffff}😀\u{1f3fd}ßẞΣςﬁȺǅяЯا中ⅰⅠ-'’.09";

/// Plain Turkish letters (no circumflex), used for the upper/lower case rule.
const TURKISH_LOWER: &str = "abcçdefgğhıijklmnoöprsştuüvyz";

fn chars_of(s: &'static str) -> Vec<char> {
    s.chars().collect()
}

fn cases() -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2048)
}

/// Run one property on `cases` random inputs, in a thread, under `TIME_LIMIT`.
fn run_property<S>(name: &'static str, cases: u32, strategy: S, check: fn(&S::Value) -> CheckResult)
where
    S: Strategy + Send + 'static,
    S::Value: Send,
{
    let (done, finished) = mpsc::channel();
    let worker = thread::spawn(move || {
        let config = Config {
            cases,
            failure_persistence: None,
            ..Config::default()
        };
        let mut runner = TestRunner::new(config);
        let outcome = runner.run(&strategy, |value| check(&value));
        let _ = done.send(());
        match outcome {
            Ok(()) => {}
            Err(TestError::Fail(why, value)) => {
                panic!("{name}: {why}\nsmallest failing input: {value:?}")
            }
            Err(TestError::Abort(why)) => panic!("{name}: aborted: {why}"),
        }
    });
    match finished.recv_timeout(TIME_LIMIT) {
        Ok(()) | Err(RecvTimeoutError::Disconnected) => {
            if let Err(panic) = worker.join() {
                std::panic::resume_unwind(panic);
            }
        }
        Err(RecvTimeoutError::Timeout) => {
            panic!("{name}: not finished after {TIME_LIMIT:?}; the stemmer may loop forever")
        }
    }
}

type CheckResult = Result<(), TestCaseError>;

fn settings() -> impl Strategy<Value = StemmerConfig> {
    let max_word_len = prop_oneof![
        Just(0usize),
        Just(1),
        Just(64),
        Just(usize::MAX),
        0usize..200,
    ];
    (any::<bool>(), max_word_len, any::<bool>()).prop_map(
        |(aggressive, max_word_len, dict_validation)| StemmerConfig {
            aggressive,
            max_word_len,
            dict_validation,
            ..StemmerConfig::default()
        },
    )
}

fn tricky_text() -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(chars_of(TRICKY)), 0..48).prop_map(String::from_iter)
}

/// A root followed by up to 12 suffix forms, sometimes in capitals: "evlerlerler", "KİTAPLARDAN".
fn suffix_chain() -> impl Strategy<Value = String> {
    (
        prop::sample::select(ROOTS),
        prop::collection::vec(prop::sample::select(SUFFIXES), 0..12),
        any::<bool>(),
    )
        .prop_map(|(root, suffixes, upper)| {
            let word: String = std::iter::once(root).chain(suffixes).collect();
            if upper {
                turkish_upper(&word)
            } else {
                word
            }
        })
}

fn any_text() -> impl Strategy<Value = String> {
    prop_oneof![any::<String>(), tricky_text(), suffix_chain()]
}

fn turkish_upper(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'i' => 'İ',
            'ı' => 'I',
            other => other.to_uppercase().next().unwrap_or(other),
        })
        .collect()
}

/// The rules that must hold for every input and every setting.
fn check_invariants(config: &StemmerConfig, word: &str) -> CheckResult {
    let stemmer = Stemmer::new(config.clone());
    let analysis = stemmer.analyze(word);
    let input_chars = word.chars().count();

    prop_assert!(
        analysis.stem.chars().count() <= input_chars,
        "stem {:?} is longer than input {:?}",
        analysis.stem,
        word
    );
    prop_assert!(
        analysis.confidence.is_finite() && (0.0..=1.0).contains(&analysis.confidence),
        "confidence {} out of range for {:?}",
        analysis.confidence,
        word
    );
    prop_assert!(
        analysis.suffixes.iter().all(|s| !s.surface.is_empty()),
        "empty suffix recorded for {:?}",
        word
    );
    let suffix_chars: usize = analysis
        .suffixes
        .iter()
        .map(|s| s.surface.chars().count())
        .sum();
    prop_assert!(
        suffix_chars <= input_chars,
        "removed suffixes are longer than input {:?}",
        word
    );

    // The three ways to stem agree.
    prop_assert_eq!(&stemmer.stem(word), &analysis.stem);
    let (stem, confidence) = stemmer.stem_with_confidence(word);
    prop_assert_eq!(&stem, &analysis.stem);
    prop_assert_eq!(confidence.to_bits(), analysis.confidence.to_bits());

    // Same input, same answer: on the same stemmer and on a new one with the same settings.
    let again = stemmer.analyze(word);
    let fresh = Stemmer::new(config.clone()).analyze(word);
    for other in [&again, &fresh] {
        prop_assert_eq!(&other.input, &analysis.input);
        prop_assert_eq!(&other.stem, &analysis.stem);
        prop_assert_eq!(&other.suffixes, &analysis.suffixes);
        prop_assert_eq!(other.confidence.to_bits(), analysis.confidence.to_bits());
    }
    Ok(())
}

#[test]
fn never_panics_and_never_grows_on_any_text() {
    run_property(
        "any text",
        cases(),
        (settings(), any_text()),
        |(config, word)| check_invariants(config, word),
    );
}

#[test]
fn never_panics_on_words_made_of_suffixes() {
    run_property(
        "suffix chains",
        cases(),
        (settings(), suffix_chain()),
        |(config, word)| check_invariants(config, word),
    );
}

#[test]
fn never_panics_on_tricky_characters() {
    run_property(
        "tricky characters",
        cases(),
        (settings(), tricky_text()),
        |(config, word)| check_invariants(config, word),
    );
}

#[test]
fn batch_matches_single_words() {
    let words = prop::collection::vec(any_text(), 0..16);
    run_property("batch", cases(), (settings(), words), |(config, words)| {
        let stemmer = Stemmer::new(config.clone());
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        let batch = stemmer.stem_batch(&refs);
        prop_assert_eq!(batch.len(), words.len());
        for (word, stem) in words.iter().zip(&batch) {
            prop_assert_eq!(stem, &stemmer.stem(word));
        }
        Ok(())
    });
}

/// Ordinary Turkish words: "KİTAPLAR" and "kitaplar" give the same stem.
///
/// Limited to words that contain a vowel and stay under the length limit in both cases,
/// because the report below shows two gaps outside that range.
#[test]
fn upper_and_lower_case_give_the_same_stem() {
    let word = prop::collection::vec(prop::sample::select(chars_of(TURKISH_LOWER)), 1..24)
        .prop_map(String::from_iter)
        .prop_filter("needs a vowel", |w| {
            w.chars().any(|c| "aeıioöuü".contains(c))
        });
    run_property(
        "case",
        cases(),
        (any::<bool>(), word),
        |(aggressive, word)| {
            let stemmer = Stemmer::new(StemmerConfig {
                aggressive: *aggressive,
                ..StemmerConfig::default()
            });
            let upper = turkish_upper(word);
            prop_assert_eq!(
                stemmer.stem(&upper),
                stemmer.stem(word),
                "upper: {:?}",
                upper
            );
            Ok(())
        },
    );
}

/// Very long input must finish quickly, with and without the length limit.
#[test]
fn very_long_input_finishes() {
    run_property(
        "long input",
        cases().min(64),
        (
            any::<bool>(),
            prop::sample::select(SUFFIXES),
            1usize..20_000,
        ),
        |(aggressive, suffix, repeat)| {
            let word = format!("ev{}", suffix.repeat(*repeat));
            for max_word_len in [64, usize::MAX] {
                let config = StemmerConfig {
                    aggressive: *aggressive,
                    max_word_len,
                    ..StemmerConfig::default()
                };
                check_invariants(&config, &word)?;
            }
            Ok(())
        },
    );
}

/// Fixed inputs that once looked risky. Each must simply not panic and not grow.
#[test]
fn hostile_examples() {
    let long_suffixes = "ler".repeat(10_000);
    let examples = [
        "",
        " ",
        "\t\n\r",
        "\u{3000}\u{00A0}",
        "ler",
        "lerlerler",
        "larlarlarlarlarlarlarlarlarlarlar",
        long_suffixes.as_str(),
        "I",
        "İ",
        "ı",
        "i",
        "İSTANBUL'DA",
        "ISPARTA",
        "i\u{0307}",
        "I\u{0307}",
        "e\u{0301}vler",
        "evler\u{0308}",
        "😀",
        "ev😀ler",
        "👍🏽lar",
        "\u{0}",
        "\u{10FFFF}ler",
        "ⱥ",
        "Ⱥlar",
        "ǅ",
        "ﬁler",
        "ev ler",
        "ev\u{200B}ler",
        "k",
        "m",
        "n",
        "a",
        "ağ",
        "ğı",
        "kâr",
        "KÂRLAR",
        "stress",
    ];
    for aggressive in [false, true] {
        for max_word_len in [0, 64, usize::MAX] {
            let config = StemmerConfig {
                aggressive,
                max_word_len,
                ..StemmerConfig::default()
            };
            for word in examples {
                if let Err(e) = check_invariants(&config, word) {
                    panic!("{word:?} with {config:?}: {e}");
                }
            }
        }
    }
}

// ── Report: rules that do not hold today ─────────────────────────────────────────────────────

fn corpus_words() -> Vec<String> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/test-corpus/ground-truth.tsv"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split('\t').next())
        .map(str::to_owned)
        .collect()
}

fn generated_words(count: usize) -> Vec<String> {
    let mut runner = TestRunner::deterministic();
    let strategy = suffix_chain();
    (0..count)
        .map(|_| strategy.new_tree(&mut runner).unwrap().current())
        .collect()
}

fn report(title: &str, words: &[String], fails: impl Fn(&str) -> Option<String>) {
    let failures: Vec<String> = words.iter().filter_map(|w| fails(w)).collect();
    println!(
        "{title}: fails for {} of {} words",
        failures.len(),
        words.len()
    );
    for f in failures.iter().take(8) {
        println!("    {f}");
    }
}

/// Prints how often some wished-for rules fail. Nothing here is enforced.
#[test]
#[ignore = "report only: run with --ignored --nocapture"]
fn report_rules_that_do_not_hold() {
    let corpus = corpus_words();
    let generated = generated_words(20_000);
    for (name, words) in [
        ("test corpus", &corpus),
        ("generated suffix chains", &generated),
    ] {
        println!("\n== {name} ({} words)", words.len());
        for aggressive in [false, true] {
            let stemmer = Stemmer::new(StemmerConfig {
                aggressive,
                ..StemmerConfig::default()
            });
            let mode = if aggressive { "aggressive" } else { "default" };
            report(&format!("{mode}: stem(stem(w)) == stem(w)"), words, |w| {
                let once = stemmer.stem(w);
                let twice = stemmer.stem(&once);
                (once != twice).then(|| format!("{w} -> {once} -> {twice}"))
            });
            report(&format!("{mode}: stem bytes <= input bytes"), words, |w| {
                let stem = stemmer.stem(w);
                (stem.len() > w.len()).then(|| {
                    format!(
                        "{w:?} ({} bytes) -> {stem:?} ({} bytes)",
                        w.len(),
                        stem.len()
                    )
                })
            });
        }
    }

    println!("\n== single examples");
    let stemmer = Stemmer::default();
    for word in ["XYZ", "KÂR", "ev ler", "I", "Ⱥ"] {
        println!("    {word:?} -> {:?}", stemmer.stem(word));
    }
    let near_limit = "ı".repeat(33);
    println!(
        "    {} bytes lower case -> {:?}; {} bytes upper case -> {:?}",
        near_limit.len(),
        stemmer.stem(&near_limit),
        turkish_upper(&near_limit).len(),
        stemmer.stem(&turkish_upper(&near_limit))
    );
}
