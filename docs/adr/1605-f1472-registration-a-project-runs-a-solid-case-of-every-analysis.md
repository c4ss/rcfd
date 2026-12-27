# ADR 1605: F-1472 registration: a project runs a solid case of every analysis

Status: **REGISTERED 2026-12-27, written before any code of F-1472 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-27 and under [the rules](../process/agent-rules.md), version 10. Branch `f1472-solid-project-runs`. Base: 6159f903b (origin/main).

Size (agent): done; 0; 0; 0; 350000

Acceptance (the follow-up `solid-project-runs-of-every-analysis` of [ADR 1559](1559-f1102-registration-a-solid-case-is-known-by-every-material-table.md), word for word): "Every limit not stated here is registered in the ADR before the run. start_run of a solid case file with each analysis that `rcfd solid` runs (among them pre-stressed, rotating, cyclic, harmonic, transient, nonlinear, time_stepping, random vibration, buckling, a reduced part and [mode_stress]) makes a project run that ends as completed, with run.json, case.snapshot, its report and every file the case names; the report and files are byte for byte those of `rcfd solid` but for the paths. A test holds the analyses of the project driver against those of run_solid_case_any, so that a new one cannot be left out. A cancelled run ends as cancelled and leaves no half-written file. A static and a modal project run keep every byte they gave before."

"Completed" is the runner's state `finished`.

## Where it stands

The driver `rcfd-solid-run` (ADR 0840) calls `rcfd_api::solid_case::run`, which solves static and modal cases only. Every other case is queued and ends as failed. A static or modal case with `[mass_properties]` finishes, but without the mass properties file. The driver takes `--stop-file` and does not read it: a cancelled solid run goes on until the runner kills it after `cancel_grace_ms` (10 s), which can cut a file in half.

## Design

- **D1. Two paths.** A static or modal case that `solid_case::run` takes goes through the code it went through: the same report with its shell warnings, the same files, the same field store. Every other case goes through one new library entry, `run_solid_case_read`: `run_solid_case_any` for a case that is already read, because a project run's text is `case.snapshot` in the run folder while its files are relative to the case's own folder. `run_any` calls the same function, so there is one place where the analyses are told apart. It no longer reads the file a second time for a static or modal case.
- **D2. Mass properties.** The plain path writes the file of `[mass_properties]` too. That is one more file and no change of another.
- **D3. No analysis can be left out.** `CaseRun` gets a function in the library that names the analysis and gives the report, a `match` without a wildcard: a new variant does not compile until it has its place there, and the driver takes every run through that function (outside its crate the enum is marked as open, so the driver itself cannot match without a wildcard). T1 also holds the variants written in the source against those that its cases reach.
- **D4. Cancel.** The driver looks at the stop file every 50 ms and cancels the token of ADR 1370 under which the case is read, built and solved. Until the first write a cancel ends the work with nothing written. After it the files, which are complete texts by then, are written to the end, and the run ends as cancelled too. The finish event is `interrupted` with exit code 7, as for `rcfd run`, which the runner turns into `cancelled`.
- **D5. Whole files.** The driver writes each file as `<name>.part` and renames it, so under the name in the case there is a whole file or none, also when the process is killed while it writes. `rcfd solid` and `solid_run` write as before.
- **D6. Files stay in the run's `output`.** On the new path a name that leads out of it (an absolute path or `..`) is refused at its key when the file is to be written. The names of the plain path are taken as before, so that no static or modal run changes.
- **D7. What the run shows.** No field store for the new analyses: the store holds one static state (ADR 0840 D3). The monitors are those of the report that are there already. The canvas shows such a run as it shows a modal one.

## Checks

