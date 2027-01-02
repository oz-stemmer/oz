# Suffix tables

The stemmer's suffixes live here, in TOML files. This is the only copy: when
the engine is built, a build script reads these files and turns them into Rust
code. Nothing is read at run time, so the table costs nothing to load.

You can add or change a suffix here without touching Rust. The folder sits
inside the `oz-core` crate so that it is packaged and published with it.

## Files

| File | What it holds |
|---|---|
| `index.toml` | The list of suffix files, in the order the engine reads them |
| `noun-inflection.toml` | Plural, possessive and case endings (`ev+ler`, `ev+de`) |
| `nominal-verb.toml` | Copula endings on nouns (`öğretmen+im`, `evde+yiz`) |
| `derivational.toml` | Suffixes that make a new noun or adjective (`göz+lük`, `tuz+suz`) |
| `verb-inflection.toml` | Tense and person endings, and the voice suffixes (`gel+iyor`, `yap+tır`) |
| `late-entries.toml` | Participles, converbs, modal and copula forms and a few noun endings, read last so they lose every tie (`ol+duğ+u`, `yap+abil+ir`) |
| `irregular-forms.toml` | Whole words whose lemma the suffix rules cannot reach (`bana` → `ben`); see [Irregular forms](#irregular-forms) |

To add a new suffix file, put its name in `files` in `index.toml`; a file of
irregular forms goes in `exceptions`. The build stops with a message if a
`.toml` file in this folder is not listed in one of them.

## One entry

```toml
[[suffix]]
label   = "Plural"
class   = "NounInflection"
surface = "lAr"
forms   = ["ler", "lar"]
harmony = "MatchBackness"
buffer  = "None"
min_stem_syllables = 1
```

| Key | Needed? | What it means |
|---|---|---|
| `label` | yes | The name shown in the analysis of a word. Two entries may have the same label. |
| `class` | yes | `NounInflection`, `VerbInflection`, `NominalVerb` or `Derivational`. Kept in the table; the matcher does not use it today. |
| `forms` | yes | Every spelling of the suffix as it appears at the end of a word, in lower case. The order inside the list does not change any result. |
| `harmony` | yes | `MatchBackness`: the first vowel of the form must be a front vowel (e i ö ü) after a front vowel and a back vowel (a ı o u) after a back vowel. `MatchBacknessRounded`: the same, and the last vowel before the suffix must be rounded (o ö u ü). `Any`: no check. A form with no vowel (`m`, `n`, `k`) is never checked. |
| `buffer` | no, default `None` | `None`, `Y`, `N` or `S`: the letter that joins the suffix to a stem ending in a vowel (`araba+y+a`). Kept in the table; the matcher does not use it today. |
| `min_stem_syllables` | no, default `1` | What is left of the word must still have at least this many vowels. |
| `surface` | no | A short way of writing the suffix for people, with the letters below. The engine ignores it. |
| `enabled` | no, default `true` | `false` keeps the entry in the file but leaves it out of the engine. The comment above each such entry says why. |

Letters used in `surface`:

| Letter | Stands for |
|---|---|
| `A` | a / e |
| `I` | ı / i / u / ü |
| `U` | u / ü |
| `D` | d / t |
| `C` | c / ç |
| `(y)` | a `y` that appears only after a vowel |

## How the engine uses the table

For each word, the engine tries every form of every entry that is turned on.
A form counts when:

1. the word ends with it and something is left in front of it,
2. what is left has at least `min_stem_syllables` vowels,
3. the harmony check above passes, and
4. the form suits the sound at the end of what is left (`src/allomorph.rs`):
   a high suffix vowel (ı i u ü) matches the roundness of the stem's last
   vowel, and the form is the one Turkish uses after that sound (`-la` only
   after a consonant, `-ta` only after a voiceless consonant, and so on).

With the built-in root list (the default), the engine first removes forms
that count, layer by layer, until what is left is a word in the list, and
keeps that word. Only a word with no known root goes on to the rules below.

The rules alone add one more check: the short person endings `-m`, `-n` and
`-k` count only after the past `-DI` or the conditional `-sA` (`geldi+m`,
`gelse+n`). The root-list search does not use this check, because it needs
`-m` and `-n` after a vowel for possession (`araba+m`, `araba+n`).

The longest form that counts is removed. If two entries both count with forms
of the same length, the entry read first gives its label. Files are read in
the order of `index.toml`, and entries in the order they appear in each file.
So order matters only for entries that share a form, for example `Poss3sg` and
`Acc` both have `i`, and `Poss3sg` is read first.

By default the rules remove one suffix. With `--aggressive` they repeat up to
eight times, in the order Turkish puts suffixes (`src/order.rs`). After the last step, the final consonant of the stem goes back to
its dictionary form (`kitab` becomes `kitap`); that rule is in the Rust code,
not in these files.

## Irregular forms

`irregular-forms.toml` lists whole words with their lemma. A word found there
gives that lemma at once, before any suffix is removed, in both modes and with
or without the root list. It is for the few very frequent words that change
their stem in a way the suffix rules do not model: the pronominal n of `o`,
`bu`, `şu` and `kendi` (`onu`, `bunlar`, `kendine`), the dative of `ben` and
`sen` (`bana`, `sana`), the i of `de-` and `ye-` before y (`diyor`, `yiyor`)
and the question particle (`mısın`, `muydu`).

```toml
[[exception]]
lemma = "ben"
note  = "the vowel changes in the dative"
forms = ["bana"]
```

| Key | Needed? | What it means |
|---|---|---|
| `lemma` | yes | The stem to give, in lower case. It may not have more letters than any of its forms. |
| `forms` | yes | The whole words, in lower case. A form may be listed only once in all the files. |
| `note` | no | A short reason for people. The engine ignores it. |

The engine searches the list with a binary search, so its size costs almost
nothing. Add a form only when it has one reading in ordinary text: `diye` is
also a word of its own and is left out, and so is `yiyecek` ("food").

## What the reader accepts

The build script has its own small reader for these files instead of a full
TOML library. It accepts:

- `[[suffix]]` headers, or `[[exception]]` in a file of irregular forms (in
  `index.toml`, only `files = [...]` and `exceptions = [...]`),
- one `key = value` per line,
- values that are strings in double or single quotes, whole numbers,
  `true` or `false`, or lists of strings (a list may run over several lines
  and may end with a comma),
- comments that start with `#`.

Anything else stops the build with the file name and line number: other kinds
of headers, dotted or quoted keys, decimal numbers, dates, multi-line strings,
an unknown key, a key given twice, an unknown `class`, `harmony` or `buffer`
value, a form with capital letters or spaces, or a form listed twice in one
entry.

## Adding a suffix

1. Add an entry to the right file, or turn on an entry with `enabled = false`.
2. Add at least two test words to `data/test-corpus/ground-truth.tsv`.
3. From the top folder of the repository, build and measure the accuracy
   before and after your change:

   ```bash
   cargo build --release -p oz-cli
   python3 scripts/eval_accuracy.py --corpus data/test-corpus/ground-truth.tsv \
       --stemmer target/release/oz --threshold 0.90
   ```

A new suffix also cuts words that only happen to end in the same letters, so a
suffix that looks right can still lower the accuracy.
