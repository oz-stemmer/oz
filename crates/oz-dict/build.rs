//! Compiles `roots.tsv` (root -> word classes) and `alternations.tsv` (stem shape -> index of its
//! root) into FST maps in `OUT_DIR`, plus the list of those roots as Rust code. `src/lib.rs`
//! embeds all three.
//!
//! The environment variable `OZ_DICT` chooses the list at build time: `open` (the default)
//! reads `data-open/`, `zemberek` reads `data/`.

use std::{env, fmt::Write as _, fs, path::PathBuf};

/// Must match the constants in `src/lib.rs` (`kind`).
fn kind_bits(kinds: &str) -> u64 {
    kinds.chars().fold(0, |bits, c| {
        bits | match c {
            'N' => 1,
            'V' => 2,
            'C' => 4,
            'P' => 8,
            'F' => 16,
            other => panic!("unknown kind {other:?} in roots.tsv"),
        }
    })
}

/// Data lines of a TSV file: no blank lines, no `#` comments, no trailing `\r`.
fn rows(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            l.split_once('\t')
                .expect("each line must be two fields separated by a tab")
        })
}

fn main() {
    println!("cargo:rerun-if-env-changed=OZ_DICT");
    // Unset or empty means the default list.
    let source = env::var("OZ_DICT")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "open".to_owned());
    let folder = match source.as_str() {
        "zemberek" => "data",
        "open" => "data-open",
        other => panic!("OZ_DICT must be `open` or `zemberek`, not {other:?}"),
    };
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let data = manifest.join(folder);
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let roots_path = data.join("roots.tsv");
    let alts_path = data.join("alternations.tsv");
    println!("cargo:rerun-if-changed={}", roots_path.display());
    println!("cargo:rerun-if-changed={}", alts_path.display());

    let text = fs::read_to_string(&roots_path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", roots_path.display()));
    let mut builder = fst::MapBuilder::memory();
    for (word, kinds) in rows(&text) {
        builder
            .insert(word, kind_bits(kinds))
            .unwrap_or_else(|e| panic!("roots.tsv must be sorted by bytes without repeats: {e}"));
    }
    fs::write(out.join("roots.fst"), builder.into_inner().unwrap()).unwrap();

    let text = fs::read_to_string(&alts_path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", alts_path.display()));
    let mut builder = fst::MapBuilder::memory();
    let mut code = String::from("static ALTERNATION_ROOTS: &[&str] = &[\n");
    for (i, (surface, root)) in rows(&text).enumerate() {
        builder.insert(surface, i as u64).unwrap_or_else(|e| {
            panic!("alternations.tsv must be sorted by bytes without repeats: {e}")
        });
        writeln!(code, "    {root:?},").unwrap();
    }
    code.push_str("];\n");
    writeln!(code, "const SOURCE: &str = {source:?};").unwrap();
    fs::write(out.join("alternations.fst"), builder.into_inner().unwrap()).unwrap();
    fs::write(out.join("alternations.rs"), code).unwrap();
}
