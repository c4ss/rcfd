# ADR 1591: F-1452 registration: a sliding run goes on from its restart file

Status: **REGISTERED 2026-12-26, written before any code of F-1452 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1452-sliding-restart.md` ([the brief](briefs/f1452-sliding-restart.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1452-sliding-restart` from origin/main at 75a66eb9a.

Size (agent): partial; 1; 0; 2; 400000

## The acceptance

The item has no text on the roadmap yet; this is the lead's goal of 2026-12-26:

> A sliding run (pimple and piso, laminar and SST) that is stopped, written and continued has the same bits in every field, in the moments and in the report's numbers as the run that was not stopped, on Windows and Linux; what cannot be continued is refused by name; in a draft pull request with green hosted checks.

## What is there

A transient run writes its fields, the flux, the time, the step count, the BDF2 levels and, with SST, the state of the model (ADR 0031, [ADR 1383](1383-f1314-registration-checkpoint-and-restart-of-the-two-equation-turbulence-state.md), [ADR 1395](1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md)). A sliding run writes none, because the joined mesh at its angle is not the mesh of the case (ADR 0637 D5). There are no keys for it to add: `rcfd run` writes and reads restart files by `--checkpoint`, `--checkpoint-every`, `--continue-from` and `restart.from`.

## What carries over from one step to the next

Read from the code. "File, now" is a section that a transient file has today; "file, new" is added here, with sliding runs only.

| State | Where it lives | In the file |
|---|---|---|
| velocity, pressure, flux, time, step count, record of the last step | `PimpleSolver` | now: `u`, `p`, `phi`, `time`, `meta`, `last` |
| old levels of velocity and flux, with their step sizes | `PimpleSolver::hist_u`, `phi_hist` | now: `hu0..2.*`, `hphi.*` |
| history of the outer-iteration criterion | `PimpleSolver::outer_firsts` | now: `outer_firsts` |
| rotor angle of the joined mesh | `SlidingJoin`, the current mesh | new: `sliding.angle` |
| joined mesh, interface faces, wrap pairs, image of a sector's rotor, geometry | `SlidingJoin`, `PimpleSolver::geom`, `Simulation::geom` | built again from the angle by the call that a step makes; the mesh in the file is the check |
| velocity on the rotor walls and on a radial inlet | conditions of `PimpleSolver::u` | new: `sliding.wall_velocity`. It holds the mesh flux of the last step, so it cannot be computed from the angle alone |
| BDF2: size, start volumes, mesh flux, Rhie-Chow defect, start wall velocity and carried interface defect of the last step | `SlidingHistory::last` | new: `sliding.last.*` |
| Rhie-Chow defect of the side seams at the start of the last step (`sector_as_annulus`) | `PimpleSolver::seam_ddt` | new: `sliding.seam.*` |
| k, omega, eddy viscosity, wall values, F1, y+, old levels of k and omega | `KOmegaSst` | now: `turb.*` |
| omega on the wall faces | condition of `KOmegaSst::omega` | new: `turb.omega_wall`. A step renews it only where the height of a wall cell changed by more than 1e-12, so it depends on the past |
| wall distance, wall faces, periodic pairs, interface marks | `KOmegaSst`, `TurbState` | built again from the mesh at the angle, by the call that a step makes |
| face viscosity | `PimpleSolver::nu_face` | computed again from the model, as for runs that do not slide |

**Set anew in every step before it is read, so not in the file:** the step data (mesh flux, remapped flux, defects), the kept-flux mark, the k balance over the interface, and the volumes in `SstMoving`. **Read by no field:** the largest relative Courant number and the state of the read-only pressure-lag check, which start anew as in runs that do not slide; a warning of that check can come at another step.

**Time averages** are refused in every transient restart today, sliding or not, and stay refused.

**ADR 1553.** Its cases that do not continue bit for bit need `k_epsilon` with `non_equilibrium`, or a `bc_kind` condition (`outflow` and the others of its table). A sliding run refuses the first, and a run with `bc_kind` conditions writes no transient file. So none of them can meet a sliding restart, and F-1436 is not touched.

## Design

**D1. The same file.** Kinds, versions and sections stay. A sliding run adds the sections above and `meta.sliding = true`. A run that does not slide writes the bytes it wrote.

**D2. Loading.** Read and check everything; build the joined mesh at the file's angle; compare it with the mesh in the file as today (equal hash, or rounding only by ADR 1431); then take the model to that mesh, and restore the fields, the levels and the new sections. An error leaves the simulation as it was.

