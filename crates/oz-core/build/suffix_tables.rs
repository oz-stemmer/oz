//! Reads the suffix tables in `crates/oz-core/suffix-tables/` and turns them into Rust.
//!
//! `build.rs` uses this module to write `SUFFIX_TABLE` at build time, so the
//! engine pays nothing at run time. The crate's tests include the same file.
//!
//! The parser reads only the small part of TOML that the tables use (see
//! `crates/oz-core/suffix-tables/README.md`). Anything else is an error that
//! names the file and line, so a table is never read in a way the author did
//! not mean.

use std::fmt::Write as _;

/// One `[[suffix]]` entry, checked and ready to be written out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub label: String,
    pub class: String,
    pub harmony: String,
    pub buffer: String,
    pub forms: Vec<String>,
    pub min_stem_syllables: usize,
    pub enabled: bool,
}

const CLASSES: &[&str] = &[
    "NounInflection",
    "VerbInflection",
    "NominalVerb",
    "Derivational",
];
const HARMONIES: &[&str] = &["MatchBackness", "MatchBacknessRounded", "Any"];
const BUFFERS: &[&str] = &["None", "Y", "N", "S"];
const SUFFIX_KEYS: &[&str] = &[
    "label",
    "class",
    "surface",
    "forms",
    "harmony",
    "buffer",
    "min_stem_syllables",
    "enabled",
];

#[derive(Debug, Clone, PartialEq, Eq)]
enum Value {
    Str(String),
    Int(i64),
    Bool(bool),
    List(Vec<String>),
}

impl Value {
    fn kind(&self) -> &'static str {
        match self {
            Value::Str(_) => "a string",
            Value::Int(_) => "a whole number",
            Value::Bool(_) => "true or false",
            Value::List(_) => "a list of strings",
        }
    }
}

/// Key/value pairs in file order, each with its line number.
type Pairs = Vec<(String, Value, usize)>;

/// A parsed file: keys before the first `[[...]]` header, then each table.
struct Doc {
    top: Pairs,
    tables: Vec<(String, usize, Pairs)>,
}

struct Parser<'a> {
    file: &'a str,
    chars: Vec<char>,
    pos: usize,
    line: usize,
}

impl<'a> Parser<'a> {
    fn new(file: &'a str, src: &str) -> Self {
        let src = src.strip_prefix('\u{feff}').unwrap_or(src);
        Self {
            file,
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
        }
    }

    fn err<T>(&self, msg: impl std::fmt::Display) -> Result<T, String> {
        Err(format!("{}:{}: {}", self.file, self.line, msg))
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }

