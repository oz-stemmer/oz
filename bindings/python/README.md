# oz-stemmer

Python package for [Öz](https://github.com/oz-stemmer/oz), a Turkish stemmer written in Rust.
It finds the stem of a Turkish word by removing its suffixes: `evler` gives `ev`.

**Status: early (version 0.1.0).**

```bash
pip install oz-stemmer
```

It needs Python 3.9 or newer. There are ready-built packages for Linux (x86_64 and aarch64, with
glibc: most distributions, not Alpine), macOS (arm64, x86_64) and Windows (x86_64). Elsewhere pip
builds it from source, which needs Rust.

## Use

```python
import oz_stemmer

oz_stemmer.stem("evler")                           # 'ev'
oz_stemmer.stem("kitaplardan")                     # 'kitap'  (stops at a known root)
oz_stemmer.stem("evliler")                         # 'evli'
oz_stemmer.stem("evliler", aggressive=True)        # 'ev'     (also removes -li)
oz_stemmer.stem_many(["evler", "masada"])          # ['ev', 'masa']

s = oz_stemmer.Stemmer(aggressive=True)
s.stem("kitaplardan")                              # 'kitap'
s.stem_many(["evler", "kitaplardan"])              # ['ev', 'kitap']
s.analyze("evler")
# {'input': 'evler', 'stem': 'ev', 'suffixes': [('ler', 'Plural')], 'confidence': 0.595...}
```

- Words are lower-cased with Turkish rules first: `I` becomes `ı` and `İ` becomes `i`.
- A word without vowels, or longer than 64 bytes in UTF-8, is returned unchanged.
- `stem_many` gives the same answers as `stem` on each word, but is faster, and other Python
  threads can run while it works. A `Stemmer` can be shared by threads and pickled.
- The confidence is a simple rule based on the number of suffixes and syllables, not a measured
  probability.

## Install from source

You need Rust (<https://rustup.rs>) and Python 3.9 or newer.

```bash
git clone https://github.com/oz-stemmer/oz && cd oz
pip install ./bindings/python
python -c "import oz_stemmer; print(oz_stemmer.stem('evler'))"   # ev
```

## Develop

```bash
cd bindings/python
python -m venv .venv && . .venv/bin/activate
pip install "maturin>=1.10,<2" pytest
maturin develop --release
cargo build --release -p oz-cli --manifest-path ../../Cargo.toml   # for the test that compares with the CLI
pytest -q
```

The test that compares the package with the `oz` command-line tool looks for the tool in
`OZ_CLI`, then in `target/release/` at the repository root, and is skipped if it finds neither.

## License

Apache 2.0 for the code. The built-in word list includes data derived from TRmorph (MIT), so the
package's licence is `Apache-2.0 AND MIT`. The `NOTICE`, `LICENSE-TRmorph` and
`THIRD-PARTY-NOTICES.txt` files that come with the package give the details.
