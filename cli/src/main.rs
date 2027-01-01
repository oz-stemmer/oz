use oz_core::{Stemmer, StemmerConfig};
use std::io::{self, BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let aggressive = args.iter().any(|a| a == "--aggressive");
    let json = args.iter().any(|a| a == "--json");

    let config = StemmerConfig {
        aggressive,
        ..Default::default()
    };
    let stemmer = Stemmer::new(config);

    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    // Split on raw bytes: a line that is not valid UTF-8 is read with U+FFFD in place of the
    // bad bytes instead of stopping the program.
    for line in stdin.lock().split(b'\n') {
        let line = match line {
            Ok(line) => line,
            Err(e) => {
                eprintln!("oz: cannot read the input: {e}");
                std::process::exit(1);
            }
        };
        let line = String::from_utf8_lossy(&line);
        let word = line.trim();
        if word.is_empty() {
            continue;
        }

        let written = if json {
            let analysis = stemmer.analyze(word);
            // Minimal JSON without pulling in serde_json as a dep yet.
            writeln!(
                out,
                r#"{{"input":"{input}","stem":"{stem}","confidence":{conf:.3}}}"#,
                input = json_escape(&analysis.input),
                stem = json_escape(&analysis.stem),
                conf = analysis.confidence,
            )
        } else {
            writeln!(out, "{}", stemmer.stem(word))
        };
        // The reader went away (for example `oz < words.txt | head`): stop quietly.
        if written.is_err() {
            return;
        }
    }
}

/// Escape a string for use inside JSON double quotes.
fn json_escape(s: &str) -> String {
    let mut escaped = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            c if (c as u32) < 0x20 => escaped.push_str(&format!("\\u{:04x}", c as u32)),
            c => escaped.push(c),
        }
    }
    escaped
}
