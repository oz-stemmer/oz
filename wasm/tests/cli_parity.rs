//! The WebAssembly build must give the same stems as the `oz` command, word for word, on the
//! whole test corpus and in both modes.
//!
//! These tests run inside WebAssembly, in Node.js. They need a file with the command's answers:
//!
//! ```bash
//! cargo build --release -p oz-cli
//! python3 scripts/cli_answers.py --stemmer target/release/oz --out target/cli-answers.tsv
//! OZ_CLI_ANSWERS="$PWD/target/cli-answers.tsv" wasm-pack test --node wasm
//! ```
#![cfg(target_arch = "wasm32")]

use oz_wasm::{stem, stem_many};
use wasm_bindgen_test::wasm_bindgen_test;

const CORPUS: &str = include_str!("../../data/test-corpus/ground-truth.tsv");
const CLI_ANSWERS: &str = include_str!(env!(
    "OZ_CLI_ANSWERS",
    "set OZ_CLI_ANSWERS to the file made by scripts/cli_answers.py (see wasm/README.md)"
));

/// One corpus word with the two stems the `oz` command gave for it.
struct Answer<'a> {
    word: &'a str,
    default: &'a str,
    aggressive: &'a str,
}

fn cli_answers() -> Vec<Answer<'static>> {
    CLI_ANSWERS
        .lines()
        .map(|line| {
            let mut cols = line.split('\t');
            let (Some(word), Some(default), Some(aggressive), None) =
                (cols.next(), cols.next(), cols.next(), cols.next())
            else {
                panic!("bad line in OZ_CLI_ANSWERS: {line:?}");
            };
            Answer {
                word,
                default,
                aggressive,
            }
        })
        .collect()
}

/// The corpus words, read the same way as scripts/eval_accuracy.py reads them.
fn corpus_words() -> Vec<&'static str> {
    CORPUS
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let mut cols = line.split('\t');
            let word = cols.next()?;
            cols.next().map(|_| word)
        })
        .collect()
}

/// Fail with a readable list if any word got a different stem.
fn assert_same(
    mode: &str,
    got: &[String],
    answers: &[Answer<'static>],
    expected: fn(&Answer<'static>) -> &'static str,
) {
    assert_eq!(got.len(), answers.len());
    let wrong: Vec<String> = answers
        .iter()
        .zip(got)
        .filter(|(a, g)| expected(a) != g.as_str())
        .map(|(a, g)| format!("{}: command {:?}, wasm {:?}", a.word, expected(a), g))
        .collect();
    assert!(
        wrong.is_empty(),
        "{mode} mode: {} of {} words differ:\n{}",
        wrong.len(),
        answers.len(),
        wrong.join("\n")
    );
}

#[wasm_bindgen_test]
fn answers_cover_the_whole_corpus() {
    let words: Vec<&str> = cli_answers().iter().map(|a| a.word).collect();
    assert!(!words.is_empty());
    assert_eq!(
        words,
        corpus_words(),
        "OZ_CLI_ANSWERS is out of date; run scripts/cli_answers.py again"
    );
}

#[wasm_bindgen_test]
fn stem_matches_the_command_in_default_mode() {
    let answers = cli_answers();
    let got: Vec<String> = answers.iter().map(|a| stem(a.word, None)).collect();
    assert_same("default", &got, &answers, |a| a.default);
}

#[wasm_bindgen_test]
fn stem_matches_the_command_in_aggressive_mode() {
    let answers = cli_answers();
    let got: Vec<String> = answers.iter().map(|a| stem(a.word, Some(true))).collect();
    assert_same("aggressive", &got, &answers, |a| a.aggressive);
}

#[wasm_bindgen_test]
fn stem_many_matches_the_command_in_both_modes() {
    let answers = cli_answers();
    let words: Vec<String> = answers.iter().map(|a| a.word.to_owned()).collect();
    assert_same(
        "default (stemMany)",
        &stem_many(words.clone(), Some(false)),
        &answers,
        |a| a.default,
    );
    assert_same(
        "aggressive (stemMany)",
        &stem_many(words, Some(true)),
        &answers,
        |a| a.aggressive,
    );
}