    fn skip_spaces(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.bump();
        }
    }

    fn skip_comment(&mut self) {
        if self.peek() == Some('#') {
            while !matches!(self.peek(), None | Some('\n' | '\r')) {
                self.bump();
            }
        }
    }

    /// Consume a line end (`\n` or `\r\n`). Returns false if there is none here.
    fn eat_newline(&mut self) -> Result<bool, String> {
        match self.peek() {
            Some('\n') => {
                self.bump();
                Ok(true)
            }
            Some('\r') => {
                self.bump();
                if self.peek() == Some('\n') {
                    self.bump();
                    Ok(true)
                } else {
                    self.err("a carriage return must be followed by a line feed")
                }
            }
            _ => Ok(false),
        }
    }

    /// After a header or a value: only spaces and a comment may follow on the line.
    fn end_of_line(&mut self) -> Result<(), String> {
        self.skip_spaces();
        self.skip_comment();
        if self.peek().is_none() || self.eat_newline()? {
            Ok(())
        } else {
            self.err(format!(
                "unexpected {:?} after the value; put one key per line",
                self.peek().unwrap()
            ))
        }
    }

    /// Skip spaces, comments and line ends (used inside lists and between lines).
    fn skip_blank(&mut self) -> Result<(), String> {
        loop {
            self.skip_spaces();
            self.skip_comment();
            if !self.eat_newline()? {
                return Ok(());
            }
        }
    }

    fn bare_key(&mut self) -> Result<String, String> {
        let mut key = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                key.push(c);
                self.bump();
            } else {
                break;
            }
        }
        if key.is_empty() {
            return self
                .err("expected a key such as `label` (quoted or dotted keys are not supported)");
        }
        Ok(key)
    }

    fn string(&mut self) -> Result<String, String> {
        let quote = self.bump().unwrap();
        if self.peek() == Some(quote) && self.chars.get(self.pos + 1) == Some(&quote) {
            return self.err("multi-line strings are not supported");
        }
        let mut out = String::new();
        loop {
            let c = match self.peek() {
                None | Some('\n' | '\r') => {
                    return self.err("a string is missing its closing quote")
                }
                Some(c) => c,
            };
            self.bump();
            if c == quote {
                return Ok(out);
            }
            if c != '\\' || quote == '\'' {
                out.push(c);
                continue;
            }
            let esc = match self.bump() {
                Some('"') => '"',
                Some('\\') => '\\',
                Some('n') => '\n',
                Some('t') => '\t',
                Some('r') => '\r',
                Some(u @ ('u' | 'U')) => {
                    let len = if u == 'u' { 4 } else { 8 };
                    let hex: String = (0..len).filter_map(|_| self.bump()).collect();
                    match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        Some(c) if hex.len() == len => c,
                        _ => return self.err(format!("bad escape \\{u}{hex}")),
                    }
                }
                other => return self.err(format!("unsupported escape \\{}", other.unwrap_or(' '))),
            };
            out.push(esc);
        }
    }

    fn list(&mut self) -> Result<Vec<String>, String> {
        self.bump(); // '['
        let mut items = Vec::new();
        loop {
            self.skip_blank()?;
            match self.peek() {
                Some(']') => {
                    self.bump();
                    return Ok(items);
                }
                Some('"' | '\'') => items.push(self.string()?),
                None => return self.err("a list is missing its closing `]`"),
                Some(c) => {
                    return self.err(format!("a list may hold only quoted strings, found {c:?}"))
                }
            }
            self.skip_blank()?;
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(']') => {}
                None => return self.err("a list is missing its closing `]`"),
                Some(c) => return self.err(format!("expected `,` or `]` in a list, found {c:?}")),
            }
        }
    }

    fn value(&mut self) -> Result<Value, String> {
        match self.peek() {
            Some('"' | '\'') => Ok(Value::Str(self.string()?)),
            Some('[') => Ok(Value::List(self.list()?)),
            Some(_) => {
                let mut word = String::new();
                while let Some(c) = self.peek() {
                    if c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '_' | '.' | ':') {
                        word.push(c);
                        self.bump();
                    } else {
                        break;
                    }
                }
                match word.as_str() {
                    "true" => Ok(Value::Bool(true)),
                    "false" => Ok(Value::Bool(false)),
                    w if is_whole_number(w) => match w.parse() {
                        Ok(n) => Ok(Value::Int(n)),
                        Err(_) => self.err(format!("the number {w} is too large")),
                    },
                    _ => self.err(format!(
                        "unsupported value {word:?}; use a quoted string, a whole number, \
                         true/false or a list of strings"
                    )),
                }
            }
            None => self.err("a key has no value"),
        }
    }

    fn parse(mut self) -> Result<Doc, String> {
        let mut doc = Doc {
            top: Vec::new(),
            tables: Vec::new(),
        };
        loop {
            self.skip_blank()?;
            let Some(c) = self.peek() else {
                return Ok(doc);
            };
            if c == '[' {
                let line = self.line;
                self.bump();
                if self.peek() != Some('[') {
                    return self
                        .err("only `[[suffix]]` headers are supported, not `[table]` headers");
                }
                self.bump();
                self.skip_spaces();
                let name = self.bare_key()?;
                self.skip_spaces();
                if self.bump() != Some(']') || self.bump() != Some(']') {
                    return self.err("a `[[...]]` header is missing its closing `]]`");
                }
                self.end_of_line()?;
                doc.tables.push((name, line, Vec::new()));
                continue;
            }
            let line = self.line;
            let key = self.bare_key()?;
            self.skip_spaces();
            if self.bump() != Some('=') {
                return self.err(format!("expected `=` after the key `{key}`"));
            }
            self.skip_spaces();
            let value = self.value()?;
            self.end_of_line()?;
            let pairs = match doc.tables.last_mut() {
                Some((_, _, pairs)) => pairs,
                None => &mut doc.top,
            };
            if pairs.iter().any(|(k, _, _)| *k == key) {
                return Err(format!(
                    "{}:{line}: the key `{key}` is given twice",
                    self.file
                ));
            }
            pairs.push((key, value, line));
        }
    }
}

fn is_whole_number(w: &str) -> bool {
    let digits = w.strip_prefix(['+', '-']).unwrap_or(w);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

fn parse_doc(file: &str, src: &str) -> Result<Doc, String> {
    Parser::new(file, src).parse()
}

/// The index file: the suffix files in the order the engine reads them, and the files of
/// irregular forms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub files: Vec<String>,
    pub exceptions: Vec<String>,
}

