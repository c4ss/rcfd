# ADR 1595: F-1456 registration: every value of a run says its state

Status: **REGISTERED 2026-12-26, written before any code of F-1456 and before any run of its checks.** Results go in addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md` version 8, for the brief
`docs/adr/briefs/f1456-value-state.md`. Branch `f1456-value-state`, base 00097b207.

Size (agent): done; 0; 0; 0; 700000

## What was read

The acceptance of F-1456 (`docs/roadmap.json` of the replan of 2026-12-26). `queries.rs`, `runs.rs`, `derive.rs` and the window methods of `rcfd-workspace`, the tool list of `rcfd-mcp`,
the runner's `finalize` and `drain`, `runctl::drive`, the end of a step in `sim.rs`; ADR 1534 (a runaway is said wherever the end of a run is read)
and ADR 1579, addendum 1 (a run at rest with a residual of 1e-11 whose pressure rise was 2.7 Pa wrong).

## Design

**D1, one record, worked out in one place** (`crates/rcfd-workspace/src/value_state.rs`), from the files of the run's folder alone, so that recorded
runs have it too. The member is `value_state`. It has `state`, one of:

| `state` | When, the first that holds |
|---|---|
| `ran_away` | the solver's finish event has `turbulence_runaway` or `residual_growth`, or its state is `diverged`; or, before the end, a warning of one of the first two is among the run's events |
| `running` | the run is queued, running or paused |
| `stopped_early` | cancelled or failed; or the solver ended by a stop request, a time limit or a step limit |
| `own_rule_not_met` | the solver ended as `not_converged`: at its iteration limit, or by an interrupt condition |
| `own_rule_met` | the solver ended as `converged` (its residual targets or a stop condition of the case), or as `finished` (a run in time at its end time, a solid case solved) |
| `not_known` | anything else: the status does not read, or no finish event was kept |

**D2, the words.** `own_rule_met` says what the program knows and no more: the run did what its own case asked. No state is called right, good,
converged or trusted. `says` is one sentence or two for a person or a model, and for `own_rule_met` it always ends: "That does not show that the value
is right: the mesh, the scheme and the set-up can still be wrong." (ADR 1579.)

**D3, the numbers beside it.**

- `residual`: of `u` and `p` of the last recorded step, the one that is largest against its target (`solver.tolerance_u`, `solver.tolerance_p` of the
  run's case and its overrides): `name`, `value`, `target`, `times_target`. A run in time has no target: `target` null. A solid case: null.
  Turbulence, energy and scalars also decide the solver's stop but are not in the run's record; the state covers them, this number does not.
- `drift`: how far the value moved over the **last fifth of the run's steps**, or as much of it as the last 1 MB of the record holds. For the reports
  of the case: the one with the largest `range / largest magnitude`, with `report`, `since_step`, `to_step`, `range`, `relative`; null with fewer than 5 recorded
  steps in that part or without a report. The last fifth is my choice: a tenth would hide a slow swing, a half would count the start.
- `field_drift`, only where the answer is of a stored field: the largest change of any value looked at between the snapshot shown and the newest
  one that lies at least a fifth of the steps before it, and that change over the largest magnitude. For a whole field it bounds the change of the
  least, greatest and mean value. Null when there is no such snapshot.
- `finer_mesh`: whether another run of the project has the same case on more cells. The same case: equal but for `mesh`, `title`, `output`,
  `solver.dt` and `solver.max_iterations`. `{exists, run, cells, state}` for the one with the most cells; null when the cells are not known. It says that
  such a run exists, not that the two agree.

No limit is set on any of these numbers: there is no source for one. The residual uses the norm of the case (`solver.residual_norm`). The notice of
F-1346 and F-1443 about a pressure that swings, and the one of ADR 1426 about an outlet behind a rotor, stand in `notices` with their first sentence
when the run has them; they do not change the state.

**D4, where.** The tools that return a value of a run of the project:

| Tool | Place of `value_state` |
|---|---|
| `run_status`, `wait_run`, `read_residuals`, `field_summary`, `render_field`, `derive_picture`, `sample_field` with `run` | the answer |
| `list_runs`, `compare_runs` | each row |
| `read_metrics`, `list_windows`, `sample_field` with `window`, `place_probe`, `seek` | `value_states`, by run id |

`list_runs`, and an answer about more than 5 runs, has `state` alone in each record; `run_status` has the rest. Answers have a size budget. Except in
`list_runs`, the record is added after the answer has been cut to its budget, so that the budget cuts what it cut before; the record then fits in the 4000 bytes between that budget
and the limit of a result. In `list_runs` it is added the same way (100 rows at 35 bytes).

The other tools, by reason: they carry no value of a run (`project_info`, `open_window`, `play`, the case, mesh and trash tools), or a raw file
(`read_project_file`), or runs that are no runs of a project (session tools, `run_headless`, `read_status_stream`, `solid_run`), or evaluations of a study
(`design_*`), or pictures written to a file (`export_view`). The last two do carry values; they are proposed as a follow-up.

**D5, a tool added later.** A test holds a table of every tool of the project list: with a place, or with the reason why not. A tool that is in
neither fails it. The test then calls every tool with a place.

**D6, the command line.** `rcfd project run-state <dir> <run>` prints the same record. `project sample` and `project window-list` call the same methods
as the tools and have it by that.

**D7, the windows.** A window needs three things to show the mark: the state per run in the answer it already reads (`list_windows`, D4), the word, and
a place that no picture covers. It is one line in the page of a window. It is included if no existing test of the Studio has to change; otherwise it is
a follow-up.

## Checks

Registered runs, made by the real runner: R1 a cavity while it computes, R2 one that is paused; S1 a cavity cancelled, S2 one ended by its step limit; N1, N2 cavities
at their iteration limits of 30 and 20; A1, A2 the steady channel of ADR 1415 with `linear_upwind` for the turbulence, in two sizes; K1 a finished run whose
`metrics.json` is gone, K2 one whose status does not read; M1 a cavity that meets its residual targets, M2 a cavity in time that reaches its end time; F1 the case
of M1 on a finer mesh.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V1 | every tool of D4 on the thirteen runs, where the tool answers for the run | the state of D1 in each | acceptance | 13 of 13 | exact | code verification |
| V2 | the numbers of D3 against the run's own files, worked out a second time in the test | equal; relative difference 1e-12 | tolerance table, row 2 | equal | exact | code verification |
| V3 | `finer_mesh` of M1 names F1 with its cells; of F1: none | exact | acceptance | as stated | exact | code verification |
| V4 | `rcfd project run-state` against `run_status` | equal | acceptance | equal | exact | code verification |
| V5 | the table of D5 against the live list; a made-up tool | nothing missing; the made-up one is named | acceptance | as stated | exact | code verification (with a negative control) |
| V6 | every answer without `value_state` and `value_states` against the answer of the same method before this item, for the tools of D4 | equal bytes | acceptance | equal | exact | unchanged default output |
| V7 | the existing tests of `rcfd-workspace`, `rcfd-mcp`, `rcfd-cli` and the Studio, unedited | pass | rule 3 | pass | exact | unchanged default output |
| V8 | a result at its size budget | at most 40000 bytes | ADR 0135 F8 | 39500 | 1.01 | code verification |

V6 is made by a switch in the test build only: the methods with the record left out are the code of before.

Planted faults: **MA** the runaway is not looked at (V1), committed as a patch; **MB** `derive_picture` leaves the record out (V1), committed as a patch.

## Decision

Done when V1 to V8 are met and both faults are caught. A miss is recorded with its number.

## Not covered

Whether a value is right. Runs of chains keep the finish event of their last stage. A run on another site is judged by the files that have been copied
back. Evaluations of a study, and pictures written by `export_view`.

## Amendment 1 (2026-12-26, with the code written and before any run)

1. **A1 and A2.** Whether a second size of the channel runs away is not known. A1 is the channel of ADR 1415 and A2 the annulus of the same
   record, which runs away at step 23 and still ends as finished with exit code 0.
2. **`list_runs`.** 100 rows need 4300 bytes, not 3500. So a page that is full by its size, and by that would pass 39500 bytes with the records,
   leaves its last rows to the next page (`next_offset`). Any other page has the rows it had. In every other answer the records shrink
   to `state` alone past 39500 bytes.
3. **V6.** There is no switch in the test build: the engine keeps the function without the records (`Workspace::unmarked`), which is the code of before, and the
   test compares the two. `wait_run`, `place_probe` and `seek` answer about the moment or write; for them the members are compared by name.
4. **`field_drift`** of a window or a probe is that of its probe's cell, the largest of the probes of the run.
5. **Reading.** The brief's list is cut to what fits the reading limit; the rest was read as well, and is named above.

## Amendment 2 (2026-12-26, before any run): the mark in the windows

The mark of D7 is small and only additive, so it is included. A window shows one line under its picture or its curves for each run whose state is
not `own_rule_met`: the run and what became of it, with the sentence of the engine behind it. A run that did what its case asked
has no line: the line says that something is missing, and its absence does not say that a value is right.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V9 | in the packaged Studio on Windows and Linux: the window of the wing at its iteration limit, of a run while it computes, of the same run cancelled, and of a run that met its own rule; and the curves of the second | the lines of the first three say `own_rule_not_met`, `running`, `stopped_early`; the last has none; the curves have the line of their run | the trial's limit in `docs/windows-trial.md` | as stated | exact | code verification |

## Addendum 1 (2026-12-26): results

Runs of GitHub Actions: 51949998731 and 51950020941 (first pair), 51952198126 (all 125 top-level test files of `rcfd-mcp` and the tests of `rcfd-workspace`,
Linux), 51952200601 (Studio on Linux), 51956233943 (Windows and Linux, and the planted faults on Linux).

| Check | Limit | Result | |
|---|---|---|---|
| V1 | the state of D1 in each | 162 answers about 13 runs, 0 wrong, on Windows and on Linux | met |
| V2 | relative difference 1e-12 | N1, N2, M1 and M2 within it, on both | met |
| V3 | exact | M1 names F1 with 576 cells; F1 and N1 have none | met |
| V4 | equal | equal for 11 runs (not K2, whose status does not read, nor R1, which moves on between the two readings) | met |
| V5 | nothing missing | nothing missing; the made-up tool is named | met |
| V6 | equal bytes | 124 answers equal, on both | met |
| V7 | the existing tests pass, unedited | one does not: `project_runs_w48f`, see below | **missed** |
| V8 | 40000 bytes | 39134 in the largest | met |
| V9 | as stated | met in the packaged Studio on Linux; Windows is run by the checks of the pull request | met on Linux |

**V7, the miss.** `f3_f11_project_tools_on_runner_made_runs` compares the whole shape of 19 answers with `golden/project_shapes.json`; 8 of them have the new
member. No additive member can pass it. The smallest edit takes the new members out before the comparison, as the test does for `launch` and
`time_unit`: 15 lines added, none removed, the golden untouched. Tried on a scratch branch only, all 19 shapes are then equal on both systems. The edit
is not in this change; it needs the maintainer's yes. `solid_nl_transient_f1144::d1` was red in the Linux run as well: it is on the Linux skip list
(ADR 1143).

**Planted faults.** MA (the runaway is not looked at): caught, 20 of 162 answers wrong. MB (`derive_picture` without the record): caught, 11 wrong.

**Faults of my own tests, found by the first runs.** V6 compared the first reading of a picture with the second, which says `reused`; it now reads
it once before. V9 asked for a residual target of 1000, which the schema refuses (at most 1); it now asks for 1. No limit was changed.

**What the numbers show.** M1 met its rule with a residual of 0.91 of its target; M2 reached its end time while its drag still moved by 4.0 % over
the last fifth. Both are `own_rule_met`: the state alone does not tell them apart, `drift` does.

## Open questions for the maintainer

1. May `project_runs_w48f.rs` take the 15 lines above? Recommended: yes.

## For the lead: roadmap entries

> F-1456: done, ADR 1595, once the edit of `project_runs_w48f.rs` is approved and in. 13 tools say what became of the run whose value they give; a window marks a run that is not at the end its case asked for.
> New: evaluations of a study (`design_*`) and pages written by `export_view` carry values of runs without the state.

## Addendum 2 (2026-12-26): a warned setting in the text of A1

The first checks of the pull request (run 51959075184, Windows) found a second red test: `rules_w19c::e2_no_error_level_false_positives_and_warnings_are_only_sv103`
reads the case texts of all test sources and allows only the warnings SV101 and SV103. The channel of A1 has `turbulence.convection = "linear_upwind"`,
of which SV309 warns. A1 needs that scheme, because it is what makes the run run away. So the case that runs is unchanged, and
its text in `value_state_f1456.rs` is now a template with the scheme as a key, as in `turbulence_runaway_said_f1340.rs`; `rules_w19c.rs` is not touched. No
limit and no run is changed. This is a second miss of V7 in the first form of the change. The Linux run of addendum 1 did not have that test,
because it is not one of `rcfd-mcp`.

**V9 on Windows:** met, in the Studio job of the same run (1166 passed, 28 skipped, none failed).

## Addendum 3 (2026-12-26): the open question answered, and a run that the test left behind

**The open question** is answered with yes (the maintainer, 2026-12-26, 16:35 UTC, passed on by the lead). The 15 lines are in
`project_runs_w48f.rs` exactly as they were tried on the scratch branch; the golden is untouched.

**A fault of my own test.** In the first checks of the pull request (run 51959075184, Windows) shard 2 of the mutations caught 44 of 49. The five
others, MB and the four patches of `windows_f1421`, did not build: `rcfd.exe` was in use. MA makes V1 fail before the
place where it cancels R1 and R2, and `shutdown` of the runner leaves its solvers running, so these two runs lived on. The guard of the test
now cancels every run that is not at its end before it stops the runner, also when the test fails. MB was caught on Linux before (addendum 1); on Windows
the next checks have to show it. No limit and no run is changed.

Note of 2026-12-27: `migrate_case` (ADR 1555 D1) came to main while this pull request was open, and V5 failed on it as it is meant to. The tool builds a mesh and writes files, its answer has names, hashes and mesh counts and no value of a run, so it stands in `QUIET` beside `set_feature`.
