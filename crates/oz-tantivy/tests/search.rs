use oz_tantivy::{register, TOKENIZER_NAME, TOKENIZER_NAME_AGGRESSIVE};
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::{
    IndexRecordOption, Schema, TextFieldIndexing, TextOptions, Value, STORED, STRING,
};
use tantivy::{doc, Index, IndexWriter, TantivyDocument};

const DOCS: [(&str, &str); 4] = [
    ("1", "Kitaplarımızı rafa dizdik."),
    ("2", "KADINLAR MATEMATİK YARIŞMASINI KAZANDI"),
    ("3", "İzmir'de hava bugün güneşli."),
    ("4", "Evde kalmak istemedik."),
];

fn search(tokenizer: &str, query: &str) -> Vec<String> {
    let mut builder = Schema::builder();
    let id = builder.add_text_field("id", STRING | STORED);
    let body = builder.add_text_field(
        "body",
        TextOptions::default().set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(tokenizer)
                .set_index_option(IndexRecordOption::WithFreqsAndPositions),
        ),
    );
    let index = Index::create_in_ram(builder.build());
    register(index.tokenizers());

    let mut writer: IndexWriter = index.writer_with_num_threads(1, 15_000_000).unwrap();
    for (doc_id, text) in DOCS {
        writer
            .add_document(doc!(id => doc_id, body => text))
            .unwrap();
    }
    writer.commit().unwrap();

    let searcher = index.reader().unwrap().searcher();
    let parser = QueryParser::for_index(&index, vec![body]);
    let query = parser.parse_query(query).unwrap();
    let hits = searcher
        .search(&query, &TopDocs::with_limit(10).order_by_score())
        .unwrap();
    let mut ids: Vec<String> = hits
        .into_iter()
        .map(|(_, address)| {
            let doc: TantivyDocument = searcher.doc(address).unwrap();
            doc.get_first(id).unwrap().as_str().unwrap().to_string()
        })
        .collect();
    ids.sort();
    ids
}

#[test]
fn inflected_forms_find_each_other() {
    assert_eq!(search(TOKENIZER_NAME_AGGRESSIVE, "kitap"), ["1"]);
    assert_eq!(search(TOKENIZER_NAME, "evler"), ["4"]);
}

#[test]
fn capitals_in_documents_match_lowercase_queries() {
    assert_eq!(search(TOKENIZER_NAME, "kadınlar"), ["2"]);
    assert_eq!(
        search(TOKENIZER_NAME_AGGRESSIVE, "matematik yarışma"),
        ["2"]
    );
    assert_eq!(search(TOKENIZER_NAME, "izmir"), ["3"]);
}

#[test]
fn default_tantivy_analyzer_misses_turkish_capitals() {
    // Tantivy's default analyzer lowercases KADINLAR to "kadinlar" and İzmir to "i̇zmir".
    assert!(search("default", "kadınlar").is_empty());
    assert!(search("default", "izmir").is_empty());
}
