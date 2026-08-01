# forensic-testgate

[![Crates.io](https://img.shields.io/crates/v/forensic-testgate.svg)](https://crates.io/crates/forensic-testgate)
[![Docs.rs](https://docs.rs/forensic-testgate/badge.svg)](https://docs.rs/forensic-testgate)
[![Rust 1.75+](https://img.shields.io/badge/rust-1.75%2B-blue.svg)](https://www.rust-lang.org)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Sponsor](https://img.shields.io/badge/sponsor-h4x0r-ea4aaa.svg)](https://github.com/sponsors/h4x0r)

[![CI](https://github.com/SecurityRonin/forensic-testgate/actions/workflows/ci.yml/badge.svg)](https://github.com/SecurityRonin/forensic-testgate/actions/workflows/ci.yml)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

**A differential test that skips is not a test that passed — this crate makes the difference impossible to miss.**

```rust
// The whole API surface, in the shape you will actually use it.
let Some(corpus) = forensic_testgate::gated("QCOW2_CORPUS_DIR") else { return };
```

When `QCOW2_CORPUS_DIR` is unset, that line prints:

```
SKIP [forensic-testgate]: QCOW2_CORPUS_DIR is unset — this test did not run.
Set QCOW2_CORPUS_DIR to the fixture it gates on to run it.
```

## Install

```toml
[dev-dependencies]
forensic-testgate = "0.1"
```

## The problem

An oracle-backed test — our parser against fqlite, analyzeMFT, dfvfs — is evidence
only when it runs. Gated behind an unset variable it returns green, and the suite
reports the same green it would report for a real pass. The usual idiom hides it
completely:

```rust
fn corpus_dir() -> Option<PathBuf> {
    std::env::var("CORPUS_DIR").ok().map(PathBuf::from)
}

#[test]
fn differential_against_the_oracle() {
    let Some(dir) = corpus_dir() else { return };   // silent
    let path = dir.join("sparse.qcow2");
    if !path.exists() { return; }                    // silent again
    ...
}
```

Nothing is wrong with that code except that it cannot tell you it did nothing.

## The design

The notice is emitted by the resolver, on the library side of the seam. There is no
`try_` or `quiet_` twin to reach for, so the silent variant is not *discouraged* —
it is unwritable.

| Variable state | Result | Rationale |
|---|---|---|
| unset or empty | notice, `None`, exit 0 | no corpus available; a legitimate skip |
| set, path exists | `Some(path)` | the test runs |
| set, path **missing** | **panic**, naming variable and value | see below |

Setting the variable is the operator saying *run this test*. If the path is not
there, collapsing that into the same "skipped" reading as never having set it
discards unambiguous intent and hides a broken corpus behind a green suite. The
escape hatch for "I don't have this corpus" is leaving the variable unset — which
is already what unset means.

### API

| Function | For |
|---|---|
| `gated(var)` | a filesystem path — existence-checked |
| `gated_file(var, name)` | a named fixture inside a gated corpus dir |
| `gated_value(var)` | a value that is *not* a path — a command name found via `PATH`, an account name, a connection string |

`gated_value` cannot check existence and does not pretend to, which is what keeps
the existence check on `gated` honest.

### Strict mode

`cargo test` captures stderr and replays it only for *failing* tests, so a notice is
visible under `--nocapture` and easy to miss otherwise. `FORENSIC_TESTGATE_STRICT=1`
turns every skip into a hard failure:

```bash
FORENSIC_TESTGATE_STRICT=1 cargo test   # in the CI job that mounts the corpora
```

That answers the question a notice cannot: *has this gate ever been able to fire?* A
gate that has never once run is worse than one that skips, and only a hard failure
surfaces it.

## Trust but verify

- **Contract tested against real process output** — the suite spawns child test
  processes and asserts on their actual stderr and exit status, not on a string the
  library handed back. A notice that existed only as a return value would prove
  nothing, since the defect being fixed is a skip nobody sees.
- **`#![forbid(unsafe_code)]`**, zero dependencies, `no_std`-friendly core logic.
- **Panic-free by lint** in the sense that matters here: `unwrap_used` and
  `expect_used` are denied: every panic this crate raises is a deliberate,
  message-carrying `assert!`.
- **MSRV 1.75**, CI-verified — a dev-dependency every fleet repo pulls in must never
  be the thing that raises a downstream MSRV.

---

[Privacy Policy](https://securityronin.github.io/forensic-testgate/privacy/) · [Terms of Service](https://securityronin.github.io/forensic-testgate/terms/) · © 2026 Security Ronin Ltd
