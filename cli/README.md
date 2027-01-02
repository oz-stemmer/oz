# oz-cli

The `oz` command finds the stem of Turkish words. It reads one word per line and prints one stem
per line.

Install it with `cargo install oz-cli`, or download it from the
[releases page](https://github.com/oz-stemmer/oz/releases). Pick the file for your computer:

| File name contains | Computer |
|---|---|
| `x86_64-unknown-linux-musl` | Linux on an Intel or AMD processor |
| `aarch64-unknown-linux-musl` | Linux on an ARM processor |
| `aarch64-apple-darwin` | Mac with an Apple chip |
| `x86_64-apple-darwin` | Mac with an Intel chip |
| `x86_64-pc-windows-msvc` | Windows on an Intel or AMD processor |
| `aarch64-pc-windows-msvc` | Windows on an ARM processor |

The programs are not signed. If a Mac refuses to open a downloaded `oz`, run
`xattr -d com.apple.quarantine oz` once.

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

License: Apache 2.0. The built-in word list includes data derived from TRmorph (MIT); the
`NOTICE` and `LICENSE-TRmorph` files give the details, and `THIRD-PARTY-NOTICES.txt` lists the
code from other projects in the ready-built programs. All three come with the downloads.
