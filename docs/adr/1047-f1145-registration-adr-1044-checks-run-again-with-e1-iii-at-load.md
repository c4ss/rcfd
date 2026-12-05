# ADR 1047: F-1145 registration: the checks of ADR 1044 run again, with E1 (iii) as the refusal at load

Status: **REGISTERED 2026-12-05, written before any run of its checks.** Before this text no check of this registration
was run. The branch was at 2a56f85d (`2a56f85dc132c076ecd41c967d071058ec465e9b`, the last commit of ADR 1044, the
fixed code of this work); `df -h /e` gave 393 GB free on E: and the machine had 22 GB of free memory. At step 0, on
2a56f85d, `python scripts/fmt_check.py rcfd-api` was clean (exit 0) and `cargo clippy -p rcfd-api --all-targets -- -D
warnings` was clean (exit 0). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1145-wall-force-report-component.md` ([the brief](briefs/f1145-wall-force-report-component.md)) and the
lead's instruction of 2026-12-05 under rule 13, and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f1145-wall-force-report-component`. Scratch folder
`E:/projects/cfd/w49i-work/f1145-wall-force-report-component-scratch` (logs in `logs1047/`), with `CARGO_TARGET_DIR` its
`target`, `CARGO_BUILD_JOBS=8` and `TMP`/`TEMP` its `tmp`.

Size (agent): done; 0; 0; 0; 40000

## Why this registration

[ADR 1044](1044-f1145-registration-second-order-wall-force-report-component.md) registered E1 (iii) as "an error from
`report_values`" for a `force` report with `component = "total_second_order"` on the patch `nope`. Its run (addendum 1)
found the refusal one step earlier: `Simulation::new` refuses the case with a located diagnostic at
`reports.fn.patch` ("mesh has no patch 'nope'"). The lead ruled on 2026-12-05 that the registered wording decides, so ADR
1044 is partial on E1 (iii), and asked for this registration under rule 13 (a set-up miss in the registration): every
check and limit of ADR 1044 on the code of 2a56f85d, with E1 (iii) stated as the refusal at load.

**The only difference from ADR 1044** is the wording of E1 (iii): the case with the report on the patch `nope` is
refused at load by `Simulation::new`, with its located diagnostic. Every other check, limit, set-up, case file, reference,
mutation and the decision rule's form are those of ADR 1044, unchanged. No code and no test is changed.

**What the test asserts.** `e1_the_component_is_refused_on_moments_turbulence_and_unknown_patches` builds the result of
(iii) as one `Result`: an error when the case does not parse, an error `"simulation refused: <diagnostics>"` when
`Simulation::new` refuses it, else the value of `report_values` for the report; it asserts that this is an error and
prints it (line `E1 (iii) unknown patch: ...`). It does not assert the old source (`report_values`). So the check reads
what the test asserts (an error) and the line the test prints, which names the source: E1 (iii) is met when the test's
assertion holds and the printed error is `simulation refused` with a diagnostic whose path is `reports.fn.patch`. The
test and the new wording agree; nothing is stopped.

## What was read

- The brief, ADR 1044 whole (registration and addendum 1), the lead's instruction, rule 13 of the rules.
- `crates/rcfd-api/tests/f1145_wall_force_report_component.rs` lines 118 to 144 (E1 and how (iii) is built and asserted).

## Table of checks