/// Read the index file: `files` (required) and `exceptions` (optional).
pub fn parse_index(file: &str, src: &str) -> Result<Index, String> {
    let doc = parse_doc(file, src)?;
    if let Some((name, line, _)) = doc.tables.first() {
        return Err(format!(
            "{file}:{line}: `[[{name}]]` does not belong in the index; it holds only `files` \
             and `exceptions`"
        ));
    }
    let (mut files, mut exceptions) = (None, Vec::new());
    for (key, value, line) in doc.top {
        match (key.as_str(), value) {
            ("files", Value::List(list)) => files = Some(list),
            ("exceptions", Value::List(list)) => exceptions = list,
            (k @ ("files" | "exceptions"), v) => {
                return Err(format!(
                    "{file}:{line}: `{k}` must be a list of strings, not {}",
                    v.kind()
                ))
            }
            (k, _) => {
                return Err(format!(
                    "{file}:{line}: unknown key `{k}`; the index holds only `files` and \
                     `exceptions`"
                ))
            }
        }
    }
    let files = files.ok_or_else(|| format!("{file}: the key `files` is missing"))?;
    for (i, name) in files.iter().chain(&exceptions).enumerate() {
        if files.iter().chain(&exceptions).take(i).any(|n| n == name) {
            return Err(format!("{file}: {name:?} is listed twice"));
        }
    }
    Ok(Index { files, exceptions })
}

/// One irregular form and the lemma it stands for (`bana` -> `ben`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exception {
    pub form: String,
    pub lemma: String,
}

const EXCEPTION_KEYS: &[&str] = &["lemma", "forms", "note"];

fn lower_word(file: &str, line: usize, what: &str, w: &str) -> Result<(), String> {
    if w.is_empty() || !w.chars().all(char::is_lowercase) {
        return Err(format!(
            "{file}:{line}: {what} {w:?} must be lower-case letters only \
             (words are lower-cased before matching)"
        ));
    }
    Ok(())
}

/// Read one file of irregular forms: `[[exception]]` tables with a `lemma` and its `forms`.
pub fn parse_exceptions(file: &str, src: &str) -> Result<Vec<Exception>, String> {
    let doc = parse_doc(file, src)?;
    if let Some((key, _, line)) = doc.top.first() {
        return Err(format!(
            "{file}:{line}: `{key}` must come after an `[[exception]]` header"
        ));
    }
    let mut out: Vec<Exception> = Vec::new();
    for (name, header_line, pairs) in doc.tables {
        let at = format!("{file}:{header_line}");
        if name != "exception" {
            return Err(format!(
                "{at}: unknown header `[[{name}]]`; use `[[exception]]`"
            ));
        }
        let (mut lemma, mut forms) = (None, None);
        for (key, value, line) in pairs {
            match key.as_str() {
                "lemma" => {
                    let l = take_str(file, &key, value, line, None)?;
                    lower_word(file, line, "the lemma", &l)?;
                    lemma = Some(l);
                }
                // Written for people; the engine does not read it.
                "note" => {
                    take_str(file, &key, value, line, None)?;
                }
                "forms" => match value {
                    Value::List(list) => forms = Some((check_forms(file, line, list)?, line)),
                    v => return Err(wrong(file, line, &key, "a list of strings", &v)),
                },
                k => {
                    return Err(format!(
                        "{file}:{line}: unknown key `{k}`; allowed keys are {EXCEPTION_KEYS:?}"
                    ))
                }
            }
        }
        let missing = |k: &str| format!("{at}: this `[[exception]]` has no `{k}`");
        let lemma = lemma.ok_or_else(|| missing("lemma"))?;
        let (forms, line) = forms.ok_or_else(|| missing("forms"))?;
        for form in forms {
            // A word with no vowel is returned as it is before the table is read.
            if !form.chars().any(|c| "aeıioöuü".contains(c)) {
                return Err(format!(
                    "{file}:{line}: the form {form:?} has no vowel, so it would never be looked up"
                ));
            }
            // The stemmer promises a stem never longer than its word.
            if lemma.chars().count() > form.chars().count() {
                return Err(format!(
                    "{file}:{line}: the lemma {lemma:?} is longer than the form {form:?}"
                ));
            }
            if let Some(e) = out.iter().find(|e| e.form == form) {
                return Err(format!(
                    "{file}:{line}: the form {form:?} is already listed, for {:?}",
                    e.lemma
                ));
            }
            out.push(Exception {
                form,
                lemma: lemma.clone(),
            });
        }
    }
    Ok(out)
}

