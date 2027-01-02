# Fresh test set

This set gives the headline numbers. Nobody working on Öz had looked at it before it was made,
so no rule, suffix or word list was chosen with it in view. The task is the same as on the
held-out set: given one word, give its dictionary form (the *lemma*).

The data is not stored in this repository. `scripts/fetch_fresh.py` downloads it and builds
`fresh.tsv` here. `scripts/eval_fresh.py` scores the stemmers on it.

**The set is sealed.** It stays useful only while nobody tunes on it. The rules for using it are
at the end of this page and in [`docs/EVALUATION.md`](../../docs/EVALUATION.md).

## Source

The set is the **test** file of UD_Turkish-ULU, a Turkish treebank in the Universal Dependencies
(UD) project, made by Metin Bilgin (Bursa Uludağ University).

**How its lemmas were made is not clear.** The text of its README says twice that the treebank
"is an automatic conversion of the ULU Treebank". Its metadata block says "Lemmas: manual
native", that is, marked by hand. That block was already in the empty first commit of the
treebank (April 2023), before any data, so it may be left over from the template. Some lemmas
in the dev file still carry a piece of a suffix (`yıl dir`, `madde i`), which points to an
automatic step. The only direct evidence of quality is the hand check below: 3 wrong lemmas in
100 words, against 6 in 100 on the held-out set.

| | |
|---|---|
| File | `tr_ulu-ud-test.conllu` |
| Where | the treebank's `dev` branch, commit `b6e35689c24bc85e6e23d9bc19ac4b89d8173098` (9 September 2025) |
| SHA-256 | `e5db92e1447033e75119f3582ab95e201654c258ec7f7c5d093e55d3da43339b` |
| Sentences | 1,480 |
| Words read | 16,998 |
| Words kept | 13,213 |
| Unique words | 5,800, in 2,507 lemma groups; 55 have more than one lemma |

**ULU has never been in a UD release.** It has no release tag, and its `master` branch holds
only the starting commit of 2023. Its README's lines "Data available since: UD v2.12" and
"Initial release" are left over from the template. The data is only on the `dev` branch. The
pinned commit and the hash make sure everyone builds the same set. If the branch is rewritten
one day, the commit may disappear from GitHub and the download will fail with "not found"; a
new source then has to be found.

## Why this treebank

These sources were checked in January 2027:

- **UD 2.19** (November 2026) is the newest UD release. Every treebank of Turkish alone in it
  with an open licence and hand-made lemmas already has its test file in the held-out set. The training
  files of six of them were used to choose the word list.
- **UD_Turkish-IMST** is licensed CC BY-NC-SA 4.0, which forbids commercial use.
- **UD_Turkish-PUD** has lemmas made by a program, not by people (its README says so).
- **UD_Turkish_English-BUTR** (CC BY-SA 4.0, lemmas marked by hand) is mixed Turkish and English
  speech, and its test file is small (35 KB).
- **The dev files of Tourism, Atis and FrameNet** were never read, but they are the same kind
  of text as the training files used for the word list and the test files whose errors were
  read. So they are not new.
- **UniMorph Turkish** (CC BY-SA 3.0) is a table of word forms, not running text. Its verb forms
  were made by a program and its noun forms were taken from Wiktionary without a check. Many of
  its forms are several words long (`küçülüyor olur muyduk`), and it treats passive and
  causative verbs as words of their own, unlike UD. It would measure a different task.
- **UD_Turkish-ULU** is the only Turkish treebank found with an open licence, ordinary Turkish
  text and no earlier use in this project. How its lemmas were made is not clear (see above),
  but a hand check found about as few errors as on the held-out set. It was chosen.

## Checks made when the set was made

Each check was made once, on 2 January 2027.

- **No shared sentences.** No sentence of the ULU test file (compared as lower-case text
  without spaces) is in the eight held-out test files, in the training files of BOUN, Kenet,
  Penn, Tourism, Atis and FrameNet, in the dev files of BOUN, Kenet and Penn, in the three IMST
  files, or in ULU's own training and dev files.
- **Words seen before.** The sentences are new, but most of the words are not. 2,613 of the
  5,800 words are also in the held-out set. 4,389 (about 3 in 4) are in the tuning files: the
  training and dev files of BOUN, Kenet and Penn, and the training files of Tourism, Atis and
  FrameNet. 1,337 words (23.1%) are in neither. 54 words are also in the project's own 218-pair
  set.
- **Errors in the lemmas.** 100 randomly chosen words from ULU's **dev** file were checked by
  hand. The dev file has the same marking as the test file, and using it keeps the test file
  unread. 3 lemmas were wrong (`olasılığıdır` with lemma `olasılığ`, `bakımını` with `bakıım`,
  `korusun` with `kor`) and 2 more are debatable (`olunur` with `olun`, where the passive is
  kept; `kaptırdığı` with `kap`, where the causative is removed). 100 words give only a rough
  figure: the real share of wrong lemmas could be anywhere from about 1% to 9%. Only the
  first five sentences of the test file were read, to check the file format. The check read
  lemmas only; no stemmer was run on the dev file.
- **Lemmas in the root list.** 88.4% of the words have a lemma that is in Öz's default root
  list. In the held-out treebanks this share goes from 87.0% (Atis) to 98.0% (TueCL); in the
  five largest it is 90.8% to 94.3%.

## Rules

The rules and the code are the same as for the held-out set (see
[`data/heldout/README.md`](../heldout/README.md#rules)): lower-case the Turkish way; leave out
proper nouns, numbers, punctuation, symbols, abbreviations, foreign words, typos and words
without a lemma; keep only words and lemmas made of letters; count each unique word once.

Some facts about ULU's marking, with examples from its dev file:

- Some UD treebanks write a word as two parts (`önemlidir` as `önemli` + `dir`). ULU does not,
  so no word of the set comes from such a split.
- In the test file, 236 running words have an empty lemma, and 198 more are left out because
  the word or the lemma has a character that is not a letter. Some lemmas have a space in them
  by mistake (`düşünmelidir` with lemma `düşün i`).
- Verbs have the bare root (`oturduk` gives `otur`). Passive endings are removed (`açıklandı`
  gives `açıkla`, `kazanılan` gives `kazan`).
- Like Kenet and Penn, ULU often cuts a derived word back to its root (`sorumlulukla` gives
  `sorumlu`, `kaçışı` gives `kaç`), but not always (`birikimi` gives `birikim`).

## How to use it

1. **Do not tune anything on this set**, and do not read its wrong words one by one.
   `scripts/eval_fresh.py` prints totals and counts per word class and kind of error, never
   single words.
2. CI does not run it.
3. Score it once per round of changes, when the changes are final. Write the result, with the
   commit it was measured on, in [`docs/EVALUATION.md`](../../docs/EVALUATION.md).
4. If a rule is changed because of a result on this set, write that down as well. The set is
   then no longer fresh, and the next round needs a new one.
5. Do not tune on ULU's training and dev files either, while this set gives the headline
   numbers. They come from the same conversion and the same author, so tuning on them would
   make the set less new. The dev file was read once, for the hand check of the lemmas.

## Licence

The treebank data is licensed **CC BY-SA 4.0** (Creative Commons Attribution-ShareAlike), as the
`LICENSE.txt` file of UD_Turkish-ULU says. It is downloaded, not copied into this repository, so
the project's Apache 2.0 licence is not affected. If you share `fresh.tsv` or the downloaded
file, they stay under CC BY-SA 4.0: name the treebank and its author, link the licence, say
that `fresh.tsv` is a changed version of the treebank file, and share any changed version under
the same licence.