Estimates and margins as ADR 1044's; the estimates of this run are ADR 1044's measured numbers.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | a3 and a1: ADR 1044's C1, on 2a56f85d (cylinder case, 40 steps, `cd2`, `cl2`, `fx2`, `fy2` against `wall_force_and_moment_second_order`) | relative difference at most 1e-12 for each of the 160 values | the acceptance of F-1145 (a3); row "Same discrete problem by two routes" | 0 | n/a (estimate 0) | code verification |
| C2 | ADR 1044's C2 (`physics.rho = 1.2`, 5 steps) | relative difference at most 1e-12 each | as C1 | 0 | n/a (estimate 0) | code verification |
| N1 | ADR 1044's N1 | relative difference at least 1e-8 | row "Same discrete problem by two routes" read the other way | 9.9e-3 | 1e6 | code verification (negative control) |
| E1 | refusals, test `e1_the_component_is_refused_on_moments_turbulence_and_unknown_patches`: (i) and (ii) as ADR 1044 (an error from `report_values`; the default `cd` of (ii) a value); **(iii) the case with a `force` report of the component on the patch `nope` is refused at load by `Simulation::new` with its located diagnostic** | (i), (ii) as ADR 1044; (iii) the test's assertion holds and its printed error is `simulation refused` with a diagnostic at `reports.fn.patch` | the design of ADR 1044; this registration | errors | n/a | code verification |
| D1 | a2: `git diff --numstat 2a56f85d <head>` lists only this ADR and `docs/roadmap/proposals/1047-F-1145.json`; and `git diff --numstat e3270639 2a56f85d` gives ADR 1044's D1 (`sim.rs` +36 -0; `schema.rs` +2 -1, the doc line extended; `docs/case-schema.md` +6 -0; otherwise the test, its data, its patch, ADR 1044 and its proposal) | as stated | rule 3; row "Bit-identity of default output" | as stated | n/a | unchanged default output |
| D2 | a2: `cargo test -p rcfd-api --release --test baseline_hashes` | passes | rule 3; row "Bit-identity of default output" | passes | n/a | unchanged default output |
| D3 | a2 and a1: ADR 1044's D3 (`--lib` and the ten named existing test files) | every test passes | rule 7; rule 2; row "Bit-identity of default output" | pass | n/a | unchanged default output |
| D4 | ADR 1044's D4 on a `git archive` copy of 2a56f85d, binaries built from the worktree at 2a56f85d's code | exactly the row `case:reports.*.component` moves, its `enum` gaining `"total_second_order"` at its end; `docs/studio-coverage.md` unchanged | rule 3 (additive golden edits); the brief | that row | n/a | unchanged default output |
| M | ADR 1044's M1 to M5, each on a `git archive` copy of 2a56f85d with the same edit, compiled in its own fresh target folder, run once against the gate | each caught by the test ADR 1044 names (M1, M2 `c1_`; M3, M4 `e1_`; M5 `c2_`) | rule 16 | caught | n/a | code verification (negative control) |
| F | `python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --all-targets -- -D warnings` (step 0, above); `cargo test -p rcfd-cli --release --test docs_site` | clean; clean; passes | rule 7 | clean | n/a | code verification |
| P | `python scripts/roadmap_proposals.py check --start 1148 docs/roadmap/proposals/1047-F-1145.json` (its `base` the full sha `2a56f85dc132c076ecd41c967d071058ec465e9b`); `python scripts/process_report.py --check` | no failure of this work (a generated file only not current is left to the lead) | rules 7 and 9 | the generated index not current | n/a | code verification |

The gate is `cargo test --release -p rcfd-api --test f1145_wall_force_report_component -- --nocapture`. The committed
mutation of ADR 1044 (`crates/rcfd-api/tests/f1145_wall_force_report_component.mutation.patch`, M1) stays as it is.

## Decision rule

**done** for F-1145 if every check above is met in its registered run with no amendment; **partial** otherwise. Each
check is run once; a miss is recorded as a miss with its number, and no limit is changed (rule 2).

## What is not covered

As ADR 1044. The maintainer's question of ADR 1044 is answered (b) by the lead on the maintainer's standing instruction
of 2026-11-26: the one whole-force component stays; no follow-up.

## Addendum 1: results (2026-12-05)

