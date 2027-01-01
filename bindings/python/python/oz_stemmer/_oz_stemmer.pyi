"""Type hints for the compiled part of oz_stemmer."""

from typing import Iterable, List, Tuple, TypedDict, final

__all__ = ["Stemmer", "__version__", "stem", "stem_many"]

__version__: str

class _Analysis(TypedDict):
    """What :meth:`Stemmer.analyze` returns."""

    input: str
    """The word, lower-cased with Turkish rules."""
    stem: str
    suffixes: List[Tuple[str, str]]
    """``(surface, label)`` pairs, in the order they were removed."""
    confidence: float
    """A simple rule, not a measured probability."""

def stem(word: str, aggressive: bool = False) -> str:
    """Return the stem of one Turkish word."""

def stem_many(words: Iterable[str], aggressive: bool = False) -> List[str]:
    """Return the stems of many words, in the same order."""

@final
class Stemmer:
    """A Turkish stemmer with fixed settings. Safe to share between threads."""

    def __new__(cls, aggressive: bool = False, max_word_len: int = 64) -> "Stemmer": ...
    @property
    def aggressive(self) -> bool: ...
    @property
    def max_word_len(self) -> int: ...
    def stem(self, word: str) -> str:
        """Return the stem of one word."""
    def stem_many(self, words: Iterable[str]) -> List[str]:
        """Return the stems of many words, in the same order."""
    def stem_with_confidence(self, word: str) -> Tuple[str, float]:
        """Return ``(stem, confidence)``."""
    def analyze(self, word: str) -> _Analysis:
        """Return the full analysis of one word."""
