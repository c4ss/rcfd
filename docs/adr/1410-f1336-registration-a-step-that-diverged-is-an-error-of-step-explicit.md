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

## Addendum 1: results (2026-12-23)

Windows, release profile, two threads.

| Id | Result | |
|---|---|---|
| E1 to E4 | annulus, sector (Euler and BDF2), deforming rotor and moved mesh, prescribed and solved; a trip and a real divergence: the error names the step, both times and the guard's message; mesh, angle and motion stay those of the last good step; a second call gives the same error; from the copy the steps are those of a run that never tripped, bit for bit | met, second run |
| I1 | one and several iterations; the text for a velocity that is not finite is that of before | met, second run |
| I2 | the strong coupling, `FlowWall::advance` and `coupled_step` | met |
| Control | the same steps under the usual limit: no error | met |
| K1, K2 | old and new program compared by bytes: state, exit code and message equal; the third row of the join's monitors and of the motion's history is gone, as D6 says; `at_cap = "stop"` ends with the guard's message, as named | met |
| B1 | runs that do not diverge: every byte equal | met |
| B2 | unedited, on the merge with 9cae3842c, every test file whose text can hold such a case, with `baseline_hashes`: rcfd-api 1196, rcfd-fv 417, rcfd-turb 35, rcfd-cli 36, rcfd-mcp 96, rcfd-runner 1, rcfd-post 82, rcfd-workspace 15 passed; 1 failed, `steep_faces_f1316::s1_every_shipped_case_is_silent`. It counts shipped cases with steep faces, 6 where it wants 7, since b1bbf6018 of the merged base changed the mesh of `cases/axial_fan_cgrid`; this item changes no case and not that rule | met but for that test |

**A miss, kept.** In the first run E2 and I1 failed for the solved motions. The mesh, the angle and the speed were right, but the state that a caller reads showed the fluid's load of the failed step. The solved rotation and translation now keep the load of the last accepted step and show that.
Two parts of the case test were changed before its first recorded comparison: the results are written before they are asserted, and the case with `at_cap = "stop"` is a test of its own that trips at step 1, because its cap stopped it in the good steps. A row with values that are not finite was added to K1.

**A gap in the first run of B2, closed.** Its selection left out test files whose names begin with `solid` or that only use such a case. They ran afterwards. Ten tests of `solid_reads_motion_history_f1074` failed there, with the early refusal of ADR 1398 that the base 4d47944a8 still had (amendment 7 of ADR 1398 takes it away). On the merge with the repair they pass; B2 above is that merge.

**Mutations: 5 of 5 caught.** MU1 by E1, E2 and K1; MU2 by E2; MU3 by I1 and K1; MU4 by K1; MU5, added, the strong coupling does not ask, by I2 and K1. A first pass fell into minutes in which the machine had no memory left; it was thrown away and repeated. MU1 is committed as `crates/rcfd-fv/tests/diverged_step_f1336.mutation.patch`.

**Existing tests that rely on Ok after a divergence:** none was found. The four files named above pass unedited.

**After the last merge** with e32678afe an arm of the case run's match was moved, without a change of what it does, because it stood in the lines that `sliding_bdf2_f1047.mutation.patch` needs. The new tests, the sliding, motion and dynamic-mesh tests and `baseline_hashes` then ran again: 410 passed, 0 failed, clippy clean.

### What each caller shows

"Same" is state `diverged`, exit code 6 and the guard's message, `PIMPLE divergence guard: ...`, or `PIMPLE pressure-lag check: ...` for the refusal of the lag check.

| Caller | Before | After |
|---|---|---|
| `step_explicit`, called from Rust | `Ok`, with the clock standing still and the angle running on | error `step 4 (t = 0.03 to 0.04 s) diverged: PIMPLE divergence guard: ...` |
| `step_implicit`, called from Rust | a finite trip: `Ok`; not finite: an error, the solver put back | a finite trip: the error above; not finite: as before |
| case run, explicit: annulus, sector, planar, deforming, solved, prescribed, layered, body, region | same | same |
| case run, implicit or strong, a finite trip | same; with `at_cap = "stop"` the cap's message | same; the guard's message too with `at_cap = "stop"` |
| case run, implicit or strong, not finite | state `failed`, exit code 1, "... the flow step gave a velocity or a torque that is not finite", or "strong coupling: non-finite velocity" | unchanged |
| case run, overset | its library's own error | unchanged |
| adaptive loop | does not call these steps: the error-controlled step is refused with a moving mesh; with `max_courant` the planned step goes through `step_explicit` | the case run's rows |
| service, its own background run | state `finished`, the outer `converged` true and that of `simulation` false, the guard's message only in `simulation.stop_reason` | unchanged |
| MCP `run_headless` | starts the runner: the case run's rows | unchanged |
| `coupled_step`, solid coupling | an error about the participant's time after the step | "flow wall: step N (t = ...) diverged: ..." |
| service-hosted participant | an answer with forces, the time standing still | the participant's error |
| aerodynamic damping | ran on without a word | "aerodynamic damping: step n: flow wall: ..." |

**Seen, not changed here; numbers from the lead: F-1357 (ADR 1436) and F-1358 (ADR 1437).** (1) The service's background run calls a run that diverged `finished`, with `converged` true. (2) A sub-iterated or strongly coupled case whose flow is not finite ends as `failed` with exit code 1, where the explicit one ends as `diverged` with 6.

### Size (agent), actual

done; 0 further registrations; 1 heavy run (the suites, in three parts); 0 questions; the bytes read were not counted.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1410, 2026-12-23, done: a moving-mesh step whose flow diverged is an error of step_explicit that names the step, its times and the guard's message; the mesh, the angle and the motion stay those of the last good step, and the same holds for step_implicit, the strong coupling, the layered and the planar mesh and the flow wall of the solid coupling. A case run ends with the state diverged, exit code 6 and the message it had; the row of the step that did not happen is no longer written to the monitors of the join and the motion's history, and with at_cap = "stop" the guard's message stands in place of the cap's. Aerodynamic damping, which ran on in silence, now stops with the error. Runs that do not diverge keep every bit. 5 of 5 mutations caught.

> Proposed new item: "The service reports a diverged background run as diverged". Deps F-1336. Acceptance: Every limit not stated here is registered in the ADR before the run. A run started in the service whose divergence guard trips is reported today with the state finished and the outer converged true, the guard's message only in simulation.stop_reason. State, flag and event say diverged, with the message; what Studio and the MCP tools show of it is looked at and named; a run that ends well keeps its answer. At least one mutation.

> Proposed new item: "A non-finite flow in implicit and strong coupling ends as diverged with exit code 6". Deps F-1336. Acceptance: Every limit not stated here is registered in the ADR before the run. A case with an implicit or strong coupling whose velocity is not finite ends today with the state failed and exit code 1, the explicit one with diverged and 6. All end as diverged with exit code 6 and a message that names the step and the coupling's iteration; runs that do not diverge keep every bit; an existing test that pins failed is reported with its text. At least one mutation.
