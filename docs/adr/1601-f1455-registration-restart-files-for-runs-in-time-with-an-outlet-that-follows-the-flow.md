# ADR 1601: F-1455 registration: restart files for runs in time with an outlet that follows the flow

Status: **REGISTERED 2026-12-26, written before any code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1455-transient-outlet-restart.md` ([the brief](briefs/f1455-transient-outlet-restart.md)). Rules: `docs/process/agent-rules.md`, version 8. The branch starts from that of [ADR 1600](1600-f1436-registration-continued-runs-with-the-bits-of-the-uninterrupted-one.md) (F-1436) and uses its sections.

Size (agent): done; 1; 0; 1; 300000

## The acceptance

> Every limit not stated here is registered in the ADR before the run. A piso or pimple run with radial_equilibrium_outlet, vent, total_pressure_inlet or target_mass_flow_outlet, laminar or with k_omega_sst, writes a restart file that holds the lagged state of these boundaries, and a continued run gives the bits of the run that was not cut, on a small case of each. A run in time that starts from the file of a steady run takes the outlet pressure of that file in place of that of the uniform initial field, where the two use the same boundary. If this changes a result that a test records, it is left out and put to the maintainer. Files written before are still read. The case schema and the page on fan flow say what can be restarted.

## What there is, from the code

- **A run in time with any `bc_kind` patch writes no file.** One line refuses it (`transient_flow_restartable`), and the notice does not name the reason.
- **`Catalogue::refresh` runs once a step,** before the step itself and not in the outer iterations. It relaxes the pressure of `vent`, `total_pressure_inlet` and `radial_equilibrium_outlet` with that of the step before (weight 0.5), and moves that of `target_mass_flow_outlet` by its last pressure and flow. A steady file holds these values already, as `bc.<patch>.p`.
- **What a step reads before `refresh`.** In a steady iteration the turbulence sweep does. In time it does not: `k_omega_sst` and `k_epsilon` sweep in the outer iterations, after `refresh`; rheology and particles are refused. So `refresh` itself is the only reader of the old conditions, and it reads the boundary velocity. That follows from the cells, except where a `pressure_outlet` with total backflow or an `opening` needs the faces that had backflow in the last step.
- **A steady file that starts a run in time** gives its velocity, pressure, flux and model state. The memory of the outlets stays that of the initial field of the new simulation. ADR 1554 measured the kick: 1.2 Pa on a fan of 20 Pa, gone after about 1 ms.
- **F-1446 (pull request 1407)** changes the steady solver for `network_outlet` with one key. The value it holds is in the file already; runs in time do not use it. Nothing to do here.

## Design

**D1. The other kinds too.** `opening`, `pressure_outlet`, `outflow` and `mass_flow` come through the same line, so the line cannot open for four kinds without a word on them. All are continued and checked. One that misses its check is refused by name instead.

**D2. The file.** The sections and names of ADR 1600 with both flags on, so that `boundary_field` shows the values of the last step right after loading, also where no step reads them. For total backflow the file holds the faces with backflow (`bc.<patch>.mask`), from which the velocity follows. No file of this kind of run exists yet, so no bytes change. An older rcfd refuses such a case as it does today.

**D3. A steady file into a run in time.** Same mesh, same patch, same kind, and one of the four kinds of the acceptance: the pressure of the file becomes the memory. For the target mass flow the pressure only, not the pair of the secant: at convergence that pair differs by rounding and gives no slope. The other kinds have no such memory and start as today.

**D4. The kind in the file.** To know that the two use the same boundary, a file with a `bc.<patch>.p` section says the kind of these patches in its `meta` (`boundary_kinds`). This adds bytes to the `meta` of steady files with such patches and moves no field. A file without the entry starts a run in time as today. The report of `--restart-from` names the patches whose pressure was taken (`boundary_pressure`).

**D5.** A file continues a run in time only if each patch has the kind of the file; otherwise an error names the patch. The steady restart stays as it is.

**D6.** What stays refused: fractional step, energy, scalars, statistics, rheology, particles, user functions, dynamic mesh, overset. A sliding mesh refuses `bc_kind` in the case itself.

## Who touches what

Agreed with the agent of F-1436: the catalogue's state and the steady part of the restart file are theirs; the part for runs in time and the start from a steady file are mine. Additions to `bc_cat.rs` go beside their code.

## Checks

The small cases of `tests/f1317` made transient: the channel of 160 cells, the annulus of 720. 24 steps of 0.02; stopped after 1 and after 12. "State" is all cell fields, the flux, the boundary velocity and pressure, and the reports.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | the four kinds | each with `piso` BDF2 and `pimple` Euler, laminar and `k_omega_sst`: the state after every further step, and the file of the end, against the run that was not cut | equal bits | tolerance table, row "Bit-identity of default output" | equal | exact | code verification |
| R2 | the other kinds (D1) | `opening`, `pressure_outlet` with total backflow, with the area average, with `prevent_reverse_flow`, `outflow`, `mass_flow` with a source; `pimple` BDF2, laminar and SST | equal bits | as R1 | equal | exact | code verification |
| R3 | the use that asked for it | a sector in a rotating frame, periodic, `radial_equilibrium_outlet` with `radial_frame_rate`, SST, BDF2, consistent correctors | equal bits | as R1 | equal | exact | code verification |
| R4 | right after loading | the state before any step, in all cases of R1 to R3 | equal bits | D2 | equal | exact | code verification |
| R5 | as a user does it | `rcfd run --max-steps 12`, then `--continue-from`: solution file and last monitor row | equal bytes | as R1 | equal | exact | code verification |
| L | a check that can fail | the cases of R1 with the `.p` section set to 0 and those of R2 with the mask inverted: the state after one step. A case whose difference is 0 is named, and what it does not show is said | above 0 | a check must be able to fail | 1e-3 to 1 | none | code verification |
| S1 | the outlet pressure of the steady file | the four kinds, steady to 1e-10, then a run in time from the file: boundary pressure before the first step against the file | equal bits | the acceptance | equal | exact | code verification |
| S2 | the kick | the same: largest change of the mean pressure of the patch over 10 steps, with D3 over without it | at most 0.1 | ADR 1554: the kick is the memory | 0.01 | 10 | code verification |
| S3 | not the same boundary | another kind on the patch, and a file without `boundary_kinds`: the state after 5 steps against that of the code before | equal bits | the acceptance | equal | exact | unchanged default output |
| E1 | refused by name | another kind on a patch (D5); a run with `bc_kind` and statistics | the words | D5, D6 | as stated | exact | code verification |
| O1 | nothing else moves | `bc_catalogue`, `laminar_restart_f1317`, `turbulent_restart_f1314`, `restart_boundary_pressure_f1317`, `continued_runs_f1436`, `restart_w19c`, `small_fan_in_time_f1431`, `rules_w19c`, `lumped`, `baseline_hashes`, unedited | pass | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

R1 to R4 run on ubuntu-24.04 and Windows, the rest on ubuntu-24.04.

**Recorded results that D3 could move,** by a search for tests with a `bc_kind` patch, `piso` or `pimple`, and a restart: three. `small_fan_in_time_f1431.rs` starts a run in time from a steady file with a radial outlet, but repeats the first step 20 times to give the outlet its memory; I expect it to pass. `fan_room_jets_f1374.rs` and `fan_free_standing_f1427.rs` use `opening` and `pressure_outlet`, which D3 leaves alone. If one moves, D3 is left out and the lead gets the numbers.

**Mutation**, committed: the pressure of the last step is not restored in a run in time. R1 must fail for `vent`, `total_pressure_inlet` and `radial_equilibrium_outlet`.

**Tests:** `crates/rcfd-api/tests/transient_outlet_restart_f1455.rs` and `crates/rcfd-cli/tests/transient_outlet_restart_f1455.rs`. **Pages:** `docs/case-schema.md`, `docs/run-control.md`, `docs/fan-flow.md`.

## Decision rule

**Done** if every row holds and the mutation is caught, where a kind of R2 that misses is refused by name. **Partial** if S1 or S2 misses, or D3 is left out for a recorded result; the restart files stand by themselves. If R1 or R3 misses, nothing is proposed for merging.

## Not covered

A transfer to another mesh. Files that go from one system to the other. The fan of ADR 1554 itself: its runs are not repeated.

## Cost

About 1.5 of 8 job hours. Code starts when the interface of ADR 1600 is final.

## Amendment 1 (2026-12-26, code and tests written, before the first run)

- **D2, total backflow.** ADR 1600 keeps the boundary velocity itself (`bc.<patch>.u`) for a patch with total backflow, not the faces with backflow. That gives the same next step, so it is used as it is and no section is added. The faces (`.mask`) are held for `prevent_reverse_flow` and normal backflow.
- **L** follows: the values are set to 0 in `.p`, `.u` and `.pb`, and `.mask` is inverted. The limit "above 0" is asserted for the four kinds of R1, `opening` and total backflow. The other kinds make their conditions anew from the cells and the flux before anything reads the old ones (section "What there is"), so 0 is expected for them. Such a row shows only that the file is read back (R4), not that a step needs it.
- **S3** compares with the start of the code before, which the test makes itself: velocity, pressure and flux of the file into a new run, nothing else. The gate also runs S3 on the code before F-1455 and compares the printed digests.
- **The other kinds in a steady file:** `meta.boundary_kinds` names only the patches with a relaxed pressure there; in a file of a run in time it names every `bc_kind` patch.
- The target mass flow in the cases is 0.08 kg/s behind an inlet of total pressure 0.5 Pa.

## Amendment 2 (2026-12-26, after the first run, before the run it describes)

First run: hosted 52024191037, ubuntu-24.04 and Windows, the same results on both. **Met:** R1 for the four kinds with `piso`, laminar; R2 for all kinds but `opening`; R3, R5, L, S1, S2 (ratios 3.9e-2, 3.3e-2, 1.3e-4, 2.3e-3) and S3, whose digests are those of the code before (ubuntu); O1; the mutation is caught (R5, O1 and the mutation on ubuntu only). Four tests failed:

- **R4 missed for `opening`, stopped after step 1:** right after loading the boundary pressure and the reports differ; every later step has equal bits. **Cause: amendment 1 was wrong about D2.** With the velocity itself in the file the patch is one of fixed velocity until the next step, and such a patch shows another boundary pressure. So D2 stands as registered: the file of a run in time holds the faces with backflow (`bc.<patch>.mask`) in place of the velocity (`.u`) for total backflow. Steady files keep the sections of ADR 1600. The limit is unchanged.
- **E1 missed for the words:** with a target mass flow in place of a vent the error was about the length of an array, since `restart_from` read the arrays before the kinds. The kinds are now compared first.
- **R1 with `piso` and `k_omega_sst`** cannot run: the case is refused (`turbulence.model`, ADR 0199). These four rows go. `piso` runs laminar, `pimple` laminar and with SST. The rows of R1 behind them have not run yet.
- **The test of S1 and S2** expected one patch in `boundary_pressure`. The case of the target mass flow also has a total-pressure inlet, whose pressure is taken too, and the report names both, as D4 says. The test now expects every patch that the file names. The numbers of S1 and S2 were met.

**L, one assertion less.** The case "total backflow" has `backflow_direction = "zero_gradient"`, where the velocity does not depend on the faces with backflow. With `.mask` in place of `.u` no step reads anything from the file there, so 0 is expected and it joins the other kinds without a memory. `opening` stays asserted.

Everything runs again on both systems.

## Addendum 1 (2026-12-27): results

Second run: hosted 52027245256, ubuntu-24.04 and Windows, commit 53a60b1f3 and a workflow file. Read against the limits above; the numbers of the two systems are the same as far as they are printed.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | equal bits | `piso` BDF2 laminar, `pimple` Euler laminar and with SST, each with the four kinds, stopped after 1 and 12 of 24 steps: every later state and the file of the end equal | yes, as amended |
| R2 | equal bits | the six other kinds, `pimple` BDF2, laminar and SST: equal | yes |
| R3 | equal bits | the rotating sector with `radial_equilibrium_outlet`, SST: equal | yes |
| R4 | equal bits | the state right after loading, in all cases of R1 to R3: equal | yes |
| R5 | equal bytes | solution file, restart file and last monitor row: equal (ubuntu) | yes |
| L | above 0 | `vent` 0.50, `total_pressure_inlet` 0.50, `radial_equilibrium_outlet` 0.33, `target_mass_flow_outlet` 0.96, `opening` 1.1e-5; 0 for the five others | yes, as amended |
| S1 | equal bits | equal for the four kinds | yes |
| S2 | at most 0.1 | `vent` 0.039, `total_pressure_inlet` 0.033, `radial_equilibrium_outlet` 1.3e-4, `target_mass_flow_outlet` 2.3e-3 | yes |
| S3 | equal bits | three cases; digests 0x4e4859ecb9ba66f7, 0xf81631aaebb8f600, 0xd8ef1ebf3195c654, the same with the code before F-1455 (ubuntu) | yes |
| E1 | the words | another kind: patch and both kinds are named, and the run is unchanged; with statistics: named, no file | yes |
| O1 | pass | the ten named files pass, unedited (ubuntu) | yes |
| Mutation | R1 fails for three kinds | R1 fails for all four, laminar and SST | caught |
| Q1 | pass | `process_report.py --check` 0 failures; the hosted checks run with the pull request | open |

**One run beyond the registration,** hosted 52035421663 (ubuntu, the same code): 18 more existing test files, those with a `bc_kind` patch and a restart (`fan_*`, `open_room_f1438`, `settled_seam_flow_f1379`, `small_fan_mesh_study_f1351`) and those that expect a run without a restart file (fractional step, overset, particles, sliding mesh). All pass unedited; their ignored tests did not run. It was made to test the statement above that D3 moves no recorded result, which rested on reading.

**Verdict by the registered rule: done,** once Q1 is met.

### What was changed on the way, and what the rows do not show

- **`piso` with `k_omega_sst` has no row.** The program refuses that case (ADR 0199, which this item does not change), so of "piso or pimple, laminar or with k_omega_sst" three of four combinations exist and are shown. The registration had listed the fourth by mistake.
- **Two faults of the first run were in the code, not in the limits:** `opening` right after loading, and the error for another kind. Amendment 2 mended both and left their limits. L lost one assertion there, for total backflow, before the second run.
- **The stop after step 1 does not test the memory of `vent`, `total_pressure_inlet` and `radial_equilibrium_outlet`:** the mutation is caught there only by the stop after step 12, since the first step starts from the initial field in either run.
- **For total backflow, area average, `prevent_reverse_flow`, `outflow` and `mass_flow` with a source L gives 0.** Their conditions are made anew before a step reads them, so for these R2 shows that the file is complete, and not that its boundary sections are needed.
- **The recorded flow runs are not repeated.** The runs on 138 168 cells of ADR 1554 and those of the fans in free rooms are ignored tests that read files from the environment. The small tests beside them pass. That D3 leaves the recorded numbers alone rests on reading: ADR 1554 gives the outlet its memory by 20 repeats of the first step, and the free rooms use kinds without this memory.
- The cases have 160 and 720 cells. No fan was computed, and the gain of D3 on the fan of ADR 1554 (a kick of 1.2 Pa) is not measured.

Existing tests, goldens and mutation patches edited: none, and none needs an edit. Hosted time: 0.7 of 8 job hours.

Size (actual): done; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1455: done.

> ADR 1601, 2026-12-27, done: piso and pimple runs with bc_kind boundaries (vent, total-pressure inlet, radial equilibrium, target mass flow, opening, pressure outlet, outflow, mass flow), laminar or for pimple also with k_omega_sst, write restart files and continue with equal bits on cases of 160 and 720 cells; another kind on a patch is refused by name. A run in time that starts from a steady file takes the outlet pressure of the four kinds that relax it, which cuts the change of that pressure in the first 10 steps to 0.013 to 3.9 % of what it was. Steady files name these kinds in their meta; older files start as before. The fan of ADR 1554 was not run again.

## Amendment 3 (2026-12-27, after the merge with main, before the run it describes)

Main now has F-1452 ([ADR 1591](1591-f1452-registration-a-sliding-run-goes-on-from-its-restart-file.md)): a run on a sliding mesh writes a restart file. That record and this one each opened a line of `transient_flow_restartable`, and neither tested what the two do together. Read from the merged code:

| Run with `bc_kind` boundaries and | Case | Transient restart file |
|---|---|---|
| `[mesh.sliding]`, every pair | refused, one list for all pairs (ADR 0637, section 5 of its design) | there is no such run, so no file can lack a part |
| `[mesh.overset]` | refused by the same list | the same |
| a dynamic mesh | runs | writes none and says why, as every dynamic mesh |
| a rotating frame that a motion turns at a changing speed | runs | writes none and says why |

**A fault of this item, found by this reading:** the last two could *continue* from a file of a run that stands still or turns at a constant speed. Before F-1455 no file of a run with `bc_kind` existed, or it was refused. After it such a file loads and is reported as `exact`, without the state of the motion. **Now refused:** `check_boundary_kinds` gives an error that names the motion, before anything changes. A run on a moving mesh without `bc_kind` patches takes such a file on main today; that is not touched here.

The sentence of the refusal no longer names the boundaries (F-1455) nor the sliding mesh (F-1452).

New rows, on ubuntu-24.04 and Windows:

| Id | Check | Limit |
|---|---|---|
| M1 | annulus and sector pair with `vent`, `total_pressure_inlet`, `target_mass_flow_outlet`, `radial_equilibrium_outlet` | the case is refused and the error names `[mesh.sliding]` |
| M2 | a vent beside a moving wall, laminar; the passage of R3 with a frame that speeds up, SST: write, and continue from the file of the same case without the motion | both refused with the name of the motion; the run is unchanged |
| M3 | a run with a moving wall from the steady file of the same box with a vent | boundary pressure before the first step: equal bits with the file; five steps without failure |

**Planted fault,** not committed: without the new refusal M2 must fail. R1 to R5, L, S1 to S3, E1, the files of O1 and the tests of F-1452 run again on the merged code, limits unchanged.

## Amendment 4 (2026-12-27, after the run of amendment 3, before the run it describes)

Hosted run 52052287336, the merged code, ubuntu-24.04 and Windows, the same on both. **Met:** M1; M2, and it fails without the new refusal; R1 to R5, L, S1 to S3, E1; the tests of F-1452; the files of O1 and six more (ubuntu); the committed mutation is caught (ubuntu).

**M3 did not reach what it checks.** Its steady run, a box of 144 cells at a Reynolds number of 100, was not at 1e-10 after 100 000 iterations, so there was no file to start from. The set-up is at fault, and M3 says nothing yet. The box now has the size, the cells and the viscosity of the channel with the vent in S1, whose steady run does converge; its walls are two patches, so that one can move. The checks and limits of M3 are unchanged. M2 uses the same box, so it and its planted fault run again.

## Addendum 2 (2026-12-27): results on the merged code

Hosted run 52055876830, the code of amendment 4, ubuntu-24.04 and Windows, the same on both. The files of O1 and the tests of F-1452 are from run 52052287336 (ubuntu; those of F-1452 also on Windows). Only the box of M2 and M3 changed between the two runs.

| Id | Measured | Met |
|---|---|---|
| M1 | all eight cases are refused; the error names the boundaries and `[mesh.sliding]` | yes |
| M2 | writing and continuing are refused with the name of the motion, for the moving wall and for the frame; the run is unchanged | yes |
| M3 | equal bits on the 8 faces (largest pressure 0.466), `boundary_pressure` names the patch, five steps without failure | yes, after amendment 4 |
| R1 to R5, L, S1 to S3, E1 | as in addendum 1; the digests of S3 are the same | yes |
| O1 | the ten files pass, unedited | yes |
| F-1452 | `sliding_restart_f1452` passes in `rcfd-api` and `rcfd-cli`; so do `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_planar_case_f729`, `overset_case_f312` and `frame_motion_f1071` | yes |
| Mutation, planted fault | the committed one fails R1; without the new refusal M2 fails, at the moving wall | caught |

**The verdict stays: done,** once the hosted checks of the pull request pass.

**Correction to amendment 4:** it speaks of "six more" files beside those of O1. They are five, and the tests of F-1452.

**What is left.** The planted fault stops the test at the moving wall, so for the frame that speeds up it is shown that the refusal is given, not that a run without it would go on. A run with a dynamic mesh and *no* `bc_kind` boundary still continues from the file of a run that stands still, with the report `exact`. That is so on main and older than this item; it is read from the code and not run. Whether to refuse it is for the lead.

After the runs main was merged again (F-1102, F-1439). It touches no file of the solver or of the restart.

Hosted time in all: 1.3 of 8 job hours. Existing tests edited: none.
