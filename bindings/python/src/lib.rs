//! Python bindings for the Öz Turkish stemmer, built with PyO3.
//!
//! The package on PyPI would be `oz-stemmer`; the import name is `oz_stemmer`.
//! This crate builds the compiled part, `oz_stemmer._oz_stemmer`. The Python
//! package in `python/oz_stemmer` re-exports it.

use std::borrow::Cow;

use oz_core::{Stemmer as CoreStemmer, StemmerConfig};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedStr;
use pyo3::types::{PyDict, PyString, PyType};

/// Default limit, in UTF-8 bytes, above which a word is returned unchanged.
const DEFAULT_MAX_WORD_LEN: usize = 64;

fn core_stemmer(aggressive: bool, max_word_len: usize) -> CoreStemmer {
    CoreStemmer::new(StemmerConfig {
        aggressive,
        max_word_len,
        ..StemmerConfig::default()
    })
}

/// Read every item of `words` as a string.
///
/// A bare `str` is refused: iterating it would stem each letter on its own.
fn collect_words(words: &Bound<'_, PyAny>) -> PyResult<Vec<PyBackedStr>> {
    if words.is_instance_of::<PyString>() {
        return Err(PyTypeError::new_err(
            "stem_many() takes a list of words, not one str; use stem() for a single word",
        ));
    }
    let mut out = Vec::with_capacity(words.len().unwrap_or(0));
    for item in words.try_iter()? {
        out.push(item?.extract::<PyBackedStr>()?);
    }
    Ok(out)
}

/// Stem many words. The Python lock is released while Rust does the work,
/// so other Python threads can run at the same time.
fn stem_all(
    py: Python<'_>,
    stemmer: &CoreStemmer,
    words: &Bound<'_, PyAny>,
) -> PyResult<Vec<String>> {
    let words = collect_words(words)?;
    Ok(py.detach(|| words.iter().map(|w| stemmer.stem(w)).collect()))
}

/// Return the stem of one Turkish word.
///
/// The word is lower-cased with Turkish rules (``I`` becomes ``ı``, ``İ``
/// becomes ``i``) before its suffixes are removed. Surrounding whitespace is
/// ignored. A word without vowels, or longer than 64 bytes in UTF-8, is
/// returned unchanged.
///
/// Args:
///     word: One word, without spaces inside it.
///     aggressive: ``False`` (default) stops at the first known root, for
///         precise matching. ``True`` also removes derivational suffixes
///         such as ``-li``, for search.
///
/// Returns:
///     The stem.
///
/// Example:
///     >>> stem("evler")
///     'ev'
///     >>> stem("kitaplardan", aggressive=True)
///     'kitap'
#[pyfunction]
#[pyo3(signature = (word, aggressive = false))]
fn stem(word: Cow<'_, str>, aggressive: bool) -> String {
    core_stemmer(aggressive, DEFAULT_MAX_WORD_LEN).stem(&word)
}

/// Return the stems of many words, in the same order.
///
/// Gives the same answers as calling :func:`stem` on each word, but is
/// faster for large inputs, and lets other Python threads run while it works.
///
/// Args:
///     words: A list, tuple or other iterable of ``str``. A single ``str``
///         is refused with ``TypeError``.
///     aggressive: Same meaning as in :func:`stem`.
///
/// Returns:
///     A new list of stems.
///
/// Example:
///     >>> stem_many(["evler", "masada"])
///     ['ev', 'masa']
#[pyfunction]
#[pyo3(signature = (words, aggressive = false))]
fn stem_many(py: Python<'_>, words: &Bound<'_, PyAny>, aggressive: bool) -> PyResult<Vec<String>> {
    stem_all(py, &core_stemmer(aggressive, DEFAULT_MAX_WORD_LEN), words)
}

/// A Turkish stemmer with fixed settings.
///
/// One instance can be shared by many threads. It can also be pickled, for
/// example to send it to worker processes.
///
/// Args:
///     aggressive: ``False`` (default) stops at the first known root.
///         ``True`` also removes derivational suffixes such as ``-li``.
///     max_word_len: Words longer than this many bytes in UTF-8 are returned
///         unchanged. Default 64.
///
/// Example:
///     >>> s = Stemmer(aggressive=True)
///     >>> s.stem("kitaplardan")
///     'kitap'
#[pyclass(name = "Stemmer", module = "oz_stemmer", frozen)]
struct Stemmer {
    inner: CoreStemmer,
}

#[pymethods]
impl Stemmer {
    #[new]
    #[pyo3(signature = (aggressive = false, max_word_len = 64))]
    fn new(aggressive: bool, max_word_len: usize) -> Self {
        Self {
            inner: core_stemmer(aggressive, max_word_len),
        }
    }

    /// ``True`` if this stemmer also removes derivational suffixes.
    #[getter]
    fn aggressive(&self) -> bool {
        self.inner.config.aggressive
    }

    /// Words longer than this many bytes in UTF-8 are returned unchanged.
    #[getter]
    fn max_word_len(&self) -> usize {
        self.inner.config.max_word_len
    }

    /// Return the stem of one word. See :func:`oz_stemmer.stem`.
    fn stem(&self, word: Cow<'_, str>) -> String {
        self.inner.stem(&word)
    }

    /// Return the stems of many words, in the same order.
    /// See :func:`oz_stemmer.stem_many`.
    fn stem_many(&self, py: Python<'_>, words: &Bound<'_, PyAny>) -> PyResult<Vec<String>> {
        stem_all(py, &self.inner, words)
    }

    /// Return ``(stem, confidence)``.
    ///
    /// The confidence is a simple rule based on the number of suffixes
    /// removed and the length of the stem. It is not a measured probability.
    fn stem_with_confidence(&self, word: Cow<'_, str>) -> (String, f32) {
        self.inner.stem_with_confidence(&word)
    }

    /// Return the full analysis of one word as a ``dict``.
    ///
    /// Keys: ``input`` (the lower-cased word), ``stem``, ``suffixes`` (a list
    /// of ``(surface, label)`` pairs, in the order they were removed) and
    /// ``confidence`` (see :meth:`stem_with_confidence`).
    fn analyze<'py>(&self, py: Python<'py>, word: Cow<'_, str>) -> PyResult<Bound<'py, PyDict>> {
        let a = self.inner.analyze(&word);
        let suffixes: Vec<(String, String)> = a
            .suffixes
            .into_iter()
            .map(|s| (s.surface, s.label))
            .collect();
        let d = PyDict::new(py);
        d.set_item("input", a.input)?;
        d.set_item("stem", a.stem)?;
        d.set_item("suffixes", suffixes)?;
        d.set_item("confidence", a.confidence)?;
        Ok(d)
    }

    fn __repr__(&self) -> String {
        let c = &self.inner.config;
        format!(
            "Stemmer(aggressive={}, max_word_len={})",
            if c.aggressive { "True" } else { "False" },
            c.max_word_len
        )
    }

    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> (Bound<'py, PyType>, (bool, usize)) {
        let c = &slf.get().inner.config;
        (slf.get_type(), (c.aggressive, c.max_word_len))
    }
}

/// Öz: a Turkish stemmer written in Rust.
#[pymodule]
mod _oz_stemmer {
    use pyo3::prelude::*;

    #[pymodule_export]
    use super::{stem, stem_many, Stemmer};

    #[pymodule_init]
    fn init(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add("__version__", env!("CARGO_PKG_VERSION"))
    }
}