/// Write the irregular forms as a Rust expression of type `&[(&str, &str)]`, sorted by form so
/// that the engine can search it with `binary_search`.
pub fn render_exceptions(exceptions: &[Exception]) -> String {
    let mut sorted: Vec<&Exception> = exceptions.iter().collect();
    sorted.sort_by(|a, b| a.form.cmp(&b.form));
    let mut out = String::from(
        "// Generated by build.rs from crates/oz-core/suffix-tables/. Do not edit.\n&[\n",
    );
    for e in sorted {
        writeln!(out, "    ({:?}, {:?}),", e.form, e.lemma).unwrap();
    }
    out.push_str("]\n");
    out
}

fn take_str(
    file: &str,
    key: &str,
    value: Value,
    line: usize,
    allowed: Option<&[&str]>,
) -> Result<String, String> {
    let Value::Str(s) = value else {
        return Err(format!(
            "{file}:{line}: `{key}` must be a quoted string, not {}",
            value.kind()
        ));
    };
    if let Some(allowed) = allowed {
        if !allowed.contains(&s.as_str()) {
            return Err(format!(
                "{file}:{line}: `{key} = {s:?}` is not allowed; use one of {allowed:?}"
            ));
        }
    }
    Ok(s)
}

fn wrong(file: &str, line: usize, key: &str, want: &str, got: &Value) -> String {
    format!("{file}:{line}: `{key}` must be {want}, not {}", got.kind())
}

fn check_forms(file: &str, line: usize, forms: Vec<String>) -> Result<Vec<String>, String> {
    if forms.is_empty() {
        return Err(format!("{file}:{line}: `forms` is empty"));
    }
    for (i, form) in forms.iter().enumerate() {
        if form.is_empty() || !form.chars().all(char::is_lowercase) {
            return Err(format!(
                "{file}:{line}: form {form:?} must be lower-case letters only \
                 (words are lower-cased before matching)"
            ));
        }
        if forms[..i].contains(form) {
            return Err(format!("{file}:{line}: form {form:?} is listed twice"));
        }
    }
    Ok(forms)
}

/// Read one suffix file into its entries, in file order.
pub fn parse_table(file: &str, src: &str) -> Result<Vec<Entry>, String> {
    let doc = parse_doc(file, src)?;
    if let Some((key, _, line)) = doc.top.first() {
        return Err(format!(
            "{file}:{line}: `{key}` must come after a `[[suffix]]` header"
        ));
    }
    let mut entries = Vec::new();
    for (name, header_line, pairs) in doc.tables {
        let at = format!("{file}:{header_line}");
        if name != "suffix" {
            return Err(format!(
                "{at}: unknown header `[[{name}]]`; use `[[suffix]]`"
            ));
        }
        let (mut label, mut class, mut harmony, mut forms) = (None, None, None, None);
        let mut buffer = "None".to_owned();
        let mut min_stem_syllables = 1;
        let mut enabled = true;
        for (key, value, line) in pairs {
            match key.as_str() {
                "label" => label = Some(take_str(file, &key, value, line, None)?),
                "class" => class = Some(take_str(file, &key, value, line, Some(CLASSES))?),
                "harmony" => harmony = Some(take_str(file, &key, value, line, Some(HARMONIES))?),
                "buffer" => buffer = take_str(file, &key, value, line, Some(BUFFERS))?,
                // Written for people; the engine does not read it.
                "surface" => {
                    take_str(file, &key, value, line, None)?;
                }
                "min_stem_syllables" => match value {
                    Value::Int(n) if n >= 0 => min_stem_syllables = n as usize,
                    v => return Err(wrong(file, line, &key, "a whole number 0 or more", &v)),
                },
                "enabled" => match value {
                    Value::Bool(b) => enabled = b,
                    v => return Err(wrong(file, line, &key, "true or false", &v)),
                },
                "forms" => match value {
                    Value::List(list) => forms = Some(check_forms(file, line, list)?),
                    v => return Err(wrong(file, line, &key, "a list of strings", &v)),
                },
                k => {
                    return Err(format!(
                        "{file}:{line}: unknown key `{k}`; allowed keys are {SUFFIX_KEYS:?}"
                    ))
                }
            }
        }
        let missing = |k: &str| format!("{at}: this `[[suffix]]` has no `{k}`");
        let label = label.ok_or_else(|| missing("label"))?;
        if label.is_empty() {
            return Err(format!("{at}: `label` is empty"));
        }
        let forms = forms.ok_or_else(|| missing("forms"))?;
        entries.push(Entry {
            label,
            class: class.ok_or_else(|| missing("class"))?,
            harmony: harmony.ok_or_else(|| missing("harmony"))?,
            buffer,
            forms,
            min_stem_syllables,
            enabled,
        });
    }
    Ok(entries)
}

