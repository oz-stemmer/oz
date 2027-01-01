# Öz: a Turkish stemmer in Rust

Öz finds the stem of a Turkish word by removing its suffixes: `evler` gives `ev`. It checks vowel
harmony and restores the final consonant (`kitabı` gives `kitap`, not `kitab`).

**Status: early.** The rule engine, a built-in list of about 33,000 Turkish roots and the
command-line tool work. There is no package on PyPI, npm or crates.io. The Python, Node.js and WASM
bindings are open pull requests.

## How well it works

Test set: the 218 word and stem pairs in
[`data/test-corpus/ground-truth.tsv`](data/test-corpus/ground-truth.tsv).

| Stemmer | Correct stems |
|---|---|
| Snowball Turkish (`snowballstemmer` 3.2.1) | 117 of 218 (53.7%) |
| **Öz, default mode** | **195 of 218 (89.4%)** |
| Öz, `--aggressive` | 199 of 218 (91.3%) |

- **The test set is small and belongs to this project.** The rules, and the way the word list is
  used, were written with it in view, so expect lower accuracy on other text.
- **The comparison favours Öz.** The set asks for the dictionary form of a word. Snowball only aims
  to give related words the same stem, which is enough for search.
- **The word list fixed most of the old errors.** `trafik` and `ankara` now stay whole, and
  `şehre` gives `şehir`. Most errors left are suffixes missing from the table (`-CI` in `kitapçı`,
  ordinals like `birinci`) and words with two readings: `sudan` is read as the country and `evin`
  as a rare word in the list, not as `su` and `ev` with a suffix.
- **Speed:** on an Apple M1 (one core, one million words of real Turkish text, output included) the
  command-line tool handles about 285,000 words per second in the default mode and 170,000 with
  `--aggressive`. Looking words up in the list makes it a little under half as fast as the rules
  alone (510,000 and 307,000 in the same run).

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
echo "kitaplardan" | target/release/oz                # kitap
echo "evliler" | target/release/oz                    # evli
echo "evliler" | target/release/oz --aggressive       # ev
echo "evler" | target/release/oz --json
# {"input":"evler","stem":"ev","confidence":0.595}
```

The default mode removes suffixes until it reaches a word in the built-in list, and keeps that word
(`evliler` gives `evli`). `--aggressive` also removes derivational suffixes such as `-li` and `-lik`
while what is left is still in the list (`evli` gives `ev`). A word in the list is never cut by an
inflection: `kapı` stays `kapı`, not `kap`. For a word with no known root the rules work alone: the
default mode removes one suffix, `--aggressive` up to eight. The confidence is a simple rule based
on the number of suffixes and syllables, not a measured probability.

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
| `crates/oz-dict` | The root word list, compiled into the binary; used by default |
| `data/dict` | The word list as text, with its source (Zemberek-NLP, Apache 2.0) and how to rebuild it |
| `crates/oz-ml`, `crates/oz-service`, `wasm` | Placeholders |
| `data/suffix-tables` | The suffixes as TOML. The engine does not read these files yet; its table is in `crates/oz-core/src/suffix.rs` |

## Next steps

1. Test on text that was not used to write the rules.
2. Add word frequencies, so that Öz can choose between two readings (`verdi`, a rare noun in the
   list, or `ver` with the past tense).
3. Finish the Python binding.

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to add a test word.

## License

Apache 2.0, see [LICENSE](LICENSE).
