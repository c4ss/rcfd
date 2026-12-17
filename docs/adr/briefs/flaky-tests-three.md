# Brief: three tests that fail at random (lead, 2026-12-17)

Size (lead): todo; 1; 0; 1; 16039

/goal Find and remove the cause of each of three tests failing at random, with a measured before and after, so a required check on pull requests does not fail by chance.

## The three tests

1. `rcfd-runner` `runner_w47b::s1_concurrency_never_exceeds_max_runs` (known to fail at random on main).
2. `rcfd-cli` `w49j_warnings::ls_cli_sv301_comes_from_the_settled_step` (known to fail at random on main).
3. `rcfd-api` `analysis_setup_f1123::t3_a_mode_whose_case_is_absent_is_refused`: failed once in hosted run 49988511271
   with "path not found" under `CARGO_TARGET_TMPDIR/f1123/proj`. Suspected: every test process of that binary deletes
   and rebuilds one shared folder. Not proven.

## What is asked

- Registration ADR 1234 first and alone. For each test: reproduce the failure (a loop of at least 50 runs, or a forced
  interleaving), state the cause from the code, and register "0 failures in N runs" with N named before the run.
- Prefer a fix in product code when the product is at fault. When the fault is in the test (for example a shared temp
  folder or a timing assumption), the fix edits an existing test file: make each such edit its own commit, change only
  what the cause needs, keep every assertion and limit, and list the old and new lines in the ADR. The lead cannot
  approve those; the maintainer is asked at merge. Never loosen a limit or add a retry to make a test pass.
- If a test cannot be made deterministic, say so and propose quarantine with its reason; do not quarantine yourself.
- The machine is busy with the lead's push checks: CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/flaky-tests-three-scratch`, check free RAM first. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` every tracked .rs file of each touched crate (`cargo fmt -p` fails here with os error 206);
  `git apply --check` every tracked `*.mutation.patch`; `baseline_hashes` passes; never re-record it.
- One hosted gate (gate.yml, windows-latest, 4 shards) at the end; hand back WAITING ON GATE with the run id. Push
  nothing but the gate branch. No commit trailers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