**D3. A file from before the first step** has an empty `sliding.angle`, and nothing is turned.

**D4. What runs.** The turning annulus and sector pairs, from a generator or named, at a constant `mesh.sliding.angular_velocity`, `piso` and `pimple`, Euler and BDF2, laminar and SST, with the options `keep_interface_flux`, `carry_interface_defect`, `sector_as_annulus`, coupled coincidences, a radial inlet and resting walls.

**D5. What is refused, by name.** As today's refusals do it: such a run goes on without restart files, and a `warning` event ("this run cannot be restarted, no restart file is written: ..."), now with the reason, comes where a file would have been written: when the run is stopped or at `--checkpoint-every`. It is no error of the case. Asking to continue such a case is an error before the run, exit code 1.

- a rotor driven by a motion (`mesh.sliding.motion`), prescribed or solved: the state of the motion and its history are not in the file;
- the planar slider;
- deforming rotor walls (F-1045);
- a run whose last step diverged;
- everything a transient file refuses today.

**D6. What a file cannot start**, each an error before the run: a sliding case from a transient file of a run that did not slide; a case that does not slide from a sliding file; another mesh or pair (no transfer between meshes); another speed: the file's angle must be `angular_velocity` times the file's time within 1e-9 of the angle. A steady file of the frozen join starts a sliding run as it does today.

## Checks

The cases are small annuli (ADR 0637) and sectors (ADR 0646) of the generators, 40 steps a turn. The whole run has 55 steps. It is stopped after step 1, after step 13 (a third of a turn, for the sector after re-imagings) and after step 47 (more than one turn). Each stop is written, read into a new simulation and continued to step 55.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | same bits in every field | {annulus, sector} x {`piso`, `pimple`} x {Euler, BDF2} x {laminar, SST}, three stops: velocity, pressure, flux, points, face viscosity, k, omega, eddy viscosity, y+, wall distance, right after loading and after every further step | equal bits | [tolerance table](../process/tolerances.md), row "Bit-identity of default output" | equal | exact | code verification |
| R2 | moments and report's numbers | the same runs: `force` and `moment` reports of the rotor and stator walls and every monitor of every step after the stop | equal bits | as R1 | equal | exact | code verification |
| R3 | the options of D4 | one BDF2 case each, stop at 13: kept flux, carried defect, both; `sector_as_annulus` laminar and SST; coupled coincidences; radial inlet (Euler); walls at rest; wall cells thin enough that the wall value of omega is renewed by rounding | equal bits | as R1 | equal | exact | code verification |
| R4 | as a user does it | `rcfd run` with a stop at step 13 and `--continue-from`, SST, sector: solution files and reports of the end against the whole run | equal bytes; equal numbers | as R1 | equal | exact | code verification |
| R5 | a second file | the file written right after loading against the file loaded | equal sections | as R1 | equal | exact | code verification |
| E1 | refused by name | the four cases of D5 and a run with time averages: no file, the reason in the message of `save_restart`; for the motion also in the `warning` event | the reason's words | D5 | as stated | exact | code verification |
| E2 | refused by name | the four files of D6, a file without `sliding.last.vol`, and one with an array of a wrong length: an error, and the simulation unchanged | an error that names it; equal bits | D6 | as stated | exact | code verification |
| N1 | control: every old level counts | BDF2, SST, sector, once with `sector_as_annulus` and once with the carried defect (the two are not available together), stop at 13: each array of the old levels (`hu*.older`, `hphi.older`, `turb.*.older`, each of `sliding.last.*` and `sliding.seam.*`, `sliding.wall_velocity`) set to zero in the file, one at a time | at least one bit of the end differs, for each | the table above | differs | exact | code verification |
| O1 | old files, defaults | `restart_w19c`, `laminar_restart_f1317`, `turbulent_restart_f1314`, `restart_boundary_pressure_f1317`, `baseline_hashes`, the sliding tests: unedited; a file of a run that does not slide has no new section | pass | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

R1 to N1 run on Windows and Linux (ubuntu-24.04).

If an array of N1 changes no bit, either it is not read, and then the table is wrong and an addendum says so, or the case does not reach it.

**Mutations.** V-a (committed): the start volumes of the last step are not restored, and the current ones stand in for them; R1 must fail in the BDF2 rows. V-b: `sliding.wall_velocity` is not restored; R1 or R2 must fail. V-c: `turb.omega_wall` is not restored; R3 must fail in the row with thin cells.

