# Root word list

Öz uses this list to stop removing suffixes once it reaches a known root. With it, `trafik` and
`ankara` stay whole, and `şehre` gives `şehir`.

## Files

| File | Content |
|---|---|
| `roots.tsv` | One root per line: `root<TAB>kinds`, sorted by UTF-8 bytes. 32,758 roots. |
| `alternations.tsv` | `stem shape<TAB>root` for roots whose stem changes before a suffix. 1,170 lines. |

Kinds: `N` noun, adjective or adverb; `V` verb root (the infinitive without -mak/-mek, so
`gelmek` is stored as `gel`); `C` closed class (conjunction, pronoun, number, postposition,
interjection and the like); `P` proper noun. A root can have several kinds (`kap` is `NV`).

One more letter is a mark, not a word class: `F` means the root takes front-vowel suffixes
although its last vowel is back (`saat+te`, `hal+i`, `gol+ü`). 538 roots carry it (`saat` is
`NF`). Zemberek calls this `InverseHarmony`.

The alternations cover three kinds of change: a dropped vowel (`şehr` for `şehir`), a doubled
consonant (`hakk` for `hak`) and a compound without its last suffix (`hanımel` for `hanımeli`).

`build.rs` in this crate turns both files into FSTs (191,172 and 11,129 bytes) when the crate is
built, and they are embedded in the binary, so nothing is loaded at run time. The release `oz`
command grew from 336,160 to 583,888 bytes (Apple M1, measured once).

## Source and licence

- **Project:** Zemberek-NLP, <https://github.com/ahmetaa/zemberek-nlp>
- **Commit:** `62ed4bdf448441e4e4d41309073de860d423db03` (22 December 2026, after release 0.22.0)
- **Folder:** `morphology/src/main/resources/tr/`
- **Licence:** Apache License 2.0, the same as Öz. Copyright 2018 Ahmet A. Akın, Mehmet D. Akın.
  Zemberek has no NOTICE file.

| File used | Lines | SHA-256 |
|---|---|---|
| `master-dictionary.dict` | 29,228 | `7d4d4eaf9e9d1a337f8b75fdac4c7d8fc82ee24aa138af5221f7514ae527a01f` |
| `non-tdk.dict` | 3,545 | `2e77ddb38e15b25fb1f704000803f1c08f21b66b6ff1a5a86e42c182f0c8aee7` |
| `proper.dict` | 2,065 | `94b0974ce96ecf39fabd2ece92de1882c2da8e91c79891bcdc08fc1a63d262cf` |

**Changes made to the Zemberek files** (as Apache 2.0 section 4 asks us to state): only the
headword, its word class and the `InverseHarmony` mark are kept; everything is lowercased with Turkish rules; verb
infinitives are cut to their root; entries with digits, spaces or punctuation, punctuation marks
and abbreviations are dropped; a copy without circumflex is added for words with â, î or û; the
`LastVowelDrop`, `Doubling` and `CompoundP3sg` attributes are turned into `alternations.tsv`.

**Left out on purpose:** `tdk-obsolete.dict` (obsolete words), and the large name lists
`proper-from-corpus.dict`, `person-names.dict` and `locations-tr.dict`. Those lists hold tens of
thousands of names, and many of them are also ordinary words or inflected forms. So `ayşe` is not
in the list.

## Note on the source of the words

- The headword list comes from Zemberek-NLP, which publishes it under the Apache 2.0 licence.
- About 95% of the headwords in Zemberek's main file also appear in the dictionary of the Turkish
  Language Association (TDK). Any full Turkish word list overlaps TDK heavily, because it is the
  reference dictionary of the language.
- Öz keeps only headwords and grammar flags (word class, stem changes). It holds no definitions,
  examples or other dictionary text.
- If a rights holder asks, we will remove or replace the list. Replacing it takes one command and
  a rebuild (see below); no code changes.
- The default list, made only from sources that put an open licence on their word files (Google
  turkish-morphology, TRmorph and Wikidata), is in `../data-open/`. This list is used only when
  Öz is built with `OZ_DICT=zemberek`.

## Rebuild

From Zemberek, checked out at the commit above:

```bash
python3 scripts/build_dict.py \
  --zemberek path/to/zemberek-nlp/morphology/src/main/resources/tr --out crates/oz-dict/data
```

The script prints the number of roots and the SHA-256 of each input file, so you can check them
against the table above.

## Use another word list

```bash
python3 scripts/build_dict.py --source my-roots.txt [--alternations my-shapes.tsv]
cargo build --release -p oz-cli
```

`my-roots.txt` is UTF-8 text with one root per line: `kitap` alone (a noun), or `gel<TAB>V` with
the kinds listed above (`F` only together with a word class, as in `saat<TAB>NF`). Give verbs as roots (`gel`, not `gelmek`). Lines starting with `#` are
skipped. `my-shapes.tsv` is optional, with `şehr<TAB>şehir` lines. Without it, `şehre` gives
`şehr`, not `şehir`. The script overwrites the two files in this folder, and the next build uses
them. A word that is not in the list goes to the rules alone. The tests in this crate check for
common words of the default list, so they fail with a very small list.
