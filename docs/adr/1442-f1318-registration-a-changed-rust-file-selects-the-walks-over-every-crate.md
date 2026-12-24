# ADR 1442: F-1318 registration: a changed Rust file selects the tests that walk the Rust files of every crate

Status: **REGISTERED 2026-12-23, written before any code of F-1318 and before any run of its checks.** Before this text: the reading below, searches with `git grep`, and the recorded seconds of the eight readers in one old gate run. No selection was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1318-select-unsafe-scan.md` ([the brief](briefs/f1318-select-unsafe-scan.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1318-select-unsafe-scan` at dd20a0ecb. Scratch folder `E:/projects/cfd/w49i-work/f1318-scratch`.

Size (agent): done; 0; 0; 0; 160000

## Acceptance, by clause

- **a** `scripts/select_tests.py` selects rcfd-gpu's test `policy` for a changed `.rs` file under `src/` of a crate that rcfd-gpu does not depend on, as [ADR 1322](1322-f1235-f1236-registration-mutation-patches-and-test-files-select-what-they-reach.md) D4 does for a changed test file;
- **b** the readers that D4 finds by the literal `"rs"` are selected with it, or left out with a reason stated for each;
- **c** a replay over every first-parent commit since 2026-11-12 drops no binary;
- **d** and still selects ADR 1133's fourteen tests;
- **e** the median and mean share are reported beside those of ADR 1322.

## What was read

`select` already collects these readers, but only for a test file whose crate rule is replaced (`if instead`). rcfd-gpu depends on rcfd-linalg alone, so a source of most crates does not select `policy`. The eight sources that hold the literal, what they read, and their seconds in gate run 49646095945 (38166 s in all):

| Reader | Reads | s |
| --- | --- | --- |
| rcfd-gpu `policy` | every `.rs` file of every crate | 0.5 |
| rcfd-runner `no_window_scan` | `src/` of every crate | 0.8 |
| rcfd-api `errors_catalogue_adr0730` | `src/` of rcfd-api, -workspace, -mcp, -runner, -project, -cli | 0.1 |
| rcfd-api `rules_w19c` | every `.rs` file below a folder `tests`, one inside a `src/` too | 55 |
| rcfd-api `w48v_adaptive_correctors` | the same (its walk is an ignored test) | 78 |
| rcfd-runner `native_start_w48i` | `src/` of rcfd-runner | 4.4 |
| rcfd-runner `start_f997` | `src/` and `tests/` of rcfd-runner | 0.1 |
| rcfd-api `case_schema_page` | none: a list of file endings | 0.03 |

Two more have the gap of `policy` for a changed source: rcfd-runner depends on rcfd-project alone, and rcfd-api does not depend on rcfd-workspace, -mcp and -cli, whose sources `errors_catalogue_adr0730` reads by paths below `crates/` that the scan does not match.

## Design

**D1.** Every changed `.rs` file of a crate selects every source that holds the literal `"rs"` or `".rs"`: the readers of ADR 1322 D4, no longer only when the crate rule is replaced. This covers `src/`, and with the same line `examples/`, `benches/`, a deleted file and a test file that keeps the crate rule, all of which `policy` walks as well (a deleted `win_start.rs` fails it).

**D2, clause b.** All eight are selected; none is left out. The last five need not be for most sources, at a cost of at most 139 s, 0.36 % of the run. A list of exceptions by name would be silently wrong on the day one of them reads more, and a wrong selection leaves a test out.

**D3.** The crate rule and what is `narrowed` are untouched, so a selection can only grow. The reason of a binary that was selected before stays the same, since the walks are added last. A fault still selects everything.

**D4.** No existing test or patch is edited. No fixture of theirs combines a source that holds the literal with a changed file that keeps the crate rule.

## Checks

