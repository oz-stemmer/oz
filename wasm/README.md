# oz-stemmer-wasm: the Öz stemmer as WebAssembly

This package is the Öz Turkish stemmer as a WebAssembly file, so it runs in a web page or in
Node.js without a server. It gives the same stems as the `oz` command: the tests check every word
of the test corpus in both modes.

It is on npm as `oz-stemmer-wasm`:

```bash
npm install oz-stemmer-wasm
```

```js
import init, { stem } from "oz-stemmer-wasm";

await init(); // a bundler or a web server must serve oz_wasm_bg.wasm next to the script
stem("kitaplardan"); // "kitap"
```

In Node.js, load the file yourself:

```js
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { initSync, stem } from "oz-stemmer-wasm";

const wasm = createRequire(import.meta.url).resolve("oz-stemmer-wasm/oz_wasm_bg.wasm");
initSync({ module: readFileSync(wasm) });
stem("evler"); // "ev"
```

The rest of this page explains how to build it yourself.

## Build

You need the `wasm32-unknown-unknown` Rust target and
[wasm-pack](https://github.com/wasm-bindgen/wasm-pack/releases) 0.15 or newer.

```bash
rustup target add wasm32-unknown-unknown
wasm-pack build wasm --target web --profile wasm-release
```

The output is in `wasm/pkg/`: `oz_wasm_bg.wasm` (the stemmer), `oz_wasm.js` (the code that loads
it) and `oz_wasm.d.ts` (TypeScript types).

Size of `oz_wasm_bg.wasm`, measured on 2027-01-01 with Rust 1.101, wasm-bindgen 0.2.132 and
wasm-opt 130 (gzip figures from `gzip -9`):

| Build | Bytes | After gzip |
|---|---|---|
| **`--profile wasm-release`, the one to use** (opt-level 3, then `wasm-opt -Os`) | **37,063** | **17,475** |
| The same build with the default root list (about 82,500 roots), all the rule changes and the suffixes in `docs/ERRORS.md`, measured on 2027-01-02 | 355,903 | 219,087 |
| The same build with the Zemberek root list (`OZ_DICT=zemberek`, about 33,000 roots), measured on 2027-01-02 | 308,168 | 188,850 |
| Same, but opt-level `"s"` | 38,943 | 18,456 |
| Same, but opt-level `"z"` | 39,547 | 18,791 |
| Plain `--release`, where wasm-opt cannot run (see below) | 39,969 | 18,449 |

opt-level `"z"` and `"s"` usually make WebAssembly smaller, but here they made it larger, so the
profile keeps the default opt-level 3. The plain release profile strips the file, which removes
the list of WebAssembly features that wasm-opt needs; wasm-opt then stops with "memory.copy
operations require bulk memory operations". The `wasm-release` profile does not strip, and
wasm-opt removes the debug names itself.

The rows other than the two root-list rows were measured before the root list was added. The
root list makes the file about 9 times larger; almost all of it is the list itself.

The JavaScript glue `oz_wasm.js` adds 10,892 bytes (3,039 after gzip). The CI fails if the
`.wasm` file grows past 400,000 bytes, about 12% above today's size, so that growth is a
choice and not an accident.

## Use

Three functions, once `init()` or `initSync()` has loaded the file. `aggressive` may be left out;
it then means `false`.

| Function | Returns |
|---|---|
| `stem(word, aggressive)` | The stem of one word |
| `stemMany(words, aggressive)` | The stems of an array of words, in the same order |
| `version()` | The package version, for example `"0.1.0"` |

The default mode stops at the first word in the built-in root list, like `oz`. Aggressive mode
also removes derivational suffixes such as `-li`, like `oz --aggressive`.

In a web page (serve the files from a web server; most browsers block module and `.wasm`
loads on a page opened from disk):

```js
import init, { stem, stemMany } from "./pkg/oz_wasm.js";

await init(); // loads oz_wasm_bg.wasm from the same folder

stem("kitaplardan");             // "kitap"
stem("evliler");                 // "evli"
stem("evliler", true);           // "ev"
stemMany(["evler", "arabalar"]); // ["ev", "araba"]
```

In Node.js:

```js
import { readFileSync } from "node:fs";
import { initSync, stem } from "./pkg/oz_wasm.js";

initSync({ module: readFileSync(new URL("./pkg/oz_wasm_bg.wasm", import.meta.url)) });
stem("evler"); // "ev"
```

## Test

The tests compare the WebAssembly answers with the `oz` command's answers for every corpus word.

```bash
# 1. The oz command's stems for the corpus
cargo build --release -p oz-cli
python3 scripts/cli_answers.py --stemmer target/release/oz --out target/cli-answers.tsv

# 2. Rust tests inside WebAssembly, run by Node.js
OZ_CLI_ANSWERS="$PWD/target/cli-answers.tsv" wasm-pack test --node wasm

# 3. The built package, called from JavaScript
wasm-pack build wasm --target web --profile wasm-release
node wasm/tests/node_parity.mjs wasm/pkg target/cli-answers.tsv
```

Step 2 calls the Rust functions directly inside WebAssembly. Step 3 goes through the JavaScript
code as well, where words are converted between JavaScript strings and UTF-8. `cargo test` on
its own runs only the small native tests in `src/lib.rs`.

## Demo page

[`docs/demo/index.html`](https://github.com/oz-stemmer/oz/blob/main/docs/demo/index.html) is a
single page with the stemmer inside it. Open it in a browser, type Turkish words or paste a text,
and see each word's stem. It loads nothing from the network, so it also works offline.

The page holds a copy of the built stemmer. After a change to the stemmer, rebuild the page:

```bash
wasm-pack build wasm --target web --profile wasm-release
python3 scripts/build_demo.py
```

Check it in headless Chromium:

```bash
uv run --with playwright python scripts/test_demo.py --answers target/cli-answers.tsv
```

## License

Apache 2.0 for the code. The built-in word list includes data derived from TRmorph (MIT), so
the package's licence is `Apache-2.0 AND MIT`. The `NOTICE`, `LICENSE-TRmorph` and
`THIRD-PARTY-NOTICES.txt` files in the package give the details. If you ship the `.wasm` file,
ship these files with it.
