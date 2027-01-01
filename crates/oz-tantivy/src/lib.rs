//! Turkish text analysis for [Tantivy](https://github.com/quickwit-oss/tantivy).
//!
//! The crate gives two token filters and a ready analyzer:
//!
//! - [`TurkishLowerCaser`] lowercases with Turkish rules: `I` becomes `ı` and `İ` becomes `i`.
//!   Tantivy's own `LowerCaser` uses the general Unicode rules, so `KADIN` becomes `kadin`
//!   instead of `kadın`, and `İzmir` becomes `i̇zmir` with a stray combining dot.
//! - [`OzStemmer`] replaces each token with its Öz stem. In the aggressive mode, `kitaplardan`
//!   and `kitap` get the same stem, so they match.
//! - [`turkish_analyzer`] chains Tantivy's simple tokenizer, the long-token filter,
//!   [`TurkishLowerCaser`] and [`OzStemmer`].
//!
//! ```
//! use oz_tantivy::{turkish_analyzer, OzStemmer};
//!
//! let mut analyzer = turkish_analyzer(OzStemmer::aggressive());
//! let mut stream = analyzer.token_stream("KİTAPLARDAN");
//! let mut tokens = Vec::new();
//! while let Some(token) = stream.next() {
//!     tokens.push(token.text.clone());
//! }
//! assert_eq!(tokens, ["kitap"]);
//! ```

use std::mem;
use std::sync::Arc;

use oz_core::{Stemmer, StemmerConfig};
use tantivy::tokenizer::{
    RemoveLongFilter, SimpleTokenizer, TextAnalyzer, Token, TokenFilter, TokenStream, Tokenizer,
    TokenizerManager,
};

/// Name under which [`register`] adds the analyzer with the default Öz mode.
pub const TOKENIZER_NAME: &str = "oz_turkish";

/// Name under which [`register`] adds the analyzer with the aggressive Öz mode.
pub const TOKENIZER_NAME_AGGRESSIVE: &str = "oz_turkish_aggressive";

/// Tokens of this many bytes or more are dropped, as in Tantivy's default analyzer.
pub const MAX_TOKEN_LEN: usize = 40;

const COMBINING_DOT_ABOVE: char = '\u{0307}';

/// Writes the Turkish lowercase form of `text` into `output`.
///
/// `I` becomes `ı` and `İ` becomes `i`. A combining dot above (U+0307) right after `I` or
/// `i` is dropped, so a decomposed `İ` and the `i̇` left behind by a non-Turkish lowercaser
/// both become a plain `i`. Every other character uses the Unicode lowercase mapping.
pub fn to_turkish_lowercase(text: &str, output: &mut String) {
    output.clear();
    output.reserve(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            'I' | 'i' if chars.peek() == Some(&COMBINING_DOT_ABOVE) => {
                chars.next();
                output.push('i');
            }
            'I' => output.push('ı'),
            'İ' => output.push('i'),
            _ => output.extend(c.to_lowercase()),
        }
    }
}

/// Token filter that lowercases with Turkish rules. See [`to_turkish_lowercase`].
#[derive(Clone, Copy, Debug, Default)]
pub struct TurkishLowerCaser;

impl TokenFilter for TurkishLowerCaser {
    type Tokenizer<T: Tokenizer> = TurkishLowerCaserFilter<T>;

    fn transform<T: Tokenizer>(self, tokenizer: T) -> Self::Tokenizer<T> {
        TurkishLowerCaserFilter {
            inner: tokenizer,
            buffer: String::new(),
        }
    }
}

/// The tokenizer that [`TurkishLowerCaser`] wraps around another tokenizer.
#[derive(Clone)]
pub struct TurkishLowerCaserFilter<T> {
    inner: T,
    buffer: String,
}

impl<T: Tokenizer> Tokenizer for TurkishLowerCaserFilter<T> {
    type TokenStream<'a> = TurkishLowerCaserTokenStream<'a, T::TokenStream<'a>>;

    fn token_stream<'a>(&'a mut self, text: &'a str) -> Self::TokenStream<'a> {
        self.buffer.clear();
        TurkishLowerCaserTokenStream {
            tail: self.inner.token_stream(text),
            buffer: &mut self.buffer,
        }
    }
}

/// The token stream of [`TurkishLowerCaserFilter`].
pub struct TurkishLowerCaserTokenStream<'a, T> {
    tail: T,
    buffer: &'a mut String,
}

impl<T: TokenStream> TokenStream for TurkishLowerCaserTokenStream<'_, T> {
    fn advance(&mut self) -> bool {
        if !self.tail.advance() {
            return false;
        }
        let text = &mut self.tail.token_mut().text;
        if text.is_ascii() && !text.contains('I') {
            // Fast path: plain ASCII without `I` lowercases the same way in every language.
            text.make_ascii_lowercase();
        } else {
            to_turkish_lowercase(text, self.buffer);
            mem::swap(text, self.buffer);
        }
        true
    }

    fn token(&self) -> &Token {
        self.tail.token()
    }

    fn token_mut(&mut self) -> &mut Token {
        self.tail.token_mut()
    }
}