`B` is the base's `scripts/select_tests.py`. New tests in `scripts/test_select_tests_f1318.py`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T1 | a | in the fixture, a walk that names only `"rs"` in a crate that the changed one does not depend on is selected for a source under `src/`, beside the crate rule; not for a file that is no `.rs` file | passes | acceptance; D1 | passes | exact | code verification |
| T2 | a | the same for `examples/`, `benches/`, a deleted source and a test file that keeps the crate rule | passes | D1 | passes | exact | code verification |
| T3 | a, b | on the repository's own tree: for one source of every crate, `policy` and the seven others are selected | all crates, 8 of 8 | acceptance; D2 | met | exact | code verification |
| T4 | b | a binary the crate rule selects keeps its reason | passes | D3 | passes | exact | unchanged default output |
| R1 | d | `select_tests_replay.py` at the code commit since 2026-11-12: its R1 | 14 of 14 tests | acceptance | 14 | exact | code verification |
| R2 | e | the same run: V1, R3, the median share | V1 equal; R3 met; at most 10.1 % | ADR 1133, unchanged | met; 0.63 % | 16 | code verification |
| C1 | c | B and the head on every commit of that range, with the same files, model and sources: binaries that B selects and the head does not | 0 | acceptance | 0 | exact | code verification |
| C2 | b, e | the same comparison: what is added | only the eight readers, each by D1 | D1, D2 | at most 8 per commit | exact | code verification |
| E1 | e | median and mean share of B and of the head; added binaries and seconds per commit | reported beside 0.631 % and 17.83 % | acceptance | mean up by less than 0.4 points | none (reported) | solution verification |
| U1 | - | every `scripts/test_*.py`, each in its own process | no fault but the two imports without `yaml` (ADR 1322, U2) | rule 7 | as stated | exact | unchanged default output |
| L | - | `git apply --check` of the tracked patches of the selector's tests; the proposal; `process_report.py --check` | valid; only `docs/adr/index.md` | rules 7, 9, 16 | as stated | exact | code verification |

### Mutations

On a scratch copy, one run of the new test file each: M1 the walks only where the crate rule is replaced, as today (T1 to T3), committed as `scripts/test_select_tests_f1318.mutation.patch`; M2 the walks for `src/` only (T2); M3 the walks for every changed file of a crate, not only `.rs` (T1); M4 the walks added before the crate rule (T4).

## Decision rule

**Done** if every row with a limit is met and M1 to M4 are caught. A dropped binary (C1) makes the item partial until the rule is corrected by an amendment.

## Not covered

A test that walks Rust files without the literal, or that names the extension in another way. A `.rs` file outside `crates/` (`python/rcfd-py`), which `policy` does not walk either. The `cargo test` runs that push_main's own crate rule plans. That `policy` finds unsafe code: its own business, not run here. The full gate, which selects nothing, stays the backstop.

## Amendment 1 (2026-12-23), after the runs of R1, R2, C1, C2, E1 and U1

U1 is missed as written: three files stop at `import yaml`, not two. The third, `test_gate_linux_f1343.py`, came after ADR 1322, whose count I copied without looking. The limit of U1 stays and its miss is recorded. Two rows are added, written before their runs:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| U1b | - | the files that fault in U1, run on a copy of the base (ddd3c321a) | each stops there with the same fault, so no test that passes at the base fails at the head | rule 7; ADR 1322, U1 | the same three | exact | unchanged default output |
| E2 | e | the head's tree, one changed `src/lib.rs` (or `main.rs`) at a time, for each crate: binaries and seconds selected by B and by the head | reported | the lead's message: the cost per change | at most 8 more | none (reported) | solution verification |

The decision rule reads U1b in place of U1.

## Addendum 1: results (2026-12-23)

