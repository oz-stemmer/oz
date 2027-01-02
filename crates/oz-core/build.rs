//! Builds `SUFFIX_TABLE` and the table of irregular forms from the TOML files in
//! `suffix-tables/` (next to this file).
//!
//! The suffix files listed in `files` in `suffix-tables/index.toml` are read in that order
//! and written to `$OUT_DIR/suffix_table.rs`, which `src/suffix.rs` includes. The files in
//! `exceptions` are written to `$OUT_DIR/exceptions.rs`, which `src/exceptions.rs` includes.
//! A mistake in a table stops the build with the file and line.

#[path = "build/suffix_tables.rs"]
mod suffix_tables;

use std::{env, fs, path::PathBuf, process};

const INDEX: &str = "index.toml";

fn main() {
    if let Err(msg) = run() {
        eprintln!("error in the suffix tables: {msg}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let manifest =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("CARGO_MANIFEST_DIR is not set")?);
    let dir = manifest.join("suffix-tables");
    // A directory here makes Cargo rerun this script when any file in it changes.
    println!("cargo:rerun-if-changed={}", dir.display());

    let read = |name: &str| {
        fs::read_to_string(dir.join(name))
            .map_err(|e| format!("cannot read {}: {e}", dir.join(name).display()))
    };
    let index = suffix_tables::parse_index(INDEX, &read(INDEX)?)?;
    let files = &index.files;

    // Every table file must be listed, so none is silently left out.
    let listing = fs::read_dir(&dir).map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
    for item in listing {
        let name = item
            .map_err(|e| e.to_string())?
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".toml")
            && name != INDEX
            && !files.contains(&name)
            && !index.exceptions.contains(&name)
        {
            return Err(format!(
                "{name} is not listed in `files` or `exceptions` in {INDEX}; add it there"
            ));
        }
    }

    let mut entries = Vec::new();
    for name in files {
        entries.extend(suffix_tables::parse_table(name, &read(name)?)?);
    }
    let mut exceptions = Vec::new();
    for name in &index.exceptions {
        let more = suffix_tables::parse_exceptions(name, &read(name)?)?;
        if let Some(e) = more.iter().find(|e| {
            exceptions
                .iter()
                .any(|x: &suffix_tables::Exception| x.form == e.form)
        }) {
            return Err(format!(
                "{name}: the form {:?} is listed in two files",
                e.form
            ));
        }
        exceptions.extend(more);
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?);
    let write = |file: &str, text: String| {
        let out = out_dir.join(file);
        fs::write(&out, text).map_err(|e| format!("cannot write {}: {e}", out.display()))
    };
    write("suffix_table.rs", suffix_tables::render(&entries))?;
    write(
        "exceptions.rs",
        suffix_tables::render_exceptions(&exceptions),
    )
}
