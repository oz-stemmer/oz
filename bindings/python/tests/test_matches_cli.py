"""The Python package must give exactly the same stems as the `oz` CLI."""

import pytest

import oz_stemmer


def tr_upper(word):
    """Upper-case with Turkish rules: i becomes İ, ı becomes I."""
    return word.replace("i", "İ").upper()


EXTRA_WORDS = [
    "çekoslovakyalılaştıramadıklarımızdanmışsınız",
    "Ankara'da",
    "stress",
    "computer",
    "naïve",
    "東京",
    "2024",
    "e-posta",
    "evler" * 20,  # 100 bytes, over the 64-byte limit
    "a" * 61 + "lar",  # exactly 64 bytes
    "a" * 62 + "lar",  # 65 bytes
    "ç" * 30 + "ler",  # 63 bytes, 33 characters
    "ç" * 31 + "ler",  # 65 bytes, 34 characters
]


def word_sets(corpus):
    words = [w for w, _ in corpus]
    return {
        "corpus": words,
        "corpus-upper": [tr_upper(w) for w in words],
        "corpus-title": [tr_upper(w[0]) + w[1:] for w in words],
        "extra": EXTRA_WORDS,
    }


@pytest.mark.parametrize("aggressive", [False, True], ids=["default", "aggressive"])
@pytest.mark.parametrize("which", ["corpus", "corpus-upper", "corpus-title", "extra"])
def test_same_stems_as_cli(cli_stem, corpus, which, aggressive):
    words = word_sets(corpus)[which]
    expected = cli_stem(words, aggressive=aggressive)

    assert [oz_stemmer.stem(w, aggressive=aggressive) for w in words] == expected
    assert oz_stemmer.stem_many(words, aggressive=aggressive) == expected

    s = oz_stemmer.Stemmer(aggressive=aggressive)
    assert [s.stem(w) for w in words] == expected
    assert s.stem_many(words) == expected


def test_corpus_accuracy_matches_cli(cli_stem, corpus):
    """Same number of correct stems on the test set as the CLI."""
    words = [w for w, _ in corpus]
    gold = [e for _, e in corpus]
    cli_correct = sum(a == b for a, b in zip(cli_stem(words), gold))
    py_correct = sum(a == b for a, b in zip(oz_stemmer.stem_many(words), gold))
    print(f"\n{py_correct} of {len(corpus)} correct (CLI: {cli_correct})")
    assert py_correct == cli_correct
