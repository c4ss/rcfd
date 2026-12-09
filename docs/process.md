# How to contribute

This is the whole process. It replaced the ADR registrations, the ledger, the roadmap shards and the process report on
2026-12-07; their history is in git.

## Work

1. Branch from `main`. One topic per branch, small commits with plain messages (no trailers, no Co-Authored-By).
2. Pick work from the [roadmap](roadmap.md) or from an issue. When an item is done, delete its line in `docs/roadmap.md` in the
   same change.
3. Explain a design choice in the matching page under [design](design/README.md) (or in the code), not in a new record.
4. Follow the clean-room rule of `CONTRIBUTING.md`: algorithms come from published sources you read, cited in the code.

## Checks before you merge

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --release --lib --bins          # what CI runs on every pull request
cargo test --release -p <crate>                        # integration tests of each crate you changed
```

For a Studio change also run `npm run typecheck` and `npm test` in `apps/studio-web`. `npm run lint:install` then `npm run lint`
runs ESLint (typescript-eslint strict-type-checked); it is not clean yet and not in CI.

CI (`.github/workflows/ci.yml`) runs fmt, clippy, the unit tests, a type check on the oldest supported toolchain, cargo deny,
the script self-tests and the Studio's Playwright suite. The full gate (`.github/workflows/gate.yml`) runs daily on main: fmt,
clippy and every non-ignored test in release with `cargo nextest` (one process per test, time limits in
`.config/nextest.toml`), plus the doc-tests. To run it locally:

```bash
cargo nextest run --workspace --release --no-fail-fast
cargo test --workspace --release --doc
```

## Fixed rules

- **Defaults stay bit-identical.** A change must not move the result of a case that does not opt in to it. New behaviour comes
  behind a case key whose default is the old behaviour.
- **Baseline hashes are never re-recorded.** A test that compares against a recorded hash or golden file fails until the cause
  is understood; the fix is in the code, not in the record.
- **Existing tests are not weakened** to make a change pass. Changing a test's limit or expectation needs the maintainer's
  approval in the pull request.
- **No ADR registration.** The ADRs in `docs/adr/` and the records in `docs/investigations/` are frozen: read them for
  history, do not add or edit them.

## Releasing

See [releasing](releasing.md).
