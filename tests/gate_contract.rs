//! The contract: a gate can never skip quietly.
//!
//! These tests assert on the *real* stderr of a *real* process, not on a string the
//! library handed back. A notice that exists only as a return value would not prove
//! anything — the whole defect being fixed is a skip nobody sees.
//!
//! The child fixtures are `#[ignore]`d rather than marker-gated, so that this file
//! contains no silent skip of its own. The parent drives them with `--ignored --exact`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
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
    assert_eq!(got, Some(PathBuf::from(dir)));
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