/// Token filter that replaces each token with its Öz stem.
///
/// Put it after [`TurkishLowerCaser`]: like Snowball, Öz expects lowercase input. A token
/// whose stem would be empty is kept as it is.
#[derive(Clone)]
pub struct OzStemmer {
    stemmer: Arc<Stemmer>,
}

impl OzStemmer {
    /// Öz in its default mode, which stops at the first word in the built-in root list:
    /// `evliler` gives `evli`.
    pub fn new() -> Self {
        Self::with_config(StemmerConfig::default())
    }

    /// Öz in its aggressive mode, which also removes derivational suffixes such as `-li`:
    /// `evliler` gives `ev`.
    pub fn aggressive() -> Self {
        Self::with_config(StemmerConfig {
            aggressive: true,
            ..StemmerConfig::default()
        })
    }

    /// Öz with any configuration.
    pub fn with_config(config: StemmerConfig) -> Self {
        Self {
            stemmer: Arc::new(Stemmer::new(config)),
        }
    }
}

impl Default for OzStemmer {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenFilter for OzStemmer {
    type Tokenizer<T: Tokenizer> = OzStemmerFilter<T>;

    fn transform<T: Tokenizer>(self, tokenizer: T) -> Self::Tokenizer<T> {
        OzStemmerFilter {
            inner: tokenizer,
            stemmer: self.stemmer,
        }
    }
}

/// The tokenizer that [`OzStemmer`] wraps around another tokenizer.
#[derive(Clone)]
pub struct OzStemmerFilter<T> {
    inner: T,
    stemmer: Arc<Stemmer>,
}

impl<T: Tokenizer> Tokenizer for OzStemmerFilter<T> {
    type TokenStream<'a> = OzStemmerTokenStream<'a, T::TokenStream<'a>>;

    fn token_stream<'a>(&'a mut self, text: &'a str) -> Self::TokenStream<'a> {
        OzStemmerTokenStream {
            tail: self.inner.token_stream(text),
            stemmer: &self.stemmer,
        }
    }
}

/// The token stream of [`OzStemmerFilter`].
pub struct OzStemmerTokenStream<'a, T> {
    tail: T,
    stemmer: &'a Stemmer,
}

impl<T: TokenStream> TokenStream for OzStemmerTokenStream<'_, T> {
    fn advance(&mut self) -> bool {
        if !self.tail.advance() {
            return false;
        }
        let token = self.tail.token_mut();
        let stem = self.stemmer.stem(&token.text);
        if !stem.is_empty() {
            token.text = stem;
        }
        true
    }

    fn token(&self) -> &Token {
        self.tail.token()
    }

    fn token_mut(&mut self) -> &mut Token {
        self.tail.token_mut()
    }
}

/// The ready Turkish analyzer: Tantivy's simple tokenizer, then tokens of [`MAX_TOKEN_LEN`]
/// bytes or more are dropped, then [`TurkishLowerCaser`], then `stemmer`.
///
/// The simple tokenizer splits on every character that is not a letter or a digit. So it
/// splits `İstanbul'da` into `İstanbul` and `da`, and text must use precomposed letters
/// (Unicode NFC), because a combining accent also splits a word.
pub fn turkish_analyzer(stemmer: OzStemmer) -> TextAnalyzer {
    TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(RemoveLongFilter::limit(MAX_TOKEN_LEN))
        .filter(TurkishLowerCaser)
        .filter(stemmer)
        .build()
}

/// Adds [`turkish_analyzer`] to `manager` twice: as [`TOKENIZER_NAME`] with the default Öz
/// mode and as [`TOKENIZER_NAME_AGGRESSIVE`] with the aggressive mode.
///
/// Call it with `index.tokenizers()`, then name the tokenizer in the text field options.
pub fn register(manager: &TokenizerManager) {
    manager.register(TOKENIZER_NAME, turkish_analyzer(OzStemmer::new()));
    manager.register(
        TOKENIZER_NAME_AGGRESSIVE,
        turkish_analyzer(OzStemmer::aggressive()),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lower(text: &str) -> String {
        let mut out = String::new();
        to_turkish_lowercase(text, &mut out);
        out
    }

    #[test]
    fn dotless_and_dotted_capital_i() {
        assert_eq!(lower("KADIN"), "kadın");
        assert_eq!(lower("ISPARTA"), "ısparta");
        assert_eq!(lower("İZMİR"), "izmir");
        assert_eq!(lower("Iğdır"), "ığdır");
        assert_eq!(lower("İstanbul"), "istanbul");
    }

    #[test]
    fn combining_dot_above_is_dropped() {
        // Decomposed İ: capital I followed by U+0307.
        assert_eq!(lower("I\u{0307}stanbul"), "istanbul");
        // What `str::to_lowercase` makes of İ.
        assert_eq!(lower(&"İstanbul".to_lowercase()), "istanbul");
    }

    #[test]
    fn other_letters_follow_unicode() {
        assert_eq!(lower("ÇĞÖŞÜ"), "çğöşü");
        assert_eq!(lower("Hello World"), "hello world");
        assert_eq!(lower("ΑΘΗΝΑ"), "αθηνα");
    }
}
