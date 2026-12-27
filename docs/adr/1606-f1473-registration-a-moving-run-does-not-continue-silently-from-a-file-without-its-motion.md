# ADR 1606: F-1473 registration: a moving run does not continue silently from a file without its motion

Status: **REGISTERED 2026-12-27, written before any code of F-1473 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1473-motion-restart.md` ([the brief](briefs/f1473-motion-restart.md)). Rules: `docs/process/agent-rules.md`, version 9. The branch starts from that of [ADR 1601](1601-f1455-registration-restart-files-for-runs-in-time-with-an-outlet-that-follows-the-flow.md) (F-1455, pull request 1457), whose addendum 2 names the fault.

Size (agent): done; 0; 0; 0; 100000

## The acceptance

> Every pair of motion in the run and motion in the file (none, dynamic mesh, frame with changing speed, sliding, overset) is either continued with equal bits, refused by name before anything changes, or taken over deliberately as a start from another state and said so in the report, never as exact. Starting a moving run from a steady or resting result stays possible where it works today. Files and runs without motion keep every byte. A planted fault is caught.

## What there is, read from the code and not yet run

Two ways lead into a run: `load_restart` (`--continue-from`, `continue_from` of the run service), which has no report, and `restart_from` (`restart.from`, `--restart-from`, chains), which has one.

**Files.** Only runs without motion and sliding runs at constant speed write a transient file. A dynamic mesh, a frame of changing speed and an overset component write none, so for these three "motion in the file" does not occur; rows W hold that.

| Run | Steady file | Transient file of a run at rest | Transient file of a sliding run |
|---|---|---|---|
| no motion | not touched here | not touched here | refused by name (ADR 1591, section 4, D6) |
| sliding | starts at angle 0, `initialised` | refused by name (ADR 1591, section 4, D6) | equal bits (ADR 1591, section 4) |
| dynamic mesh | starts at time 0, `initialised` | **taken as `exact`** | refused by name |
| frame, changing speed | library and chain: starts at time 0; `restart.from` is refused | laminar: refused without a name; **SST: taken as `exact`** | refused by name |
| overset | **`transferred`, and then not used** | **the same**; `--continue-from` refused without a name | refused by name |

- **Dynamic mesh.** The run keeps the time of the file, and its mesh stands where the case builds it. The first step moves a prescribed wall from there to its place at the end of the step: with a displacement `d(t)` that has not been 0 until then, the whole way of the time before in one step.
- **Frame.** The speeds of the steps before are not there. The first step takes its angular acceleration from the speed at time 0.
- **Overset.** The solver that couples the meshes has its own fields. `restart_from` sets those of the other solver, which the first step overwrites. The docs say that restart files are refused; no code does it.

**Who uses these ways.** Searched: tests, examples, scripts, the pages, the fan recipes. No one starts a dynamic mesh, a varying frame or an overset run from a file. `docs/dynamic-mesh.md` lists restart among the things that do not exist, `docs/case-schema.md` says that the frame and the overset run refuse it, and a test of F-1071 holds the refusal at `restart.from`. A user can still do it. One use is sound: let the flow settle at rest, then let the body go or a wall start to move.

## Design

**D1. Continue** (`load_restart`). A run with a dynamic mesh, a frame of changing speed or an overset component refuses every transient file and names the motion. For the dynamic mesh the error points to `--restart-from`.

**D2. Start from a resting transient result** (`restart_from`), dynamic mesh. It stays, with the numbers of today: fields, old levels and time of the file. The report says `initialised`, `from` `transient`, and in `motion` that the motion starts from its first state at the time of the file. **Condition:** a prescribed motion stands at the time of the file where it stands at time 0 (no point it moves is further away than 1e-12 of the size of the mesh). Otherwise the error names the time and how far the first step would jump, and says what to do: start from a steady file, or write an expression that starts at that time. A body and a solved motion have their own state, which starts anew; they are taken. The condition holds for a file of another mesh too (`transferred`).

**D3. Frame of changing speed.** Every transient file is refused by name, in `restart_from` too, as the page says. A steady file stays as it is.

**D4. Overset.** Every file is refused by name, as the page says. Nothing that works is lost: the fields were not used.

**D5.** With `bc_kind` boundaries the refusal of ADR 1601, amendment 3, stays, also where D2 would take the file. No such start ever worked, and its test holds the words.

**D6.** Every refusal comes before anything changes. Sliding runs, runs without motion and all files are not touched.

## Checks

Small cases: a channel of 160 cells with an inflow and a wall that moves; a ring of 144 cells with a body; the sector of 240 cells of ADR 1601 in a frame, with a fixed outlet pressure; the overset case of ADR 1386 (its table 1 of checks, row O1). Steps of 0.02, cut after 12 steps.

First on the code before (F), then on the new one (all others). "State" is all cell fields, the flux, the boundary velocity and pressure.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | show the fault | code before: a wall with `d = 0.05 t^2`, from the file of the channel at rest, against the uninterrupted moving run, after 1 and 12 further steps: largest difference of the velocity over the largest velocity; the report | reported; "shown" if above 1e-2 after one step | the brief | 0.1 | none (reported) | code verification |
| F2 | show the fault | code before: the sector with SST in a frame that speeds up, from the file of a frame at the constant speed it has at the cut: the same | reported; "shown" if above 1e-3 | the brief | 1e-2 | none (reported) | code verification |
| F3 | show the fault | code before: an overset run from a steady and from a transient file of the background, one step, against the same run without a file | reported; "shown" if the bits are equal while the report says `transferred` | the brief | equal | none (reported) | code verification |
| M1 | the pairs | every cell of the table above: the outcome and the words. After a refusal the state is unchanged | as D1 to D6 | the acceptance | as stated | exact | code verification |
| M2 | never exact | no pair with a motion in one of the two and not in the other gives `exact` | none | the acceptance | none | exact | code verification |
| T1 | stays possible | D2: a wall that starts to move after the cut, laminar and with SST; a body: the state right after the start against that of the resting run at the cut | equal bits | the acceptance | equal | exact | unchanged default output |
| T2 | stays possible | the three runs of T1, and starts from a steady file for the dynamic mesh, the frame and the sliding mesh: digests of the state after each of 5 steps, from the same test on this code and on the code before, per system | equal | the acceptance | equal | exact | unchanged default output |
| T3 | what D2 gives | T1's wall against the uninterrupted moving run, whose wall rests until the cut | reported | - | below 1e-2 | none (reported) | code verification |
| W | no such file | a dynamic mesh, a frame of changing speed and an overset run write no file and name the motion | as stated | the acceptance | as stated | exact | code verification |
| O1 | nothing else moves | `baseline_hashes`, `restart_w19c`, `laminar_restart_f1317`, `turbulent_restart_f1314`, `continued_runs_f1436`, `sliding_restart_f1452`, `transient_outlet_restart_f1455`, `frame_motion_f1071`, `overset_case_f312`, `component_diagonal_f738`, `numbering_key_f1309`, `dynamic_mesh`, unedited | pass | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

M, T and W run on ubuntu-24.04 and Windows, the rest on ubuntu-24.04.

**Mutation,** committed: the condition of D2 is left out. M1 must fail for the moved wall. **Planted, not committed:** the report says `exact` again for D2; M2 must fail.

**Tests:** `crates/rcfd-api/tests/motion_restart_f1473.rs`. **Pages:** `docs/run-control.md`, `docs/dynamic-mesh.md`, `docs/case-schema.md`.

## Decision rule

**Done** if M1, M2, T1, T2, W, O1 and Q1 hold and both faults are caught. A row F that is not "shown" is said so; the refusal stays, since the state is missing in any case. **Partial** if T1 or T2 misses.

## Not covered

A restart file that holds the state of a motion. Compressible runs, which write no file. The library's own moving-mesh calls.

## Cost

About 1 of 4 job hours, my own bound; the lead gave none.

## Amendment 1 (2026-12-27, after the first run, before the run it describes)

**What the first run showed** (52057965393): all rows held on both systems. The second planted fault did not run: the check of my workflow that the fault is in place counted the files against the wrong tree. And one refusal was less than the acceptance asks: a run with one of the three motions that is told to *continue* from a **steady** file was refused by the words for its solver ("checkpoints are available for steady SIMPLE/SIMPLEC runs only", or "written for a different mesh" for the overset run), without the motion.

**D1, wider.** `load_restart` refuses the steady file too with the words of D1. Nothing that was accepted is refused by this. M1 now asks for the words in every pair but one, a sliding run that is told to continue from a steady file, which keeps its words (D6). No limit is changed. All rows are run again on this code.

## Addendum 1 (2026-12-27): results

Hosted run 52059049174, the code of amendment 1, ubuntu-24.04 and Windows. The faults F and the "before" of T2 come from the code of the parent commit 82fdf8677, in the same jobs. The registration was committed before any code; the change itself was already written when the faults ran, and no limit was changed after a run.

| Id | Measured, the same on both systems | Met |
|---|---|---|
| F1 | the wall that had moved 2.9 mm, report `exact`: velocity 0.286 and pressure 5.3 times the largest value away after one step, 1.5e-3 and 9.1e-4 after 12; the same through `load_restart` | shown (above 1e-2) |
| F2 | the sector with SST in a frame that speeds up, report `exact`: velocity 3.6e-2 away after one step, 4.6e-2 after 12: it does not go away | shown (above 1e-3) |
| F3 | an overset run from a file, report `transferred`: its first step has the bits of the run without a file, for a steady and a transient file | shown |
| M1 | 21 pairs. To start (`restart_from`): 12 refused by name with the state unchanged, 9 taken over, 4 of them from a transient and 5 from a steady file, none as `exact`; each of the 9 then takes two steps. To continue (`load_restart`): all 21 refused with the state unchanged, 20 with the name of the motion, and the sliding run with a steady file by its solver, as before | yes |
| M2 | no pair is `exact` | yes |
| T1 | wall laminar, wall SST, body: equal bits with the run at rest at the cut | yes |
| T2 | six runs, 5 steps each: the 30 digests of the code before | yes |
| T3 | 0 after 1 and after 12 steps: the start equals the run that had the (resting) moving mesh from the beginning | reported |
| W | six runs write no file and name the motion | yes |
| O1 | the twelve files pass, unedited (ubuntu) | yes |
| Mutation, planted fault | without the condition of D2, M1 fails at the three moved walls; with `exact` in the report again, M2 fails | both caught |

**The verdict is done,** once the hosted checks of the pull request pass.

**What changes for a user.** Refused now and accepted before: `--continue-from` a file at rest for a dynamic mesh, or for a frame of changing speed with SST; `--restart-from` for a dynamic mesh whose prescribed wall has moved by then, and for an overset run. The first and third gave wrong first steps, the second a lasting error, and the overset run did not use the file. A script that reads `exact` for a dynamic mesh now reads `initialised`.

**Not proven.** Layering, a rigid motion of the whole mesh and a solved motion of a region take the same way and are not run here. For a frame of changing speed with the file of another mesh the refusal is read, not run. The size of the fault is that of two small cases.

**Existing tests edited:** none, and none would need it. Hosted time: 0.7 of 4 job hours.

Size (actual): done; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1473: done.

> ADR 1606, 2026-12-27, done: a run with a dynamic mesh, a frame of changing speed or an overset component no longer continues from the file of a run at rest as if it were its own; each pair of run and file is refused by name or taken as a start that the report names. A run at rest still starts a run on a dynamic mesh, with the digests of before, unless the prescribed motion has already moved by the time of the file. Layered, rigid and solved region motions are untested.
