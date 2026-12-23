# ADR 1410: F-1336 registration: a step that diverged is an error of step_explicit

Status: **REGISTERED 2026-12-23, written before any code of F-1336 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1336-diverged-step-is-an-error.md` ([the brief](briefs/f1336-diverged-step-is-an-error.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1336-diverged-step-is-an-error`, base 4d47944a8, scratch folder `E:/projects/cfd/w49i-work/f1336-diverged-step-scratch`.

Size (agent): done; 0; 1; 0; 400000

## The acceptance, by clause

(a) `step_explicit` returns an error that names the step, the time and the divergence when the flow has diverged. (b) The caller's mesh and angle stay those of the last good step. (c) `step_implicit` and the dynamic mesh are mended or shown right. (d) A case run
ends with the message, the state and the exit code of today. (e) Runs that do not diverge keep every bit. (f) Every caller is named with what the user sees today and after.

## The cause, read

When the divergence guard (ADR 0067) trips, the flow solver writes `PimpleSolver::diverged`, does not move its clock, and returns an ordinary `StepInfo` with the old time. So do all its moving steps, which have put the new mesh into the solver before. A caller must look at `diverged`; `step_explicit` does not, and lets the source and the technique accept the angle and the mesh of a step that did not happen. From then on the angle runs ahead of the clock.

| Place | Looks at the divergence today |
|---|---|
| `step_explicit` (`rcfd-fv`, `motion_mesh.rs`) | no: the defect |
| `step_implicit`, several iterations | only at a torque or velocity that is not finite: an error with the step and its times, the solver put back. A trip with finite fields (the Courant limit, the refusals before a step does work) is accepted when the torque test is met |
| `step_implicit`, one iteration | no: the defect of `step_explicit` |
| `strong_step_with`, `strong_step_motion` (`fsi.rs`) | only at a velocity or force that is not finite; a trip with finite fields is accepted |
| `FlowWall::advance` (`cosim.rs`), the solid coupling | only at a velocity that is not finite. `coupled_step` then stops because the participant's time did not move, with a message about times; a participant hosted by the service answers with forces |
| `DynMesh::step_layered`, the planar slider's own loop (`rcfd-api`) | no; the layered step can then remap a diverged field onto a changed mesh |
| the overset step | its library returns an error; the lag refusal sets the record itself. Not changed |
| the adaptive loop (`timectl`, `stepctl`) | `StepController` looks at it. It calls neither step: with a moving mesh the error-controlled loop is not entered. To be shown in the table |

## Design

**D1, one question.** `PimpleSolver::undiverged()` is `Ok(())`, or an error made of the record: `step N (t = T0 to T1 s) diverged: <the guard's message>`.

**D2, `step_explicit`.** It asks before it does any work, so a solver that has diverged is refused with the same error every time, and after the flow step, before the source and the technique accept. The technique's mesh and the source's angle stay those of the last good step. The solver itself is left as the guard left it: `diverged` set, the fields and the geometry of the failed step to look at, the clock at the last good step. That is the contract of the solver's own steps. A caller who wants to go on puts back the solver from its own copy, as after any
divergence; taking a copy at every step would cost every run for the sake of the last one. A retry with a smaller step then gives the bits of a run that never tried the large one.

**D3, `step_implicit`.** The iteration goes on as today when a trial's flow has tripped with finite fields, because a later iterate may be sound and such a run must keep its bits. The iterate that is to be accepted is asked. If it has diverged, the step fails as `step_explicit` does and leaves the solver as the guard left it. Every other failure puts the solver back, with the texts of today.

**D4, the strong coupling and the flow wall.** As D3 for the iterate that is to be kept, at the cap too. `FlowWall::advance` returns the error; the text for a velocity that is not finite stays.

**D5, layered mesh and planar slider.** They ask at the same two places. The layered stack takes back its piston.

**D6, the case run.** An error of the moving step with `diverged` set is the divergence, not a failure of the motion: the run goes the way it goes today, with the solver's geometry, the `StepInfo` of the record, the guard's message, state `diverged`, exit code 6. One thing is no longer written: the row of the failed step in the monitors of the join (`sliding_angle`, `sliding_interface_flux`, `sliding_gcl`, `sliding_non_orthogonality`, `sliding_image`, `sliding_offset`, `sliding_flux_residual`, `sliding_k_flux`) and in the motion's history.
It stood at the old time with the angle of a step that did not happen.