Code: the commit "select_tests.py: every changed Rust file of a crate ..." with its test; the committed mutation: 571ed91de. The replay, the comparison and the script tests ran at 571ed91de, one after the other.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| T1 to T4 | pass | 4 of 4; the older selector tests (9, 7 and 5) pass unedited | yes |
| R1 | 14 of 14 tests | 14 of 14 (13 of 13 binaries) | yes |
| R2 | V1 equal; R3 met; median at most 10.1 % | equal (19 crates, 1673 targets); met (leaf 127, root 1663, data 22 of 1671); 0.632 % | yes |
| C1 | 0 dropped | 0 over 2023 commits; no reason of a shared binary changed | yes |
| C2 | only the eight readers, by D1 | 12 commits gain 1 to 5 binaries, all by D1; 96 commits are `ALL` for both | yes |
| E1 | reported | below | - |
| U1 | no fault but two imports without `yaml` | 48 files: 45 pass, three stop at `import yaml` | **no** (amendment 1) |
| U1b | the same faults at the base | the same three, the same fault | yes |
| E2 | reported | below | - |
| L | valid; only `docs/adr/index.md` | the selector's patches apply; the proposal is valid; only the index is not current | yes |

**E1, share of the test time selected.**

| | commits | median | mean | above 10.1 % |
| --- | --- | --- | --- | --- |
| ADR 1322, its head | 1981 | 0.631 % | 17.83 % | 571 |
| base (B) | 2023 | 0.632 % | 18.4959 % | 597 |
| head | 2023 | 0.632 % | 18.4960 % | 597 |

The difference to ADR 1322 comes from the 42 newer commits, not from this change. The 12 commits that gain binaries gain 3.5 s in the median, 5.8 s at most. `policy` is added in all 12. Most merges with a source also change a test file, for which ADR 1322 D4 selected the readers already.

**E2, one changed source at a time.** `policy` was selected for 3 of the 19 crates (rcfd-core, -linalg, -gpu), now for all.

| Changed crate | Added binaries | Added s |
| --- | --- | --- |
| rcfd-core | 0 | 0 |
| rcfd-project, rcfd-runner | 1: `policy` | 0.5 |
| rcfd-gpu, rcfd-linalg | 3: `native_start_w48i`, `no_window_scan`, `start_f997` | 5.3 |
| rcfd-api, -dist, -fem, -fv, -io, -mesh, -particles, -post, -reactor, -tsstore, -turb | 4: these and `policy` | 5.8 |
| rcfd-cli, -mcp, -workspace | 5: these and `case_schema_page` | 5.8 |

Before, the least selected was 87 binaries and 515 s (rcfd-cli). The seconds are those of gate run 49646095945, running time only; what it costs to build rcfd-gpu's and rcfd-runner's tests was not measured.

**Correction to "What was read".** `errors_catalogue_adr0730` had no gap for rcfd-workspace, -mcp and -cli: the scan found it already, as it did `rules_w19c` and `w48v_adaptive_correctors`, and none of the three is ever added. So the cost is 5.8 s at most and not the 139 s of D2. `no_window_scan` did have the gap.

**Mutations.** M1 (committed) caught by T1 to T4, M2 by T2, M3 by T1, M4 by T4; the unchanged copy passes.

Not proven: what "Not covered" lists. `policy` itself was not built or run here, so that it fails on a planted unsafe block is taken from its text. The pull-request check and push_main were not run end to end with the new selection.

Deviations: U1's wrong count, by amendment 1. Existing tests, goldens and patches edited: none.

Size (actual): done; 0; 0; 0; 165000

Decision by the registered rule, as amended: F-1318 **done**.

### For the lead: roadmap entries

> status: done

> ADR 1442, 2026-12-23, done: scripts/select_tests.py selects rcfd-gpu's policy, the scan for unsafe code, and the seven other tests that hold the literal "rs" for every changed .rs file of a crate, under src/ or not. For one changed source it adds at most 5 of 1671 binaries and 5.8 s. Over the 2023 first-parent commits since 2026-11-12 no binary is dropped, 12 commits gain 1 to 5, and ADR 1133's fourteen tests are still selected; the share stays at median 0.632 % and mean 18.50 % (ADR 1322: 0.631 % and 17.83 % over 1981 commits). Four of four mutations caught.
