//! BM25 retrieval runs for several Turkish analyzers, on a test set in BEIR layout.
//!
//! For every analyzer this builds a Tantivy index of the corpus in memory, searches every
//! labelled query, and writes the top hits as a TREC run file. `scripts/retrieval/evaluate.py`
//! turns the run files into scores.
//!
//! ```bash
//! cargo run --release -p oz-tantivy --example bm25_eval -- \
//!   --corpus corpus.jsonl --queries queries.jsonl --qrels qrels.jsonl --out runs/
//! ```
//!
//! The analyzers differ only in their filters. All use Tantivy's simple tokenizer and drop
//! tokens of 40 bytes or more.
//!
//! | Name | Filters after the tokenizer |
//! |---|---|
//! | `none` | Tantivy's `LowerCaser` (this is Tantivy's default analyzer) |
//! | `tr-lower` | `TurkishLowerCaser` |
//! | `snowball` | `TurkishLowerCaser`, then Snowball Turkish from `rust-stemmers` |
//! | `oz` | `TurkishLowerCaser`, then `OzStemmer::new()` |
//! | `oz-aggressive` | `TurkishLowerCaser`, then `OzStemmer::aggressive()` |

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use oz_tantivy::{OzStemmer, TurkishLowerCaser, MAX_TOKEN_LEN};
use serde_json::Value as Json;
use tantivy::collector::TopDocs;
use tantivy::query::{BooleanQuery, Occur, Query, TermQuery};
use tantivy::schema::{IndexRecordOption, Schema, TextFieldIndexing, TextOptions, FAST};
use tantivy::tokenizer::{
    LowerCaser, RemoveLongFilter, SimpleTokenizer, TextAnalyzer, Token, TokenFilter, TokenStream,
    Tokenizer,
};
use tantivy::{doc, Index, IndexWriter, Term};

const CONFIGS: [&str; 5] = ["none", "tr-lower", "snowball", "oz", "oz-aggressive"];
const ANALYZER: &str = "eval";

fn analyzer(config: &str) -> TextAnalyzer {
    let base = TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(RemoveLongFilter::limit(MAX_TOKEN_LEN));
    match config {
        "none" => base.filter(LowerCaser).build(),
        "tr-lower" => base.filter(TurkishLowerCaser).build(),
        "snowball" => base
            .filter(TurkishLowerCaser)
            .filter(SnowballTurkish)
            .build(),
        "oz" => base
            .filter(TurkishLowerCaser)
            .filter(OzStemmer::new())
            .build(),
        "oz-aggressive" => base
            .filter(TurkishLowerCaser)
            .filter(OzStemmer::aggressive())
            .build(),
        other => panic!("unknown analyzer {other:?}; expected one of {CONFIGS:?}"),
    }
}

struct Args {
    corpus: PathBuf,
    queries: PathBuf,
    qrels: PathBuf,
    out: PathBuf,
    depth: usize,
    configs: Vec<String>,
}

fn parse_args() -> Args {
    let mut corpus = None;
    let mut queries = None;
    let mut qrels = None;
    let mut out = None;
    let mut depth = 100;
    let mut configs: Vec<String> = CONFIGS.iter().map(|c| c.to_string()).collect();
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .unwrap_or_else(|| panic!("{flag} needs a value"))
        };
        match flag.as_str() {
            "--corpus" => corpus = Some(PathBuf::from(value())),
            "--queries" => queries = Some(PathBuf::from(value())),
            "--qrels" => qrels = Some(PathBuf::from(value())),
            "--out" => out = Some(PathBuf::from(value())),
            "--depth" => depth = value().parse().expect("--depth takes a number"),
            "--configs" => configs = value().split(',').map(|c| c.to_string()).collect(),
            other => panic!("unknown flag {other:?}"),
        }
    }
    Args {
        corpus: corpus.expect("--corpus is required"),
        queries: queries.expect("--queries is required"),
        qrels: qrels.expect("--qrels is required"),
        out: out.expect("--out is required"),
        depth,
        configs,
    }
}

/// Reads an id that BEIR files store either as a string or as a number.
fn id_of(value: &Json, key: &str) -> String {
    match &value[key] {
        Json::String(s) => s.clone(),
        Json::Number(n) => n.to_string(),
        other => panic!("field {key:?} is not a string or number: {other}"),
    }
}

fn read_jsonl(path: &Path) -> Vec<Json> {
    let file = File::open(path).unwrap_or_else(|e| panic!("cannot open {}: {e}", path.display()));
    BufReader::new(file)
        .lines()
        .map(|line| line.expect("read error"))
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(&line).expect("bad JSON line"))
        .collect()
}

/// Query ids with at least one relevant document. Accepts BEIR JSONL or TSV qrels.
fn labelled_queries(path: &Path) -> BTreeSet<String> {
    let is_tsv = path.extension().is_some_and(|e| e == "tsv");
    let mut ids = BTreeSet::new();
    if is_tsv {
        let file = File::open(path).expect("cannot open qrels");
        for line in BufReader::new(file).lines().skip(1) {
            let line = line.expect("read error");
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() >= 3 && cols[2].trim().parse::<i64>().unwrap_or(0) > 0 {
                ids.insert(cols[0].to_string());
            }
        }
    } else {
        for row in read_jsonl(path) {
            if row["score"].as_i64().unwrap_or(0) > 0 {
                ids.insert(id_of(&row, "query-id"));
            }
        }
    }
    ids
}

