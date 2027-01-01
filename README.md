# Öz: a Turkish stemmer in Rust

Öz finds the stem of a Turkish word by removing its suffixes: `evler` gives `ev`. It checks vowel
harmony and restores the final consonant (`kitabı` gives `kitap`, not `kitab`).

**Status: early.** The rule engine and the command-line tool work. There is no dictionary yet, and
no package on PyPI, npm or crates.io. The Node.js module builds from source (see below). The
Python and WASM bindings are open pull requests.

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

## Node.js

The Node.js module in [`bindings/node`](bindings/node) is built with napi-rs. It gives the same
stems as the `oz` command: its tests check all 218 test words in both modes. It is not on npm yet.
The planned package name is `oz-stemmer`, because the `@oz` scope on npm belongs to another user.

Build it from source. You need Rust and Node.js 22 or newer.

```bash
cd bindings/node
npm install
npm run build      # the native module for this computer
npm test
```

```js
const { stem, stemMany } = require("./index.js"); // "oz-stemmer" once installed

stem("evler");                              // "ev"
stem("kitaplardan", { aggressive: true });  // "kitap"
stem("KAPILAR");                            // "kapı" (Turkish casing: I is ı)
stemMany(["evler", "evde"]);                // ["ev", "ev"]
```

TypeScript types come with it. [`bindings/node/README.md`](bindings/node/README.md) lists all
functions.

Speed in million words per second: one million words (the 218 test words repeated), Node.js 24,
median of 5 runs of `npm run bench` on GitHub's CI machines. Every stem is kept in an array.

| Machine | `stem()` in a loop | `stemMany()` | `stem()`, aggressive | `stemMany()`, aggressive |
|---|---|---|---|---|
| Linux x64 (Intel Xeon Platinum 8573C) | 1.05 | 0.97 | 0.58 | 0.60 |
| Linux arm64 | 1.00 | 0.91 | 0.57 | 0.58 |
| Windows x64 (AMD EPYC 7763) | 0.67 | 0.65 | 0.39 | 0.41 |
| Windows arm64 (Cobalt 200) | 1.00 | 0.93 | 0.57 | 0.59 |
| macOS arm64 (Apple M1, virtual, busy) | 0.73 | 0.70 | 0.39 | 0.43 |

`stemMany()` and `stem()` in a loop run at about the same speed. GitHub gives different
processors from run to run, so take these numbers as a rough guide.

## Layout

| Folder | State |
|---|---|
| `crates/oz-core` | The rule engine: suffix table, vowel harmony, consonant changes |
| `cli` | The `oz` command |
| `bindings/node` | The Node.js module (napi-rs); its own Cargo workspace |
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