All runs in the release profile under the scratch folder, on the code of 2a56f85d (the worktree's code is that commit's:
the commits after it add only this ADR and its proposal). Each registered run was made once; no amendment was written,
no limit and no test was changed. Logs in `logs1047/`: `fmt_step0.log`, `clippy_step0.log`, `docs_site_reg.log` (the link
check of this file before its commit), `gate_run.log`, `checks_run.log`, `m1_build.log` to `m5_build.log`,
`m1_run.log` to `m5_run.log`, `d4_build.log`, `d4_write.log`, `d4_inventory.diff`, `d4_coverage.diff`,
`docs_site_final.log`.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | at most 1e-12, 160 values | 0 | yes |
| C2 | at most 1e-12, 20 values | 0 | yes |
| N1 | at least 1e-8 | 9.931e-3 (`cd2` 1.5160315369, `cd` 1.5011244042) | yes |
| E1 | (i), (ii) errors from `report_values`, (ii)'s `cd` a value; (iii) the assertion holds and the error is `simulation refused` at `reports.fn.patch` | (i) "is for force and force_coefficient reports only"; (ii) "needs laminar flow with constant viscosity on a static mesh", `cd` 13.5438582; (iii) `simulation refused: [Diagnostic { path: "reports.fn.patch", ..., message: "mesh has no patch 'nope'" }]`, assertion held | yes |
| D1 | only this ADR and the proposal after 2a56f85d; ADR 1044's D1 before it | `git diff --numstat 2a56f85d 914d628a`: this ADR +73 -0 and `docs/roadmap/proposals/1047-F-1145.json` +8 -0 (this addendum adds lines to the same ADR only); `e3270639 2a56f85d`: `schema.rs` +2 -1, `sim.rs` +36 -0, `docs/case-schema.md` +6 -0, the test, its data, its patch, ADR 1044 and its proposal | yes |
| D2 | passes | `baseline_hashes` 3 passed, 1 ignored | yes |
| D3 | every test passes | `--lib` 160 passed, 4 ignored; `case_schema_page` 2, `case_hashes_w48u` 1, `rules_w19c` 8 (1 ignored), `ui_metadata_adr0730` 7, `schema_defaults_f834` 1, `defaults_w49c` 5, `moments_w49g` 3, `force_effective_w49a` 4, `w26c_reports` 2, `force_reports_moving_wall_f440` 6, all passed | yes |
| D4 | exactly the one row; coverage page unchanged | one line of `inventory.json` (line 1110, `enum` gains `"total_second_order"` at its end), as ADR 1044 addendum 1 shows it; `docs/studio-coverage.md` identical | yes |
| M | each caught by the named test | M1 by `c1_` (2.63e-2; also `c2_`), M2 by `c1_` (0.52; also `c2_`), M3 by `e1_` ((ii) gave 17.96), M4 by `e1_` ((i) gave a value), M5 by `c2_` (0.167); each compiled in its own fresh target folder | yes |
| F | clean; clean; passes | fmt_check exit 0 and clippy exit 0 at step 0; `docs_site` 2 passed | yes |
| P | no failure of this work | `roadmap_proposals.py check`: "F-1145: todo -> done"; `process_report.py --check`: only `docs/adr/index.md` not current (generated, left to the lead) | yes |

Deviations: none. Not run: `npm test` (the brief), the whole workspace suite, the lead's application of the committed
patch.

Size (agent, actual): done; 0; 0; 0; 30000

**Decision by the registered rule: done.** Every check is met in its registered run with no amendment.

## For the lead: roadmap entries

Status proposed: done.

> ADR 1047, 2026-12-05, done: ADR 1044's checks run again on its code with E1 (iii) registered as the refusal at load by Simulation::new: total_second_order equals wall_force_and_moment_second_order on the cylinder of ADR 0763 bit for bit (relative difference 0, limit 1e-12; 9.9e-3 from the default total), the three refusals hold, every default bit-identical (baseline_hashes, --lib and 10 named tests pass), one additive inventory row for the lead; 5 of 5 mutations caught.

The same entry is in `docs/roadmap/proposals/1047-F-1145.json`; no follow-up. The additive golden edit is ADR 1044's
(addendum 1).
