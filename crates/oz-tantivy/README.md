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
by 0.057 over no stemming. The default mode raised it by 0.013.

## Use it

```toml
[dependencies]
oz-tantivy = { git = "https://github.com/oz-stemmer/oz" }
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
- Öz sometimes removes endings that only look like suffixes. At commit `35b039b`, `kadın`
  (woman) becomes `kat`, the same stem as `kat` (floor), in both modes. In search, such an
  error matters only when two different words end up with the same stem.

## Does it help search?

Yes. On WebFAQ, a native Turkish test set with 10,000 questions, aggressive Öz and Snowball
both raise nDCG@10 by about 0.06 over no stemming. We found no clear difference between the
two.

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
| Öz, default | `oz` | `TurkishLowerCaser`, then Öz default mode (`oz-core` at `35b039b`) |
| Öz, aggressive | `oz-aggressive` | `TurkishLowerCaser`, then Öz aggressive mode |

Each document is indexed as its title and text. WebFAQ answers have no titles; RAG Eval passages
have their section path as the title.

### Results: WebFAQ, 10,000 questions

| Analyzer | nDCG@10 | Change from no stemming | Recall@100 | Change from no stemming |
|---|---|---|---|---|
| No stemming | 0.475 [0.467, 0.484] | | 0.820 [0.813, 0.828] | |
| Turkish lowercase only | 0.478 [0.469, 0.486] | +0.002 [+0.001, +0.004] | 0.821 [0.814, 0.829] | +0.001 [−0.001, +0.003] |
| Snowball | 0.535 [0.527, 0.544] | +0.060 [+0.055, +0.065] | 0.880 [0.874, 0.886] | +0.060 [+0.054, +0.066] |
| Öz, default | 0.489 [0.480, 0.497] | +0.013 [+0.009, +0.017] | 0.828 [0.821, 0.836] | +0.008 [+0.003, +0.013] |
| Öz, aggressive | 0.532 [0.524, 0.541] | +0.057 [+0.051, +0.063] | 0.875 [0.868, 0.881] | +0.055 [+0.048, +0.061] |

Aggressive Öz minus Snowball: nDCG@10 −0.003 [−0.008, +0.002], too small to tell apart from
chance. Recall@100 −0.005 [−0.011, +0.000]: the range ends exactly at 0, so this is on the edge.

### Results: Turkish RAG Eval, 58 questions

| Analyzer | nDCG@10 | Change from no stemming | Recall@100 | Change from no stemming |
|---|---|---|---|---|
| No stemming | 0.394 [0.296, 0.496] | | 0.845 [0.741, 0.931] | |
| Turkish lowercase only | 0.393 [0.295, 0.495] | −0.001 [−0.002, +0.000] | 0.845 [0.741, 0.931] | +0.000 [+0.000, +0.000] |
| Snowball | 0.467 [0.359, 0.576] | +0.073 [−0.003, +0.155] | 0.897 [0.810, 0.966] | +0.052 [−0.034, +0.138] |
| Öz, default | 0.438 [0.335, 0.542] | +0.044 [−0.019, +0.111] | 0.914 [0.828, 0.983] | +0.069 [+0.000, +0.155] |
| Öz, aggressive | 0.530 [0.420, 0.637] | +0.136 [+0.049, +0.224] | 0.931 [0.862, 0.983] | +0.086 [+0.000, +0.172] |

Aggressive Öz minus Snowball: nDCG@10 +0.062 [−0.002, +0.128], Recall@100 +0.034 [−0.052,
+0.121]. Both ranges include 0, the first only just.

### What the numbers say

- **Stemming helps Turkish search.** On WebFAQ, Snowball and aggressive Öz each add between
  0.055 and 0.060 to nDCG@10 and to Recall@100. On the 58 reworded questions, only aggressive
  Öz has a clear gain in nDCG@10 over no stemming (+0.136).
- **Aggressive Öz and Snowball score about the same.** Neither set shows a clear difference
  between them.
- **The default Öz mode is weak for search.** It removes only one suffix, so many forms of the
  same word stay apart. It added 0.013 to nDCG@10 on WebFAQ.
- **Turkish lowercasing alone has a clear but tiny effect on WebFAQ:** +0.002 nDCG@10. It made
  nDCG@10 better for 178 questions and worse for 174. It fixes Turkish words in capitals, such
  as `KREDİ KARTI`. It breaks English words and brand names in capitals: `EXPEDIA` becomes
  `expedıa` and no longer matches `Expedia`.
- **Aggressive Öz merges the most word forms.** Distinct words in the WebFAQ index: no stemming
  200,831; Turkish lowercase only 198,740; Snowball 96,791; Öz default 123,614; Öz aggressive
  68,492.

### Limits

- Both sets are question answering: a short question and a short answer. Other kinds of search,
  such as news or product search, may behave differently.
- WebFAQ labels only one answer per question, so its absolute scores are rough and cannot be
  compared with fully judged test sets. The labels come from the web pages, not from any
  analyzer, so the missing labels favour none of them.
- Only BM25 was tested, with one tokenizer. Stop words, apostrophe handling and other
  tokenizers were not tested.
- The numbers hold for `oz-core` at `35b039b`. A change to the suffix rules changes them; run the
  benchmark again after one.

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
