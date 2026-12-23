# ADR 1415: F-1340 registration: a runaway of the turbulence quantities is reported

Status: **REGISTERED 2026-12-23, written before any code of F-1340 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1340-omega-runaway.md) (`docs/adr/briefs/f1340-omega-runaway.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1340-omega-runaway` at 0305e74f5, scratch folder `E:/projects/cfd/w49i-work/f1340-scratch`.

Size (agent): done; 0; 0; 0; 450000

## The acceptance, by clause

(a) The cause of the runaway of omega on the annulus of ADR 1394 amendment 2 is found by one-change runs, among them the undershoot to the floor, the explicit part of the convection, the wall value of omega and the time step. (b) A warning of the case check names the scheme, what to use instead and what that costs in accuracy, measured on one case; or the cause is removed behind an opt-in. (c) A run, steady or transient, whose turbulence quantities leave a registered range says so. (d) This fires on no tracked case, changes no bit of a run that stays in range, and a run that ends with a message today keeps it. (e) First, who can meet it: the tracked cases and tests with a scheme without a limiter for the turbulence equations, and whether they stay bounded. (f) No existing test or golden is edited; if one pins an output that would change, I stop with its text.

## What was read

ADRs 1394 and 1387 (the watch of growing residuals); in the code `sst.rs`, `model.rs`, `turb.rs`, the run loop of `runctl.rs` and `service.rs`, the guards and the status in `sim.rs`, `residual_growth.rs`, `rules.rs`. Nothing was built or run for this item. **Not blind**: ADR 1394 has the history of the run, with omega at its floor of 1e-10 by step 4, 171 at step 22, 2.6e10 at step 23 and 1e80 at step 32.

## Who can meet it (clause e), from a search of the tracked files

The schemes without a limiter are `central`, `blended`, `linear_upwind` and `quick`. The default of `turbulence.convection` is `upwind`, so only who sets the key can meet it.

- Tracked case files (`*.toml`): **none** sets the key.
- Tests that set it in a case: `sector_as_annulus_flow_f1293` (every scheme, 20 steps), `gradient_schemes_case_f1322` (every scheme, no flow run with a runaway expected), `gradient_schemes_sector_f1322` (every scheme, 20 steps; `quick` 60 steps; the ignored known miss, which runs away), `gradient_equations_f291` (`linear_upwind`), `physics_schema` (`tvd_van_leer`, limited).
- Tests that set it on the library's model: in rcfd-turb `f286_transient_sst`, `f294_transient_kepsilon`, `f294_transient_sa`, `f295_seam_diffusivity`, `flat_plate_sst`, `sst_deforming_f1048`, `validation_flat_plate_wall_law`, `w34c_sst_plate_hypotheses`; in rcfd-api `gradient_equations_f291`, `gradient_options_f256`, `fan01_diagnosis_w35c`, `gradient_schemes_sector_f1322`.

Row T measures whether they stay bounded.

## Stage 1: the cause, by one-change runs

In a scratch copy, not committed. The annulus of ADR 1394 amendment 2, k-omega SST, `linear_upwind` for all, 60 steps. For each run: the first step at which omega is at its floor, the first step at which its largest value is above 1e4, the cell and what is beside it, the largest value.

| Id | One change | It asks |
| --- | --- | --- |
| X0 | none | the start |
| XC | no cross-diffusion source in a cell whose omega is at the floor | is the source `2 sigma / omega grad k . grad omega` at the floor what jumps |
| XF | the floor 1e-3 for 1e-10 | does the jump scale with one over the floor |
| XE | the face value of omega, extrapolated, not below zero | is the explicit part of the convection what undershoots |
| XW, XK | `upwind` for omega alone; for k alone | which equation |
| XV | `wall_omega = "low_re"` | the wall value of omega |
| XT | half and a quarter of the time step, same end time | the time step |
| XO | Euler; 10 outer iterations | the time scheme and the coupling |

**What I expect.** The cross-diffusion source divides by omega. A cell at 1e-10 with a gradient of omega beside it gets a source of the order of 1e10, which is the size of the jump at step 23. The undershoot comes from the extrapolation across the steep fall of omega off the wall. An amendment names the cause before any library code.

## Stage 2: the design

**D1. A warning, not an opt-in.** A limited scheme that keeps omega from undershooting exists already and is one word in the case. A second way to the same would be a new key without a new ability. If stage 1 shows that a limited scheme does not cure the cause, this is decided again in the amendment.

**D2. The range.** After every iteration or step of a run with a turbulence model, each transported quantity `q` has a reference `Q` and an upper limit `1e3 Q`. With `U` the largest speed in the cells and on the boundaries, `y` the smallest distance of a wall cell from its wall, `L` the diagonal of the mesh, and `start` the largest value at the start of the run and on the boundaries now:

| Quantity | `Q` | Why |
| --- | --- | --- |
| k | `max(start, U^2)` | k is made from the mean flow's energy |
| omega | `max(start, U / y)` | omega follows the strain, at most `U / y`; the wall value of the model is a boundary value |
| epsilon | `max(start, U^3 / y)` | `k omega` of the two above |
| nuTilda | `max(start, U L)` | the largest velocity times the largest length |

`U`, `Q` and the limits are the largest seen so far in the run, so that a flow that slows down does not trip it. The factor 1e3 leaves room for a transient; a runaway passes any factor within a few steps. A value that is not finite is outside too. Lower limits are not used: the models clip there themselves and a stable run may touch them. Quantities of other names (the Reynolds stresses, a plugin's) are checked for finite values only.

**D3. What the run does.** The first time a quantity is outside: one `warning` event with the quantity, the value, the limit, the cell, its place and the step; at the end the sentence is added to the reason of the outcome, as ADR 1387 does for grown residuals, and the status and the report carry it. **The run is not stopped and its state and exit code do not change.** That is how a run that ends with a message today keeps that message: a stop at the runaway would take the place of a later one. A run that ends as `diverged` or `failed` keeps its reason to the letter. The watch reads and never writes the fields.

**D4. The warning of the case check**, `SV309` (SV308 is used by a branch that has not landed), at `turbulence.convection`, needs the case only: a model with transport equations and one of the four schemes. It names `tvd_van_leer`, the measured cost of row A, and says what was seen. It has a fix.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| X | a | the runs of stage 1 | recorded; the amendment names a cause whose removal alone keeps omega below 1e4 over the 60 steps | acceptance | as expected above | none | code verification |
| R1 | c | that annulus by a case and `runctl::drive`: one `warning`, at the first step at which a quantity is outside; the reason names quantity, value, cell and step; the state is what it was | exact | D3 | step 23 or 24 | exact | code verification |
| R2 | c, d | the same with `tvd_van_leer`: no warning, the reason of the base | exact | D3 | none | exact | code verification (negative control) |
| R3 | c | a steady run with one cell of each of k, omega, epsilon, nuTilda set outside, and one set to NaN, between two iterations: named | exact | D2 | named | exact | code verification |
| R4 | d | a run that runs away and later ends by the Courant guard: reason and state equal to the base's program | equal text | brief (2) | equal | exact | unchanged default output |
| R5 | c | the same as R1 in a session of the service: one `warning` event | exact | D3 | one | exact | code verification |
| T | d, e | every test of `crates/*/tests` that runs a turbulence model, not ignored, in a copy whose watch also runs beside the library's models and writes its largest `value / limit` to a file | no value above 1, except where a test runs away on purpose, each named | brief (2) | 1e-2 | 1e2 | unchanged default output |
| B1 | d | the output files, the standard output and the exit code of base and head for in-range cases: SST, k-epsilon, Spalart-Allmaras; steady and transient; `upwind`, `linear_upwind` and `tvd_van_leer` | equal bytes, but for the new `SV309` | rule 3 | equal | exact | unchanged default output |
| B2 | d, f | unedited: `baseline_hashes`, `case_hashes_w48u`, the tests listed above, those that read the rules, the schema or the outcome, `--lib` of rcfd-api and rcfd-turb, `docs_site` | 0 failed | rule 3 | 0 | exact | unchanged default output |
| W | b | `SV309` for the 14 schemes and every model, laminar runs included; its fix silences it | exactly as D4 | acceptance | as stated | exact | code verification |
| A | b | a developing channel, 20 by 1, uniform inlet, `nu` 1e-4, SST, steady, 40 x 16, 80 x 32 and 160 x 64 cells: the drag of the wall and the largest k at the outlet with `upwind`, `tvd_van_leer` and `linear_upwind` (`quick` too, if `linear_upwind` runs away) | recorded: the difference of `tvd_van_leer` from `linear_upwind` on each mesh, beside the change of `linear_upwind` from mesh to mesh; every run converged | none | below 1 % | none | solution verification |
| Q | | rustfmt, clippy, `process_report.py --check` | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

### Mutations

In a copy: MA the factor 1e30: R1. MB `SV309` leaves out `quick`: W. MC the watch looks at k only: R1, R3. MD the sentence is added to a `diverged` run too: R4's committed part. MA and MB are committed beside their tests.

## Decision rule

**done** when every row with a limit is met in its one registered run, the cause is registered before the library code, X and A are recorded and A is in the text of `SV309`, and every mutation is caught. A row that misses becomes an ignored `*_known_miss`, and the item is **partial**. If T finds a tracked run outside the range, the range is not widened to fit: the case is diagnosed and the item is partial unless the case really runs away.

## Not covered

A stop at the runaway, for the reason in D3; a limiter for the four schemes; lower limits; runs of the library without `Simulation`, which have no place to report to.

## Amendment 1 (2026-12-23): the cause, from stage 1; before any library code

Stage 1 ran in a scratch copy with switches that are not committed.

| Run | Omega first at the floor, step | Largest omega first above 1e4, step | Largest over the run |
| --- | --- | --- | --- |
| X0 no change | 4, 24 cells at r = 1.92, near the outer wall | 23, 2.6e10 | 7.8e80 |
| **XC no cross-diffusion source at the floor** | 4 | **never** | 179 |
| XF floor 1e-3 | 4 | never | 179 |
| **XE face value of omega not below zero** | **never** | **never** | 163 |
| XW `upwind` for omega alone | never | never | 164 |
| XK `upwind` for k alone | 4 | 23, 3.4e10 | 3.0e81 |
| XV `wall_omega = "low_re"` | 4 | 23, 1.7e9 | 3.1e81 |
| XT half the step; a quarter | 7; 13 | 46; 98, the same time within 7 % | 2.0e80; 5.2e84 |
| XO Euler; 10 outer iterations | 4; 4 | 23; 22 | 7.3e80; 2.0e87 |
| `tvd_van_leer`, the control | never | never | 162 |

**The cause has two parts, and removing either one stops the runaway.** (1) The extrapolation of `linear_upwind` for omega gives a value below zero on a face next to the steep fall of omega off the wall. The cell behind it falls to the floor of 1e-10. (2) In such a cell the cross-diffusion source `2 sigma / omega grad k . grad omega` is divided by 1e-10. In the step of the jump it is 1.2e10 to 3.0e10 there and the production source is 5e-10. It starts when the gradients of k and omega in a floor cell come to point the same way. The scheme of k, the wall value of omega, the time step, the time scheme and the number of outer iterations do not matter.

**The remedy is D1 as registered**: a limited scheme removes part (1), so the warning names one. XC and XF keep omega bounded but leave 90 cells at the floor, which is no solution, so they are no remedy. `quick` had cells at the floor too in ADR 1394, without a jump in 60 steps; that is why it is in the warning.

D2 to D4 stay as registered.

## Amendment 2 (2026-12-23): two details of D2; before any run of the new code

- "On the boundaries now" means **prescribed** values, those of a face whose value does not depend on the cell. A zero-gradient or periodic face repeats the value of its cell, so a runaway beside it would raise its own limit.
- A run without a wall takes for `y` the smallest cell size, the cube root of the smallest volume.
- R3 for a value that is not finite is checked on the watch itself: the models clip with `max`, which turns a NaN into the lower limit, so a NaN set between two iterations need not be there after the next.

## Amendment 3 (2026-12-23): row A's first run, and what follows from it; before the registered run of the tests

`linear_upwind` for k and omega **ran away in row A itself**: 160 x 64 cells, the steady channel, omega 1.5e12 at iteration 3 in the cell row at the wall beside the inlet. The run then went on for 20 000 iterations with a velocity residual between 0.2 and 0.8 and an outlet k of 3.6e-8, against 8.27e-3 with `tvd_van_leer`. The other eight runs converged in 246 to 492 iterations. So the row's "every run converged" is **missed** by that run, and the defect does not need a sliding mesh or a time step.

- `quick` is run on the three meshes too, as the row says. The report ends a run at its first runaway.
- The cost of `tvd_van_leer` in the text of `SV309` is that against `linear_upwind` on the two meshes on which that converged.
- New row **R6** (clause c, D3): that channel through `runctl::drive`, at most 5 iterations: one `warning` at iteration 3 for omega, the sentence in the reason, state `not_converged` and exit code 5 as without it. Limit: exact.
- R4 uses `time_scheme = "euler"` and a rotor whose angle is an expression, since the annulus takes no boundary value that changes in time and such a motion needs Euler. Stage 1 (row XO) has the runaway with Euler too.


## Addendum 1 (2026-12-23): results

Library of the runs: 23c72768b, the only library commit; the next one changes the line breaks of one expression in `runctl.rs`.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| X | a cause whose removal alone keeps omega below 1e4 | XC 179, XE 163, against 7.8e80; amendment 1 | yes |
| R1 | exact | one warning at step 23 (omega 2.55e10, limit 1.8e6), in the reason, the `finish` event, the report and the status; `finished`, exit 0 | yes |
| R2 | exact | `tvd_van_leer`, 60 steps: nothing said | yes |
| R3 | exact | k, omega, epsilon, nuTilda named at the next iteration; NaN and infinity on the watch itself (amendment 2) | yes |
| R4 | equal text | base and head: `diverged`, exit 6, step 29, the same reason; the files are equal but for the report page, which has the new line | yes |
| R5 | exact | one line in the session's log and one `warning` event | yes |
| R6 | exact | omega 1.54e12 at iteration 3; `not_converged`, exit 5 | yes |
| T | no value above 1 | the largest is 1.9e-3 (omega in the first sweep of `flat_plate_sst`); k 1.0e-3, epsilon 1.0e-3, nuTilda 1.0e-3. 164 test files of rcfd-turb, rcfd-api, rcfd-cli, rcfd-runner and rcfd-workspace ran, all passed; 2558 watches, in 102 of them. Their ignored tests did not run | yes |
| B1 | equal bytes | 18 cases: every file, the standard output and the exit code equal. `SV309` is on the standard error only | yes |
| B2 | 0 failed | rcfd-api with its lib tests 1062 passed, rcfd-turb 70, rcfd-cli 41, rcfd-mcp 313, rcfd-workspace 46, rcfd-runner 11, `docs_site` 2. **10 failed**, all in `solid_reads_motion_history_f1074` | but for 10 that fail on the base too, see below |
| W | exactly as D4 | 14 schemes x 8 models; the fix silences it | yes |
| A | recorded; every run converged | below; 11 of 12 converged | **no**, `linear_upwind` on 160 x 64 |
| Q | clean | rustfmt and clippy clean; `process_report.py --check` names `docs/adr/index.md` only | yes |

**A.** Wall drag, and largest k at the outlet:

| Cells | `upwind` | `tvd_van_leer` | `quick` | `linear_upwind` |
| --- | --- | --- | --- | --- |
| 40 x 16 | 0.039776, 0.013437 | 0.039961, 0.013439 | 0.040029, 0.013454 | 0.040384, 0.013512 |
| 80 x 32 | 0.020144, 0.010462 | 0.020313, 0.010483 | 0.020589, 0.010529 | 0.021042, 0.010613 |
| 160 x 64 | 0.009165, 0.008255 | 0.009273, 0.008274 | 0.009522, 0.008316 | **ran away at iteration 3** |

Against `linear_upwind`, `tvd_van_leer` changes the drag by 1.0 % and 3.5 % and k by 0.5 % and 1.2 %. The estimate, below 1 %, was too low. The mesh changes the drag by about half each time, so these meshes are far from converged and the table says which scheme differs by how much, not which one is right.

**Mutations.** Four of four caught; the control passed first in the same copy. MA: R1, R3, R5, R6. MB: W. MC: R1, R3, R4, R5, R6. MD: R4. MA and MB are committed beside the test.

**By clause.** (a) amendment 1. (b) W, and A in the text of `SV309`. (c) R1, R3, R5, R6. (d) R2, R4, B1, B2, T. (e) T. (f) `docs_site` and the pages `case-schema.md`, `run-control.md`, `dynamic-mesh.md`.

**Deviations.** Amendments 2 and 3. The report of row A ran before the text of `SV309` was written, as planned, and is an ignored test of the new file. The first registered run of R5 read the log of the session only; the check of the event was added to the test after it, and the whole file passed again. **The 10 failures** are the refusal of a rotor motion by F-1327 (ADR 1398): the same 10 tests of that file fail in the base 0305e74f5 without this branch, with the same message. The repair, 4137bfa72, is on the lead's branch and not in the base.

Size (actual): partial; 0; 1; 0; about 600000

**Decision by the rule: partial**, because row A's "every run converged" is missed by one run. That run is an instance of the defect this item is about, and the new watch names it at iteration 3. It is not made an ignored test, since R6 holds the same run with its right outcome. Nothing of the function is missing.

## Open questions for the maintainer

None. That a run which ran away is not stopped follows from "a run that ends with a message today keeps it"; the follow-up offers a stop as an option.

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 1415, 2026-12-23, partial by its registered rule: one of the twelve runs of row A did not converge, because it ran away itself; the function is complete. With turbulence.convection = linear_upwind omega of k-omega SST runs away for two reasons together: the extrapolated face value of omega falls below zero beside the steep fall off the wall, so the cell drops to the floor of 1e-10, and the cross-diffusion source, divided by omega there, becomes 1e10. Removing either one keeps omega bounded; the time step, the time scheme, the outer iterations, the wall value of omega and the scheme of k do not matter. It needs no sliding mesh: a steady channel of 160 x 64 cells runs away at iteration 3. The check of a case now warns (SV309) of the four schemes without a limiter, central, blended, linear_upwind and quick, and names tvd_van_leer, which changed the wall drag of that channel by 1.0 and 3.5 % against linear_upwind where the mesh changed it by 48 %. A run whose k, omega, epsilon or nuTilda passes 1000 times what its start, its boundary values and the speed of the flow explain says so once during the run and in the reason at its end, in the report, the status and the service; it is not stopped, and state and exit code stay. Numbers and output files of runs in range are equal byte for byte. In all tests with a turbulence model the largest value was 0.0019 of its limit. No opt-in cures linear_upwind itself. Four of four mutations caught.

> Gap: A run that ran away still ends as finished with exit code 0, so a script that reads only the exit code does not see it. linear_upwind for the turbulence has no limiter of its own; the warning names other schemes. The accuracy of tvd_van_leer against linear_upwind on the finest mesh of row A is not known, since linear_upwind ran away there. Low values and the stresses of the Reynolds stress model have no limit.

> Follow-up `turbulence-runaway-stop` (A run whose turbulence quantities ran away can end with its own state and exit code; after F-1340): Every limit not stated here is registered in the ADR before the run. An opt-in, off by default, ends a steady or transient run at the first iteration or step at which the watch of ADR 1415 finds a quantity outside its range, with state diverged, exit code 6 and the sentence as the reason. On the annulus and on the steady channel of ADR 1415 the run ends at step 23 and at iteration 3. A run in range gives the same bytes with and without the key, and without the key every bit stays. An existing test or golden that pins the outcome is not changed.
