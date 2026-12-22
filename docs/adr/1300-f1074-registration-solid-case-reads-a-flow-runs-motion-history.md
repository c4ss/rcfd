# ADR 1300: F-1074 registration: the solid case's speed history from the motion history of a flow run

Status: **REGISTERED 2026-12-22, written before any code of F-1074 and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1074-solid-reads-motion-history.md` ([the brief](briefs/f1074-solid-reads-motion-history.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1074-solid-reads-motion-history`, base
e17393195 (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f1074-solid-reads-motion-history-scratch`.

Size (agent): done; 0; 0; 0; 70000

## The acceptance (F-1074, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. The speed history of solid-transient-speed-history-loads may name the motion history of a flow run (a project run and a motion name, or a path), read with the axis and origin of the motion; the time base and the interpolation are registered. Checks: the history the solid case uses equals the file to round-off at its own times; a history whose axis or origin differs from the solid case's beyond a registered tolerance is refused (CP007); a missing run or motion is refused naming the valid ones; the solid result from a written-out table equals the one from the run reference bit for bit. The schema golden gains only the new keys; that golden edit is additive and needs the maintainer's approval.

Clauses: (a1) a run and a motion, or a path; (a2) the axis and origin of the motion; (a3) time base and interpolation registered; (a4)
the history equals the file; (a5) CP007; (a6) a missing run or motion; (a7) the same result as the table; (a8) the schema rows. The
brief adds: the runs that count, histories longer and shorter, `validate_case`, confined paths, a trace of the input in the report.

## What was read

`crates/rcfd-api/src/solid_case/speed_history.rs`, `solid_case.rs` (`parse_toml_in`, `build`, `run_transient`, `dynamic_report`),
`motion_history.rs`, `motions.rs`, `runctl.rs` (`write_results`), `case_save.rs` (`project_of`), `chain.rs` (`apply_set`),
`validate_case.rs`; `crates/rcfd-project/src/project.rs`, `records.rs`; `crates/rcfd-runner/src/runner.rs` (`launch`, `finalize`);
`crates/rcfd-mcp/src/solid.rs`; `crates/rcfd-api/src/sim/sliding.rs` (the comparison of a motion's axis with its pair's);
[ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md) (D6, CP007),
[ADR 1121](1121-f1073-registration-solid-transient-speed-history.md), [ADR 1260](1260-f1072-registration-motion-history-and-outcomes.md),
[ADR 1296](1296-f1211-registration-pre-stress-and-euler-stiffness-in-the-solid-speed-history.md). No external source was read.

**Run beforehand**, as the lead asked: the set-up test S0 on a `git archive` copy of the base commit. It makes the flow runs and the
project of the tests, and runs the rod under each written-out table. It uses none of the new keys and compares nothing.

## Design

**D1. The keys**, beside the schema as the others of the table:

```text
[transient.speed_history]
run = "r-20261222T101500-1a2b"      # a run of the project
motion = "rotor"
# or
file = "../flow/out/motions/rotor.csv"   # relative to the case's folder
motion = "rotor"                    # optional, default the name of the file
flow_case = "../flow/case.toml"     # only for a file that is not in a run's folder
```

`times` and `speeds` are then refused; `coriolis`, `spin_softening` and `prestress` stay as they are. The form of the keys is checked
when the case is read (VS100), the files are read when the model is built (VS110, CP007): so `validate_case` can confine the names first, and
`rcfd solid --check`, `solid_check` and `validate_case` find every refusal below without a run.

**D2. Where a run is.** The project is the nearest folder above the case's folder with `rcfd-project.json` (`case_save::project_of`).
The run is `runs/<id>` there, its history `output/motions/<motion>.csv`. So `rcfd solid`, which knows of no project, resolves a run
for every case file inside one; outside a project `run` is refused with the advice to use `file`. The id must have the form of
a run id and the motion must be one of the files found, so neither can lead out of the folder.

**D3. Which runs count.** Finished: yes. Cancelled: yes, since the solver stops between two steps and writes its results; the
history is valid as far as it goes. Queued, running, paused: refused, since the files are written at the end. Failed: refused, also
when files are there: the last speeds of a diverged run are not to be used. The same holds for a `file` in the folder of a run. A `file` elsewhere has no
state. A run continued from another writes a history that starts at its own first time; files are never appended to.

**D4. The axis and origin of the motion** are not in the CSV. They come from the flow case: `case.snapshot` of the run with the `set` entries
of its `run.json` applied, or `flow_case`. The case file of today is not read for a run: it may have changed. A `file` outside a run's
folder without `flow_case` is refused, because its axis could not be checked. `axis` and `origin` of the solid case are optional here
and default to the motion's.

**D5. CP007.** If the solid case gives `axis`, the sine of the angle to the motion's axis is at most 1e-6 and the two point the same
way (the other way round the sign of the acceleration load would be wrong). If it gives `origin`, its distance from the line of the
motion's axis is at most 1e-6 of the largest distance of a mesh node from that line; a shift along the axis is free. 1e-6 is the
tolerance of ADR 1083 D5 (RP104) for an axis written in decimals; the error of the load is then of that relative size too.
Within the tolerance the solid case's own values are used. The message starts with `CP007: ` for the tools that have no codes;
`validate_case` gives the code in its field instead.

**D6. Time base and interpolation.** The solid's time is the flow's time: `t = 0` is the start of both. The speed is
piecewise linear between the rows and the acceleration is the slope of the segment, as for a table (ADR 1121 D2). Units are those of the
columns, s and rad/s. Used are `time_s` and `speed_rad_s`, found by name. Not used: `angle_rad`, whose derivative would only give the
speed back with an error; `acceleration_rad_s2`, the value at the end of a step: with it the speed and the acceleration
load would no longer belong to the same motion, and a brake or a stop would give a value that no segment has. Solved and prescribed
motions are read alike.

**D7. The length.** A longer history is cut by the run. A shorter one, or one that starts after 0, is refused at `run` or `file` with its
span; when `relative_to_mode` makes the step unknown before the run, at the run (ADR 1121). The time of a flow run is a sum of steps, so its end can lie a few
units of round-off before the same time in the solid case: a run that ends at most 1e-9 (relative) after the last row is
taken, with the last time moved to its end. A written-out table keeps the strict rule of ADR 1121.

**D8. The file** needs at least 2 rows, finite numbers and increasing times; otherwise it is refused with the line.

**D9. The trace.** The report of a case with a reference has `speed_history`: `run` (null for a file outside a run), `motion`, `file` (relative
to the project for a run, else as written), `hash` (`rcfd_project::records::hash_bytes` of the bytes read), `rows`, `time` {`start`, `end`},
`motion_axis`, `motion_origin`. A digest and not a copy: the runs of a project are not changed after they end.

**D10. Confinement.** `validate_case` passes `file` and `flow_case` through its caller's rule before the build, as `mesh.file`; `solid_check` and
`solid_run` pass them and the folder of the run through the sandbox. `rcfd solid` reads any path, as it does for `mesh.file`.

Held (as in ADR 1121 question 1): the schema rows of the four keys, additive, with the three digests of existing tests. Also CP007 in the
description of the tool `validate_case` with its golden and in `docs/mcp-tools.md`.

The code is a new file `solid_case/motion_reference.rs` with small hunks in `speed_history.rs`, `solid_case.rs`, `validate_case.rs` and
`rcfd-mcp/src/solid.rs`. These choices are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## The models

Flow: the sector of ADR 1260 (24 x 16 and 20 x 8 cells), 60 steps of 0.005 s, real runs written by `write_results`: (1) two
solved motions, `rotor` on a shaft spring to `motor` under a constant torque; (2) `rotor` prescribed, 200 rad/s^2. Solid: the rod of ADR 1121 (Hex8, 20 x 1 x
1), 29 steps of 0.01 s. The project is made with `rcfd-project`; the run service is not started.

## Checks

Tests: `crates/rcfd-api/tests/solid_reads_motion_history_f1074.rs` (S0 to V1) and
`crates/rcfd-mcp/tests/solid_motion_history_sandbox_f1074.rs` (V2).

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | a1, a3, a4 | three histories by run: the table used against the file's rows, and its value at the file's own times | bits equal; 1e-12 of the largest speed | acceptance; tolerance table, "only rounding separates the two" | 0 | exact | code verification |
| E1 | a1, a7 | three histories, by run, by a file in the run's folder and by a file elsewhere, with and without the three opt-in terms: state, energies, `.vtu` and report (without D9's entry) against the written-out table | 18 of 18 equal bit for bit | acceptance | equal | exact | code verification |
| R1 | D9 | the entry of the report through `run_solid_case_any` with every value; none for a table | equal | D9 | equal | exact | code verification |
| A1 | a2, a5 | ten axes and origins: 0.5e-6 and 2e-6 off in angle and in radii, the other way round, across, shifted along the axis, another length; CP007 at the key and line; the solid's own axis used inside the tolerance | 10 of 10 | D5 | 10 | exact | code verification |
| A2 | a2 | a run whose `set` entries give another axis and origin, its case file changed since | equal | D4 | equal | exact | code verification |
| N1 | a1, a6 | 17 refusals at their key, with a line where the case has one: missing run and motion (naming the valid ones), forms mixed, missing files, a bad file, no project | 17 of 17 | acceptance; D1 to D8 | 17 | exact | code verification |
| N2 | D3 | the six states of a run, by run and by file | 12 of 12 | D3 | 12 | exact | code verification |
| T1 | a3 | a run shorter than the history, to its end but for 1e-10, 1e-6 longer, a step longer | 4 of 4 | D7 | 4 | exact | code verification |
| V1 | a5, a6, D10 | `validate_case` on seven cases: code, key and line; a file outside refused by the caller's rule; no file changed | 7 of 7; unchanged | the brief; D10 | 7 | exact | code verification |
| V2 | D10 | `solid_check` with the sandbox below the project: `file`, `flow_case` and `run` refused with 1004 at the key; a table checked | 4 of 4 | D10 | 4 | exact | code verification |
| B1 | defaults | unedited: `solid_speed_history_f1073`, `solid_speed_history_default_bits_f1211` (digests of table cases), `solid_speed_history_prestress_f1211` | pass | rule 3 | pass | exact | unchanged default output |
| B2 | defaults | unedited: `solid_rigid_modes_f1080`, `solid_case_shell_sections_f1040`, `case_hashes_w48u`, `motion_history_f1072`, `validate_case_shell_default_bits_f1247`; `validate_case_f1032`, `validate_case_corrected_f1032`, `solid_tools_f405`, `project_list_f270`; `docs_site`; `--lib` of `rcfd-api` and `rcfd-mcp` | pass | rule 3 | pass | exact | unchanged default output |

S0, the set-ups alone, has no limit. No solver file is changed, so `baseline_hashes` is left to the gate. No row is a validation: the item claims no agreement
with a measured case.

**Mutations** (rule 16), each on a `git archive` copy with a `CARGO_TARGET_DIR` of its own:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the column `angle_rad` is read as the speed | H1 (committed as `solid_reads_motion_history_f1074.mutation.patch`) |
| MU2 | an axis pointing the other way is accepted | A1 |
| MU3 | the origin is not compared | A1 |
| MU4 | a failed run is accepted | N2 |
| MU5 | the `set` entries of the run are not applied | A2 |
| MU6 | `validate_case` does not confine the files | V1 |
| MU7 | the last time is not moved | T1 |
| MU8 | the motion's axis is used in place of the solid case's | A1 |
| MU9 | `solid_check` does not confine the files | V2 |

### The registered run

Release, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under the scratch folder: each test once, then the unmutated copy and the mutations, `rustfmt
--check` on the tracked `.rs` files of `rcfd-api` and `rcfd-mcp`, clippy of both with `--all-targets -- -D warnings`, `git apply --check` on
every tracked `*.mutation.patch`, `scripts/roadmap_proposals.py check`, `scripts/process_report.py --check`. Then one hosted gate, whose
result the lead reads.

## Decision rule

**Done** if every row holds in the one run and each mutation is caught by what it names; the held schema rows are listed for the lead,
who may keep the item partial for them as F-1073 is. An amendment that only corrects a defective set-up is reported beside the
result and leaves the decision to the lead. **Partial** if a row is missed or a mutation survives. **Todo** if the run cannot be made.

## What is not covered

An offset between the two times. Coupling back from the solid to the flow. A sum of motions. A run on another site whose files were not
fetched (refused as a missing history). A solid case with `[transient]` is not run by the run service (it refuses every dynamic analysis today), so it
is run with `rcfd solid` or `solid_run`. An axis changed with `--set` in a flow run outside a project: `flow_case` cannot show it.

## Amendment 1 (2026-12-22, after run 1 on a37f131c6 and before the correction)

**Run 1 missed row B1.** `solid_speed_history_f1073`, test `e1_non_increasing_time_refused`, line N4: a table with `times`, `speeds` and the key
`file`, unknown until now, is expected to be refused with one diagnostic at `file`. The new code refused it with two, at `times` and
at `speeds`. Every other row was met and every mutation caught by what it names; the numbers are in the addendum.

**This is a fault of the code, not of a set-up.** D1 says that a table and a reference exclude each other, but not which key is told, and
the choice made changed the place of a refusal that existed. The exception of the decision rule for a defective set-up does
not apply: run 1 stands as a miss of B1.

**The correction** (rule 13). With both `times` and `speeds` the table is complete, so the reference is the key too many: one diagnostic at `run` or
`file`. With only one of the two, that key is refused, as registered in N1. No limit and no existing test changes.

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| N3 | D1, defaults | a complete table with `run` and `motion`, and with `file`: one diagnostic, at `run` and at `file`, with its line | 2 of 2 | the unedited test of F-1073 (N4) | 2 | exact | code verification |

MU10: the complete table is not told apart; must be caught by N3. N3 is a new test in the same file; the others are not touched.
The whole registered run is then made again on the corrected commit, all rows and all mutations, and both runs are reported.

## Addendum 1: results (2026-12-22)

**Run 1** on a37f131c6: every row met except **B1, missed** (amendment 1: a fault of the code). **Run 2** on e8c4b9677, after the
correction, the whole run again: every row met. No limit and no existing test changed.

| # | Limit | Run 1 | Run 2 |
|---|---|---|---|
| H1 | bits equal; 1e-12 | equal; 0 | equal; 0 |
| E1 | 18 of 18 | 18 | 18 |
| R1 | equal | equal | equal |
| A1 | 10 of 10 | 10 | 10 |
| A2 | equal | equal | equal |
| N1 | 17 of 17 | 17 | 17 |
| N2 | 12 of 12 | 12 | 12 |
| N3 | 2 of 2 | not yet a row | 2 |
| T1 | 4 of 4 | 4 | 4 |
| V1 | 7 of 7; unchanged | 7; unchanged | 7; unchanged |
| V2 | 4 of 4 | 4 | 4 |
| B1 | pass | **missed**: `solid_speed_history_f1073`, line N4 | pass, unedited |
| B2 | pass | pass, unedited | pass, unedited |

**Mutations: 10 of 10 caught** in run 2, each by the row it names; the unmutated copy passes. MU1 is also caught by N1, MU3 by V1.

Clippy of `rcfd-api` and `rcfd-mcp` (`--all-targets -- -D warnings`) and `rustfmt --check`: exit 0 in both runs. `git apply --check`: 399 of 399.
No golden or hash is edited. The run service was not started: the tests make the project's runs with `rcfd-project` and the files of
real flow runs.

**One thing beside D7.** In a case whose `relative_to_mode` sets the step, the tolerance of 1e-9 at the end does not apply, and a history that is
too short is refused by the check of ADR 1121 when the run starts, at `transient.speed_history.times`, a key such a case does not have; the line is then
that of the table. No row covers it.

**Decision.** The registered rule gives partial for run 1. The corrected run holds in every row, but the clause of the schema
golden (a8) is not met: its rows are held. Proposed: **partial**.

Size (actual): partial; 0 further registrations, 1 amendment; 0 heavy runs; 0 new questions; about 80504 bytes of diff.

## Open questions for the maintainer

None new. The schema rows of `run`, `motion`, `file` and `flow_case` go with those of the rest of the table (ADR 1121 question 1; option (a),
recommended: add them and re-record the three digests).

## For the lead: roadmap entries

> F-1074: partial.

> ADR 1300, 2026-12-22, partial: [transient.speed_history] of a solid case names the motion history of a flow run by run and motion (runs/<id>/output/motions/<motion>.csv of the project above the case) or by file (with flow_case outside a run's folder); times and speeds are the file's rows bit for bit, linear in between, the acceleration is the slope; axis and origin come from the case the run had, and a solid axis or origin off by more than 1e-6 (angle; largest radius) or pointing the other way is CP007, in validate_case at the key without a run. State, energies, .vtu and report equal the written-out table's bit for bit in 18 of 18 comparisons; 17 of 17 refusals at their key, a missing run or motion naming the valid ones; queued, running, paused and failed runs refused; the report names the run, file and hash. Run 1 missed an unedited test of F-1073 (the place of one refusal); after the correction of amendment 1 every row holds, 10 of 10 mutations caught.

> gap: Missing: the schema entry of run, motion, file and flow_case with that of [transient.speed_history] (additive, three digests in existing tests to re-record, as F-1073; needs the maintainer's approval). Held with it: CP007 in the validate_case tool description, its golden and docs/mcp-tools.md.