**Tests:** `crates/rcfd-api/tests/sliding_restart_f1452.rs` and `crates/rcfd-cli/tests/sliding_restart_f1452.rs`.

## Existing tests that must change

Two assertions state that a sliding run writes no file: row E2 in `sliding_case_f303.rs` (lines 378 and 382) and row E2s in `sliding_sector_case_f711.rs` (line 727). They turn round with this item. The edit needs the maintainer's word, which the lead asks for. **Until then both tests are red on this branch and are named as waiting; there is no pull request before the answer.** The planar slider's assertion stays as it is.

## Decision rule

**Done** if all rows hold on both systems and V-a, V-b and V-c are caught. **Partial** if a row of R3 misses and its option is refused by name instead. If R1 or R2 misses in any combination, the item is not done, and that combination writes no file.

## Not covered

A file that goes from one system to the other: the joined mesh can differ there by more than rounding, and then it is refused. Motions, the planar slider, deforming walls and time averages, as listed.

## Cost

About 3 of 10 job hours.

## Amendment 1 (2026-12-26, after the first run, before the run it describes)

First run: hosted 51936691216, ubuntu-24.04 and Windows, code of commit 40d91d2d9. On both systems R1, R2, R4, R5, E1 and E2 met their limits in every combination. O1 passed but for the two waiting tests. V-a and V-b were caught.

**R3 and N1 did not run to their end:** the test asked for `solver.periodic_partner = "new_level"`, and the key's value is `"implicit"`. A set-up defect; three rows of R3 were met before it. V-c could not be judged for the same reason. All of it runs again with that word corrected and every limit unchanged.

**One row is added to R3,** since D4 claims named pairs and no check had one: two sector blocks from a mesh file, each with its own periodic pair, SST, BDF2, all three stops; equal bits.

## Amendment 2 (2026-12-26, after the second run, before the run it describes)

Second run: hosted 51942917754, ubuntu-24.04 and Windows. All rows of R3 met their limit on both systems, the named pair at all three stops too. **Two checks missed, with the same result on both systems.** Both limits stay.

**N1 missed for three levels, and the table was wrong there.** Setting them to zero changed no bit, because no step reads them:

- the older of the two seam levels (`sliding.seam.0.*` of that code): the next step drops every level but the last before it computes. The file now holds the last one only, as `sliding.seam.step` and `sliding.seam.defect`;
- `turb.k.older` and `turb.omega.older`: the next step starts by shifting the levels, so `old` becomes the older one and `older` the oldest, which only `bdf2_bounded` reads, and that scheme is refused on a sliding mesh. They stay in the file, which every transient SST run writes in this form (ADR 1383).

N1 now asks for a changed bit from `turb.k.old` and `turb.omega.old` too, which it had left out and which are the levels that matter, and it names the two arrays above as the only ones without effect.

**V-c was not caught:** without `turb.omega_wall` the row with thin cells kept its bits. Two reasons, from the code. Its cells are so thin that every step renews the value. And with `wall_omega = "automatic"` omega is set in the wall cells themselves, so the value on the face enters only the gradient in the cross diffusion. Two changes make the check able to see the fault:

1. After the last step the files of both runs are compared, section by section, equal bytes, in every row of R1 and R3. This is stricter than the fields and reports.
2. A new row of R3 with `wall_omega = "low_re"`, where the face value is read: the annulus of the thin row, SST, BDF2, 20 steps, stops at 7 and 13, with wall cells graded 20, 40, 60, 90, 130, 200, 300 and 500; equal bits. By an estimate of the rounding (a few 1e-16 on a height near 1e-3) the limit of 1e-12 lies inside this range, so that some steps renew the value and others do not.

V-c must fail in at least one gradation of the new row. If it does not, the section is not shown to be needed, and the item is partial by the decision rule.

## Addendum 1 (2026-12-26): results

Hosted run 51946108957, ubuntu-24.04 and Windows, the code of amendment 2; E1, E2, R4 and V-b also in the first run. The results are the same on both systems unless stated.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1, R2 | equal bits | all 16 combinations, stops after 1, 13 and 47 of 55 steps: equal right after loading, after every further step, and in the file of the end | yes |
| R3 | equal bits | all nine options, the named pair at three stops, and the eight gradations of the `low_re` row: equal | yes |
| R4 | equal bytes, equal numbers | solution file, restart file and last monitor row equal; the refused case ends with exit code 1 | yes |
| R5 | equal sections | equal, in every row | yes |
| E1 | the reason's words | all cases of D5; for the motion in the `warning` event too | yes |
| E2 | an error that names it; equal bits | all files, the simulation unchanged and able to go on | yes |
| N1 | a changed bit for each level | missed as registered in the second run, for the three levels of amendment 2, which no step reads; with the corrected list every other level changes bits | **no**, then yes as amended |
| O1 | pass, unedited | all pass, but for the two waiting tests: `k0_l0_the_optional_table` and `k_the_sector_generator_and_the_optional_table` | **waiting** |

