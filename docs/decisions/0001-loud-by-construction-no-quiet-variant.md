# 1. Loud by construction — no quiet variant, and set-but-missing is a failure

Date: 2026-08-02

## Status

Accepted

## Context

A fleet-wide sweep of env-gated tests found 794 gate sites across 42 repos, of which
216 skip with no output at all. The concentrations are in exactly the tests that carry
the most evidential weight: differential tests validating a parser against an
independent oracle, and end-to-end runs over the Case-001 corpora.

A gate that never fires is indistinguishable from a gate that passed. `cargo test`
prints `ok` either way. For a correctness claim resting on "we validated against
fqlite / analyzeMFT / dfvfs," that is not a style problem — it is a claim with no
evidence behind it, presented as though it had evidence.

Two idioms were already in use. The loud one prints a notice; the silent one does not.
Both are equally easy to write, and the silent one is shorter. Documentation telling
contributors to remember the notice is exactly the control that has already failed 216
times.

## Decision

**1. The notice is emitted by the resolver, not the caller.** `gated`, `gated_file`,
and `gated_value` print the skip notice themselves. There is no `try_` or `quiet_`
twin. A caller cannot omit the notice because the notice is not theirs to omit.

This is the secure-by-default discipline applied to tests: do not document "remember
to print a skip notice," make the omission unwritable. The code-review test — *can a
competent developer who hasn't read the docs call this incorrectly?* — is satisfied by
the signature, not by a convention.

**2. Unset and set-but-missing are different outcomes, not one "skipped".**

- *unset or empty* → notice, `None`, exit 0. A legitimate skip: no corpus available.
- *set, path exists* → `Some(path)`. The test runs.
- *set, path missing* → **panic**, naming the variable and showing the offending value.

The third is the substantive call. Setting the variable is the operator saying "run
this test." If the path it names is not there, degrading that to the same reading as
never having set it discards unambiguous intent and leaves a broken corpus behind a
green suite. The two states have different causes and different fixes, so they get
different messages and different severities. The escape hatch for "I genuinely don't
have this corpus" is to leave the variable unset, which is already what unset means.

An absent *entry* inside a present corpus directory (`gated_file`) is a skip, not a
failure — a corpus legitimately holds a subset of the fixtures — but it still names
the variable, the directory, and the entry it looked for.

**3. `FORENSIC_TESTGATE_STRICT` escalates every skip to a failure.** `cargo test`
captures stderr and replays it only for failing tests, so a notice alone is visible
under `--nocapture` and easy to miss otherwise. A notice cannot answer *has this gate
ever been able to fire?* — and a gate that has never run once is worse than one that
skips, because it has never been observed to work at all. A CI job that mounts the
corpora and sets `STRICT=1` fails on any gate that does not open, which surfaces both
a never-fired gate and a corpus that silently went away.

## Consequences

- Migrating a repo is mechanical: delete the local `corpus_dir()` helper, call `gated`.
- The set-but-missing panic will surface stale local configuration the first time
  anyone runs the suite with an old variable exported. That is the point; it was
  already broken, just quietly.
- `gated_value` exists because not every gate is a path (a bare command name resolved
  through `PATH`, an account name, a connection string). It cannot check existence and
  does not pretend to, which is what keeps `gated`'s existence check meaningful.
- This crate is a `dev-dependency` in every fleet repo, so its MSRV floor (1.75) is
  held deliberately low and CI-verified.
