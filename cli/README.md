# oz-cli

The `oz` command finds the stem of Turkish words. It reads one word per line and prints one stem
per line.

```bash
cargo install oz-cli

echo "evler" | oz                      # ev
echo "kitaplardan" | oz                # kitaplar
echo "kitaplardan" | oz --aggressive   # kitap
echo "evler" | oz --json
# {"input":"evler","stem":"ev","confidence":0.595}
```

The default mode removes one suffix. `--aggressive` removes up to eight. The confidence is a simple
rule based on the number of suffixes and syllables, not a measured probability.

**Status: early.** There is no word list yet, so words that end like a suffix are cut too far.
See the [project page](https://github.com/oz-stemmer/oz) for accuracy and limits.

To use the stemmer from Rust code, use the [`oz-core`](https://crates.io/crates/oz-core) crate.

License: Apache 2.0.
