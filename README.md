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
- **Speed:** the command-line tool stems about 1.8 million words per second in default mode and
  1.0 million with `--aggressive`, on one core of an Apple M1 (one million words of Turkish text,
  output written to a file). `cargo bench -p oz-core` measures the library; see
  [`crates/oz-core/benches/stem.rs`](crates/oz-core/benches/stem.rs).

Reproduce:

```bash
cargo build --release -p oz-cli
python3 scripts/eval_accuracy.py --corpus data/test-corpus/ground-truth.tsv \
  --stemmer target/release/oz --threshold 0.71
```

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