New tests only, hosted Windows and Linux, each row once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| P1 `start_run` through `rcfd-mcp` with the real runner, one small case for each of: buckling, pre-stressed, rotating, rotating with Coriolis, cyclic, harmonic, transient, direct harmonic, nonlinear, nonlinear transient, time_stepping (creep, viscoelastic), fatigue, random vibration, reduction, superelement, `[mode_stress]`, static with `[mass_properties]`: state `finished`; `run.json` and `case.snapshot` there; the files of `output` have the names and bytes `rcfd solid` gives, the report but for the folder in its paths | all | acceptance | equal | exact | code verification |
| T1 the driver on every solid case file of `solid_cases`, `solid_cases_si` and `mode_wall_f1051` that the library runs, against `run_solid_case_any` on the same text: names and bytes of the files | equal | acceptance | equal | exact | code verification |
| T2 the variants of `CaseRun` in the source of the library, against those reached by T1 with a reduction, a superelement and a nonlinear transient case added | the same set | acceptance | 9 of 9 | exact | code verification |
| C1 cancel by the stop file at 1/4 and 3/4 of the time to the end, for a static, a nonlinear and a reduction case | exit 7, `interrupted`, no `output` folder, no field store; at most 1500 ms from the stop file to the exit | ADR 1416: 1000 ms to the end of the work; 50 ms to see the file; the rest for the process to end on a busy machine | 200 ms | 7 | code verification |
| C2 a cancel as soon as the `output` folder is there | every file named by the case is there and equal to that of an uncancelled run, no `.part`; `interrupted`, or `finished` when the run ended first | D4, D5 | met | exact | code verification |
| C3 `cancel_run` through `rcfd-mcp` during the solve | state `cancelled`, no `output` file | acceptance | met | exact | code verification |
| X1 `rotating.table = "../../x.csv"` and an absolute name | refused at the key, nothing outside `output` | D6 | met | exact | input refusal |
| S1 every static and modal case of the three folders, with a field store: the driver of the base against that of the branch: files of `output`, of the store, exit code, and the status stream without its times | equal bytes | acceptance; rule 3 | equal | exact | unchanged default output |
| S2 every solid case file by `rcfd solid`, base against branch, since D1 touches its entry | equal bytes | rule 3 | equal | exact | unchanged default output |
| T the existing tests of solid cases, solid project runs, `solid_run` and its cancel, unedited, in the pull request | 0 failed but for M5 below | acceptance | 0 | exact | unchanged default output |

## Mutations

- MU1 the driver sends every case down the plain path, as before: P1, T1. **Committed as a patch.**
- MU2 the stop file is not looked at: C1.
- MU3 the mass properties file is left out of the plain path: P1 or its row in the driver's test.
- MU4 a name may lead out of `output`: X1.

## Decision rule

**done** when every row is met and MU1 to MU4 are caught on both systems. **partial** otherwise.

## An existing test that says the opposite

`crates/rcfd-mcp/tests/solid_case_recognition_f1102.rs` (row M5 of ADR 1559) holds that the three `[time_stepping]` files end as **failed** in a project run, because they did. The acceptance of this item asks for the contrary, so M5 fails with any correct code. The edit needs the maintainer and is not made here; its exact lines go to the lead.

## The two held branches

- `f1264-project-run-sandbox` (F-1264, F-1265) adds `--root` to the driver's arguments and a check in `load`. This item leaves `load` as it is and splits only the arm of `--stop-file` in `parse`. Its list `OUTPUT_KEYS` in `solid_case.rs` lacks `mode_stress.vtu`; the table is outside the trees that its `output_files` reads, so it needs an arm of its own. With that list the driver can refuse a name of D6 before the solve.
- `f1124-run-setup-in-mode` (F-1124) starts a set-up's solid case through `start_run`. It does not touch the driver; its set-ups in mode `fea` get every analysis through this item.

## Not covered

Fields of the new analyses in the store and on the canvas; progress within a long solve; `--set`, continued runs and pausing of a solid run, which stay refused or without effect. A process that is killed while it writes can leave a `.part` file.

## Sources

ADR 0438, 0785, 0840, 0873, 1028, 1288, 1370, 1416, 1559, 1581, read in the repository. No outside source.

## Open questions for the maintainer

1. May M5 of `solid_case_recognition_f1102.rs` be edited as listed by the lead? Recommendation: yes, the acceptance cannot be met otherwise.

## Amendment 1 (2026-12-27, before any run)

Found while writing the code; no limit changes.

- T1: four of the case files end with an error in the library too (seen in the runs of ADR 1581: `coriolis_whirl`, `tet10`, `tet10_flat`, `cantilever_tet10_amg`). For such a file the driver must end as failed with the library's words and write nothing. The two flow cases of `mode_wall_f1051` are not cases of the driver and are left out. The files without an analysis of their own in the repository, a reduction, a superelement and a nonlinear transient, are made by the test.
- D2: a static or modal case whose `[mass_properties]` cannot be given (its report is refused) finished before, silently without the file. It now ends as failed with the words of `rcfd solid`. This is a change for such a case, and the acceptance asks for it: "every file the case names".
- D5 and D6 hold for the files. The names of the plain path are refused by nothing, as before.

