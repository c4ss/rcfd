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
