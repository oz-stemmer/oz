//! The `oz` command must not crash on unusual input or when its reader stops early.

use std::io::{Read, Write};
use std::process::{Command, Stdio};

fn run(args: &[&str], input: &[u8]) -> (bool, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_oz"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start oz");
    child.stdin.take().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().expect("wait for oz");
    (
        output.status.success(),
        String::from_utf8(output.stdout).expect("oz prints UTF-8"),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn invalid_utf8_line_does_not_stop_the_program() {
    let (ok, stdout, stderr) = run(&[], b"evler\n\xff\xfe\nkitaplar\n");
    assert!(ok, "oz failed: {stderr}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 3, "output: {stdout:?}");
    assert_eq!(lines[0], "ev");
    assert_eq!(lines[2], "kitap");
}

#[test]
fn windows_line_endings_are_accepted() {
    let (ok, stdout, _) = run(&[], b"evler\r\nkitaplar\r\n");
    assert!(ok);
    assert_eq!(stdout, "ev\nkitap\n");
}

#[test]
fn json_output_escapes_quotes_backslashes_and_control_characters() {
    let (ok, stdout, stderr) = run(&["--json"], "ev\"ler\nev\\ler\nev\u{1}ler\n".as_bytes());
    assert!(ok, "oz failed: {stderr}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 3, "output: {stdout:?}");
    assert!(
        lines[0].starts_with(r#"{"input":"ev\"ler","stem":"#),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].starts_with(r#"{"input":"ev\\ler","stem":"#),
        "{}",
        lines[1]
    );
    assert!(
        lines[2].starts_with(r#"{"input":"ev\u0001ler","stem":"#),
        "{}",
        lines[2]
    );
}

#[test]
fn closed_output_pipe_is_not_a_crash() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_oz"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start oz");
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || {
        let chunk = "evler\n".repeat(10_000);
        for _ in 0..50 {
            if stdin.write_all(chunk.as_bytes()).is_err() {
                break; // oz has stopped reading: expected
            }
        }
    });
    let mut stdout = child.stdout.take().unwrap();
    let mut first = [0u8; 3];
    stdout.read_exact(&mut first).unwrap();
    assert_eq!(&first, b"ev\n");
    drop(stdout); // like `oz < words.txt | head -1`

    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    child.wait().unwrap();
    writer.join().unwrap();
    assert!(!stderr.contains("panicked"), "oz panicked: {stderr}");
}
