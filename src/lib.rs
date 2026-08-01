//! Loud-by-construction environment gates for oracle-backed tests.
//!
//! RED stage: signatures only. The behaviour these must exhibit is specified by
//! `tests/gate_contract.rs`, which currently fails against this stub.

#![forbid(unsafe_code)]

use std::path::PathBuf;

/// Resolve a filesystem path from `var`.
pub fn gated(_var: &str) -> Option<PathBuf> {
    None
}

/// Resolve a non-path value from `var`.
pub fn gated_value(_var: &str) -> Option<String> {
    None
}
