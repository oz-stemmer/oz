use oz_core::{Stemmer, StemmerConfig};
use std::io::{self, BufRead, BufReader, BufWriter, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let aggressive = args.iter().any(|a| a == "--aggressive");
    let json = args.iter().any(|a| a == "--json");

    let config = StemmerConfig {
        aggressive,
        ..Default::default()
    };
    let stemmer = Stemmer::new(config);

    // Read and write in large blocks: writing each line on its own took more time than
    // stemming. The output is flushed whenever no whole line is left to read, before
    // waiting for more input, so a program that sends one word and waits gets its stem
    // at once.
    let mut input = BufReader::with_capacity(64 * 1024, io::stdin().lock());
    let mut out = BufWriter::with_capacity(64 * 1024, io::stdout().lock());
    let mut bytes = Vec::new();
    loop {
        // The reader went away (for example `oz < words.txt | head`): stop quietly.
        if !input.buffer().contains(&b'\n') && out.flush().is_err() {
            return;
        }
        bytes.clear();
        // Read raw bytes: a line that is not valid UTF-8 is read with U+FFFD in place of the
        // bad bytes instead of stopping the program.
        match input.read_until(b'\n', &mut bytes) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                let _ = out.flush();
                eprintln!("oz: cannot read the input: {e}");
                std::process::exit(1);
            }
        }
        let line = String::from_utf8_lossy(&bytes);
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
        // The reader went away: stop quietly.
        if written.is_err() {
            return;
        }
    }
    let _ = out.flush();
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
