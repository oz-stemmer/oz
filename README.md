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

### On new text (held-out test)

Test set: 17,895 different words from real sentences, taken from the test part of eight
Universal Dependencies Turkish treebanks (release 2.19). People wrote down the dictionary form
of every word. Nobody looked at these words while writing the rules.
[`data/heldout/README.md`](data/heldout/README.md) gives the sources, the rules and the licence.

| Stemmer | Correct dictionary form | 95% interval | Search view: precision | Search view: recall |
|---|---|---|---|---|
| Word returned unchanged | 4,044 of 17,895 (22.6%) | 22.0% to 23.2% | none joined | 0.0% |
| Snowball Turkish (`snowballstemmer` 3.2.1) | 9,080 of 17,895 (50.7%) | 50.0% to 51.5% | 79.2% | 15.2% |
| **Öz, default mode** | **6,068 of 17,895 (33.9%)** | 33.2% to 34.6% | 68.1% | 5.7% |
| Öz, `--aggressive` | 6,091 of 17,895 (34.0%) | 33.3% to 34.7% | 34.2% | 48.8% |

- **On new text Öz is well behind Snowball.** It gets 33.9% against Snowball's 50.7%, which is
  16.8 points lower (95% interval 16.0 to 17.7). The 71.1% above does not carry over.
- **The default mode stops too early.** It removes one ending, but most words in real text carry
  more than one. It leaves endings on 8,072 words (45%).
- **`--aggressive` goes too far.** It cuts into the root of 6,167 words (34%).
- **Both modes cut words that need no change.** 2,538 words that are already in dictionary form
  lose letters (2,599 with `--aggressive`): `çok` becomes `ço`, `iyi` becomes `i`, `en` becomes
  `e`, `kadar` becomes `kat`. Returning the word unchanged is right for 96.6% of adverbs and
  67.2% of adjectives; Öz gets 22.7% and 36.2%.
- **Verbs are hard for all of them.** Öz gets 22.0% of verbs right (32.5% with `--aggressive`),
  Snowball 14.5%.
- **Search view.** This asks whether forms of the same word get the same stem (recall) and
  whether words that get the same stem really belong together (precision), over every pair of
  words. Snowball and Öz's default mode join few forms (recall 15.2% and 5.7%), and most of
  what they join belongs together. `--aggressive` joins many more (48.8%), but only about a third
  of the pairs it joins are right (34.2%).
- **The answers in the set have some errors.** A hand check of 100 words found 6 wrong lemmas, so
  no stemmer can reach 100%.
- CI runs this test on every pull request and shows the numbers in the job summary. It does not
  block a merge.

Reproduce (the download is about 6 MB):

```bash
python3 scripts/fetch_heldout.py
pip install snowballstemmer==3.2.1
cargo build --release -p oz-cli
python3 scripts/eval_heldout.py --stemmer target/release/oz --json heldout-results.json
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
2. Raise the held-out score: the default mode leaves most endings in place, `--aggressive` cuts
   into roots, and both cut words that need no change. Do not tune the rules on the held-out set
   itself.
3. Finish the Python binding.

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to add a test word.

## License

Apache 2.0, see [LICENSE](LICENSE).