fn main() -> tantivy::Result<()> {
    let args = parse_args();
    std::fs::create_dir_all(&args.out)?;

    let corpus = read_jsonl(&args.corpus);
    let doc_ids: Vec<String> = corpus.iter().map(|d| id_of(d, "_id")).collect();
    let doc_texts: Vec<String> = corpus
        .iter()
        .map(|d| {
            let title = d["title"].as_str().unwrap_or("");
            let text = d["text"].as_str().unwrap_or("");
            if title.is_empty() {
                text.to_string()
            } else {
                format!("{title}\n{text}")
            }
        })
        .collect();
    drop(corpus);

    let labelled = labelled_queries(&args.qrels);
    let queries: Vec<(String, String)> = read_jsonl(&args.queries)
        .iter()
        .map(|q| {
            (
                id_of(q, "_id"),
                q["text"].as_str().unwrap_or("").to_string(),
            )
        })
        .filter(|(id, _)| labelled.contains(id))
        .collect();
    eprintln!(
        "corpus: {} documents; queries with labels: {} (of {} labelled ids)",
        doc_ids.len(),
        queries.len(),
        labelled.len()
    );

    for config in &args.configs {
        let started = Instant::now();
        let mut builder = Schema::builder();
        let row = builder.add_u64_field("row", FAST);
        let body = builder.add_text_field(
            "body",
            TextOptions::default().set_indexing_options(
                TextFieldIndexing::default()
                    .set_tokenizer(ANALYZER)
                    .set_index_option(IndexRecordOption::WithFreqs),
            ),
        );
        let index = Index::create_in_ram(builder.build());
        index.tokenizers().register(ANALYZER, analyzer(config));

        // One thread and a large budget give one segment, so the term count is exact.
        let mut writer: IndexWriter = index.writer_with_num_threads(1, 1_000_000_000)?;
        for (i, text) in doc_texts.iter().enumerate() {
            writer.add_document(doc!(row => i as u64, body => text.as_str()))?;
        }
        writer.commit()?;
        let index_secs = started.elapsed().as_secs_f64();

        let searcher = index.reader()?.searcher();
        let segments = searcher.segment_readers();
        assert_eq!(
            segments.len(),
            1,
            "expected one segment, so the term count is exact"
        );
        let terms: usize = segments
            .iter()
            .map(|s| s.inverted_index(body).map(|ii| ii.terms().num_terms()))
            .sum::<tantivy::Result<usize>>()?;
        let rows: Vec<_> = segments
            .iter()
            .map(|s| s.fast_fields().u64("row"))
            .collect::<tantivy::Result<_>>()?;

        let mut query_analyzer = analyzer(config);
        let run_path = args.out.join(format!("{config}.run"));
        let mut run = BufWriter::new(File::create(&run_path)?);
        let mut empty = 0usize;
        let search_started = Instant::now();
        for (qid, text) in &queries {
            let mut clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
            let mut stream = query_analyzer.token_stream(text);
            while let Some(token) = stream.next() {
                let term = Term::from_field_text(body, &token.text);
                clauses.push((
                    Occur::Should,
                    Box::new(TermQuery::new(term, IndexRecordOption::WithFreqs)),
                ));
            }
            if clauses.is_empty() {
                empty += 1;
                continue;
            }
            let query = BooleanQuery::new(clauses);
            let hits =
                searcher.search(&query, &TopDocs::with_limit(args.depth).order_by_score())?;
            for (rank, (score, address)) in hits.iter().enumerate() {
                let i = rows[address.segment_ord as usize]
                    .first(address.doc_id)
                    .expect("every document has a row") as usize;
                writeln!(
                    run,
                    "{qid} Q0 {} {} {score:.6} {config}",
                    doc_ids[i],
                    rank + 1
                )?;
            }
        }
        run.flush()?;
        eprintln!(
            "{config:>14}: {} segment(s), {terms} distinct terms, index {index_secs:.1} s, \
             search {:.1} s, {empty} queries without tokens -> {}",
            segments.len(),
            search_started.elapsed().as_secs_f64(),
            run_path.display()
        );
    }
    Ok(())
}

/// Snowball Turkish from `rust-stemmers`, as a Tantivy token filter.
#[derive(Clone)]
struct SnowballTurkish;

impl TokenFilter for SnowballTurkish {
    type Tokenizer<T: Tokenizer> = SnowballFilter<T>;

    fn transform<T: Tokenizer>(self, tokenizer: T) -> SnowballFilter<T> {
        SnowballFilter { inner: tokenizer }
    }
}

#[derive(Clone)]
struct SnowballFilter<T> {
    inner: T,
}

impl<T: Tokenizer> Tokenizer for SnowballFilter<T> {
    type TokenStream<'a> = SnowballStream<T::TokenStream<'a>>;

    fn token_stream<'a>(&'a mut self, text: &'a str) -> Self::TokenStream<'a> {
        SnowballStream {
            tail: self.inner.token_stream(text),
            stemmer: rust_stemmers::Stemmer::create(rust_stemmers::Algorithm::Turkish),
        }
    }
}

struct SnowballStream<T> {
    tail: T,
    stemmer: rust_stemmers::Stemmer,
}

impl<T: TokenStream> TokenStream for SnowballStream<T> {
    fn advance(&mut self) -> bool {
        if !self.tail.advance() {
            return false;
        }
        let token = self.tail.token_mut();
        token.text = self.stemmer.stem(&token.text).into_owned();
        true
    }

    fn token(&self) -> &Token {
        self.tail.token()
    }

    fn token_mut(&mut self) -> &mut Token {
        self.tail.token_mut()
    }
}
