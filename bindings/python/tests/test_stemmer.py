"""Behaviour of the oz_stemmer package that does not need the CLI."""

import pickle
import threading
from concurrent.futures import ThreadPoolExecutor
from importlib.metadata import version

import pytest

import oz_stemmer
from oz_stemmer import Stemmer, stem, stem_many


def test_version_matches_package_metadata():
    assert oz_stemmer.__version__ == version("oz-stemmer")


def test_basic_words():
    assert stem("evler") == "ev"
    assert stem("masada") == "masa"
    assert stem("kitaplardan") == "kitaplar"
    assert stem("kitaplardan", aggressive=True) == "kitap"
    assert stem_many(["evler", "masada"]) == ["ev", "masa"]


def test_stemmer_class():
    s = Stemmer(aggressive=True)
    assert s.aggressive is True
    assert s.max_word_len == 64
    assert s.stem("kitaplardan") == "kitap"
    assert s.stem_many(["evler", "kitaplardan"]) == ["ev", "kitap"]
    assert repr(s) == "Stemmer(aggressive=True, max_word_len=64)"
    assert repr(Stemmer()) == "Stemmer(aggressive=False, max_word_len=64)"


def test_stem_with_confidence_and_analyze():
    s = Stemmer()
    word, conf = s.stem_with_confidence("evler")
    assert word == "ev"
    assert 0.0 <= conf <= 1.0
    a = s.analyze("EVLER")
    assert a == {
        "input": "evler",
        "stem": "ev",
        "suffixes": [("ler", "Plural")],
        "confidence": pytest.approx(conf),
    }
    assert s.analyze("ev")["suffixes"] == []


# --- Turkish casing -------------------------------------------------------


def test_dotless_capital_i_becomes_dotless_i():
    # Python's own "KAPILAR".lower() gives "kapilar"; Turkish needs "kapılar".
    assert stem("KAPILAR") == "kapı"
    assert stem("KAPILAR") == stem("kapılar")


def test_dotted_capital_i_becomes_plain_i():
    # Python's "İ".lower() gives "i" plus a combining dot (U+0307).
    assert stem("İNSANLAR") == "insan"
    assert stem("İstanbul") == stem("istanbul")
    assert "\u0307" not in stem("İstanbul")


def test_upper_and_lower_case_agree():
    for word in ["evler", "kitaplar", "gözler", "çiçekler", "ağaçlar"]:
        upper = word.replace("i", "İ").upper()
        assert stem(upper) == stem(word), word
        assert stem(upper, aggressive=True) == stem(word, aggressive=True), word


# --- Empty, odd and non-Turkish input ---------------------------------------


def test_empty_and_blank():
    assert stem("") == ""
    assert stem("   ") == ""
    assert stem("  evler\n") == "ev"
    assert stem_many([]) == []
    assert stem_many(["", "evler", ""]) == ["", "ev", ""]


@pytest.mark.parametrize("word", ["stress", "東京", "2024", "🙂", "ßß", "---"])
def test_non_turkish_comes_back_unchanged(word):
    assert stem(word) == word
    assert stem(word, aggressive=True) == word


@pytest.mark.parametrize("word", ["computer", "naïve", "Москва", "café"])
def test_other_languages_do_not_fail(word):
    assert isinstance(stem(word), str)
    assert isinstance(stem(word, aggressive=True), str)


def test_wrong_types_raise_type_error():
    with pytest.raises(TypeError):
        stem(None)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        stem(5)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        stem(b"evler")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        stem_many(None)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        stem_many(["evler", 3])  # type: ignore[list-item]


def test_stem_many_refuses_a_single_string():
    with pytest.raises(TypeError, match="not one str"):
        stem_many("evler")
    with pytest.raises(TypeError):
        Stemmer().stem_many("evler")


def test_lone_surrogate_raises_instead_of_crashing():
    with pytest.raises(UnicodeEncodeError):
        stem("ev\ud800ler")
    with pytest.raises(UnicodeEncodeError):
        stem_many(["evler", "ev\ud800ler"])


def test_stem_many_takes_any_iterable():
    words = ["evler", "masada"]
    expected = ["ev", "masa"]
    assert stem_many(tuple(words)) == expected
    assert stem_many(w for w in words) == expected
    assert stem_many(iter(words)) == expected
    assert stem_many(dict.fromkeys(words)) == expected


# --- Long input ---------------------------------------------------------------


def test_long_input_comes_back_unchanged():
    long_word = "evler" * 20_000  # 100,000 characters
    assert stem(long_word) == long_word
    assert stem(long_word, aggressive=True) == long_word
    assert stem_many([long_word, "evler"]) == [long_word, "ev"]


def test_max_word_len_counts_utf8_bytes():
    # "kitaplardan" is 11 bytes.
    assert Stemmer(max_word_len=10).stem("kitaplardan") == "kitaplardan"
    assert Stemmer(max_word_len=11).stem("kitaplardan") == "kitaplar"
    # "çiçekler" is 8 characters but 10 bytes.
    assert Stemmer(max_word_len=9).stem("çiçekler") == "çiçekler"
    assert Stemmer(max_word_len=10).stem("çiçekler") == "çiçek"


def test_negative_max_word_len_is_refused():
    with pytest.raises(OverflowError):
        Stemmer(max_word_len=-1)


def test_many_words_at_once(corpus):
    words = [w for w, _ in corpus] * 500  # about 100,000 words
    assert stem_many(words) == [stem(w) for w in words]


# --- Threads and processes --------------------------------------------------


def test_threads_share_one_stemmer(corpus):
    words = [w for w, _ in corpus] * 20
    for s in (Stemmer(), Stemmer(aggressive=True)):
        expected = [s.stem(w) for w in words]
        with ThreadPoolExecutor(max_workers=8) as pool:
            batches = list(pool.map(lambda _: s.stem_many(words), range(16)))
            singles = list(pool.map(s.stem, words))
        assert all(b == expected for b in batches)
        assert singles == expected


def test_threads_use_module_functions(corpus):
    words = [w for w, _ in corpus]
    expected = stem_many(words, aggressive=True)
    results = []
    errors = []

    def work():
        try:
            for _ in range(20):
                results.append(stem_many(words, aggressive=True))
                results.append([stem(w, aggressive=True) for w in words])
        except Exception as e:  # pragma: no cover
            errors.append(e)

    threads = [threading.Thread(target=work) for _ in range(8)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    assert not errors
    assert len(results) == 8 * 20 * 2
    assert all(r == expected for r in results)


def test_pickle_round_trip():
    s = Stemmer(aggressive=True, max_word_len=30)
    t = pickle.loads(pickle.dumps(s))
    assert isinstance(t, Stemmer)
    assert (t.aggressive, t.max_word_len) == (True, 30)
    assert t.stem("kitaplardan") == "kitap"


# --- Documentation ----------------------------------------------------------


@pytest.mark.parametrize(
    "obj",
    [oz_stemmer, stem, stem_many, Stemmer],
    ids=["module", "stem", "stem_many", "Stemmer"],
)
def test_docstring_examples_are_right(obj):
    import doctest

    globs = {"stem": stem, "stem_many": stem_many, "Stemmer": Stemmer, "oz_stemmer": oz_stemmer}
    finder = doctest.DocTestFinder(recurse=False)
    runner = doctest.DocTestRunner()
    tests = finder.find(obj, globs=globs)
    assert tests and tests[0].examples, "no examples found"
    for t in tests:
        runner.run(t)
    assert runner.failures == 0
