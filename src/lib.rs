//! Loud-by-construction environment gates for oracle-backed tests.
//!
//! A differential test that validates a parser against an independent oracle is only
//! evidence when it *runs*. Gated behind an unset environment variable it returns
//! green, and a green skip is indistinguishable from a green pass.
//!
//! This crate removes the quiet variant from the vocabulary. There is no `try_` or
//! `quiet_` twin of [`gated`] to reach for: the notice is emitted by the resolver, on
//! the library side of the seam, so a caller cannot omit it — not even by accident.
//!
//! ```no_run
//! # fn main() {
//! let Some(corpus) = forensic_testgate::gated("QCOW2_CORPUS_DIR") else { return };
//! // ... the test body runs only when the corpus is really there
//! # }
//! ```
//!
//! # The three outcomes
//!
//! | Variable state | Result | Why |
//! |---|---|---|
//! | unset (or empty) | notice on stderr, `None` | no corpus available; a legitimate skip |
//! | set, path exists | `Some(path)` | the test runs |
//! | set, path missing | **panic** | misconfiguration — see below |
//!
//! ## Why set-but-missing fails instead of skipping
//!
//! Setting the variable *is* the operator saying "run this test." If the path it names
//! is not there, degrading that to the same "skipped" reading as never having set it
//! discards unambiguous intent, and hides a broken corpus behind a green suite. The two
//! states are different failures and they get different messages. The escape hatch for
//! "I don't have this corpus" is to leave the variable unset, which is exactly what it
//! means.
//!
//! Point [`gated`] at filesystem paths. For a gate whose value is *not* a path — a bare
//! command name resolved via `PATH`, an account name, a connection string — use
//! [`gated_value`], which cannot check existence and does not pretend to.
//!
//! # Strict mode
//!
//! `cargo test` captures stderr and only replays it for *failing* tests, so a skip
//! notice is visible under `--nocapture` but easy to miss otherwise. Setting
//! `FORENSIC_TESTGATE_STRICT=1` turns every skip into a hard failure. That is the
//! mechanism for the question a notice cannot answer on its own: *has this gate ever
//! been able to fire?* A CI job with the corpora mounted and `STRICT=1` set fails if
//! any gate is unsatisfied, so a test that has never run once cannot hide.

#![forbid(unsafe_code)]

use std::path::PathBuf;

/// Set to a non-empty value other than `0` to turn every skip into a failure.
pub const STRICT_VAR: &str = "FORENSIC_TESTGATE_STRICT";

const TAG: &str = "forensic-testgate";

fn strict_enabled() -> bool {
    match std::env::var(STRICT_VAR) {
        Ok(v) => !v.is_empty() && v != "0",
        Err(_) => false,
    }
}

fn unset_notice(var: &str) -> String {
    format!(
        "SKIP [{TAG}]: {var} is unset — this test did not run. \
         Set {var} to the fixture it gates on to run it."
    )
}

fn empty_notice(var: &str) -> String {
    format!(
        "SKIP [{TAG}]: {var} is set but empty — this test did not run. \
         An empty value is treated as absent."
    )
}

fn missing_notice(var: &str, value: &str) -> String {
    format!(
        "[{TAG}]: {var} is set to \"{value}\" but no such path exists. \
         The variable is set, so this test was meant to run — a missing corpus is a \
         misconfiguration, not a skip. Unset {var} if the fixture is genuinely unavailable."
    )
}

fn absent_entry_notice(var: &str, dir: &str, name: &str) -> String {
    format!(
        "SKIP [{TAG}]: {var} points at \"{dir}\", which does not contain \"{name}\" — \
         this test did not run. The corpus is present but incomplete."
    )
}

/// Emit the notice and skip — or, under strict mode, fail.
fn miss<T>(msg: &str) -> Option<T> {
    assert!(!strict_enabled(), "{msg}");
    eprintln!("{msg}");
    None
}

fn resolve(var: &str) -> Option<String> {
    let Ok(raw) = std::env::var(var) else {
        return miss(&unset_notice(var));
    };
    if raw.trim().is_empty() {
        return miss(&empty_notice(var));
    }
    Some(raw)
}

/// Resolve a filesystem path from `var`, always reporting when the gate does not open.
///
/// Returns `None` (with a notice on stderr) when `var` is unset or empty.
///
/// # Panics
///
/// Panics when `var` is set to a path that does not exist, and — under
/// [`STRICT_VAR`] — when it is unset or empty.
pub fn gated(var: &str) -> Option<PathBuf> {
    let raw = resolve(var)?;
    let path = PathBuf::from(&raw);
    assert!(path.exists(), "{}", missing_notice(var, &raw));
    Some(path)
}

/// Resolve `name` inside the corpus directory named by `var`.
///
/// This is the `dir.join(name)` + "is it actually there?" shape, with both halves made
/// loud. An absent *entry* is a skip rather than a failure — unlike a corpus directory
/// that is not there at all, a corpus legitimately holds only some of the fixtures —
/// but the notice names both the variable and the entry it looked for.
///
/// # Panics
///
/// Panics when `var` names a directory that does not exist, and — under
/// [`STRICT_VAR`] — when the variable is unset or the entry is absent.
pub fn gated_file(var: &str, name: &str) -> Option<PathBuf> {
    let dir = gated(var)?;
    let entry = dir.join(name);
    if !entry.exists() {
        return miss(&absent_entry_notice(var, &dir.to_string_lossy(), name));
    }
    Some(entry)
}

/// Resolve a non-path value from `var`, always reporting when the gate does not open.
///
/// Use this for gates whose value is not a filesystem path — a bare command name
/// resolved through `PATH`, an account name, a connection string. No existence check is
/// possible for such a value, and this function does not pretend otherwise.
///
/// # Panics
///
/// Under [`STRICT_VAR`], panics when `var` is unset or empty.
pub fn gated_value(var: &str) -> Option<String> {
    resolve(var)
}

#[cfg(test)]
mod tests {
    use super::{empty_notice, missing_notice, unset_notice};

    #[test]
    fn every_notice_names_the_variable() {
        for msg in [
            unset_notice("SOME_VAR"),
            empty_notice("SOME_VAR"),
            missing_notice("SOME_VAR", "/nowhere"),
        ] {
            assert!(
                msg.contains("SOME_VAR"),
                "notice must name the variable: {msg}"
            );
        }
    }

    #[test]
    fn the_missing_notice_shows_the_offending_value_verbatim() {
        let msg = missing_notice("V", "/gone/corpus.E01");
        assert!(msg.contains("/gone/corpus.E01"));
    }

    #[test]
    fn the_two_skip_reasons_read_differently() {
        assert!(unset_notice("V").contains("unset"));
        assert!(!missing_notice("V", "/x").contains("is unset"));
    }
}