## Checks

A flow trips deterministically with a small `divergence_courant_limit`, at a chosen step where the speed grows; a second way is a real divergence to values that are not finite (one corrector at a large step).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | a | `step_explicit` on the annulus, the sector (Euler, BDF2), the deforming rotor and a moved mesh, prescribed and solved: `Ok` up to the last good step, then an error that contains `step N`, both times and the guard's whole message; the same with a real divergence | every case | acceptance | met | 1 | code verification |
| E2 | b | after E1: angle, image and points of the technique's mesh, and the state of the source, against a copy taken after the last good step; the clock too | every bit | acceptance | equal | 1 | code verification |
| E3 | b | a second call after the error | the same error; nothing of E2 moves | acceptance | equal | 1 | code verification |
| E4 | b | the solver put back from a copy, then steps under the usual limit, against a run that never tripped: velocity, pressure, flux, angle | every bit | rule 3; acceptance | equal | 1 | code verification |
| I1 | c | `step_implicit` with one and with several iterations and a finite trip: E1, E2 and E3; with a velocity that is not finite: the text of today and the solver put back | every case | acceptance | met | 1 | code verification |
| I2 | c | the strong coupling (body, solved motion) with a finite trip: error, body and motion at the last good step; `FlowWall::advance` and `coupled_step`: the error names the divergence, both participants put back | every case | acceptance | met | 1 | code verification |
| K1 | d, f | case texts of every moving kind (annulus, sector, planar, deforming, solved, implicit; prescribed, layered, body, strong body, solved and strong solved dynamic mesh; overset and a fixed mesh as controls), each tripped at a later step, and by `pressure_lag_check = "raise"` where the case takes it, with the old and the new program: state, exit code, steps taken, reason, and the event and state of the service's own run | equal bytes, except the exceptions named below | acceptance | equal | 1 | unchanged default output |
| K2 | d | the monitors of K1 | equal but for the missing last row of the names in D6 | D6 | equal | 1 | unchanged default output |
| B1 | e | the same cases without a trip, 3 to 5 steps, old and new program: every field and monitor by hash | every bit | rule 3 | equal | 1 | unchanged default output |
| B2 | e | the existing tests of `rcfd-fv`, `rcfd-turb`, `rcfd-api` (with `baseline_hashes`), `rcfd-cli`, `rcfd-mcp`, `rcfd-workspace`, `rcfd-post`, unedited | pass | rule 2 | pass | 1 | unchanged default output |

**Exceptions of K1, named before the run.** A sub-iterated or strongly coupled case can end today with another text although the kept iterate had diverged: `at_cap = "stop"` puts the cap's message over the guard's. After the change it is the guard's message. State and exit code stay `diverged` and 6.

The table of callers with the measured texts goes into the addendum, from K1.

## Existing tests that may rely on Ok after a divergence

Read, not run: `rcfd-turb/tests/sliding_lag_f1269.rs` (`step`, lines 137 to 144), `rcfd-fv/tests/sliding_large_step_f1272.rs` (line 98), `rcfd-fv/tests/lag_follow_f1273.rs` (line 155), `rcfd-turb/tests/sst_bdf2_decay_f1262.rs` (line 131, ignored by default). Each unwraps the result while its flow grows. Most stop before the guard's limit, so they should pass. One that does not is reported with its text and not edited.

## Mutations

MU1 `step_explicit` does not ask after the flow step (E1, E2). MU2 it asks after the source and the technique have accepted (E2). MU3 `step_implicit` does not ask (I1). MU4 the case run takes the error as a failure of the motion (K1's committed form, state and exit code). MU1 is committed as a patch.

Negative control: with the default limit the cases of E1 make the same steps without an error.

## Decision rule

Done when every row is met on Windows and the four mutations are caught; an existing test that relies on Ok makes it partial until its edit is answered. Partial when a clause is missed. Todo when `step_explicit` still returns Ok.

## Not covered

- The solver's own steps (`PimpleSolver::step` and the moving ones) still return their `StepInfo` and set `diverged`: their contract of ADR 0067.
- What the service says after its own background run of a tripped case is recorded and not changed.
