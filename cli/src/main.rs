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
    let mut line = String::new();
    loop {
        if !input.buffer().contains(&b'\n') {
            out.flush().expect("Failed to write stdout");
        }
        line.clear();
        if input.read_line(&mut line).expect("Failed to read stdin") == 0 {
            break;
        }
        let word = line.trim();
        if word.is_empty() {
            continue;
        }

        if json {
            let analysis = stemmer.analyze(word);
            // Minimal JSON without pulling in serde_json as a dep yet.
            writeln!(
                out,
                r#"{{"input":"{input}","stem":"{stem}","confidence":{conf:.3}}}"#,
                input = analysis.input,
                stem = analysis.stem,
                conf = analysis.confidence,
            )
            .expect("Failed to write stdout");
        } else {
            writeln!(out, "{}", stemmer.stem(word)).expect("Failed to write stdout");
        }
    }
}
