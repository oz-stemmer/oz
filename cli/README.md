# oz-cli

The `oz` command finds the stem of Turkish words. It reads one word per line and prints one stem
per line.

Install it with `cargo install oz-cli`, or download it for Linux, macOS or Windows from the
[releases page](https://github.com/oz-stemmer/oz/releases).

```bash
echo "evler" | oz                      # ev
echo "kitaplardan" | oz                # kitap
echo "evliler" | oz                    # evli
echo "evliler" | oz --aggressive       # ev
echo "evler" | oz --json
# {"input":"evler","stem":"ev","confidence":0.595}
```

The default mode removes suffixes until it reaches a word in the built-in list, and keeps that word.
`--aggressive` also removes derivational suffixes such as `-li` while what is left is still in the
list. A word with no known root goes to the rules alone: one suffix in the default mode, up to
eight with `--aggressive`. The confidence is a simple rule based on the number of suffixes and
syllables, not a measured probability.

**Status: early.** See the [project page](https://github.com/oz-stemmer/oz) for accuracy and
limits.

To use the stemmer from Rust code, use the [`oz-core`](https://crates.io/crates/oz-core) crate.

License: Apache 2.0. The built-in word list keeps the licences of its sources; see the `NOTICE`
file.