**Planted faults.** V-a (committed) and V-b: caught. V-c: missed by the registered row, caught by the row of amendment 2, on Linux, where it was planted: with grading 200 the continued run differs, with the seven others it does not. So omega on the wall has to be in the file, but it matters only in a narrow band of wall cells, and one row out of eight shows it.

**Not run:** Q1 is the pull request's. The deforming, planar and motion cases are refused, not continued. A file that goes from one system to the other was not tried.

Size, actual: partial; 1; 1; 2; about 300000. Hosted time before the pull request: 0.9 job hours of 10.

**Decision by the registered rule:** every row of R1 to R5 holds on both systems and the three faults are caught, so the item is done **once** the maintainer has answered on the two waiting tests, they pass, and the hosted checks are green.

## For the lead: roadmap entry

If F-1452 is not on the roadmap when this is merged, the whole entry, in the form of `docs/roadmap.json`:

```json
{
  "id": "F-1452",
  "title": "A sliding run goes on from its restart file with the same bits",
  "phase": 9,
  "deps": ["F-1314"],
  "status": "done",
  "acceptance": "Every limit not stated here is registered in the ADR before the run. A sliding run (pimple and piso, laminar and SST) that is stopped, written and continued has the same bits in every field, in the moments and in the report's numbers as the run that was not stopped, on Windows and Linux; what cannot be continued is refused by name; in a draft pull request with green hosted checks.",
  "note": "ADR 1591, 2026-12-26: annulus and sector, generated or named, Euler and BDF2, stopped after 1, 13 and 47 of 55 steps (40 a turn), equal bits in fields, reports, monitors and the file of the end on Windows and Linux; the options of mesh.sliding too. Same file and flags. Refused by name: a rotor driven by a motion, the planar slider, deforming rotor walls, time averages.",
  "evidence": ["docs/adr/1591-f1452-registration-a-sliding-run-goes-on-from-its-restart-file.md"]
}
```

## Addendum 2 (2026-12-26): the two waiting tests

The maintainer has approved the three lines (list of 2026-12-26, point 18). Rows E2 of `sliding_case_f303.rs` and E2s of `sliding_sector_case_f711.rs` now ask that a sliding run does write a restart file; nothing else in the two files changed. Both run in the hosted checks of the pull request, and not before. The branch was merged with origin/main, which brings F-1049.

## Amendment 3 (2026-12-26, after a miss found outside this record, before the run it describes)

**The claim of addendum 1 is too wide.** The rotating disc of ADR 1589 (the pull request of F-1450) does not go on with equal bits. Hosted run 52000664803 on ubuntu-24.04, one machine, one program: the disc on its mesh L1 (3252 cells), 30 steps from the start against 15 and 15 with a restart, differs from the first step after the restart on. Relative there: moment of the disc 3e-16, least y+ 1e-14, pressure residual 4e-12. Mesh L3 differs too. A repeated run, one thread against all, and L1 on another machine give equal bits, so the restart is at fault.

**Cause, read from the code and not yet shown by a run:** `sliding.wall_velocity` holds the velocity of the turning rotor walls and of the radial inlet, but not that of the walls in `mesh.sliding.resting_walls` (ADR 1571, section 1 of its design, "The key"). A step sets that one anew too: its tangential part is 0 and its normal part is the mesh flux over the area, here about 1e-16. After loading it was exactly 0, and the next step reads it as the old wall velocity in the pressure gradient on the wall. No row of R3 had this key.

**Repair:** `sliding.wall_velocity` holds these walls as well. The section keeps its name. A file without these values is refused only when the case has `resting_walls`, by an error that names the key; the section of every other case is as before, so such files still load. No released version wrote a sliding file.

**New checks, limits as in R1 and R3:**