/// Write the enabled entries as a Rust expression of type `&[SuffixDef]`.
pub fn render(entries: &[Entry]) -> String {
    let mut out = String::from(
        "// Generated by build.rs from crates/oz-core/suffix-tables/. Do not edit.\n&[\n",
    );
    for e in entries.iter().filter(|e| e.enabled) {
        let forms: Vec<String> = e.forms.iter().map(|f| format!("{f:?}")).collect();
        writeln!(
            out,
            "    SuffixDef {{ label: {:?}, class: SuffixClass::{}, harmony: HarmonyReq::{}, buffer: Buffer::{}, forms: &[{}], min_stem_syllables: {} }},",
            e.label,
            e.class,
            e.harmony,
            e.buffer,
            forms.join(", "),
            e.min_stem_syllables
        )
        .unwrap();
    }
    out.push_str("]\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: &str = r#"# comment
[[suffix]]
label   = "Plural"  # trailing comment
class   = "NounInflection"
surface = 'lAr'
forms   = [
  "ler", # front
  "lar",
]
harmony = "MatchBackness"
buffer  = "None"
min_stem_syllables = 1
"#;

    fn plural() -> Entry {
        Entry {
            label: "Plural".into(),
            class: "NounInflection".into(),
            harmony: "MatchBackness".into(),
            buffer: "None".into(),
            forms: vec!["ler".into(), "lar".into()],
            min_stem_syllables: 1,
            enabled: true,
        }
    }

    #[test]
    fn reads_one_entry() {
        assert_eq!(parse_table("t.toml", ONE).unwrap(), vec![plural()]);
    }

    #[test]
    fn windows_line_ends_and_bom_read_the_same() {
        let crlf = format!("\u{feff}{}", ONE.replace('\n', "\r\n"));
        assert_eq!(parse_table("t.toml", &crlf).unwrap(), vec![plural()]);
    }

    #[test]
    fn defaults_and_disabled_entries() {
        let src = r#"[[suffix]]
label = "X"
class = "Derivational"
forms = ["ca"]
harmony = "Any"
enabled = false
"#;
        let e = &parse_table("t.toml", src).unwrap()[0];
        assert_eq!(
            (e.buffer.as_str(), e.min_stem_syllables, e.enabled),
            ("None", 1, false)
        );
        assert_eq!(render(std::slice::from_ref(e)), render(&[]));
    }

    #[test]
    fn escapes_in_strings() {
        let src = r#"[[suffix]]
label = "a\u00e7\"b"
class = "Derivational"
forms = ["\u00e7a"]
harmony = "Any"
"#;
        let e = &parse_table("t.toml", src).unwrap()[0];
        assert_eq!((e.label.as_str(), e.forms[0].as_str()), ("aç\"b", "ça"));
    }

    #[test]
    fn rejects_mistakes_with_file_and_line() {
        let bad = [
            (
                "[[suffix]]\nlabel = \"X\"\nharmoy = \"Any\"\n",
                "t.toml:3: unknown key `harmoy`",
            ),
            (
                "[[suffix]]\nlabel = \"X\"\nlabel = \"Y\"\n",
                "t.toml:3: the key `label` is given twice",
            ),
            (
                "[[suffix]]\nlabel = \"X\"\nclass = \"Noun\"\n",
                "t.toml:3: `class = \"Noun\"` is not allowed",
            ),
            (
                "[[suffix]]\nlabel = \"X\"\nclass = \"Derivational\"\nharmony = \"Any\"\n",
                "t.toml:1: this `[[suffix]]` has no `forms`",
            ),
            (
                "[[suffix]]\nforms = [\"Lar\"]\n",
                "form \"Lar\" must be lower-case",
            ),
            (
                "[[suffix]]\nforms = [\"la\", \"la\"]\n",
                "form \"la\" is listed twice",
            ),
            ("[[suffix]]\nforms = [\"la\"\n", "missing its closing `]`"),
            (
                "[[suffix]]\nlabel = \"X\nclass = 1\n",
                "t.toml:2: a string is missing its closing quote",
            ),
            ("[suffix]\n", "t.toml:1: only `[[suffix]]` headers"),
            (
                "label = \"X\"\n",
                "t.toml:1: `label` must come after a `[[suffix]]` header",
            ),
            (
                "[[suffix]]\nlabel = \"X\" class = \"Any\"\n",
                "t.toml:2: unexpected 'c'",
            ),
            (
                "[[suffix]]\nmin_stem_syllables = 1.5\n",
                "t.toml:2: unsupported value",
            ),
            (
                "[[suffix]]\nenabled = \"no\"\n",
                "t.toml:2: `enabled` must be true or false",
            ),
        ];
        for (src, want) in bad {
            let got = parse_table("t.toml", src).unwrap_err();
            assert!(
                got.contains(want),
                "input {src:?}\n got: {got}\nwant: {want}"
            );
        }
    }

    #[test]
    fn index_lists_files_in_order() {
        let src = "files = [\n  \"b.toml\",\n  \"a.toml\",\n]\n";
        let index = parse_index("index.toml", src).unwrap();
        assert_eq!(index.files, ["b.toml", "a.toml"]);
        assert!(index.exceptions.is_empty());
        let src = "files = [\"a.toml\"]\nexceptions = [\"x.toml\"]\n";
        assert_eq!(
            parse_index("index.toml", src).unwrap().exceptions,
            ["x.toml"]
        );
        assert!(
            parse_index("index.toml", "files = [\"a.toml\", \"a.toml\"]\n")
                .unwrap_err()
                .contains("listed twice")
        );
        assert!(parse_index(
            "index.toml",
            "files = [\"a.toml\"]\nexceptions = [\"a.toml\"]\n"
        )
        .unwrap_err()
        .contains("listed twice"));
        assert!(parse_index("index.toml", "order = []\n")
            .unwrap_err()
            .contains("unknown key `order`"));
    }

    #[test]
    fn reads_exceptions_sorted_by_form() {
        let src = r#"# comment
[[exception]]
lemma = "o"
note  = "pronominal n"
forms = ["onu", "ona"]

[[exception]]
lemma = "ben"
forms = ["bana"]
"#;
        let list = parse_exceptions("x.toml", src).unwrap();
        assert_eq!(list.len(), 3);
        assert_eq!(
            (list[2].form.as_str(), list[2].lemma.as_str()),
            ("bana", "ben")
        );
        let out = render_exceptions(&list);
        let bana = out.find("(\"bana\", \"ben\")").unwrap();
        let ona = out.find("(\"ona\", \"o\")").unwrap();
        let onu = out.find("(\"onu\", \"o\")").unwrap();
        assert!(bana < ona && ona < onu);
    }

    #[test]
    fn rejects_bad_exceptions() {
        let bad = [
            ("[[exception]]\nforms = [\"ona\"]\n", "has no `lemma`"),
            ("[[exception]]\nlemma = \"o\"\n", "has no `forms`"),
            (
                "[[exception]]\nlemma = \"kendi\"\nforms = [\"ken\"]\n",
                "longer than the form",
            ),
            (
                "[[exception]]\nlemma = \"o\"\nforms = [\"on\"]\n\
                 [[exception]]\nlemma = \"on\"\nforms = [\"on\"]\n",
                "already listed",
            ),
            ("[[exception]]\nlemma = \"O\"\n", "must be lower-case"),
            (
                "[[exception]]\nlemma = \"ş\"\nforms = [\"şş\"]\n",
                "has no vowel",
            ),
            ("[[suffix]]\nlemma = \"o\"\n", "use `[[exception]]`"),
            (
                "[[exception]]\nlemma = \"o\"\nlabel = \"x\"\n",
                "unknown key `label`",
            ),
        ];
        for (src, want) in bad {
            let got = parse_exceptions("x.toml", src).unwrap_err();
            assert!(
                got.contains(want),
                "input {src:?}\n got: {got}\nwant: {want}"
            );
        }
    }

    #[test]
    fn render_is_a_rust_expression() {
        let out = render(&[plural()]);
        assert!(out.contains(
            "SuffixDef { label: \"Plural\", class: SuffixClass::NounInflection, harmony: HarmonyReq::MatchBackness, buffer: Buffer::None, forms: &[\"ler\", \"lar\"], min_stem_syllables: 1 },"
        ));
        assert!(out.trim_end().ends_with(']'));
    }
}
