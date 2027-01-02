# oz-tantivy: Turkish search for Tantivy

This crate adds Turkish support to [Tantivy](https://github.com/quickwit-oss/tantivy), a search
engine library in Rust. In Tantivy, an *analyzer* is the chain of steps that turns text into the
words the index stores, and a *token filter* is one step in that chain. This crate gives two
token filters and a ready analyzer:

- `TurkishLowerCaser` lowercases with Turkish rules: `I` becomes `ı` and `İ` becomes `i`.
  Tantivy's own lowercaser uses the general Unicode rules. It turns `KADIN` into `kadin`
  instead of `kadın`, and it adds an extra dot character to the `i` of `İzmir`.
- `OzStemmer` replaces each word with its Öz stem. `OzStemmer::new()` uses the default mode and
  `OzStemmer::aggressive()` the aggressive mode.
- `turkish_analyzer(stemmer)` chains Tantivy's simple tokenizer, a filter that drops words of
  40 bytes or more, `TurkishLowerCaser` and the stemmer. `register` adds it to an index under
  two names: `oz_turkish` (default mode) and `oz_turkish_aggressive`.

**For search, use the aggressive mode.** On the larger test set below (WebFAQ), it raised nDCG@10
by 0.083 over no stemming. The default mode raised it by 0.076, Snowball by 0.060.

## Use it

```toml
[dependencies]
oz-tantivy = "0.1"
tantivy = "0.27"
```

```rust
use oz_tantivy::{register, TOKENIZER_NAME_AGGRESSIVE};
use tantivy::schema::{IndexRecordOption, Schema, TextFieldIndexing, TextOptions};
use tantivy::Index;

let mut builder = Schema::builder();
let body = builder.add_text_field(
    "body",
    TextOptions::default().set_indexing_options(
        TextFieldIndexing::default()
            .set_tokenizer(TOKENIZER_NAME_AGGRESSIVE)
            .set_index_option(IndexRecordOption::WithFreqsAndPositions),
    ),
);
let index = Index::create_in_ram(builder.build());
register(index.tokenizers());
```

A small demo indexes six sentences and searches them with Tantivy's default analyzer and with
this one. It shows how the pieces fit; it is not a measurement.

```bash
cargo run -p oz-tantivy --example search
cargo run -p oz-tantivy --example search -- "kitap okumak"
```

Things to know:

- The simple tokenizer splits on every character that is not a letter or a digit. It splits
  `İstanbul'da` into `İstanbul` and `da`.
- Text must use precomposed letters (Unicode NFC), because a combining accent also splits a
  word. `TurkishLowerCaser` itself handles a decomposed `İ` if your tokenizer keeps it in one
  word.
- Öz can still cut a word that is not in its word list and only ends like a suffix. In search,
  such an error matters only when two different words end up with the same stem.

## Does it help search?

Yes. On WebFAQ, a native Turkish test set with 10,000 questions, Snowball raises nDCG@10 by
0.060 over no stemming and aggressive Öz by 0.083. Aggressive Öz is ahead of Snowball by a small
but clear margin: +0.023 (95% interval +0.018 to +0.027).

### How we scored

- **Search method:** BM25, the standard keyword-search scoring, as built into Tantivy 0.27
  (k1 = 1.2, b = 0.75). A query is every word of the question, joined with OR.
- **nDCG@10** shows how high the right answer appears in the first 10 results. It is 1 when the
  right answer is first and 0 when it is not in the first 10.
- **Recall@100** is the share of questions whose right answer is in the first 100 results.
- **Ranges** are 95% intervals. We drew 10,000 random samples of the questions and scored every
  analyzer on the same samples; the range holds the middle 95% of the results. When the range
  of a difference does not include 0, the difference is clear. When it does, the difference is
  too small to tell apart from chance.
- **Checks:** both metrics follow the definitions of `trec_eval`, the standard scoring tool. We
  compared them with `pytrec_eval` on all ten runs; they agree to six decimals. Running the
  WebFAQ benchmark twice, from two different builds, gave byte-identical result files.

### Test sets

| Set | Questions | Documents | Language | Licence |
|---|---|---|---|---|
| [WebFAQ Retrieval](https://huggingface.co/datasets/PaDaS-Lab/webfaq-retrieval), Turkish test split | 10,000 | 144,846 answers | Native Turkish | CC BY 4.0 |
| [Turkish RAG Eval](https://huggingface.co/datasets/RizgarOzan/turkish-rag-eval), passage level | 58 | 2,103 passages | Native Turkish | CC BY-SA 4.0 |

- **WebFAQ** comes from FAQ pages on Turkish websites. Each question has one right answer: the
  answer given on the same page. No person judged the pairs, and a good answer from another
  website counts as wrong.
- **Turkish RAG Eval** has 58 questions that one person wrote. The documents are passages from 54
  Turkish Wikipedia health articles; the right answers come from 27 of them. The questions were
  reworded on purpose, so they share fewer words with the answer. 58 questions is small, so the
  ranges are wide.
- **Sets we did not use.** MIRACL, Mr. TyDi, XOR-TyDi QA and mMARCO have no Turkish. The Turkish
  versions of BEIR and MS MARCO are machine translations, and most of them give their licence
  as "other" or "unknown". The MTEB copy of TurHistQuAD mixes answer strings into its documents
  (the median document has 3 words), so it does not test document search.
- The Öz rules were not tuned on either set.

### The five analyzers

All five use Tantivy's simple tokenizer, drop words of 40 bytes or more, and use no stop words.
They differ only in the steps after that. Snowball is the widely used rule-based stemmer.

| Name in the results | Name in the benchmark | Steps |
|---|---|---|
| No stemming | `none` | Tantivy's lowercaser (Tantivy's default analyzer) |
| Turkish lowercase only | `tr-lower` | `TurkishLowerCaser` |
| Snowball | `snowball` | `TurkishLowerCaser`, then Snowball Turkish (`rust-stemmers` 2.0.0, Snowball 3.2.1) |
| Öz, default | `oz` | `TurkishLowerCaser`, then Öz default mode (`oz-core` with its built-in word list) |
| Öz, aggressive | `oz-aggressive` | `TurkishLowerCaser`, then Öz aggressive mode |

Each document is indexed as its title and text. WebFAQ answers have no titles; RAG Eval passages
have their section path as the title.

### Results: WebFAQ, 10,000 questions

| Analyzer | nDCG@10 | Change from no stemming | Recall@100 | Change from no stemming |
|---|---|---|---|---|
| No stemming | 0.475 [0.467, 0.484] | | 0.820 [0.813, 0.828] | |
| Turkish lowercase only | 0.478 [0.469, 0.486] | +0.002 [+0.001, +0.004] | 0.821 [0.814, 0.829] | +0.001 [−0.001, +0.003] |
| Snowball | 0.535 [0.527, 0.544] | +0.060 [+0.055, +0.065] | 0.880 [0.874, 0.886] | +0.060 [+0.054, +0.066] |
| Öz, default | 0.552 [0.543, 0.560] | +0.076 [+0.071, +0.082] | 0.890 [0.883, 0.896] | +0.069 [+0.063, +0.076] |
| Öz, aggressive | 0.558 [0.549, 0.566] | +0.083 [+0.077, +0.088] | 0.902 [0.896, 0.907] | +0.081 [+0.075, +0.088] |

Aggressive Öz minus Snowball: nDCG@10 +0.023 [+0.018, +0.027], Recall@100 +0.021 [+0.017,
+0.026]. Default Öz minus Snowball: nDCG@10 +0.016 [+0.012, +0.021], Recall@100 +0.009 [+0.005,
+0.014]. All four ranges are above 0.

With the Zemberek word list (`OZ_DICT=zemberek`) the Öz rows were 0.550 and 0.556 for nDCG@10
and 0.887 and 0.896 for Recall@100. The default list minus the Zemberek list: nDCG@10 +0.001
[+0.000, +0.003] in the default mode and +0.002 [+0.000, +0.003] in the aggressive mode.

### Results: Turkish RAG Eval, 58 questions

| Analyzer | nDCG@10 | Change from no stemming | Recall@100 | Change from no stemming |
|---|---|---|---|---|
| No stemming | 0.394 [0.296, 0.496] | | 0.845 [0.741, 0.931] | |
| Turkish lowercase only | 0.393 [0.295, 0.495] | −0.001 [−0.002, +0.000] | 0.845 [0.741, 0.931] | +0.000 [+0.000, +0.000] |
| Snowball | 0.467 [0.359, 0.576] | +0.073 [−0.003, +0.155] | 0.897 [0.810, 0.966] | +0.052 [−0.034, +0.138] |
| Öz, default | 0.528 [0.421, 0.636] | +0.135 [+0.050, +0.225] | 0.914 [0.828, 0.983] | +0.069 [−0.017, +0.172] |
| Öz, aggressive | 0.523 [0.417, 0.629] | +0.129 [+0.046, +0.219] | 0.931 [0.862, 0.983] | +0.086 [+0.000, +0.172] |

Aggressive Öz minus Snowball: nDCG@10 +0.056 [−0.003, +0.118], Recall@100 +0.034 [−0.034,
+0.103]. With only 58 questions the ranges are wide. With the Zemberek word list the Öz rows
were 0.533 and 0.534 for nDCG@10, with the same Recall@100.

### What the numbers say

- **Stemming helps Turkish search.** On WebFAQ, Snowball adds 0.060 to nDCG@10 and Öz adds 0.076
  (default) and 0.083 (aggressive). On the 58 reworded questions, both Öz modes have a clear gain
  in nDCG@10 over no stemming (+0.135 and +0.129); Snowball's gain (+0.073) is not clear.
- **Öz is a little ahead of Snowball.** On WebFAQ the gap is small but clear in both modes. On
  the small set it is larger but less certain.
- **The two Öz modes are close.** The built-in word list lets the default mode remove all the
  endings down to a known word, so it is no longer weak for search. The aggressive mode is still
  a little higher on WebFAQ.
- **Turkish lowercasing alone has a clear but tiny effect on WebFAQ:** +0.002 nDCG@10. It made
  nDCG@10 better for 178 questions and worse for 174. It fixes Turkish words in capitals, such
  as `KREDİ KARTI`. It breaks English words and brand names in capitals: `EXPEDIA` becomes
  `expedıa` and no longer matches `Expedia`.
- **Öz merges more word forms than Snowball.** Distinct words in the WebFAQ index: no stemming
  200,831; Turkish lowercase only 198,740; Snowball 96,791; Öz default 83,944; Öz aggressive
  75,544.

### Limits

- Both sets are question answering: a short question and a short answer. Other kinds of search,
  such as news or product search, may behave differently.
- WebFAQ labels only one answer per question, so its absolute scores are rough and cannot be
  compared with fully judged test sets. The labels come from the web pages, not from any
  analyzer, so the missing labels favour none of them.
- Only BM25 was tested, with one tokenizer. Stop words, apostrophe handling and other
  tokenizers were not tested.
- The numbers hold for `oz-core` with its default word list and the rule changes of January
  2027. A change to the suffix rules or the word list changes them; run the benchmark again
  after one.

### Reproduce

```bash
python3 scripts/retrieval/fetch.py --out target/retrieval   # about 60 MB, checks SHA-256
cargo build --release -p oz-tantivy --example bm25_eval

D=target/retrieval/webfaq-tr
target/release/examples/bm25_eval --corpus $D/corpus.jsonl --queries $D/queries-test.jsonl \
  --qrels $D/qrels-test.jsonl --out target/runs/webfaq-tr
python3 scripts/retrieval/evaluate.py --qrels $D/qrels-test.jsonl --runs target/runs/webfaq-tr

D=target/retrieval/turkish-rag-eval
target/release/examples/bm25_eval --corpus $D/corpus.jsonl --queries $D/queries.jsonl \
  --qrels $D/qrels/test.jsonl --out target/runs/turkish-rag-eval
python3 scripts/retrieval/evaluate.py --qrels $D/qrels/test.jsonl --runs target/runs/turkish-rag-eval
```

`evaluate.py` needs `numpy`.

## License

Apache 2.0. Öz builds in the word list from `oz-dict`, which includes data derived from
TRmorph (MIT). If you ship a program built with it, include the `NOTICE` and
`data-open/LICENSE-TRmorph` files of the `oz-dict` crate.
