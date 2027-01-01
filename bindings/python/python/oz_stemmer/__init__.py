"""Öz: a Turkish stemmer with a Rust core.

Example:
    >>> import oz_stemmer
    >>> oz_stemmer.stem("evler")
    'ev'
    >>> oz_stemmer.stem("kitaplardan", aggressive=True)
    'kitap'
    >>> oz_stemmer.stem_many(["evler", "masada"])
    ['ev', 'masa']
    >>> s = oz_stemmer.Stemmer(aggressive=True)
    >>> s.stem("kitaplardan")
    'kitap'
"""

from ._oz_stemmer import Stemmer, __version__, stem, stem_many

__all__ = ["Stemmer", "__version__", "stem", "stem_many"]
