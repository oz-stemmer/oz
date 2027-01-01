# Öz: a Turkish stemmer in Rust

Öz finds the stem of a Turkish word by removing its suffixes: `evler` gives `ev`. It checks vowel
harmony and restores the final consonant (`kitabı` gives `kitap`, not `kitab`).

**Status: early.** The rule engine, the command-line tool and the Python package work. There is no
dictionary yet, and no package on PyPI, npm or crates.io. The Node.js and WASM bindings are open pull
requests.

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

## Python

The Python package is in [`bindings/python`](bindings/python). It is not on PyPI yet, so install it
from source. You need Rust (<https://rustup.rs>) and Python 3.9 or newer.

```bash
git clone https://github.com/oz-stemmer/oz && cd oz
pip install ./bindings/python
```

```python
import oz_stemmer

oz_stemmer.stem("evler")                          # 'ev'
oz_stemmer.stem("KAPILAR")                        # 'kapı'  (Turkish casing: I becomes ı)
oz_stemmer.stem("kitaplardan", aggressive=True)   # 'kitap'
oz_stemmer.stem_many(["evler", "masada"])         # ['ev', 'masa']

stemmer = oz_stemmer.Stemmer(aggressive=True)     # one instance can be shared by threads
stemmer.stem_many(["evler", "kitaplardan"])       # ['ev', 'kitap']
```

The package gives exactly the same stems as the command-line tool. The tests check this on the test
set, in both modes.

**Speed** on one million words (the test-set words, repeated), Apple M1, one core, Python 3.13,
median of five runs:

| Call | Words per second |
|---|---|
| `stem()` in a loop | 0.83 million |
| `stem_many()` | 0.91 million |
| `stem_many(aggressive=True)` | 0.48 million |

Most of the time goes to the stemming itself, not to Python, so `stem_many` is only about 10% faster
than a loop. It does let other Python threads run while it works. Reproduce with
`python bindings/python/bench/bench_speed.py`.

## Layout

| Folder | State |
|---|---|
| `crates/oz-core` | The rule engine: suffix table, vowel harmony, consonant changes |
| `cli` | The `oz` command |
| `bindings/python` | The Python package `oz-stemmer` (import `oz_stemmer`) |
| `crates/oz-dict` | Dictionary lookup; works, but has no word list and is not connected yet |
| `crates/oz-ml`, `crates/oz-service`, `wasm` | Placeholders |
| `data/suffix-tables` | The suffixes as TOML. The engine does not read these files yet; its table is in `crates/oz-core/src/suffix.rs` |

## Next steps

1. Add a word list, so that words such as `trafik` and `ankara` stay whole.
2. Test on text that was not used to write the rules.
3. Publish the Python package on PyPI.

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to add a test word.

## License

Apache 2.0, see [LICENSE](LICENSE).
