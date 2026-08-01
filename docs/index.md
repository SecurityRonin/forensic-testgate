# forensic-testgate

Loud-by-construction environment gates for oracle-backed tests.

A differential test that skips is not a test that passed. This crate removes the quiet
variant from the vocabulary: the skip notice is emitted by the resolver, so a caller
cannot omit it.

```rust
let Some(corpus) = forensic_testgate::gated("QCOW2_CORPUS_DIR") else { return };
```

- [Purpose & Scope](PRD.md)
- [ADR 0001 — loud by construction](decisions/0001-loud-by-construction-no-quiet-variant.md)
- [Privacy Policy](privacy.md) · [Terms of Service](terms.md)
