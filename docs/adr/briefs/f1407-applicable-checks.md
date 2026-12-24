# Brief: F-1407 (lead, 2026-12-24)

Size (lead): done; 0; 0; 1; 16039

/goal A pull request starts the tests its change can affect, and a fault of the selection still starts everything.

## What is asked

- ADR 1519, item F-1407 "A pull request runs the tests its change can affect", on the branch of F-1405, its own draft pull request.
  The maintainer asked on 2026-12-24: "looks like when we update things like CI it runs every tests which is a bit silly - can we
  make it so tests run in github are more applicable to the changes being made?"
- (1) `.github/` and the gate's own scripts no longer select everything: the readers the scan finds, and for what drives the test run
  a small fixed smoke list with one mutation. Toolchain files, `.cargo/` and every `Cargo.toml` still select everything.
- (2) `Cargo.lock` selects the crates that depend on a package that changed; everything when that cannot be decided.
- (3) The Rust and Studio jobs of ci.yml do nothing for a change that cannot reach them. The names of the required checks still
  report; show how GitHub treats a skipped job and a skipped matrix job. Pushes to main and the daily and weekly gates run all.
- (4) A fault of the plan runs everything.
- Evidence: a replay of the last 300 merges of main, jobs and job hours old and new, and every past failure on record still selected
  or named with the reason. For crates that reach almost everything: numbers and options, no cut.
- The edits of existing tests that (1) needs wait for the maintainer (item 79).

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
