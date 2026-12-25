# Brief: F-1404 (lead, 2026-12-24)

Size (lead): done; 0; 0; 0; 16039

/goal scripts/select_tests.py no longer takes a backtick in a Rust comment for a string, shown to lose no literal of Rust code.

## What is asked

- ADR 1516, item F-1404 "The test selector does not take a backtick in Rust for a string", as a draft pull request on
  f1401-mutation-shards. F-1210 adds one test, one patch and documents, and selects 1 742 binaries, because a doc comment of
  `crates/rcfd-core/src/fluids.rs` names `docs/reference-data.md` in backticks.
- Show that it misses nothing: over all `.rs` files, every place where the scan loses a literal, and that each is in a comment
  or cannot open a file. Look for the counterexample: a raw string or a macro with a backtick pair around a real path.
- A positive control (a real reader stays selected), a negative one (the doc comment of `fluids.rs`), a mutation.
- No existing selector test is edited: if one needs it, stop.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