- **R3, resting walls** (`r3_resting_walls`): annulus and sector, laminar and SST, with `inner` or `zmax` at rest, `zmax` being a no-slip wall here; BDF2, `linear_upwind`, 5 outer iterations with 2 correctors, stops after 1 and 13 of 20 steps: equal bits.
- **X1a:** the disc of ADR 1589 on L1, 30 steps against 15 and 15, and on L3, 10 steps against 5 and 5, both from the start: equal restart files and equal bits in every step's record, on ubuntu-24.04.
- **V-d** (planted): without the repair `r3_resting_walls` must fail. The rows that catch it are named.

If X1a misses, there is a further cause, and the case with `resting_walls` is not claimed. If V-d is not caught, the new rows do not guard the repair, and a row that does is needed before the pull request goes on.

**Every boundary array that a step sets anew,** read from the code of `SlidingJoin`, `PimpleSolver` and `KOmegaSst`, and whether the file holds it. The claim of equal bits is per option, and each has the row named here.

| Array | Set by | Read by the next step | In the file | Row |
|---|---|---|---|---|
| velocity of the turning rotor walls | every step | yes: start velocity of the wall | `sliding.wall_velocity` | R1, R2 |
| velocity of the rotor walls at rest, `rotor_walls = "rest"` | every step (normal part only) | yes | `sliding.wall_velocity`, the same list | R3 "walls at rest" |
| velocity of the walls in `resting_walls` | every step (normal part only) | yes | **no; from this amendment in `sliding.wall_velocity`** | R3 resting walls, X1a |
| velocity of the radial inlet | every step | yes | `sliding.wall_velocity` | R3 "radial inlet" |
| velocity of the walls on the motion's shaft | every step | yes | no; needs `mesh.sliding.motion`, which is refused (D5) | E1 |
| velocity of deforming rotor walls and of the planar slider | every step | yes | no; both are refused (D5) | E1 |
| velocity on all boundary faces at the start of the last step | every BDF2 step | yes | `sliding.last.wall` | R1, N1 |
| pressure gradient on the moving walls, also of `mesh.sliding.pressure.turning_walls` | every step | no: made at the start of a step and dropped at its end | not needed | R1; no row has `turning_walls` |
| Rhie-Chow defect of the side seams | every step with `sector_as_annulus` | yes | `sliding.seam.*` | R3, N1 |
| omega on the wall faces | a step in which the wall cell's height changes | yes | `turb.omega_wall` | R3 `low_re` |
| eddy viscosity on the wall faces, y+ | every sweep of the model | yes | `turb.wall_nut`, `turb.y_plus` | R1, R2 with SST |
| face viscosity | every outer iteration | no: computed again from the model | not needed | R1, R2 with SST |
| outlet pressure of lumped components and of the `bc_kind` conditions | every outer iteration | yes | not held for a sliding run; the sliding mesh refuses both | none needed |

All other conditions (stator walls, fixed velocities, k on the walls, k and omega at an inlet) are set when the case is built, and no step changes them. `mesh.sliding.pressure.turning_walls` is by this reading continued with equal bits, but no row shows it, so it is not claimed.

**E2 gets one more file:** a case with `resting_walls` and a file whose `sliding.wall_velocity` lacks these walls: an error that names the key, and the simulation unchanged.

## Addendum 3 (2026-12-26): results of amendment 3

Hosted run 52002708051, the code of commit 96d957dab; ubuntu-24.04 (AMD EPYC 9V45) and Windows.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R3, resting walls | equal bits | all eight combinations, stops after 1 and 13 of 20 steps, on both systems | yes |
| X1a | equal files, equal bits | L1, 30 steps against 15 and 15, and L3, 10 against 5 and 5: restart files equal, no step differs (ubuntu-24.04) | yes |
| V-d | caught | without the repair all eight combinations fail, the wall velocity right after loading first (ubuntu-24.04) | yes |
| E2, the file without these walls | an error that names the key | as asked, in the test and for the disc's old file of F-1450 | yes |
| R1 to R3, R5, E1, E2, N1 | as before | all met again, on both systems | yes |

**The cause is confirmed:** with the repair the disc goes on with equal bits. The claim of equal bits holds for the options that have a row in the table of amendment 3. It is **not** made for `mesh.sliding.pressure.turning_walls`, which has no row. R4 was not run again; the hosted checks of the pull request run it.

**What let the fault through:** the table of the registration listed "velocity on the rotor walls" from one list of the code, and the walls at rest are in another. D4 claimed "resting walls", and its row tried `rotor_walls = "rest"` only.

Hosted time of the search and the repair: 0.5 job hours, 1.4 in all.
