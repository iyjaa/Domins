//! End-to-end checks that run the real binary.
use std::io::Write;
use std::process::{Command, Stdio};

fn domins(args: &[&str], input: &str) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_domins"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start domins");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write input");
    let out = child.wait_with_output().expect("wait");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.success(), text)
}

#[test]
fn play_recommends_a_tile() {
    let (ok, out) = domins(&["play", "-f", "1"], "00 12 34 56 11 22 33\nq\ny\n");
    assert!(ok, "{out}");
    assert!(out.contains("Recommended:"), "{out}");
    assert!(out.contains("Goodbye"), "{out}");
}

#[test]
fn explain_shows_measured_numbers() {
    let input = "00 12 34 56 11 22 33\nq\ny\n";
    let (ok, out) = domins(&["play", "-f", "1", "--explain"], input);
    assert!(ok, "{out}");
    assert!(
        out.contains("opp passes") && out.contains("worlds"),
        "{out}"
    );
}

#[test]
fn sim_reports_a_difference() {
    let (ok, out) = domins(&["sim", "-g", "2", "-w", "2"], "");
    assert!(ok, "{out}");
    assert!(out.contains("Difference:"), "{out}");
}

#[test]
fn unknown_option_fails() {
    let (ok, _) = domins(&["play", "--nope"], "");
    assert!(!ok);
}

#[test]
fn versus_reports_both_policies() {
    let args = [
        "versus", "-a", "greedy", "-b", "greedy", "-g", "5", "--seed", "1",
    ];
    let (ok, out) = domins(&args, "");
    assert!(ok, "{out}");
    assert!(out.contains("50.0%"), "{out}");
}
