# Brief: F-1219 (lead, 2026-12-18)

Size (lead): todo; 1; 0; 1; 16039

/goal Make scripts/select_tests.py select, for a changed non-Rust file under a crate, only the test binaries that read it, and for a change that only moves an action's pinned version in a workflow file select no Rust tests, with the replays of the acceptance.

## What is asked

- The item is F-1219 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1236 first and alone,
  naming every check and limit before any run.
- Also in scope (lead, from the Dependabot runs of 2026-12-17): the pull-request check selects "tests, all" for a pull request whose only change is an action version pin in .github/workflows; register a rule for that case and show it by a test. Edits to existing tests of scripts/ go in their own commits and wait for the maintainer.
- Never edit an existing test, golden or hash table without it being its own commit listed for the maintainer; never
  re-record `baseline_hashes`; defaults keep their bits.
- The machine is busy with the lead's push checks: CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1219-select-tests-non-rust-files-scratch`, check free RAM first. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` every tracked .rs file of each touched crate (`cargo fmt -p` fails here with os error 206);
  `git apply --check` every tracked `*.mutation.patch` (two are known stale: canvas-f1150.spec and
  overset_fingerprints_adr0748); `python scripts/process_report.py --check`.
- Write the roadmap proposal `docs/roadmap/proposals/1236-F-1219.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- One hosted gate (gate.yml, windows-latest, 4 shards) at the end if any Rust source or test changed; hand back
  WAITING ON GATE with the run id. Push nothing but the gate branch. No commit trailers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
