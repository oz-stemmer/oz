# Öz: a Turkish stemmer in Rust

Öz finds the stem of a Turkish word by removing its suffixes: `evler` gives `ev`. It checks vowel
harmony and restores the final consonant (`kitabı` gives `kitap`, not `kitab`).

**Status: early.** The rule engine and the command-line tool work. There is no dictionary yet, and
no package on PyPI, npm or crates.io. The Python, Node.js and WASM bindings are open pull requests.

## How well it works

Test set: the 218 word and stem pairs in
[`data/test-corpus/ground-truth.tsv`](data/test-corpus/ground-truth.tsv).

| Stemmer | Correct stems |
|---|---|
| Snowball Turkish (`snowballstemmer` 3.2.1) | 117 of 218 (53.7%) |
| **Öz, default mode** | **155 of 218 (71.1%)** |

- **The test set is small and belongs to this project.** The rules were written with it in view, so
  expect lower accuracy on other text.
- **The comparison favours Öz.** The set asks for the dictionary form of a word. Snowball only aims
  to give related words the same stem, which is enough for search.
- **Most errors need a dictionary.** `trafik` becomes `trafi` and `ankara` becomes `ankar`, because
  their endings look like suffixes.
- **Speed:** the command-line tool handles about 0.6 million words per second on an Apple M1
  (one core, one million words, output included).

Reproduce:

```bash
cargo build --release -p oz-cli
python3 scripts/eval_accuracy.py --corpus data/test-corpus/ground-truth.tsv \
  --stemmer target/release/oz --threshold 0.71
```

## Search

[`crates/oz-tantivy`](crates/oz-tantivy) plugs Öz into the Tantivy search engine. We tested it on
the Turkish test split of WebFAQ: 10,000 questions and 144,846 answers from Turkish websites
(CC BY 4.0). The search method is BM25, the standard keyword-search scoring. nDCG@10 shows how
high the right answer appears in the first 10 results (1 is best). Recall@100 is the share of
questions whose right answer is in the first 100.

| Analyzer | nDCG@10 | Recall@100 |
|---|---|---|
| No stemming (Tantivy's default) | 0.475 | 0.820 |
| Snowball Turkish | 0.535 | 0.880 |
| Öz, default mode | 0.489 | 0.828 |
| Öz, aggressive mode | 0.532 | 0.875 |

Aggressive Öz and Snowball score about the same: aggressive Öz minus Snowball is −0.003 nDCG@10
(95% interval −0.008 to +0.002). The default mode helps little, so use the aggressive mode for
search. The crate's README has the method, the intervals and a second, small test set.

## Use it

```bash
git clone https://github.com/oz-stemmer/oz && cd oz
cargo build --release -p oz-cli

echo "evler" | target/release/oz                      # ev
echo "kitaplardan" | target/release/oz                # kitaplar
echo "kitaplardan" | target/release/oz --aggressive   # kitap
echo "evler" | target/release/oz --json
# {"input":"evler","stem":"ev","confidence":0.595}
```

The default mode removes one suffix. `--aggressive` removes up to eight. The confidence is a simple
rule based on the number of suffixes and syllables, not a measured probability.

From Rust:

```rust
use oz_core::Stemmer;

let stemmer = Stemmer::default();
assert_eq!(stemmer.stem("evler"), "ev");
```

## Layout

| Folder | State |
|---|---|
| `crates/oz-core` | The rule engine: suffix table, vowel harmony, consonant changes |
| `cli` | The `oz` command |
| `crates/oz-tantivy` | Tantivy token filters (Turkish lowercasing, Öz stemming) and a search benchmark |
| `crates/oz-dict` | Dictionary lookup; works, but has no word list and is not connected yet |
| `crates/oz-ml`, `crates/oz-service`, `wasm` | Placeholders |
| `data/suffix-tables` | The suffixes as TOML. The engine does not read these files yet; its table is in `crates/oz-core/src/suffix.rs` |

## Next steps

1. Add a word list, so that words such as `trafik` and `ankara` stay whole.
2. Test on text that was not used to write the rules.
3. Finish the Python binding.

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to add a test word.

## License

Apache 2.0, see [LICENSE](LICENSE).
