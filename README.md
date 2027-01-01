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
Universal Dependencies Turkish treebanks (release 2.19). The lemma (dictionary form) of every
word was marked by hand; in some treebanks it was converted from an older hand marking. The rules
were not written with these sentences in view. Only 153 of the words (0.9%) also appear in the
project's own set; without them Öz gets 33.6%.
[`data/heldout/README.md`](data/heldout/README.md) gives the sources, the rules and the licence.

| Stemmer | Matches the treebank lemma | 95% interval | Running words | Search view: precision | Search view: recall |
|---|---|---|---|---|---|
| Word returned unchanged | 4,044 of 17,895 (22.6%) | 21.4% to 24.0% | 49.6% | none joined | 0.0% |
| Snowball Turkish (`snowballstemmer` 3.2.1) | 9,080 of 17,895 (50.7%) | 48.5% to 53.3% | 60.2% | 79.2% | 15.2% |
| **Öz, default mode** | **6,068 of 17,895 (33.9%)** | 32.6% to 35.3% | 45.4% | 68.1% | 5.7% |
| Öz, `--aggressive` | 6,091 of 17,895 (34.0%) | 32.1% to 36.4% | 43.2% | 34.2% | 48.8% |

- **How to read it.** "Matches the treebank lemma" counts each different word once. "Running
  words" counts every word of the text, so common words weigh more. The 95% intervals allow for
  the fact that forms of the same lemma go together: they resample whole lemma groups.
- **On new text Öz is well behind Snowball.** It gets 33.9% against Snowball's 50.7%, which is
  16.8 points lower (95% interval 15.4 to 18.5). Snowball is ahead in all eight treebanks, by 10.6
  to 21.6 points. The 71.1% above does not carry over.
- **On running text Öz is no better than leaving words alone.** It gets 45.4% of running words
  right; returning every word unchanged gets 49.6% (difference 4.2 points, 95% interval -0.2 to
  9.3 in favour of leaving words alone).
- **Both modes cut words that need no change.** 2,538 words that are already a lemma lose letters
  (2,599 with `--aggressive`): `çok` becomes `ço`, `iyi` becomes `i`, `en` becomes `e`, `kadar`
  becomes `kat`. Returning the word unchanged is right for 96.6% of adverbs and 67.2% of
  adjectives; Öz gets 22.7% and 36.2%.
- **The default mode stops too early.** It removes one ending, but most words in real text carry
  more than one. Its stem is longer than the lemma for 8,072 words (45%).
- **`--aggressive` goes too far.** Its stem is shorter than the lemma for 6,167 words (34%). Some
  of these only remove a derived ending that the treebank keeps (`satıcı` becomes `sat`); many cut
  into the root (`yardım` becomes `yart`).
- **Verbs are hard for all of them.** Öz gets 22.0% of verbs right (32.5% with `--aggressive`),
  Snowball 14.5%.
- **Search view.** This asks whether forms of the same word get the same stem (recall) and
  whether words that get the same stem really belong together (precision), over every pair of
  words. Snowball and Öz's default mode join few forms (recall 15.2% and 5.7%), and most of what
  they join belongs together. `--aggressive` joins many more (48.8%), but only about a third of
  the pairs it joins are right (34.2%; 63.9% when counted per word instead of per pair).
- **The treebanks are not perfect.** A hand check of 100 words found 6 wrong lemmas, so no
  stemmer can reach 100%. Treebanks also differ on derived words: BOUN keeps `güçlü` whole, Penn
  often gives `güç`.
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
| `crates/oz-core/suffix-tables` | The suffixes as TOML, the only copy. The engine reads them when it is built; the README there explains the format |

## Next steps

1. Add a word list, so that words such as `trafik` and `ankara` stay whole.
2. Raise the held-out score: the default mode leaves most endings in place, `--aggressive` cuts
   into roots, and both cut words that need no change. Do not tune the rules on the held-out set
   itself.
3. Finish the Python binding.

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to add a test word.

## License

Apache 2.0, see [LICENSE](LICENSE).
