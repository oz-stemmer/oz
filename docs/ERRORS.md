# Errors on the project test set

This page sorts every wrong stem that `main` (commit `35b039b`) gives on the 218 word and stem
pairs in `data/test-corpus/ground-truth.tsv`, in both modes. It says which errors come from a
rule bug, which are fixed on this branch, and which need a dictionary.

## Summary

| | Default mode | Aggressive mode |
|---|---|---|
| `main` | 155 of 218 (71.1%) | 119 of 218 (54.6%) |
| This branch | 183 of 218 (83.9%) | 184 of 218 (84.4%) |

The rules were written with this set in view, so these numbers flatter the stemmer. The same
fixes were also measured on a held-out set built from Universal Dependencies treebanks (see
[Held-out check](#held-out-check)).

## Kinds of error

Each error is counted once, under its cause. "Fixed" means the stem is right on this branch.

| Kind of error | Default: errors | Default: fixed | Aggressive: errors | Aggressive: fixed | Examples (word: stem on `main`, right stem) |
|---|---|---|---|---|---|
| Wrong suffix order or precedence | 8 | 8 | 48 | 46 | `trafik`: `trafi`, should stay `trafik` (the 1st person plural `-k` was removed, but `-k` only follows the past `-DI` or the conditional `-sA`). Aggressive `arabalar`: `arap`, should be `araba` (a case ending `-a` was removed from before the plural) |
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
| **Total** | **63** | **29** | **99** | **65** | |

One pair that `main` got right is now wrong in default mode: `arabam` gives `arabam`, not
`araba`. On `main` it came out right by accident: the stemmer took the final `-m` for the
1st person verb ending. That ending only follows `-DI` or `-sA` (rule 1 below), so it no longer
applies here. The proper fix is the 1st person possessive `-m` after a vowel (`araba+m`). It was
tried and dropped, because it cost accuracy on both test sets: words like `kalem`, `adam` and
`akşam` lost their `m`.

So default mode goes from 155 to 155 + 29 - 1 = 183 correct, and aggressive mode from 119 to
119 + 65 = 184.

## What this branch changes

Each rule comes from Turkish grammar. Each has unit tests with words that are **not** in the
218-pair set; the words are listed here.

| # | Rule | Where | Test words outside the 218-pair set |
|---|---|---|---|
| 1 | The short person endings `-m`, `-n`, `-k` follow only the past `-DI` or the conditional `-sA` (`geldim`, `gelsen`, `geldik`), and that `-DI` or `-sA` must itself fit the stem before it by harmony and voicing | `allomorph.rs` | `bebek`, `erkek`, `kalem`, `akşam`, `insan`, `pratik`, `kritik` stay whole; `geldik`, `gelsem` give `gel` |
| 2 | A suffix that starts with a vowel almost never follows a vowel: Turkish adds a buffer letter instead. A few Arabic loans are exceptions (`cami+i`) | `allomorph.rs` | `şiir`, `fiil` stay whole |
| 3 | The buffer letters y, s, n come only after a vowel (`araba+y+a`, `araba+s+ı`, `araba+n+ın`) | `allomorph.rs` | `dersi` gives `ders`, `kursu` gives `kurs` |
| 4 | The instrumental `-lA` without its `y` follows consonants only (`kalem+le`, `araba+y+la`) | `allomorph.rs` | `yola`, `dile`, `bala` give `yol`, `dil`, `bal` |
| 5 | A suffix that starts with d/t or c/ç agrees in voicing with the last sound of the stem (`kitap+ta`, `ev+de`) | `allomorph.rs` | `hayatı`, `devleti`, `millete` give `hayat`, `devlet`, `millet` |
| 6 | Rounding harmony: a high suffix vowel (ı i u ü) matches the stem vowel in roundness as well as backness | `harmony.rs` | `kabul`, `sabun` stay whole; `gözü`, `topu`, `kızı` give `göz`, `top`, `kız` |
| 7 | A one-syllable stem keeps its ğ, because k becomes ğ in longer words. The two common exceptions, `çok` and `gök`, are handled by name | `mutation.rs` | `bağlar`, `çağda`, `yağı`, `sağa` give `bağ`, `çağ`, `yağ`, `sağ`; `çoğu`, `göğe` give `çok`, `gök`; `bıçağı`, `yaprağa` still give `bıçak`, `yaprak` |
| 8 | After n, k becomes g, not ğ, so a stem ending in `eng` goes back to `enk`. Loanwords keep a final ng | `mutation.rs` | `dengi`, `ahengi` give `denk`, `ahenk`; `mitinge`, `holdingi` give `miting`, `holding` |
| 9 | Verbs that end in a vowel take a buffer y: `-yAcAk`, `-yArAk`, `-yIncA`, `-yIcI` added to the table | `suffix.rs` | `başlayacak`, `yürüyecek`, `okuyarak`, `bekleyince`, `dinleyici` give `başla`, `yürü`, `oku`, `bekle`, `dinle` |
| 10 | Before `-Iyor`, a verb loses a final a or e. The rule restores it only for a consonant followed by l, that is the verbs made with `-lA` (`başla` → `başlıyor`). The negative `-mA` shrinks to `-m` there (`gelmiyor`); aggressive mode removes it, unless the verb root itself ends in m | `stemmer.rs` | `başlıyor`, `dinliyor`, `ağlıyor`, `hazırlıyor` give `başla`, `dinle`, `ağla`, `hazırla`; aggressive `gelmiyor`, `anlamıyor`, `beklemiyor` give `gel`, `anla`, `bekle`, and `gömüyor`, `emiyor`, `demiyor` give `göm`, `em`, `de` |
| 11 | Some nouns drop their last vowel before a case or possessive ending that starts with a vowel (`şehir` → `şehri`). A native word cannot end in a consonant followed by a more sonorous r, l, n or m, so the vowel goes back between them | `stemmer.rs` | `fikri`, `ismi`, `nehre`, `metni`, `ömrü` give `fikir`, `isim`, `nehir`, `metin`, `ömür`; `filmi`, `turizmi` still give `film`, `turizm` |
| 12 | The 1st and 2nd person plural possessives `-ImIz`, `-InIz` added to the table | `suffix.rs` | `hepimiz`, `ülkemiz`, `evleriniz` give `hep`, `ülke`, `evler` |
| 13 | Aggressive mode keeps Turkish suffix order: no case ending before the plural, no case or possessive ending on a bare verb, no person ending inside a word. `-dI`, `-mIş`, `-sA` right after a vowel are verb endings, because the copula would be `-ydI`; the copula `-DIr` takes no y and is not affected | `order.rs` | aggressive `odalar`, `kasaya`, `duvarda`, `aradı`, `yakıyor`, `gelmektedir` give `oda`, `kasa`, `duvar`, `ara`, `yak`, `gel` |

Rules 1 to 5 live in `allomorph.rs`, which `suffix::strip_one_where` calls for every candidate
split. The check that `-mIz` and `-nIz` (rule 12) follow only vowels is in the same file.

The suffix table changed in two places (rules 9 and 12). The new forms are in the TOML files in
`crates/oz-core/suffix-tables/`.

### With the built-in root list

The root list answers first, so the rules only see words with no known root. Rules 2 to 6 and
the `-mIz`/`-nIz` check also filter the splits that the root-list search tries. Rule 1 does not:
that search needs `-m` and `-n` after a vowel for possession (`araba+m`, `araba+n`), which rule 1
forbids.

Measured on the held-out test (17,895 words) and on a development set built the same way from
the BOUN development split (5,222 words), words right in the default mode:

| Where rules 2 to 6 apply | Where rule 1 applies | Held-out | Development set |
|---|---|---|---|
| `main` before this branch (root list, none of these rules) | | 13,606 | 3,960 |
| rules only | rules only | 13,693 | 3,975 |
| rules and root-list search | rules and root-list search | 13,111 | 3,792 |
| **rules and root-list search** | **rules only** | **13,751** | **3,998** |

The last row is what this branch does. With `--aggressive` the same rows give 13,530, 13,649,
13,155 and 13,713 on the held-out test.

### Known misses of these rules

- Rule 11 also fires on nouns that end in a vowel after such a pair, because their last vowel
  looks like the dative: `metre`, `hücre`, `şifre`, `tekne` give `metir`, `hücür`, `şifir`,
  `tekin` (on `main`: `metr`, `hücr`, `şifr`, `tekn`, also wrong). Skipping the rule after a bare
  `-a` or `-e` was tried and lowered both test sets.
- Rule 11 never reaches `aklı`, `oğlu`, `gönlü`: the longer `-lI` ("with") wins (`ak+lı`).
- Rule 13 blocks a case ending before `-lAr`, which is right for the plural but not for the 3rd
  person `-lAr`: aggressive `okuldalar` gives `okulda`, `evdeler` gives `evde`.
- Words that are nouns of their own but look like verb forms (`gelir`, `yazar`, `çıkmaz`) still
  need a dictionary: aggressive `yazarlar` gives `yaz`.

## Held-out check

The held-out set has 17,895 unique words (55,739 running words) from the test splits of eight
Universal Dependencies 2.19 Turkish treebanks. It is scored with `scripts/eval_heldout.py` from
pull request #10: a stem is right if it equals the word's lemma in the treebank.

- "Running words" counts every time a word appears in the text, not each different word once.
- The 95% intervals come from that scorer: a bootstrap that resamples whole lemma groups (1,000
  rounds), because the forms of one lemma are not independent. They are wider than a simple
  binomial interval.
- 153 of the words also appear in the 218-pair set; the last column leaves them out.

| | Unique words right | 95% interval | Running words right | Unique words right, without the 153 |
|---|---|---|---|---|
| `main`, default | 6,068 (33.9%) | 32.6% to 35.3% | 45.4% | 5,959 of 17,742 (33.6%) |
| This branch, default | 7,007 (39.2%) | 37.7% to 40.8% | 55.4% | 6,881 of 17,742 (38.8%) |
| `main`, aggressive | 6,091 (34.0%) | 32.1% to 36.4% | 43.2% | 6,011 of 17,742 (33.9%) |
| This branch, aggressive | 10,388 (58.0%) | 56.8% to 59.3% | 65.5% | 10,260 of 17,742 (57.8%) |

For comparison, the same scorer gives 22.6% (running words 49.6%) if every word is left
unchanged. Pull request #10 reports 50.7% (running words 60.2%) for the Snowball Turkish stemmer
on the same set.

The scorer also has a "search view": how often two forms of the same lemma get the same stem
(recall) and how often two words with the same stem share a lemma (precision). In aggressive mode
precision rose from 34.2% to 66.4% and recall fell from 48.8% to 33.8%. Aggressive mode now
joins fewer unrelated words, but also fewer related ones. Default mode: precision 68.1% to 72.9%,
recall 5.7% to 6.5%.

### Each rule on its own

The held-out set was used only to keep or drop a rule, never to find one. Each kept rule was
switched off alone, with all others on; the table shows how much it adds. No kept rule lowers
the held-out score. The last two rows are rules that did lower it and were dropped; they were
measured by switching them on.

| # | Rule | 218 set, default | 218 set, aggressive | Held-out without the 153, default | Held-out without the 153, aggressive |
|---|---|---|---|---|---|
| 1 | Short person endings | +8 | +9 | +3.33 points | +2.28 points |
| 13 | Suffix order (aggressive only) | 0 | +31 | 0 | +10.54 points |
| 5 | Voicing of d/t and c/ç | 0 | 0 | +0.59 points | +1.18 points |
| 12 | Plural possessives | +2 | 0 | +0.38 points | +1.10 points |
| 6 | Rounding harmony | +1 | +1 | +0.26 points | +0.46 points |
| 9 | Buffer y on verbs | +3 | +3 | +0.20 points | +0.46 points |
| 10 | `-lA` verbs before `-Iyor` | +2 | +2 | +0.13 points | +0.32 points |
| 10 | Negative `-m` before `-Iyor` (aggressive only) | 0 | +1 | 0 | +0.65 points |
| 11 | Dropped vowel | +3 | +3 | +0.13 points | +0.35 points |
| 7 | One-syllable stems keep ğ | +6 | +6 | +0.11 points | +0.25 points |
| 4 | Instrumental `-lA` after consonants | +2 | +2 | +0.11 points | +0.14 points |
| 3 | Buffer letters after vowels | 0 | 0 | +0.05 points | +0.07 points |
| 2 | No vowel-initial suffix after a vowel | +1 | +1 | +0.04 points | +0.06 points |
| 8 | `eng` back to `enk` | +1 | +1 | +0.01 points | +0.03 points |
| - | Dropped: possessive `-m` after a vowel (measured when it was tried) | -1 | -1 | -0.30 points | -0.40 points |
| - | Dropped: no vowel restore after a bare `-a`/`-e` (measured when it was tried) | -1 | -1 | -0.02 points | -0.02 points |

The gains overlap, so they do not add up to the total. With every rule switched off, the
stemmer gives exactly the `main` numbers.

## What is left

In default mode 35 pairs are still wrong:

- **Needs a dictionary (25).** The 8 two-valid-splits errors, the 8 loanwords and proper nouns,
  and 9 errors from the missing `-CI`, `-CA` and `-IncI`. Without a word list the stemmer cannot
  tell `köy+e` from `kö+ye`, or know that `kanepe` is a word of its own.
- **One suffix per word in default mode (8).** Default mode removes one suffix by design, so
  `gidiyorum` gives `gidiyor`. Aggressive mode gets these right.
- **The gold label for `okut` (1)** and **`arabam` (1)**, both explained above.

In aggressive mode 34 pairs are still wrong: 13 two-valid-splits errors, 8 loanwords and proper
nouns, 9 missing-suffix errors, `istiyorum` (gives `ist`), `okut`, and two order errors:
`okulun` gives `ok` (`-un` can also be read as a reflexive verb suffix) and `arabam`.

The derivational suffixes `-CI`, `-CA` and the ordinal `-IncI` were not added on purpose. The
218-pair set removes them (`demirci` → `demir`), but the treebank lemmas keep them
(`gazeteci`, `yolcu`, `okuyucu`, `kitaplık` stay whole). Without a dictionary `-CI` would also
break common nouns that end in ç (`ağacı`, `ilacı`, `sonucu`, `amacı`). See the next section. The
[second round](#second-round-error-groups-from-the-tuning-files) uses `-CI` inside the root-list
search only, where the list checks what is left.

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

## Suffixes added after the root list

A study of the suffixes the stemmer did not know proposed 24 additions, in a fixed order (here
`kendi` is part of row 3, so the table has 23 rows). Each was added on its own, in that order, and
measured against the step before it on the BOUN train and dev splits (27,672 different words,
default mode), with the Zemberek list, the default list at the time. Each was then checked again
with today's default list (see [With the default list](#with-the-default-list)). The rule for
keeping one:

- fixed − broken > 2·√(fixed + broken), or an exact sign test when fewer than 10 words changed;
- the changed words were read by hand;
- exceptions taken straight from the grammar, with no word broken, are kept without the count
  test;
- the train and dev splits of Kenet (40,688 words) and Penn (24,496 words) are a cross-check:
  an addition that helps BOUN but hurts them is probably a BOUN habit, not Turkish.

**The held-out set is no longer new.** The study that proposed the list also sorted the errors
on the held-out set and estimated each addition's gain on it. Here the held-out set was only
scored: once when the list was done, once more after the review fixes below, and once after the
switch to today's default list. No rule was changed because of any of these runs. The next round
needs a fresh test set.

"Net" is fixed minus broken. Numbers in brackets are fixed / broken. This first table is with
the Zemberek list.

| # | Addition | BOUN, default | BOUN, aggressive: net | Kenet: net | Penn: net | Kept |
|---|---|---|---|---|---|---|
| 1 | Participle `-DIk` before a vowel (`-DIğ-`: `olduğu`) | +726 (726 / 0) | +767 | +681 | +554 | yes |
| 2 | Ability `-(y)Abil` (`yapabilir`) | +296 (296 / 0) | +319 | +223 (226 / 3) | +274 | yes |
| 3 | Possessive + n + case as one unit (`alanında`), ranked below a plain case ending; `kendi` forms | +278 (297 / 19) | +84 | +276 (332 / 56) | +256 (273 / 17) | yes |
| 4 | Converb `-(y)Ip` (`gelip`) | +216 (216 / 0) | +224 | +331 (333 / 2) | +74 | yes |
| 5 | Future `-(y)AcAğ-` before a vowel (`yapacağı`) | +218 (218 / 0) | +230 | +209 | +277 | yes |
| 6 | Relative `-ki`, only after a locative, a genitive or a time word | +147 (148 / 1) | +149 | +166 (170 / 4) | +185 (190 / 5) | yes |
| 7 | Loanwords that take front-vowel suffixes (`saatte`, `hali`): a mark in the root list | +137 (145 / 8) | +136 | +211 (252 / 41) | +142 (158 / 16) | yes |
| 8 | Copula `-(y)DI` after a vowel (`gibiydi`), with a check that the y is not part of the root (`kolaydı`) | +128 (128 / 0) | +120 | +215 (218 / 3) | +159 (160 / 1) | yes |
| 9 | Participle `-DIk` (`yaptıklarını`) | +50 (50 / 0) | +20 | +51 | +28 (29 / 1) | yes |
| 10 | Participle `-(y)An` (`yöneten`) | +45 (61 / 16) | +26 | +84 (96 / 12) | +40 (49 / 9) | yes |
| 11 | Equative `-CA` (`kolayca`), ranked below | +48 (48 / 0) | +49 | +110 (118 / 8) | +32 (33 / 1) | yes |
| 12 | Plural possessives `-(I)mIz`, `-(I)nIz` | 0: already in the table | | | | tests only |
| 13 | `demek`, `yemek` with i (`diyor`, `yiyen`) | +25 (25 / 0) | +25 | +27 | +13 | yes |
| 14 | Copula `-(y)ken` (`çocukken`) | +26 (26 / 0) | +26 | +35 (36 / 1) | +7 (11 / 4) | yes |
| 15 | Copula `-(y)sA` after a vowel (`hastaysa`) | +26 (26 / 0) | +27 | +21 | +13 | yes |
| 16 | `o`, `bu`, `şu` with n (`onu`, `bunlar`): 48 forms | +21 (21 / 0) | +21 | +20 | +18 | yes |
| 17 | Inability `-(y)AmA`, and `-(y)AmIyor` as one unit (`bulamıyor`) | +56 (78 / 22) | +31 | +85 (116 / 31) | +32 (49 / 17) | yes |
| 18 | Negative `-mIyor` as one unit (`istemiyor`) | +25 (25 / 0) | +25 | +32 | +25 | yes |
| 19 | Question particle `mi` (`musun`, `mıydı`): 47 forms | +17 (17 / 0) | +17 | +20 | +12 | yes |
| 20 | Optative `-(y)AlIm` (`gelelim`) | +11 (11 / 0) | +9 | +10 (13 / 3) | 0 | yes |
| 21 | Copula `-(y)mIş` after a vowel (`rüyaymış`) | +12 (12 / 0) | +10 | +16 (17 / 1) | +2 | yes |
| 22 | Converb `-mAdAn` (`çıkmadan`) | +6 (6 / 0) | +5 | +6 (10 / 4) | −5 (4 / 9) | **no** |
| 23 | `ben`, `sen` (`bana`, `senin`): 14 forms | +3 (3 / 0) | +3 | +5 | +5 | yes |

**Fixes after review**, measured the same way against the step before:

| Fix | BOUN, default | BOUN, aggressive: net | Kenet: net | Penn: net |
|---|---|---|---|---|
| `-(y)AmA` never ends a word: another suffix always follows it, so `kanama` and `oda+m+a` stay nouns. `-(y)AmIyor` keeps its own entry | +6 (6 / 0) | +6 | +10 (11 / 1) | +2 |
| `yiyip` added to the `yemek` forms; `yiyeceğim` and `yiyeceğini` removed, because they are also "my food" and "his food" | +1 (1 / 0) | +1 | 0 (1 / 1) | 0 |
| `-ki` after n only when a high vowel comes before it (not `sanki`); nouns of time take `-ki` (`ayki`, `yılki`); the copula in y after one open syllable only for `o`, `bu`, `şu`, `ne`, `su` (`duydu` is `duy+du`) | +2 (2 / 0) | +2 | +5 (5 / 0) | +3 (3 / 0) |

The last fix first had no nouns of time; that version broke `sezonki` on BOUN and `anki` on
Penn. The irregular forms are now 201, in `crates/oz-core/suffix-tables/irregular-forms.toml`.
They are looked up before any suffix is removed, in both modes, with or without the root list.

**Dropped.** `-mAdAn` passed on BOUN but lost 5 words on Penn. Most of them are nouns in `-mA`
with the ablative (`anlaşmadan`, `araştırmadan`, `sözleşmeden`), which Penn reads as "from the
agreement" and the new unit read as "without agreeing". Adding `-(y)AmAdAn` as well broke
`aşamadan` on BOUN and did not help Penn.

**Variants tried and dropped.** For item 3: letting the rules prefer plain endings over the unit
(−109 on BOUN) and ranking the unit higher on verb-only roots (+3, 4 / 1, below the test). For
item 14: ranking `-(y)ken` below a suffix that fits its root (no change on BOUN). For item 8, the
check that the y belongs to the root was measured alone: 4 / 0 on BOUN (`kolaydı`, `saraydı`,
`şeydi`, `doydukları`), 5 / 0 on Kenet, 3 / 1 on Penn.

### With the default list

The default list is now the open-licence list (Google turkish-morphology, TRmorph and names from
Wikidata; `OZ_DICT=zemberek` gives the Zemberek list). Every item was checked again with it, in a
different way from the first round: in the finished code, each item was switched off alone, and
the BOUN train+dev words were compared with and without it. So each number below is what the
item adds when all the others are there. The keeping rule is the same.

The front-harmony mark of item 7 came from Zemberek. The open list has its own now: both of its
sources mark such a vowel themselves (Google writes `sa{t`, TRmorph `^pA`), and
`scripts/build_dict_open.py` turns that mark into `F`. 546 roots carry it; 466 of them carry it
in the Zemberek list too, which has 538.

| # | Item switched off | BOUN, default: net (fixed / broken) | BOUN, aggressive: net | Kenet: net | Penn: net |
|---|---|---|---|---|---|
| 1 | Participle `-DIk` before a vowel (`-DIğ-`) | +774 (774 / 0) | +780 | +714 | +575 |
| 2 | Ability `-(y)Abil` | +356 (356 / 0) | +366 | +250 (253 / 3) | +356 (357 / 1) |
| 3 | Possessive + n + case as one unit | +242 (250 / 8) | +96 | +246 (283 / 37) | +204 (212 / 8) |
| 3 | `kendi` forms (37) | +4 (4 / 0) | +4 | +4 | +3 |
| 4 | Converb `-(y)Ip` | +220 (220 / 0) | +227 | +331 (333 / 2) | +70 |
| 5 | Future `-(y)AcAğ-` before a vowel | +238 (238 / 0) | +240 | +225 (226 / 1) | +289 |
| 6 | Relative `-ki` | +158 (159 / 1) | +157 | +173 (177 / 4) | +190 (196 / 6) |
| 7 | Front-harmony mark `F` (546 roots in the open list) | +133 (143 / 10) | +134 | +211 (251 / 40) | +137 (153 / 16) |
| 8 | Copula `-(y)DI` after a vowel | +127 (127 / 0) | +112 | +206 | +162 |
| 8 | its check that the y is not part of the root | +2 (2 / 0) | +2 | +1 | +1 (2 / 1) |
| 9 | Participle `-DIk` | +50 (50 / 0) | +17 | +56 | +34 (35 / 1) |
| 10 | Participle `-(y)An` | +35 (59 / 24) | +20 | +67 (80 / 13) | +30 (46 / 16) |
| 11 | Equative `-CA` | +52 (53 / 1) | +51 | +121 (130 / 9) | +29 (32 / 3) |
| 13 | `demek`, `yemek` with i | +26 (26 / 0) | +26 | +27 | +13 |
| 14 | Copula `-(y)ken` | +25 (25 / 0) | +24 | +36 (37 / 1) | +8 (12 / 4) |
| 15 | Copula `-(y)sA` after a vowel | +27 (27 / 0) | +24 | +19 | +12 |
| 16 | `o`, `bu`, `şu` with n | +22 (22 / 0) | +22 | +19 | +18 |
| 17 | Inability `-(y)AmA` and `-(y)AmIyor` | +56 (72 / 16) | +37 | +93 (111 / 18) | +36 (48 / 12) |
| 18 | Negative `-mIyor` | +23 (23 / 0) | +23 | +28 | +21 |
| 19 | Question particle `mi` | +19 (19 / 0) | +19 | +23 | +13 |
| 20 | Optative `-(y)AlIm` | +11 (11 / 0) | +9 | +11 (13 / 2) | 0 |
| 21 | Copula `-(y)mIş` after a vowel | +12 (12 / 0) | +11 | +16 | +2 |
| 23 | `ben`, `sen` | +4 (4 / 0) | +4 | +2 | +2 |
| fix | `-(y)AmA` never ends a word | +6 (6 / 0) | +6 | +11 (12 / 1) | +2 |
| fix | tighter `-ki` and copula-y checks | +2 (2 / 0) | +2 | +5 | +3 |

All items are kept. Four of them change too few words to pass the count test:

- the `kendi` forms and the `ben`, `sen` forms (4 fixed, 0 broken each). They are exceptions
  taken from the grammar, which the rule keeps without the count test;
- the check that the y of a copula belongs to the root (item 8; 2 / 0 on BOUN, 1 / 0 on Kenet,
  2 / 1 on Penn);
- the tighter `-ki` and copula-y checks (2 / 0 on BOUN, 5 / 0 on Kenet, 3 / 0 on Penn).

The last two are not grammar exceptions, so the written rule does not cover them. They are kept
because they only block a reading that the grammar does not allow (`kola+ydı` for `kolaydı`,
`san+ki`), they were measured as part of their item in the first round, and together they fix 15
words and break 1 over the three treebanks.

`-(y)ken` passes on BOUN and Kenet but just fails the count test on Penn (12 fixed, 4 broken:
a net of 8, where more than 8 is needed), and loses 2 running words there. It is kept, as in the
first round, because Penn is only the cross-check and the item does not make Penn worse
overall. `-mAdAn` (item 22) was not tried again. On the 218-pair set only `-CA` changes the count:
without it the default mode gets 198 instead of 199.

The broken words are of the same kinds as with the Zemberek list: derived words that BOUN keeps
whole (`saatli`, `kontrollü`; item 7), passives of verbs in `-a` (`yıkanan` gives `yık`; item
10) and verbs in `-a` before the inability suffix (`bulamayan` gives `bul`; item 17). Nouns in
`-CI` with the genitive that the list does not have are more frequent with the open list
(`futbolcunun` gives `futbolç`; 8 words on BOUN, item 3); with the Zemberek list they showed up on
the held-out set (`oyuncunun` gives `oyunç`).

### Result

| | `main`, default list | With the additions, default list | `main`, Zemberek list | With the additions, Zemberek list |
|---|---|---|---|---|
| BOUN train+dev, default | 21,320 (77.0%) | 23,873 (86.3%) | 20,911 (75.6%) | 23,431 (84.7%) |
| BOUN train+dev, aggressive | 21,225 (76.7%) | 23,532 (85.0%) | 21,059 (76.1%) | 23,387 (84.5%) |
| Kenet train+dev, default | 31,243 (76.8%) | 34,077 (83.8%) | 31,217 (76.7%) | 34,060 (83.7%) |
| Penn train+dev, default | 18,383 (75.0%) | 20,499 (83.7%) | 18,299 (74.7%) | 20,452 (83.5%) |
| 218-pair set, default | 198 (90.8%) | 199 (91.3%) | 196 (89.9%) | 198 (90.8%) |
| 218-pair set, aggressive | 201 (92.2%) | 202 (92.7%) | 200 (91.7%) | 202 (92.7%) |
| Held-out, default | 13,957 (78.0%), 76.7% to 79.2% | 15,356 (85.8%), 84.9% to 86.7% | 13,751 (76.8%), 75.6% to 78.1% | 15,141 (84.6%), 83.7% to 85.5% |
| Held-out, aggressive | 13,826 (77.3%), 76.1% to 78.4% | 15,116 (84.5%), 83.4% to 85.4% | 13,713 (76.6%), 75.4% to 77.9% | 15,004 (83.8%), 82.9% to 84.7% |
| Held-out running words, default / aggressive | 87.1% / 86.4% | 92.8% / 91.8% | 86.6% / 86.1% | 92.2% / 91.4% |

On the held-out set, with the default list, the change is +7.8 points in the default mode (95%
interval +6.8 to +8.8; 1,494 words fixed, 95 broken) and +7.2 with `--aggressive` (+6.2 to
+8.1). With the Zemberek list it is +7.8 (+6.8 to +8.7; 1,482 fixed, 92 broken) and +7.2 (+6.2
to +8.1). The intervals resample whole lemma groups. With the additions, the default list is 1.2
points ahead of the Zemberek list (0.7 to 1.7), and 0.6 with `--aggressive` (0.2 to 1.1). The
first Zemberek-list run, before the review fixes, gave 15,139 and 15,002.

**The rules alone** (no root list: the build without the `dict` feature, and words with no known
root; the choice of list does not matter here) also gain on BOUN train+dev: 9,883 → 12,226 words in the default mode (35.7% → 44.2%;
2,630 fixed, 287 broken) and 15,855 → 17,809 with `--aggressive` (57.3% → 64.4%; 3,014 fixed,
1,060 broken). But they now cut more nouns that only end like a new suffix: `zaman` gives `zam`
and `hemen` gives `hem` (`-(y)An`), `gece` gives `ge` (`-CA`), `erken` gives `er` (`-ken`),
`oyunu` gives `oy` (the possessive unit). With the root list these stay whole. Also, without the
list `istemiyor` gives `ist`: the longer `-(y)AmIyor` wins over `-mIyor`.

### What got worse

- **Speed.** With the default list the command-line tool stems one million words in 2.03 s
  instead of 1.80 s (default mode, about 11% fewer words per second) and in 3.10 s instead of
  2.69 s (aggressive, about 13% fewer). With the Zemberek list: 2.00 s instead of 1.79 s and
  3.08 s instead of 2.68 s. Median of 5, Apple M1, each pair measured in the same session.
- **Size.** The WebAssembly file grew from 344,725 to 355,903 bytes with the default list
  (214,787 to 219,087 after gzip), and from 296,490 to 308,168 with the Zemberek list. The
  release `oz` command grew from 666,528 to 683,120 bytes (default list) and from 600,480 to
  633,584 (Zemberek list).
- **Aggressive mode gains less than the default mode.** With the default list it was 0.7 points
  below the default mode on the held-out set and is now 1.3 points below (Zemberek list: 0.2,
  now 0.8).
- **Words broken on BOUN that were kept as a cost.** With the default list, each item switched
  off alone in the finished code: item 3 breaks 8, item 7 breaks 10 (derived words such as
  `saatli` and `kontrollü` now lose their suffix, which BOUN keeps), item 10 breaks 24 (mostly
  passive verbs whose `-n` after a vowel is not in the table: `atanan` gives `at`, `yıkanan`
  gives `yık`), item 17 breaks 16. With the Zemberek list, added one by one in the first round:
  19, 8, 16 and 22; the review fix of item 17 then gave back 6 of its 22 (`kanama`, `odama`,
  `inceleme`).
- **The 95 held-out words that got worse** with the default list, sorted by a simple script, so
  the groups are rough (the 92 with the Zemberek list fall into the same groups):
  - 38 where the treebank keeps a participle in the lemma (`gittiğim` has the lemma `gittik`);
    the stemmer now gives the verb.
  - 28 where the stem is shorter than the treebank lemma; 12 of them are `-(y)Ip` forms that the
    treebank keeps whole (`bilip`, `yıkayıp`).
  - 20 verbs and nouns in `-a` or `-e` cut to their last consonant (`atamıyoruz` gives `at`, not
    `ata`; `yaramadı` gives `yar`).
  - 9 others. Among them, words in `-CI` with the genitive that are not in the root list
    (`yatırımcının` gives `yatırımç`, `pastacının` gives `pastaç`). They are left for the next
    round, and the second round below fixes them.
- **Not changed here and wrong on `main` too:** `seninki` gives `se` and `beninki` gives `be`
  (the genitive `-nin` after the short root `se` wins over `-in` after `sen`). With today's default
  list `seninki` stays whole and `beninki` gives `benin`.

## Second round: error groups from the tuning files

This round took the error groups left after the suffix additions and fixed the ones that pass the
same rule as above. The rule is checked on the BOUN train and dev files, in the default mode:
fixed − broken must be more than 2·√(fixed + broken). When fewer than 10 words change, a sign
test is used instead: it asks how likely the split of fixed and broken words is by chance. The
train and dev files of Kenet and Penn are a cross-check. Every rule was chosen on these files.
Two candidates were also dropped because they broke a pair of the project's own 218-pair set,
and one known error of that set (`evin`) is fixed by step 5. The held-out set and the fresh set
of pull request #23 were scored at the end, before and after the review fixes; no rule was
changed because of them.

Each step is measured against the one before it, with the default list. The numbers in
parentheses are fixed / broken; "needs" is 2·√(fixed + broken).

| # | Change | BOUN, default | BOUN, aggressive | Kenet | Penn | 218 pairs, default / aggressive |
|---|---|---|---|---|---|---|
| 1 | A `-CI` noun that the list does not have stays whole (`futbolcunun` gives `futbolcu`, not `futbolç`) | +107 (107 / 0), needs 20.7 | +109 (109 / 0) | +269 (274 / 5) | +188 (189 / 1) | 199 / 202 |
| 2 | A passive or reflexive `-n` after a verb that ends in a vowel (`yıkanan` gives `yıka`, not `yık`) | +50 (50 / 0), needs 14.1 | +46 (46 / 0) | +17 (19 / 2) | +20 (20 / 0) | 199 / 202 |
| 3 | The forms of `birbiri` as irregular forms (`birbirine` gives `birbiri`, not `birbir`) | +12 (12 / 0), needs 6.9 | +12 (12 / 0) | +7 (7 / 0) | +3 (3 / 0) | 199 / 202 |
| 4 | Eight words in the list that look like a shorter noun with `-In` give way to it when a suffix follows (`içinde` gives `iç`, `altında` gives `alt`, `evine` gives `ev`) | +38 (38 / 0), needs 12.3 | +38 (38 / 0) | +35 (35 / 0) | +30 (30 / 0) | 199 / 202 |
| 5 | Five of these words give way even on their own (`evin` gives `ev`, `yerin` gives `yer`) | +5 (5 / 0), sign test p = 0.03 | +5 (5 / 0) | +4 (4 / 0) | +4 (4 / 0) | 200 / 203 |
| 6 | Review fix of step 2: the `-n` is not tried after the plural-like ending `-lAr` (`atanlar` gives `at` again) | no change | no change | +1 (1 / 0) | no change | 200 / 203 |

How each works:

1. **`-CI`.** The suffix table already had the agent noun `-CI`, but it was switched off. It is
   now used only inside the root-list search, and it counts as the weaker reading next to a
   suffix that fits the root, so `genci` is still `genç` and `ağacı` is still `ağaç`. When the
   search reaches a root through `-CI`, the stem is the `-CI` noun with the noun suffixes built
   on it (`denizcilik` stays whole), as for a derived word that the list has (`oyuncu`). The
   rules without the list never remove it. The cost: a `-CI` noun with `-lIk` now keeps the
   `-lIk` (`ırkçılık` stays whole; Kenet's lemma is `ırkçı`; 5 words on Kenet), and `yükseltici`
   is read as `yükselti` + `-ci` (Penn's lemma is `yükselt`).
2. **Passive `-n`.** The table has no bare `-n`: it would cut too many words. Instead, a verb stem
   that ends in a vowel and `n`, and is not a word of its own, is also tried without the `n` when
   what is left is a verb. This comes after the aorist and progressive forms, so `dener` is still
   `dene`, not `de`. It is not tried after another voice suffix, so `solunun` is still `sol`, and
   (step 6) not after `-lAr`, so `atanlar` and `bilenler` are read as a participle with the
   plural (`at`, `bil`). The cost left on Kenet: `okunmuş` now gives `oku`.
3. **`birbiri`.** Like `kendi`, it takes an extra `n` before a case ending (`birbiri` + `n` +
   `e`). Kenet and Penn give `birbirleri` as the lemma of the plural forms; BOUN gives `birbiri`.
   All 28 forms go to `birbiri`, and the table of irregular forms now has 229.
4. **Look-alike words.** When another suffix follows `altın`, `aşkın`, `ayın`, `belin`, `evin`,
   `için`, `peşin` or `üstün`, they count as the weaker reading, so the shorter noun wins when
   it is possible. They were picked from the tuning files, where the shorter noun is the usual
   lemma of these forms. On their own they stay whole (`için`, `altın`), and so do forms that
   have no other reading (`altınlar`).
5. **Words that give way on their own.** `ayın`, `evin`, `taşın`, `yerin` and `yükün` go through
   the search like words that are not in the list. In the three tuning files these words on their
   own have the shorter noun as their lemma 108 times out of 109 (once `taşın`).

**Tried and not kept.** The numbers are on BOUN train and dev, default mode, unless marked.

- **`-CA` adverbs kept whole** (`iyice`, `kolayca`): +28 (32 / 4), Kenet +52, Penn +18. But the
  218-pair set takes `arabaca` back to `araba`, and this broke it. The list marks nouns and
  adjectives the same way, so it cannot tell `iyice` (a word of its own) from `organizasyonca`
  (BOUN gives the noun). This needs an adjective mark in the list.
- **`-(y)IcI` nouns kept whole** in the default mode (`seçici`, `koruyucu`): +53 (66 / 13), Kenet
  +19 (50 / 31, needs 18.0), Penn +84. But the 218-pair set wants `okuyucu` to give `oku`, and
  the treebanks disagree on these words.
- **The `-a`/`-e` verb preferred when both readings are verbs.** Before the progressive it fails:
  −17 (7 / 24). It fixes `yarıyor` (`yara`) but breaks `biliyor` (`bile`), `atıyor` (`ata`) and
  `buluyor` (`bula`). Before the aorist it also fails: +4 (8 / 4, needs 6.9). Both readings are
  real Turkish verbs, so the choice needs word frequencies.
- **A list of fixed-form adverbs** from the Zemberek lexicon (Apache 2.0: 1,300 one-word
  adverbs, 245 of them not in the default list, such as `hakkında`, `nedeniyle`, `sayesinde`). It
  was not built. It was estimated by counting which of these words would become right or wrong
  if kept whole: −53 (7 / 60), Kenet +60 (77 / 17), Penn +22 (36 / 14). BOUN splits these forms
  (`hakkında` gives `hak`, `nedeniyle` gives `neden`), so it fails the rule.
- **A review suggestion: no `-CI` after a verb ending.** It changed nothing on BOUN and broke 5
  words on Kenet and Penn (`planlamacılara`), because the `-mA` in `planlama` is read as the
  negative, a verb ending. Not kept.

**Already right with the default list:** `gelen` gives `gel`, `yıllarca` gives `yıl`, `seninki`
stays whole (Kenet's lemma; BOUN gives `sen`) and `oyuncunun` gives `oyuncu` (it is in the list).
`beninki` still gives `benin`.

### Result of the second round

| | `main` | This branch |
|---|---|---|
| BOUN train+dev, default | 23,873 of 27,672 (86.3%) | 24,085 (87.0%) |
| BOUN train+dev, aggressive | 23,532 (85.0%) | 23,742 (85.8%) |
| Kenet train+dev, default | 34,077 of 40,688 (83.8%) | 34,410 (84.6%) |
| Penn train+dev, default | 20,499 of 24,496 (83.7%) | 20,744 (84.7%) |
| 218-pair set, default / aggressive | 199 / 202 | 200 / 203 |
| 218-pair set with the Zemberek list, default / aggressive | 198 / 202 | 199 / 203 |
| Held-out, default | 15,356 of 17,895 (85.8%), 84.9% to 86.7% | 15,463 (86.4%), 85.5% to 87.2% |
| Held-out, aggressive | 15,116 (84.5%), 83.4% to 85.4% | 15,212 (85.0%), 84.0% to 85.9% |
| Held-out running words, default / aggressive | 92.8% / 91.8% | 93.5% / 92.4% |
| Held-out with the Zemberek list, default | 15,141 (84.6%), 83.7% to 85.5% | 15,261 (85.3%), 84.4% to 86.1% |
| Held-out with the Zemberek list, aggressive | 15,004 (83.8%), 82.9% to 84.7% | 15,108 (84.4%), 83.4% to 85.3% |
| Fresh set, default | 4,755 of 5,800 (82.0%), 80.5% to 83.4% | 4,797 (82.7%), 81.3% to 84.0% |
| Fresh set, aggressive | 4,717 (81.3%), 79.9% to 82.7% | 4,752 (81.9%), 80.5% to 83.3% |
| Fresh set running words, default / aggressive | 88.5% / 88.3% | 89.3% / 89.0% |

- **Tuning files.** BOUN: 212 fixed, 0 broken (aggressive 210 / 0). Kenet: 339 / 6. Penn: 246 / 1.
- **Held-out set.** +0.6 points in the default mode (95% interval +0.4 to +0.8; 117 fixed, 10
  broken) and +0.5 with `--aggressive` (+0.3 to +0.8). With the Zemberek list: +0.7 (+0.5 to
  +0.9; 124 fixed, 4 broken) and +0.6 (+0.4 to +0.8). Of the 10 broken words, 6 are forms of
  `birbiri` whose treebank lemma is `birbir` or `birbirleri`, and 2 are forms of `ev` whose
  lemma is `evin`. The intervals allow for the fact that forms of one lemma go together.
- **Fresh set** (totals only): +0.7 points in the default mode (95% interval +0.4 to +1.1; 44
  fixed, 2 broken) and +0.6 with `--aggressive` (+0.3 to +1.0; 37 fixed, 2 broken). Before the
  review fixes it gave 4,796 and 4,751.
- **Speed.** Stemming one million words takes 0.9% more processor cycles in the default mode
  and 1.2% more with `--aggressive`. The number of instructions grows by 0.3% and 0.8%. Each
  figure is the median of 7 runs, branch and `main` in turns. Cycles were counted instead of
  seconds because the machine was busy: in 11 earlier turns, before the review fixes, single
  runs took 3.3 to 6.8 seconds in the default mode. In 11 more turns the median processor time
  was the same for both in the default mode (3.33 seconds). With `--aggressive` it was 5.59
  seconds against 4.98, while the fastest runs were 4.40 against 4.43.
- **Size.** The release `oz` command is 683,120 bytes on both, and 633,584 with the Zemberek
  list. The WebAssembly file grew from 355,903 to 359,416 bytes (219,087 to 220,690 after gzip).

## How to reproduce

```bash
cargo build --release -p oz-cli
python3 scripts/eval_accuracy.py --corpus data/test-corpus/ground-truth.tsv \
  --stemmer target/release/oz --threshold 0.90
```

`eval_accuracy.py` runs default mode only. The aggressive numbers come from running
`target/release/oz --aggressive` on the same words and comparing with the second column.

The held-out numbers use `scripts/fetch_heldout.py` and `scripts/eval_heldout.py` from pull
request #10 (UD 2.19 test splits, not stored in this repository).

The next round is scored on the fresh set, which no earlier work has used; see
[`EVALUATION.md`](EVALUATION.md).
