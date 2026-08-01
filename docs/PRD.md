# forensic-testgate — Purpose & Scope

## Purpose

Make it impossible for an environment-gated test to skip without saying so.

Fleet correctness claims rest on differential tests that validate a parser against an
independent oracle. Those tests are gated on environment variables pointing at corpora
and oracle binaries that are not committed. When the variable is unset the test returns
early and the suite reports green — the same green a real pass produces.

## Scope

In scope:

- Resolving a gate variable to a path, a fixture inside a corpus directory, or a
  non-path value, always reporting when the gate does not open.
- Distinguishing "no corpus available" from "the variable points somewhere broken".
- A strict mode that escalates every skip to a failure, so CI can prove a gate is able
  to fire at all.

Out of scope:

- Downloading, mounting, or managing corpora.
- Any opinion about what a test does once the gate opens.
- Runtime (non-test) configuration. This is a `dev-dependency`.

## Users

Fleet contributors writing oracle-backed or corpus-backed tests, and the CI jobs that
run them.

## Constraints

- Zero dependencies; `#![forbid(unsafe_code)]`.
- MSRV 1.75, CI-verified — every fleet repo pulls this in as a dev-dependency, so it
  must never be the crate that raises a downstream MSRV.
- The API must have no quiet variant. See
  [ADR 0001](decisions/0001-loud-by-construction-no-quiet-variant.md).
