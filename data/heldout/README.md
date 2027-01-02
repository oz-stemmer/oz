# Held-out test set

This set checks Öz on text that was not used to write the rules. It comes from the Universal
Dependencies (UD) Turkish treebanks: sentences in which the dictionary form (the *lemma*) of
every word was marked by hand, or converted from an older hand marking. The task is the same as
in the project's own set: given one word, give its lemma. 153 of the 17,895 words (0.9%) also
appear in the project's own set; the results file reports the score without them as well.

The data is not stored in this repository. `scripts/fetch_heldout.py` downloads it and builds
`heldout.tsv` here. `scripts/eval_heldout.py` scores the stemmers on it.

**Do not tune the rules on this set.** It is useful only while nobody does. If you need
real text to work on, use the `train` and `dev` files of the same treebanks, never `test`.

**This set has since been read.** The study behind the suffixes added in `docs/ERRORS.md` sorted
its errors. It is now a regression check (CI fails when Öz's default mode drops below 85.3%),
and the headline numbers come from the fresh set in [`../fresh/README.md`](../fresh/README.md).
[`docs/EVALUATION.md`](../../docs/EVALUATION.md) says which set is for what.

## Sources

Only the **test** file of each treebank is used, from UD release 2.19 (November 2026). Each file
is pinned to a commit and checked against a SHA-256 hash in `scripts/fetch_heldout.py`.

| Treebank | What the sentences are | Words read | Words kept | Unique words |
|---|---|---|---|---|
| UD_Turkish-BOUN | mixed: news, essays, instructions, biographies | 12,015 | 8,969 | 5,237 |
| UD_Turkish-GB | examples from a Turkish grammar book | 16,803 | 12,743 | 4,678 |
| UD_Turkish-Kenet | example sentences from a dictionary | 17,817 | 14,657 | 8,036 |
| UD_Turkish-Penn | news sentences translated from English | 10,055 | 6,923 | 3,279 |
| UD_Turkish-Tourism | customer reviews of a travel company | 10,106 | 7,623 | 1,264 |
| UD_Turkish-Atis | flight questions translated from English | 4,815 | 3,035 | 463 |
| UD_Turkish-FrameNet | example sentences from a word-meaning project | 1,467 | 1,172 | 906 |
| UD_Turkish-TueCL | short sentences from a four-language parallel set | 883 | 617 | 357 |
| **All** | | **73,961** | **55,739** | **17,895** |

"Unique words" are counted after lower-casing. A word found in several treebanks counts once in
the total, so the column does not add up to the total.

Not used:

- **UD_Turkish-IMST**: licensed CC BY-NC-SA 4.0, which forbids commercial use.
- **UD_Turkish-PUD**: its lemmas were made by a program, not by people.
- Turkish-German and Turkish-English mixed-language sets, and Ottoman Turkish.

## Rules

1. **Lower case, the Turkish way.** `I` becomes `ı` and `İ` becomes `i`. The accents in `â`,
   `î`, `û` are dropped. The same is done to the word and to its lemma.
2. **Words that are left out:** proper nouns, numbers, punctuation, symbols and the UD class
   "other"; words marked as an abbreviation, a foreign word or a typo; words without a lemma;
   and any word or lemma with a character that is not a letter (an apostrophe, digit, hyphen or
   dot). Proper nouns are left out because their lemmas keep capital letters and the apostrophe
   (`Ankara'da`), which a stemmer should handle by a separate rule.
3. **Verbs** have the bare root as lemma, as in the project's own set: `geliyor` gives `gel`,
   not `gelmek`. UD also removes most passive and causative endings: `yapıldı` gives `yap`.
4. **Words that UD splits in two.** UD writes some words as two parts, for example
   `önemlidir` = `önemli` + `dir` and `arasındaki` = `arasında` + `ki`. The set keeps the word as
   written and takes the lemma and word class of the first part, which holds the root
   (`önemlidir` gives `önem` in BOUN). 548 of the kept running words come from such splits.
5. **One entry per word.** The score counts each unique word once. 626 words have more than one
   lemma in the data (`yemek` is the noun "food" or the verb `ye`, "eat"); the stem counts as
   correct if it equals any of them. Some of these extra lemmas are annotation errors. Word class breakdowns use the most frequent class of the word.
6. **Derived words are not treated the same way in every treebank.** BOUN and GB mostly keep a
   derived word whole (`güvenlik` stays `güvenlik`). Kenet, Penn and Tourism often cut it back
   (`güçlü` gives `güç`). The set takes each treebank's lemma as it is.

## Known errors in the lemmas

A hand check of 100 randomly chosen words, done once, found 6 with a wrong lemma (for example
`gittiğin` with lemma `gittik`, and `sayısını` with `sayıs`) and 2 more that are debatable. So even a
perfect stemmer would score below 100%, probably around 92 to 94%. This is a rough estimate from
100 words, not a measured number: the real share of wrong lemmas could be anywhere from about 3%
to 15%.

## How the score is counted

- **Matches the treebank lemma:** each unique word counts once.
- **Running words:** each word counts as often as it occurs in the text, so common words such as
  `ve`, `bir` and `bu` weigh much more.
- **95% intervals:** forms of the same lemma are not independent (`ol` alone has 194 forms in the
  set). The intervals therefore come from a bootstrap that resamples whole lemma groups (1,000
  rounds, fixed seed). The results file also keeps the simpler Wilson interval, which treats
  every word as independent and is narrower, often by half or more.
- **Kinds of error:** the stem changed a word that was already a lemma; the stem is shorter than
  the lemma (this includes removing a derived ending that the treebank keeps, such as `satıcı`
  to `sat`); the stem is longer than the lemma; or other.

## The "search view" score

A search engine does not need real words. It needs all forms of one word to share a stem, and
forms of different words to have different stems. For every pair of unique words in the set:

- **precision** is the share of pairs that get the same stem and really do share a lemma;
- **recall** is the share of pairs that share a lemma and do get the same stem.

Pairs grow with the square of the number of forms, so a few verbs with very many forms (`ol`,
`et`, `yap`, `ver`) carry much of the weight: the 12 lemmas with the most forms hold half of all
pairs.
The results file also gives the same two numbers averaged per word ("B-cubed"), which weights
every word equally.

## Licence

The treebank data is licensed **CC BY-SA 4.0** (Creative Commons Attribution-ShareAlike). It is
downloaded, not copied into this repository, so the project's Apache 2.0 licence is not affected.
If you share `heldout.tsv` or the downloaded files, they stay under CC BY-SA 4.0: name the
treebanks and their authors, link the licence, and share any changed version under the same
licence. The treebanks are published by the Universal Dependencies project at
https://universaldependencies.org, each with its own authors listed in its README.
