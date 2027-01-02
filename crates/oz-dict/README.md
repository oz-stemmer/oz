# oz-dict

The Turkish root word list used by the [Öz stemmer](https://github.com/oz-stemmer/oz). Most
people do not need this crate directly: [`oz-core`](https://crates.io/crates/oz-core) uses it by
default.

The list is compiled into the program when it is built, so there is nothing to load at run time.

- **Default list:** about 82,500 roots made from Google turkish-morphology (Apache 2.0) and
  TRmorph (MIT), and about 650 well-known names from Wikidata (CC0). The sources and the exact
  changes are in `data-open/README.md`.
- **Zemberek list:** about 33,000 roots from the Zemberek-NLP lexicon (Apache 2.0). Set
  `OZ_DICT=zemberek` when you build to use it. See `data/README.md`.

```rust
use oz_dict::{kind, RootDict};

let dict = RootDict::embedded();
assert!(dict.contains("kitap"));
assert_ne!(dict.kinds("gel") & kind::VERB, 0);  // verbs are stored without -mek/-mak
assert_eq!(dict.alternation("şehr"), Some("şehir")); // a stem shape and its root
```

License: Apache 2.0 for the code. The default word list includes data derived from TRmorph (MIT),
so the crate's licence is `Apache-2.0 AND MIT`. If you ship a program with this crate in it,
include the `NOTICE` and `data-open/LICENSE-TRmorph` files.
