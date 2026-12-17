use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn reads_combined_source_from_stdin_without_prelude() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_soil-wasm"))
        .args(["--stdin", "--no-prelude", "--no-call"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn soil-wasm");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(b"(println (+ 20 22))\n")
        .expect("write source");
    let output = child.wait_with_output().expect("wait");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "42");
}
