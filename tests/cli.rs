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

#[test]
fn versus_writes_two_rows_per_deal() {
    let path = std::env::temp_dir().join(format!("domins-{}.csv", std::process::id()));
    let file = path.to_str().expect("utf-8 path");
    let args = [
        "versus", "-a", "random", "-b", "greedy", "-g", "3", "--seed", "1", "--csv", file,
    ];
    let (ok, out) = domins(&args, "");
    assert!(ok, "{out}");
    let csv = std::fs::read_to_string(&path).expect("csv file");
    let _ = std::fs::remove_file(&path);
    assert_eq!(csv.lines().count(), 7, "{csv}");
    assert!(csv.starts_with("seed,policy_a"), "{csv}");
}

#[test]
fn old_play_mode_flag_still_works() {
    for flag in ["-r", "--rules", "-m", "--mode"] {
        let (ok, out) = domins(&["play", flag, "spilang", "-f", "1"], "q\ny\n");
        assert!(ok, "{flag}: {out}");
    }
}

#[test]
fn zero_games_or_worlds_are_rejected() {
    for args in [
        &["sim", "-g", "0"][..],
        &["sim", "-w", "0"],
        &["versus", "-a", "greedy", "-b", "greedy", "-g", "0"],
    ] {
        let (ok, out) = domins(args, "");
        assert!(!ok, "{args:?}: {out}");
    }
}
