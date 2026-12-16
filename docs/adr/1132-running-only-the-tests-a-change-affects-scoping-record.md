# ADR 1132: Running only the tests a change affects (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It states what exists, what four read-only scouts
of the lead found, and the three items the lead entered from it (F-1186 to F-1188); each item's own registration fixes
its limits before any code.

Written by the lead (Claude Fable 5.2, `claude-fable-5-2`) at main 9ccee919b from the reports of four background agents
(Claude Opus 5.5), which changed nothing in the repository and ran no build or test. Their full notes are not in the
repository; the numbers below are the ones the items rest on, and each item's registration measures its own again.

## The maintainer's request

In the maintainer's words (2026-12-16): "Swarm the scoping of a new ticket that gives us the ability to run only tests
affected by code changes".

## What exists

- Only `scripts/push_main.py` selects, once per merge, by crate: every integration-test binary of a touched crate and of
  the crates that depend on it, cut to a budget of 30 minutes (the cut stops at the first binary that does not fit).
  Never cut: fmt and clippy of the touched packages, the tests the index maps to the merge's ADRs, `--lib` of the touched
  crates, `baseline_hashes`, and with a docs change `docs_site`, the docs readers (ADR 1072) and the built group
  (ADR 1101).
- The full gate (`gate.yml`, `scripts/gate_test.py`) selects nothing; `--shard` splits the full set.
- One gate is 10.6 hours of test time (run 49646095945): rcfd-fv 53.3 %, rcfd-api 25.3 %; the 30 slowest tests take
  46.5 %, 100 tests over 60 s take 63 %, and 78 % of tests run under 1 s. Each shard builds for 24 to 38 minutes.

## What the history says

- Nine tests went from ok to failed between consecutive gates since November. Four have a cause in code. The crate rule
  selects all four; one of them (case files seeded under a `tests/` folder that two sweeping tests list) only because
  the same merge touched `src/` of the same crate.
- In three traced cases the failing binary was selected and then cut by the budget, and no run of the left-out tests
  followed: 075d8fc8f (F-471, 768 binaries left out), 33fbf2c9d (F-1038, 574), 9d28cde34 (F-1116, 272). Since
  2026-11-28, 100 of 127 merges left binaries out; the ledger's last `leftout` line is of 2026-11-27, its last gate line
  of 2026-11-22, and `escaped=` was written once (`none`).
- Five of the nine no selection can catch: timing, flaky runner tests, the runner's temp path. The scheduled full gate
  stays whatever is built.

## What a selection can rest on

- The crate graph alone saves little where the work is: a change in core, mesh or linalg selects 93 to 100 % of the
  1,350 binaries, fem 73 %, fv 59 %; rcfd-api depends on 15 of the other 18 crates. Replayed over 492 first-parent
  commits, a commit that touches a crate selects a median of 10.1 % of test seconds, but a change in rcfd-fv selects 85 %.
- Compile data: a test binary's `deps/*.d` file lists its own files and what `include_str!` pulls in, not the workspace
  crates it links, and nothing read at run time. 353 of 1,350 test roots read repository files while they run.
- ADR 1072's scan of string literals extends to `cases/`, `validation-data/`, `example-projects/` and `meshes/`; it is a
  heuristic (paths built from variables, reads by a child process are missed), so a file no test is found reading
  selects everything, and a test that lists a folder counts as reading every file in it.
- Recorded coverage per test is feasible (the gate already starts one process per test) but costs an instrumented full
  run of an unmeasured slowdown, cannot see data files, constants, cfg or new tests, and by inference mostly trims tests
  that already run under a second. It is a second stage, to be decided by a measurement (F-1188), not built now.
- A static symbol graph, as the file-level import graph of JavaScript test runners: the maintainer asked (2026-12-16) "can we
  not scope affected tests programmatically by detecting relationships and changes in a manner similar to the
  typescript/jest/nx/react world". F-1186 is the project-graph form of that. The file-level form needs a symbol index of
  the workspace (rust-analyzer can export one), because a Rust test links whole crates and a change reaches it through
  paths, trait impls, generics and macros; it would cut inside the large crates without an instrumented run, and is as
  blind to data files as coverage. Not checked by anyone yet; F-1188 measures it beside coverage.
- Published practice read by the scouts (cargo-nextest filtersets, guppy's determinator, Bazel's test rules) keeps a
  full run on the main branch beside any selection.

## The items

1. F-1186: the selector. Whole test binaries from the crate graph, the reader scan and a select-everything list; one
   script that push_main and a dispatched gate both use; proven by a replay over the history above.
2. F-1187: a selected test is never dropped unseen. The budget's cut is followed by a run of what it left out, and gate
   results and escapes reach the ledger. This is what would have stopped the three regressions above, and it does not
   wait for F-1186.
3. F-1188: the measurement that decides a finer selection, by a static symbol graph or by recorded coverage.

## Questions for the maintainer

1. Where selected runs go when they do not fit the local budget: (a) a dispatched gate run with the selection as input
   (recommended: hosted runners are free for this repository); (b) a longer local budget.
2. Whether a selected, hosted run may stand in for the full gate as an agent's registered run: (a) no, the brief's rule
   stays the full gate until F-1186's replay is met, then per brief (recommended); (b) yes at once.
