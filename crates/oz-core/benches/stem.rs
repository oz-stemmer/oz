//! Speed benchmarks for `Stemmer::stem`, in default and aggressive mode.
//!
//! ```text
//! python3 scripts/fetch_bench_text.py    # once: makes data/bench/tatoeba-tur-100k.txt
//! cargo bench -p oz-core --bench stem
//! ```
//!
//! The text benchmark stems 100,000 running words of Turkish: the first Tatoeba
//! sentences (CC BY 2.0 FR), one word per line. Without that file it stems the
//! words of the test set repeated to 100,000 words instead, and its name says
//! `test-set-repeated`, so the two results are never mixed up.
//!
//! The speed of the `oz` command in the README was measured like this:
//!
//! ```text
//! python3 scripts/fetch_bench_text.py --words 1000000 --out data/bench/tatoeba-tur-1m.txt
//! cargo build --release -p oz-cli
//! time target/release/oz < data/bench/tatoeba-tur-1m.txt > stems.txt
//! time target/release/oz --aggressive < data/bench/tatoeba-tur-1m.txt > stems.txt
//! ```

use criterion::{criterion_group, criterion_main, Criterion, SamplingMode, Throughput};
use oz_core::{Stemmer, StemmerConfig};
use std::hint::black_box;
use std::path::Path;

const SHORT_WORD: &str = "evler";
const LONG_WORD: &str = "avrupalılaştıramadıklarımızdanmışsınız";
const TEXT_WORDS: usize = 100_000;

fn stemmers() -> [(&'static str, Stemmer); 2] {
    let aggressive = StemmerConfig {
        aggressive: true,
        ..Default::default()
    };
    [
        ("default", Stemmer::default()),
        ("aggressive", Stemmer::new(aggressive)),
    ]
}

/// Returns the name of the word list and its words.
fn text_words() -> (&'static str, Vec<String>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if let Ok(text) = std::fs::read_to_string(root.join("data/bench/tatoeba-tur-100k.txt")) {
        let words: Vec<String> = text.lines().map(str::to_owned).collect();
        assert_eq!(words.len(), TEXT_WORDS, "rerun scripts/fetch_bench_text.py");
        return ("tatoeba-100k", words);
    }
    let corpus = std::fs::read_to_string(root.join("data/test-corpus/ground-truth.tsv"))
        .expect("read data/test-corpus/ground-truth.tsv");
    let test_words: Vec<&str> = corpus
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split('\t').next())
        .collect();
    let words = test_words
        .iter()
        .cycle()
        .take(TEXT_WORDS)
        .map(|w| w.to_string())
        .collect();
    ("test-set-repeated-100k", words)
}

fn single_words(c: &mut Criterion) {
    for (mode, stemmer) in stemmers() {
        c.bench_function(&format!("short_word/{mode}"), |b| {
            b.iter(|| stemmer.stem(black_box(SHORT_WORD)))
        });
        c.bench_function(&format!("long_word/{mode}"), |b| {
            b.iter(|| stemmer.stem(black_box(LONG_WORD)))
        });
    }
}

fn text(c: &mut Criterion) {
    let (name, words) = text_words();
    let mut group = c.benchmark_group(format!("text/{name}"));
    group.throughput(Throughput::Elements(words.len() as u64));
    group.sampling_mode(SamplingMode::Flat);
    group.sample_size(20);
    for (mode, stemmer) in stemmers() {
        group.bench_function(mode, |b| {
            b.iter(|| {
                for w in &words {
                    black_box(stemmer.stem(black_box(w)));
                }
            })
        });
    }
    group.finish();
}

criterion_group!(benches, single_words, text);
criterion_main!(benches);