## Amendment 2 (2026-12-27, after run 1, 52056888156, before run 2)

No limit and no line of the program changes. Run 1 missed T2 and P1 on both systems, by one fault of the new tests: their nonlinear transient case names a `spin_origin` on a plane without nodes, and the library refuses it.

- The case is now the spinning bar of ADR 1002 D5 with 3 steps, in both tests.
- T1 had counted that refusal as an allowed error. It now allows an error only for the four files amendment 1 names.
- P1 goes on after a case that `rcfd solid` ends with an error, and counts it as missed.
- MU1 is now also run against P1, as registered; run 1 had run it against T1 only.
- Run 2 leaves out D1 of `solid_nl_transient_f1144` on Linux: it holds bytes recorded on Windows and is in the approved list of tests left out there (`docs/investigations/f1311-linux-gate/skip-list.tsv`).
- M5 is run with the proposed edit applied on the gate branch only.

## Addendum 1 (2026-12-27): results

Run 2, [52061282282](https://github.com/c4ss/rcfd/actions/runs/52061282282), Linux and Windows, both green. The gate branch held the commit ddbd044cb of this branch and the files of the run.

| Check | Limit | Linux | Windows | |
| --- | --- | --- | --- | --- |
| P1 | all equal | 18 of 18 finished, records there, files equal | 18 of 18 | met |
| T1 | equal | 44 cases equal; 4 end with the library's error, 2 flow cases left out | the same | met |
| T2 | the same set | 9 of 9 variants | 9 of 9 | met |
| C1 | exit 7, nothing written, at most 1500 ms | 6 of 6, at most 70 ms | 6 of 6, at most 55 ms | met |
| C2 | whole files, no `.part` | 4 of 4 (1 interrupted, 3 finished) | 4 of 4 (2 and 2) | met |
| C3 | `cancelled`, no file | cancelled, wait of 100 ms, no file | 151 ms, no file | met |
| X1 | refused at the key, nothing outside | 2 of 2 | 2 of 2 | met |
| S1 | equal bytes | 17 cases, 77 files, 0 different | the same | met |
| S2 | equal bytes | 47 cases, 80 files, 0 different | the same | met |
| Mass properties of a static and a reduction case (D2) | equal bytes | 2 of 2 | 2 of 2 | met |
| T, the 10 neighbouring test files named in the run | 0 failed but M5 | 0 failed, D1 of f1144 left out (amendment 2) | 0 failed | met there; the whole set runs in the pull request |

Mutations, on both systems: MU1 caught by T1, P1, C3 and the other tests of the driver; MU2 by C1 alone; MU3 by the mass properties row alone; MU4 by X1 alone.

M5 of `solid_case_recognition_f1102`: unedited it misses in run 1 ("1 of 4 as registered"), where the three `[time_stepping]` files ended as `finished`. With the proposed edit it gives 4 of 4 on both systems, and under MU1 it misses again (1 of 4).

Run 1, 52056888156, missed T2 and P1 by the fault of the tests in amendment 2; its S1, S2, C1 to C3 and X1 were met with the same program.

Outcome by the decision rule: **done**, when the pull request's own run has met T. The edit of M5 is open, and the pull request stays red there until the maintainer has decided it.

Existing tests, goldens and mutation patches edited: none. New F ids: none.

Not proven: a process killed while it writes (it can leave a `.part`); times of a cancel on cases larger than some seconds.

Size (actual): done; 220 added lines of program, 592 of new tests and the committed patch; two hosted runs, 85 job minutes.

## For the lead: roadmap entries

> F-1472: done with ADR 1605, when the pull request is merged with the maintainer's word on M5. Studio inventory and coverage: no change.
> The follow-up `solid-project-runs-of-every-analysis` of ADR 1559 is this item.
> For F-1264 and F-1265: `OUTPUT_KEYS` needs `mode_stress.vtu`; check `fatigue.table` too.

## Addendum 2 (2026-12-27): M5 is decided

The maintainer approved the edit of `crates/rcfd-mcp/tests/solid_case_recognition_f1102.rs` on 2026-12-27 at 10:28 UTC (point 33 of the lead's list, patch `38c8e193687ae6b2`). It is applied as the commit of its own that names the approval, word for word the patch that run 2 had on the gate branch (4 of 4 on both systems, 1 of 4 under MU1). Open question 1 is answered: yes.

Existing tests edited: this one. Goldens and mutation patches: none. With F-1472 in the roadmap the proposal's base is the main it was merged with.
