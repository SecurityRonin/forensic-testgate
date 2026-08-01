//! The contract: a gate can never skip quietly.
//!
//! These tests assert on the *real* stderr of a *real* process, not on a string the
//! library handed back. A notice that exists only as a return value would not prove
//! anything — the whole defect being fixed is a skip nobody sees.
//!
//! The child fixtures are `#[ignore]`d rather than marker-gated, so that this file
//! contains no silent skip of its own. The parent drives them with `--ignored --exact`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::{Command, Output};

/// A variable that must never exist in any environment this suite runs in.
const ABSENT: &str = "FORENSIC_TESTGATE_DEFINITELY_UNSET_VAR";

fn run_child(test_name: &str, env: &[(&str, &str)]) -> Output {
    let exe = std::env::current_exe().unwrap();
    let mut cmd = Command::new(exe);
    cmd.args([test_name, "--exact", "--ignored", "--nocapture"]);
    cmd.env_remove(ABSENT);
    cmd.env_remove("FORENSIC_TESTGATE_STRICT");
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().unwrap()
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

// ---------------------------------------------------------------- child fixtures

#[test]
#[ignore = "child fixture driven by the parent contract tests"]
fn child_gated_unset() {
    assert!(forensic_testgate::gated(ABSENT).is_none());
}

#[test]
#[ignore = "child fixture driven by the parent contract tests"]
fn child_gated_value_unset() {
    assert!(forensic_testgate::gated_value(ABSENT).is_none());
}

#[test]
#[ignore = "child fixture driven by the parent contract tests"]
fn child_gated_set_but_missing() {
    let _ = forensic_testgate::gated("FORENSIC_TESTGATE_POINTS_NOWHERE");
}

#[test]
#[ignore = "child fixture driven by the parent contract tests"]
fn child_gated_file_dir_unset() {
    assert!(forensic_testgate::gated_file(ABSENT, "anything.img").is_none());
}

#[test]
#[ignore = "child fixture driven by the parent contract tests"]
fn child_gated_file_entry_absent() {
    assert!(
        forensic_testgate::gated_file("FORENSIC_TESTGATE_REAL_DIR", "definitely-absent.img")
            .is_none()
    );
}

// ------------------------------------------------------------- the core contract

#[test]
fn unset_gate_emits_a_skip_notice_naming_the_variable() {
    let out = run_child("child_gated_unset", &[]);
    let err = stderr_of(&out);
    assert!(
        err.contains(ABSENT),
        "skip notice must name the variable; stderr was:\n{err}"
    );
    assert!(
        err.to_lowercase().contains("skip"),
        "skip notice must say it is skipping; stderr was:\n{err}"
    );
    assert!(
        out.status.success(),
        "an unset gate is a skip, not a failure"
    );
}

#[test]
fn unset_gate_returns_none() {
    assert!(forensic_testgate::gated(ABSENT).is_none());
}

#[test]
fn gated_value_unset_emits_a_skip_notice_naming_the_variable() {
    let out = run_child("child_gated_value_unset", &[]);
    let err = stderr_of(&out);
    assert!(
        err.contains(ABSENT),
        "gated_value skip notice must name the variable; stderr was:\n{err}"
    );
    assert!(err.to_lowercase().contains("skip"));
}

#[test]
fn a_set_variable_pointing_at_an_existing_path_is_returned() {
    let dir = std::env::temp_dir();
    std::env::set_var("FORENSIC_TESTGATE_EXISTING_PATH", &dir);
    let got = forensic_testgate::gated("FORENSIC_TESTGATE_EXISTING_PATH");
    std::env::remove_var("FORENSIC_TESTGATE_EXISTING_PATH");
    assert_eq!(got, Some(dir));
}

/// The unset-vs-missing distinction. A variable set to a path that is not there is a
/// misconfiguration — the operator asked for the test to run — so it must NOT degrade
/// into the same "skipped" reading as never having set it.
#[test]
fn a_set_variable_pointing_at_a_missing_path_fails_loudly() {
    let out = run_child(
        "child_gated_set_but_missing",
        &[(
            "FORENSIC_TESTGATE_POINTS_NOWHERE",
            "/no/such/corpus/anywhere",
        )],
    );
    let err = stderr_of(&out);
    assert!(
        !out.status.success(),
        "a variable pointing at a missing path must fail, not skip; stderr was:\n{err}"
    );
    assert!(
        err.contains("FORENSIC_TESTGATE_POINTS_NOWHERE"),
        "the failure must name the variable; stderr was:\n{err}"
    );
    assert!(
        err.contains("/no/such/corpus/anywhere"),
        "the failure must show the offending value; stderr was:\n{err}"
    );
}

/// The two skip reasons must be distinguishable in the output, not one generic notice.
#[test]
fn unset_and_missing_produce_different_messages() {
    let unset = stderr_of(&run_child("child_gated_unset", &[]));
    let missing = stderr_of(&run_child(
        "child_gated_set_but_missing",
        &[(
            "FORENSIC_TESTGATE_POINTS_NOWHERE",
            "/no/such/corpus/anywhere",
        )],
    ));
    assert_ne!(
        unset.contains("unset"),
        missing.contains("unset"),
        "unset and set-but-missing must not read identically"
    );
}

/// Strict mode is how CI proves a gate is *able* to fire. A gate that has never run
/// is worse than one that skips, and only a hard failure surfaces it.
#[test]
fn strict_mode_turns_an_unset_skip_into_a_failure() {
    let out = run_child("child_gated_unset", &[("FORENSIC_TESTGATE_STRICT", "1")]);
    let err = stderr_of(&out);
    assert!(
        !out.status.success(),
        "under FORENSIC_TESTGATE_STRICT an unset gate must fail; stderr was:\n{err}"
    );
    assert!(
        err.contains(ABSENT),
        "strict failure must name the variable"
    );
}

#[test]
fn strict_mode_is_off_by_default() {
    let out = run_child("child_gated_unset", &[]);
    assert!(out.status.success());
}

// ------------------------------------------- a named fixture inside a gated corpus

/// The `dir.join(name)` + `if !path.exists() { return }` shape is the fleet's most
/// common gate, and both halves of it skip quietly today. The missing *entry* is a
/// skip rather than a failure — a corpus directory legitimately holds a subset of the
/// fixtures — but it must still say so, and name what it looked for.
#[test]
fn gated_file_with_an_unset_dir_emits_a_notice_naming_the_variable() {
    let out = run_child("child_gated_file_dir_unset", &[]);
    let err = stderr_of(&out);
    assert!(
        err.contains(ABSENT),
        "must name the variable; stderr:\n{err}"
    );
    assert!(err.to_lowercase().contains("skip"));
    assert!(out.status.success());
}

#[test]
fn gated_file_with_a_present_dir_but_absent_entry_names_both() {
    let dir = std::env::temp_dir();
    let out = run_child(
        "child_gated_file_entry_absent",
        &[("FORENSIC_TESTGATE_REAL_DIR", &dir.to_string_lossy())],
    );
    let err = stderr_of(&out);
    assert!(
        err.contains("FORENSIC_TESTGATE_REAL_DIR"),
        "must name the variable; stderr:\n{err}"
    );
    assert!(
        err.contains("definitely-absent.img"),
        "must name the fixture it looked for; stderr:\n{err}"
    );
    assert!(
        out.status.success(),
        "an absent entry in a present corpus is a skip, not a failure"
    );
}

#[test]
fn gated_file_returns_the_path_when_the_entry_is_there() {
    let dir = std::env::temp_dir().join("forensic-testgate-selftest");
    std::fs::create_dir_all(&dir).unwrap();
    let entry = dir.join("present.img");
    std::fs::write(&entry, b"x").unwrap();
    std::env::set_var("FORENSIC_TESTGATE_PRESENT_DIR", &dir);
    let got = forensic_testgate::gated_file("FORENSIC_TESTGATE_PRESENT_DIR", "present.img");
    std::env::remove_var("FORENSIC_TESTGATE_PRESENT_DIR");
    assert_eq!(got, Some(entry));
}
