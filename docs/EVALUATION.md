# How Öz is measured

Öz is measured on four kinds of data. Each has one job. Using a set for a job it is not meant
for makes its numbers look better than they are.

| Set | What it is | Its job | Where |
|---|---|---|---|
| **Tuning files** | The training and dev files of the UD 2.19 treebanks BOUN, Kenet and Penn; the word list also used the training files of Tourism, Atis and FrameNet | Work on the rules: read errors, try changes, count what they fix and break | Downloaded by hand; see [`docs/ERRORS.md`](ERRORS.md) and [`crates/oz-dict/data-open/README.md`](../crates/oz-dict/data-open/README.md) |
| **218-pair set** | 218 words and stems chosen by hand for this project | A quick check that nothing basic breaks. CI gate | [`data/test-corpus/ground-truth.tsv`](../data/test-corpus/ground-truth.tsv) |
| **Held-out set** | 17,895 words from the test files of eight UD 2.19 Turkish treebanks | A regression check: did a change make things worse? CI gate. It is no longer new, so its numbers are not the headline | [`data/heldout/README.md`](../data/heldout/README.md) |
| **Fresh set** | 5,800 words from the test file of UD_Turkish-ULU, a treebank never used before | The headline numbers. Sealed: not in CI, scored once per round | [`data/fresh/README.md`](../data/fresh/README.md) |

"UD" is Universal Dependencies, a project that publishes sentences in which every word has its
dictionary form (its *lemma*). In the treebanks used here the lemmas were marked by hand, or
converted from an older hand marking; for ULU this is not clear (see
[`data/fresh/README.md`](../data/fresh/README.md)).

## Why the held-out set is no longer the headline

The suffixes added in [`docs/ERRORS.md`](ERRORS.md#suffixes-added-after-the-root-list) were
measured on the tuning files, but they were proposed by a study that had also sorted the errors
on the held-out set. So the held-out set helped choose the rules, and its numbers may flatter
Öz. It is still a good regression check: a change that loses many held-out words is very likely
a bad change.

## The rules for each set

**Tuning files.** Use them freely. BOUN is the main one; Kenet and Penn are the cross-check.
A change is kept when, on BOUN, it fixes clearly more words than it breaks: fixed − broken >
2·√(fixed + broken), a margin that chance alone would rarely reach. Kenet and Penn must not get
worse. The full rule is in [`docs/ERRORS.md`](ERRORS.md).

**218-pair set.** CI fails when fewer than 90% of the pairs are right, that is fewer than 197
of 218. `main` gets 199, so a change may lose 2 pairs. The gate used to be 91%, which is 199:
one lost pair failed it, even when the change was better on real text.

**Held-out set.** CI builds the set and fails when Öz's default mode matches fewer than 85.3%
of its words. `main` gets 85.8% (15,356 of 17,895), so the gate fails when a change loses 92
or more words, about half a point. The `--aggressive` mode is reported but has no floor. When a
change raises the score, raise the floor in `.github/workflows/ci.yml` to about half a point
below the new score. Do not change a rule because of a single held-out word; look for the same
error in the tuning files.

**Fresh set.** Sealed:

1. Never tune on it, and never read its wrong words one by one. `scripts/eval_fresh.py` prints
   totals and counts per word class and kind of error, never single words.
2. CI does not run it. Do not tune on ULU's training and dev files either, while this set gives
   the headline numbers.
3. Score it once per round of changes, when the changes are final. Add a row to the table
   below, with the commit.
4. If a rule is ever changed because of a fresh-set result, write it in the table. The set is
   then no longer fresh, and the next round needs a new one.

## Headline numbers: the fresh set

Measured once, on `main` at commit `dd190a5` (2 January 2027), with `snowballstemmer` 3.2.1.
The set has 5,800 different words in 2,507 lemma groups, and 13,213 running words.

| Stemmer | Matches the treebank lemma | 95% interval | Running words | 95% interval | Search view: precision | Search view: recall |
|---|---|---|---|---|---|---|
| Word returned unchanged | 1,174 of 5,800 (20.2%) | 18.8% to 21.7% | 45.5% | 39.5% to 51.5% | none joined | 0.0% |
| Snowball Turkish | 2,663 of 5,800 (45.9%) | 43.4% to 48.5% | 54.5% | 48.7% to 59.7% | 81.3% | 21.1% |
| **Öz, default mode** | **4,755 of 5,800 (82.0%)** | 80.5% to 83.4% | 88.5% | 86.5% to 90.2% | 75.6% | 82.2% |
| Öz, `--aggressive` | 4,717 of 5,800 (81.3%) | 79.9% to 82.7% | 88.3% | 86.5% to 89.9% | 73.7% | 83.2% |

- "Matches the treebank lemma" counts each different word once. "Running words" counts every
  word of the text, so common words weigh more. The 95% intervals resample whole lemma groups,
  because forms of one lemma go together.
- Öz's default mode is 36.1 points above Snowball (95% interval 33.0 to 38.9) and 61.7 points
  above returning the word unchanged (59.5 to 63.9).
- On the held-out set Öz gets 85.8%, 3.8 points more. The held-out set may flatter Öz a
  little, because its errors were read while the latest suffixes were chosen. But the drop may
  also come from different text or a different way of marking lemmas, and this set cannot say
  how much each adds. For comparison, Öz's default mode scores 82.3% (Atis) to 91.3% (TueCL) on
  the eight held-out treebanks, and 84.2% on Kenet.
- Without the 54 words that are also in the 218-pair set, Öz's default mode gets 81.8%.
- The Zemberek word list was not measured on this set.

### Every fresh-set score

| Date | Commit | What was measured | Öz default | Öz `--aggressive` | Changed because of it |
|---|---|---|---|---|---|
| 2 January 2027 | `dd190a5` (`main`) | First score, when the set was made | 82.0% (80.5% to 83.4%) | 81.3% (79.9% to 82.7%) | nothing |

## Other numbers on `main` (`dd190a5`)

| Set | Öz default | Öz `--aggressive` | Snowball | Word unchanged |
|---|---|---|---|---|
| 218-pair set | 199 of 218 (91.3%) | 202 of 218 (92.7%) | 117 of 218 (53.7%) | |
| Held-out set, different words | 15,356 of 17,895 (85.8%), 84.9% to 86.7% | 15,116 (84.5%), 83.4% to 85.4% | 9,080 (50.7%), 48.5% to 53.3% | 4,044 (22.6%), 21.4% to 24.0% |
| Held-out set, running words | 92.8% | 91.8% | 60.2% | 49.6% |

## How to reproduce

```bash
cargo build --release -p oz-cli
pip install snowballstemmer==3.2.1

# 218-pair set (CI gate)
python3 scripts/eval_accuracy.py --corpus data/test-corpus/ground-truth.tsv \
  --stemmer target/release/oz --threshold 0.90

# Held-out set (CI gate)
python3 scripts/fetch_heldout.py
python3 scripts/eval_heldout.py --stemmer target/release/oz --min-default 0.853

# Fresh set: once per round, when the changes are final
python3 scripts/fetch_fresh.py
python3 scripts/eval_fresh.py --stemmer target/release/oz --json fresh-results.json
```

The two downloads are about 6 MB and 1.3 MB. Both sets are licensed CC BY-SA 4.0 and are not
stored in this repository.
