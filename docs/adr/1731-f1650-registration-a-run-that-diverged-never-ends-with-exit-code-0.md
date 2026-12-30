# ADR 1731: F-1650 registration: a run that diverged never ends with exit code 0

Status: **REGISTERED 2026-12-28, written before any code of F-1650 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1650-diverged-exit-code](briefs/f1650-diverged-exit-code.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 30110e43e, origin/main; the fault is there.

Size (agent): done; 0; 0; 0; 400000

Read: the files of the brief's reading list, `Simulation::step` in `sim.rs`, the end of a run in the runner, and `advance` and `iterate` of the variable-density solver.

## What is wrong

Seen with a release build of the main branch on small cases, before this text.

| Case | Ends today as | Last residuals of velocity and pressure |
| --- | --- | --- |
| variable density in time, compressible, a closed drum of flat tetrahedra | `finished`, 0, with the reason "variable-density solver diverged at time ..." | finite |
| the same with another mesh | `diverged`, 6, "residuals are not finite" | the pressure is not finite |
| variable density, steady, the same drum, three of six meshes | `not_converged`, 5 | finite |
| a passive scalar whose algebraic expression overflows, in time and steady | `finished` and `converged`, 0 | finite |
| a passive scalar whose source overflows: its residual is not a number | `finished` and `converged`, 0 | finite |
| free surface and compressible solver after a failed step | `diverged`, 6, "residuals are not finite"; the solver's own message is lost | not finite |

The causes:

1. **`Simulation::step`** gets the end of a failed step from the solver as a text only (`reason_override`). It stops the run, but sets neither a failure nor a divergence. `runctl::drive` then sees a run that is done, and a run in time that is done is `finished`.
2. **`runctl::drive`** looks for numbers that are not finite in two places, the residuals of velocity and pressure. A temperature, density or scalar can be broken while these two are finite, since they are measured before the energy equation is solved. Largest values made with `f64::max` pass over a NaN, so "converged" can be true beside one.
3. **`runctl::drive`** asks for the step limit of the launch before it asks how the last step ended. A step that failed at exactly that limit ends as `step_limit`, 0. The same holds for the stop file and the time limit, with 7 and 8.

What stands behind it is right already: the runner makes `failed` of 6, and `finished` of 0 and 5; the finish event, the metrics of a run and the MCP tools repeat state and code of `drive`; the service has its own reading of the same two marks of `Simulation` (`failure` and `diverged`, ADR 1436). So all of them told the same wrong tale, and one repair in `Simulation` reaches them all.

## Design

- **D1, one mark.** A step that ends the run because of a reason of the solver, and has not converged, is a breakdown: `failure()` has the solver's text and `diverged()` is true. This holds for every solver, since the rule stands where the text is read and not where it is made; a solver that comes later has it too. The only good reason a solver gives by itself is that of a steady state it has reached, and that step is converged.
- **D2, the fields are looked at.** After each step that ended without a message of its own, velocity, pressure, face flux, temperature, density or volume fraction, the turbulence quantities and the scalars are looked at, as are the residuals of temperature and scalars. The first that is not finite ends the run as a breakdown; the message names it, the cell and its place. A steady run whose divergence guard has tripped keeps the guard's message, and a caller that steps on by hand can still do so.
- **D3, the step before the limits.** `drive` ends the run on the failure of the step it has just made, before it looks at a stop, a time limit or a step limit, and before it writes a periodic restart file of the broken state.
- **D4, the record.** The finish event has `divergence` for a breakdown as for the guards: `kind` `non_finite`, the quantity and the cell where they are known, and the step. State names, codes and event names stay.
- **D5, a new start.** The mark of a breakdown is cleared when a next step begins, since a simulation can be given a new state and be run again.
- **What changes for a user.** Runs of the first five rows end with 6 in the place of 0 or 5. A run that was 6 stays 6, now with the solver's message. A user function that fails keeps `failed`, 1. A run in which every number is finite keeps every bit and its end.

## Checks

New file `crates/rcfd-api/tests/diverged_end_f1650.rs`. The drum is made by the test: 12 faces around, 3 rings, 3 layers, inner points moved by up to 2.5 mm by a generator of its own, so that the meshes are the same on every system.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A variable density in time, compressible, 12 drums at a start speed of 600 m/s: each run whose reason says "diverged" or whose last residual of temperature is not finite has state `diverged` and code 6, with the message of the solver; and at least one of them has finite last residuals of velocity and pressure | all; at least 1 | cause 1 | all 12; 2 | exact | code verification |
| B the same drums steady at 10 m/s | all; at least 1 | cause 1 | 6 of 12 | exact | code verification |
| C a scalar, in time and steady, whose algebraic expression or whose source overflows: `diverged`, 6, the scalar named, last residuals of velocity and pressure finite | 4 of 4 | cause 2 | 4 | exact | code verification |
| D a run of C with the step limit at the step that breaks, and with a stop asked for right after it: `diverged`, 6; no restart file is written | met | cause 3 | met | exact | code verification |
| E free surface and compressible gas: `diverged`, 6, with the solver's own message | met | D1 | met | exact | code verification |
| F the finish event of A and C: `state`, `exit_code`, `ok` false, `divergence` with `kind` `non_finite` | met | D4 | met | exact | code verification |
| G the service, case C in time: by `run.start`, `run.step` and `run.headless` the session is `failed` with `diverged` true and the same message | met | ADR 1436 | met | exact | code verification |
| H runs that end well, in time and steady, and one at its step limit: `finished`, `converged`, `step_limit`, 0 | met | D2 | met | exact | unchanged default output |
| I every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Mutations: `diverged_end_f1650.mutation.patch`, the breakdown is not marked, as before: A must fail. `diverged_end_f1650.limit.mutation.patch`, `drive` looks at the limits first, as before: D must fail.

## Decision rule

**done** when A to I hold in the pull request on every system it runs on and both mutations are caught; **partial** otherwise.

## Not covered

A run that blows up and stays finite. The guards of the constant-density solvers find that (ADR 0067 and ADR 0077); the variable-density, free-surface and compressible solvers have no such guard. A steady low-Mach drum with a continuity error of 1e17 ends as `not_converged`, 5, and one in time would end as `finished`, 0. That needs a limit of its own and is a proposal for a follow-up. `turbulence.stop_on_runaway = false` keeps a run going by the user's own choice.

## Amendment 1 (2026-12-28, before any run of the checks)

D2 leaves the turbulence quantities out. `turbulence.stop_on_runaway`, on by default, already ends a run in which one of them is not finite, with state `diverged` and code 6. A user who switches it off is promised that the run goes on (`docs/run-control.md`), and D2 as registered would have broken that. No check named these quantities, and no limit changes.

## Results 1 (2026-12-28, Windows, hosted run 52281829391, 38 test files by name)

177 tests passed, 11 are ignored in the source and 2 failed. Both mutations were caught.

| Check | Result |
| --- | --- |
| A | 12 of 12 drums end as `diverged`, 6, with the solver's message; 4 of them had finite last residuals of velocity and pressure |
| B | **not run**: the test wrote the inner iterations of a run in time into a steady case, which the case check refuses |
| C, D, E, G | hold |
| F | holds for A and C, asserted in their tests |
| H | **not run**: the scalar of the good runs had a source and no place to leave, which the case check refuses |
| I | the existing tests of the other 37 files pass, unedited; the rest runs in the pull request |

The two case texts of the test were corrected: the inner iterations are written for a run in time only, and the scalar has a fixed value at the lid. With a build of the program the corrected texts give what B and H ask for: six of six drums end as 6 with the solver's message, and the two good runs end as 0. The limits are the registered ones.

## Results 2 (2026-12-30, Windows, hosted run 52848989785, 57 test files by name, together with F-1652)

365 tests passed, 59 are ignored in the source and 2 failed. The run was one of this branch with F-1652 on top.

- A, C, D, F, G, H and I hold in it.
- B and the test of E failed, in one assertion: `divergence.kind` was `value_range` and not `non_finite`. That was a fault of F-1652, whose watch took over the kind of a failure that the solver had already named. It is corrected there; the tests are unchanged. State, exit code and message were right in both.
- B and H on this branch alone have still to run, with the corrected case texts of results 1.

## Results 3 (2026-12-30, Windows, hosted run 52857637527, this branch alone with main 63609d721 merged in)

The seven tests of this item passed: A to H hold, B and H for the first time on this branch with the corrected case texts. I beyond the 37 files of results 1 and every other system run in the pull request.
