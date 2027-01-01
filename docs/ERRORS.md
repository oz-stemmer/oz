# Errors on the project test set

This page sorts every wrong stem that `main` (commit `35b039b`) gives on the 218 word and stem
pairs in `data/test-corpus/ground-truth.tsv`, in both modes. It says which errors come from a
rule bug, which are fixed on this branch, and which need a dictionary.

## Summary

| | Default mode | Aggressive mode |
|---|---|---|
| `main` | 155 of 218 (71.1%) | 119 of 218 (54.6%) |
| This branch | 182 of 218 (83.5%) | 183 of 218 (83.9%) |

The rules were written with this set in view, so these numbers flatter the stemmer. The same
fixes were also measured on a held-out set built from Universal Dependencies treebanks (see
[Held-out check](#held-out-check)).

## Kinds of error

Each error is counted once, under its cause. "Fixed" means the stem is right on this branch.

| Kind of error | Default: errors | Default: fixed | Aggressive: errors | Aggressive: fixed | Examples (word: stem on `main`, right stem) |
|---|---|---|---|---|---|
| Wrong suffix order or precedence | 8 | 7 | 48 | 45 | `trafik`: `trafi`, should stay `trafik` (the 1st person plural `-k` was removed, but `-k` only follows the past `-DI` or the conditional `-sA`). Aggressive `arabalar`: `arap`, should be `araba` (a case ending `-a` was removed from before the plural) |
| Consonant change (k/ğ, k/g) | 7 | 7 | 7 | 7 | `dağa`: `dak`, should be `dağ` (ğ was turned back into k in a one-syllable word). `rengi`: `reng`, should be `renk` |
| Buffer letters (y, s, n) and suffix forms after vowels | 6 | 6 | 6 | 6 | `okula`: `oku`, should be `okul` (read as `oku+la`, but the instrumental `-la` never follows a vowel). `okuyacak`: `okuy`, should be `oku` (the table had no `-yacak`) |
| Vowel harmony check | 1 | 1 | 1 | 1 | `istanbul`: `istanp`, should stay `istanbul` (`-ul` after `a`: a high suffix vowel must also match the roundness of the stem vowel) |
| Verb forms before `-Iyor` | 2 | 2 | 3 | 2 | `söylüyor`: `söyl`, should be `söyle` (the last vowel of `söyle` drops before `-iyor`). Still wrong: aggressive `istiyorum` gives `ist`, should be `iste` |
| Dropped vowel not put back | 3 | 3 | 3 | 3 | `şehre`: `şehr`, should be `şehir` |
| Suffix missing from the table | 11 | 2 | 9 | 0 | `evimiz`: `evim`, should be `ev` (no `-ImIz`; fixed). Still wrong: `demirci`: `demirç` (no `-CI`), `insanca`: `insanç` (no `-CA`), `birinci`: `birinç` (no ordinal `-IncI`) |
| Default mode removes only one suffix (by design) | 8 | 0 | 0 | 0 | `gidiyorum`: `gidiyor`, should be `git`; `evleri`: `evler`, should be `ev` |
| Needs a dictionary: two valid splits | 8 | 0 | 13 | 0 | `köye`: `kö` (`köy+e` and `kö+ye` are both well formed). `kanadı`: `kana` (`kanat+ı` or `kana+dı`). `okulu`: `oku` (`okul+u` or `oku+lu`). Aggressive `masalar`: `ma` (`ma+sa+lar` would be a verb) |
| Loanword, proper noun or compound that ends like a suffix | 8 | 0 | 8 | 0 | `kanepe`: `kanep`, `ankara`: `ankar`, `ayakkabı`: `ayakkap`, `gecekondu`: `gecekon` |
| Questionable gold label | 1 | 0 | 1 | 0 | `okut`: the gold stem is `oku`, but `okut` is a verb of its own in dictionaries (see [Gold labels to check](#gold-labels-to-check)) |
| **Total** | **63** | **28** | **99** | **64** | |

One pair that `main` got right is now wrong in default mode: `arabam` gives `arabam`, not
`araba`. On `main` it came out right by accident: the stemmer took the final `-m` for the
1st person verb ending. That ending only follows `-DI` or `-sA` (rule 1 below), so it no longer
applies here. The proper fix is the 1st person possessive `-m` after a vowel (`araba+m`). It was
tried and dropped, because it cost accuracy on both test sets: words like `kalem`, `adam` and
`akşam` lost their `m`.

So default mode goes from 155 to 155 + 28 - 1 = 182 correct, and aggressive mode from 119 to
119 + 64 = 183.

## What this branch changes

Each rule comes from Turkish grammar. Each has unit tests with words that are **not** in the
218-pair set; the words are listed here.

| # | Rule | Where | Test words outside the 218-pair set |
|---|---|---|---|
| 1 | The short person endings `-m`, `-n`, `-k` follow only the past `-DI` or the conditional `-sA` (`geldim`, `gelsen`, `geldik`) | `allomorph.rs` | `bebek`, `erkek`, `kalem`, `akşam` stay whole; `geldik`, `gelsem` give `gel` |
| 2 | A suffix that starts with a vowel never follows a vowel (Turkish adds a buffer letter instead) | `allomorph.rs` | `şiir`, `fiil` stay whole |
| 3 | The buffer letters y, s, n stand only between two vowels (`araba+y+a`, `araba+s+ı`, `araba+n+ın`) | `allomorph.rs` | `dersi` gives `ders`, `kursu` gives `kurs` |
| 4 | The instrumental `-lA` without its `y` follows consonants only (`kalem+le`, `araba+y+la`) | `allomorph.rs` | `yola`, `dile`, `bala` give `yol`, `dil`, `bal` |
| 5 | A suffix that starts with d/t or c/ç agrees in voicing with the last sound of the stem (`kitap+ta`, `ev+de`) | `allomorph.rs` | `hayatı`, `devleti`, `millete` give `hayat`, `devlet`, `millet` |
| 6 | Rounding harmony: a high suffix vowel (ı i u ü) matches the stem vowel in roundness as well as backness | `harmony.rs` | `kabul`, `sabun` stay whole; `gözü`, `topu`, `kızı` give `göz`, `top`, `kız` |
| 7 | A one-syllable stem keeps its ğ (k becomes ğ only in longer words) | `mutation.rs` | `bağlar`, `çağda`, `yağı`, `sağa` give `bağ`, `çağ`, `yağ`, `sağ`; `bıçağı`, `yaprağa` still give `bıçak`, `yaprak` |
| 8 | After n, k becomes g, not ğ, so a stem ending in ng goes back to nk | `mutation.rs` | `dengi`, `ahengi` give `denk`, `ahenk` |
| 9 | Verbs that end in a vowel take a buffer y: `-yAcAk`, `-yArAk`, `-yIncA`, `-yIcI` added to the table | `suffix.rs` | `başlayacak`, `yürüyecek`, `okuyarak`, `bekleyince`, `dinleyici` give `başla`, `yürü`, `oku`, `bekle`, `dinle` |
| 10 | Before `-Iyor`, verbs made with `-lA` lose their last vowel (`başla` → `başlıyor`), and the negative `-mA` shrinks to `-m` (`gelmiyor`). The stem gets its vowel back; aggressive mode also removes the `-m` | `stemmer.rs` | `başlıyor`, `dinliyor`, `ağlıyor`, `hazırlıyor` give `başla`, `dinle`, `ağla`, `hazırla`; aggressive `gelmiyor`, `anlamıyor`, `beklemiyor` give `gel`, `anla`, `bekle` |
| 11 | Some nouns drop their last vowel before a vowel-initial suffix (`şehir` → `şehri`). A word cannot end in a consonant followed by a more sonorous r, l, n or m, so the vowel goes back between them | `stemmer.rs` | `fikri`, `ismi`, `nehre`, `metni`, `ömrü` give `fikir`, `isim`, `nehir`, `metin`, `ömür`; `filmi`, `turizmi` still give `film`, `turizm` |
| 12 | The 1st and 2nd person plural possessives `-ImIz`, `-InIz` added to the table | `suffix.rs` | `hepimiz`, `ülkemiz`, `evleriniz` give `hep`, `ülke`, `evler` |
| 13 | Aggressive mode keeps Turkish suffix order: no case ending before the plural, no case or possessive ending on a bare verb, no person ending inside a word, and `-dI`, `-mIş`, `-sA` right after a vowel are verb endings, not the copula (which would be `-ydI`) | `order.rs` | aggressive `odalar`, `kasaya`, `duvarda`, `aradı`, `yakıyor` give `oda`, `kasa`, `duvar`, `ara`, `yak` |

Rules 1 to 5 live in one function, `allomorph::form_fits_stem`, which `suffix::strip_one`
calls for every candidate split.

The suffix table in `crates/oz-core/src/suffix.rs` changed in two places (rules 9 and 12).
The TOML files in `data/suffix-tables/` are not read by the engine yet and were not changed.

## Held-out check

The held-out set has 17,895 unique words (55,739 running words) from the test splits of eight
Universal Dependencies 2.19 Turkish treebanks. It is scored with `scripts/eval_heldout.py` from
pull request #10: a stem is right if it equals the word's lemma in the treebank. 153 of the words
also appear in the 218-pair set; the last column leaves them out.

| | Unique words right | 95% interval | Running words right | Unique words right, without the 153 |
|---|---|---|---|---|
| `main`, default | 6,068 (33.9%) | 32.6% to 35.3% | 45.4% | 5,959 of 17,742 (33.6%) |
| This branch, default | 6,969 (38.9%) | 37.5% to 40.5% | 54.7% | 6,844 of 17,742 (38.6%) |
| `main`, aggressive | 6,091 (34.0%) | 32.1% to 36.4% | 43.2% | 6,011 of 17,742 (33.9%) |
| This branch, aggressive | 10,322 (57.7%) | 56.4% to 59.0% | 64.7% | 10,195 of 17,742 (57.5%) |

For comparison, the same scorer gives 22.6% (running words 49.6%) if every word is left
unchanged. Pull request #10 reports 50.7% (running words 60.2%) for the Snowball Turkish stemmer
on the same set.

The scorer also has a "search view": how often two forms of the same lemma get the same stem
(recall) and how often two words with the same stem share a lemma (precision). In aggressive mode
precision rose from 34.2% to 66.2% and recall fell from 48.8% to 33.1%. Aggressive mode now
joins fewer unrelated words, but also fewer related ones. Default mode: precision 68.1% to 72.8%,
recall 5.7% to 6.5%.

### Each rule on its own

The held-out set was used only to keep or drop a rule, never to find one. Each rule was switched
off alone, with all others on. The table shows how much each rule adds. A rule that lowered the
held-out score would have been dropped; none did.

| # | Rule | 218 set, default | 218 set, aggressive | Held-out without the 153, default | Held-out without the 153, aggressive |
|---|---|---|---|---|---|
| 1 | Short person endings | +7 | +8 | +3.14 points | +2.09 points |
| 13 | Suffix order (aggressive only) | 0 | +31 | 0 | +10.77 points |
| 5 | Voicing of d/t and c/ç | 0 | 0 | +0.52 points | +1.07 points |
| 12 | Plural possessives | +2 | 0 | +0.39 points | +1.10 points |
| 6 | Rounding harmony | +1 | +1 | +0.26 points | +0.45 points |
| 9 | Buffer y on verbs | +3 | +3 | +0.21 points | +0.46 points |
| 10 | `-lA` verbs before `-Iyor` | +2 | +2 | +0.14 points | +0.31 points |
| 10 | Negative `-m` before `-Iyor` (aggressive only) | 0 | +1 | 0 | +0.64 points |
| 11 | Dropped vowel | +3 | +3 | +0.13 points | +0.35 points |
| 4 | Instrumental `-lA` after consonants | +2 | +2 | +0.12 points | +0.13 points |
| 7 | One-syllable stems keep ğ | +6 | +6 | +0.11 points | +0.22 points |
| 3 | Buffer letters between vowels | 0 | 0 | +0.06 points | +0.07 points |
| 2 | No vowel-initial suffix after a vowel | +1 | +1 | +0.05 points | +0.05 points |
| 8 | ng back to nk | +1 | +1 | +0.02 points | +0.03 points |
| - | Dropped: possessive `-m` after a vowel | -1 | -1 | -0.30 points | -0.40 points |

The gains overlap, so they do not add up to the total.

## What is left

- **Needs a dictionary (25 default-mode errors).** The two-valid-splits and loanword rows above,
  and the 9 missing derivation suffixes. Without a word list the stemmer cannot tell `köy+e` from `kö+ye`, or
  know that `kanepe` is a word of its own.
- **One suffix per word in default mode (8 errors).** Default mode removes one suffix by design,
  so `gidiyorum` gives `gidiyor`. Aggressive mode gets these right.
- **Derivational suffixes `-CI`, `-CA` and the ordinal `-IncI` were not added.** The 218-pair set
  removes them (`demirci` → `demir`), but the treebank lemmas keep them (`gazeteci`, `yolcu`,
  `okuyucu`, `kitaplık` stay whole), and without a dictionary `-CI` would also break common
  nouns ending in ç (`ağacı`, `ilacı`, `sonucu`, `amacı`). See the next section.
- **Aggressive mode, three order errors left:** `okulun` gives `ok` (`-un` can also be read as a
  reflexive verb suffix), `arabam` gives `arabam` (see above), `plastik` gives `plasti` (`plasti`
  ends in `-ti`, so `-k` looks like a past-tense person ending).

## Gold labels to check

These rows were not changed here. They should be looked at before the set is used to set goals.

1. **Repeated rows.** `kitabı` appears 3 times, and `eller`, `evi` and `kitaba` twice each. The file
   has 218 rows but 213 different words, so these words count more than once.
2. **Derivation: the set and the treebanks disagree.** The set removes derivational and voice
   suffixes: `kitaplık` → `kitap`, `demirci` → `demir`, `yazıcı` → `yaz`, `okuyucu` → `oku`,
   `okut` → `oku`, `yaptır` → `yap`. Universal Dependencies lemmas keep derivation
   (`kitaplık`, `gazeteci`, `okuyucu` stay whole). Dictionaries list `okutmak`, `yazıcı` and
   `okuyucu` as words of their own. The project should pick one convention; today the 218-pair
   set rewards stripping that the held-out set counts as wrong.
3. **Ordinals.** `birinci` → `bir`, `ikinci` → `iki`, `üçüncü` → `üç`. The treebanks disagree
   with each other (`birinci` is lemmatized as `birinci` 17 times and as `bir` once).
4. **`kanada` → `kanat`.** Written in lower case, `kanada` is most often the country name
   (Kanada), so it is a weak test of t → d.
5. **`okur` → `oku`.** `okur` is also a noun ("reader") with `okur` as its dictionary form.
6. **A note with the wrong direction.** The note for `gidiyor` says "d→t before -iyor"; the change
   is t → d (`git` → `gidiyor`). The stem `git` is right.

## How to reproduce

```bash
cargo build --release -p oz-cli
python3 scripts/eval_accuracy.py --corpus data/test-corpus/ground-truth.tsv \
  --stemmer target/release/oz --threshold 0.71
```

`eval_accuracy.py` runs default mode only. The aggressive numbers come from running
`target/release/oz --aggressive` on the same words and comparing with the second column.

The held-out numbers use `scripts/fetch_heldout.py` and `scripts/eval_heldout.py` from pull
request #10 (UD 2.19 test splits, not stored in this repository).
