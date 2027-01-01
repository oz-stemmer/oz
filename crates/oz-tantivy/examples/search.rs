//! A small search demo: the same few Turkish sentences, searched with Tantivy's default
//! analyzer and with the Öz analyzer.
//!
//! ```bash
//! cargo run -p oz-tantivy --example search
//! cargo run -p oz-tantivy --example search -- "kitap okumak"
//! ```

use oz_tantivy::{register, TOKENIZER_NAME_AGGRESSIVE};
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::{IndexRecordOption, Schema, TextFieldIndexing, TextOptions, STORED};
use tantivy::{doc, Index, IndexWriter, TantivyDocument};

const SENTENCES: [&str; 6] = [
    "Kitaplarımızı yeni rafa dizdik.",
    "Kütüphaneden aldığım kitabı okudum.",
    "KADINLAR MATEMATİK YARIŞMASINI KAZANDI",
    "İzmir'de hava bugün güneşli.",
    "Çocuklar evde oyun oynuyor.",
    "Yarışmalara katılan öğrencilere ödül verildi.",
];

const QUERIES: [&str; 4] = ["kitap", "kadın yarışma", "izmir", "çocuk oyunları"];

fn main() -> tantivy::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let queries: Vec<String> = if args.is_empty() {
        QUERIES.iter().map(|q| q.to_string()).collect()
    } else {
        vec![args.join(" ")]
    };

    for tokenizer in ["default", TOKENIZER_NAME_AGGRESSIVE] {
        println!("== analyzer: {tokenizer}");
        let (index, body) = build_index(tokenizer)?;
        let searcher = index.reader()?.searcher();
        let mut parser = QueryParser::for_index(&index, vec![body]);
        parser.set_conjunction_by_default();
        for query_text in &queries {
            let query = parser.parse_query(query_text)?;
            let hits = searcher.search(&query, &TopDocs::with_limit(3).order_by_score())?;
            println!("  query {query_text:?}: {} hit(s)", hits.len());
            for (score, address) in hits {
                let doc: TantivyDocument = searcher.doc(address)?;
                let text = doc
                    .get_first(body)
                    .and_then(|v| tantivy::schema::Value::as_str(&v))
                    .unwrap_or("");
                println!("    {score:.3}  {text}");
            }
        }
    }
    Ok(())
}

fn build_index(tokenizer: &str) -> tantivy::Result<(Index, tantivy::schema::Field)> {
    let mut builder = Schema::builder();
    let body = builder.add_text_field(
        "body",
        TextOptions::default().set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(tokenizer)
                .set_index_option(IndexRecordOption::WithFreqsAndPositions),
        ) | STORED,
    );
    let index = Index::create_in_ram(builder.build());
    register(index.tokenizers());
    let mut writer: IndexWriter = index.writer_with_num_threads(1, 15_000_000)?;
    for sentence in SENTENCES {
        writer.add_document(doc!(body => sentence))?;
    }
    writer.commit()?;
    Ok((index, body))
}
