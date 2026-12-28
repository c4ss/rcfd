# ADR 1701: F-1620 registration: a run in time that starts from a steady run

Status: **REGISTERED 2026-12-27, written before any code of F-1620 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. The brief is the lead's message of 2026-12-27; its text is under "The task". Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 1; 300000

## The task

> A steady solution starts a run in time on the same mesh, with velocity, pressure level, face fluxes, the quantities of the turbulence model and the temperature; the first step is Euler where bdf2 has no older level; the time starts at 0. Another mesh, model or fluid is refused. Bits of all present runs unchanged. A steady laminar and a steady SST solution started in time stay put; a cylinder at Re 100 started from a steady state reaches the known period; each refusal; one planted fault, the turbulence state not taken over.

Narrowed by the lead the same day, after the reading below: prove and repair the old time level of the temperature, look for the same omission in every other quantity, the checks, the guide, and let the refusal of `--continue-from` point to `--restart-from`.

## What was read (origin/main 2601a8afb)

Most of it is there since F-115, F-1314 ([ADR 1383](1383-f1314-registration-checkpoint-and-restart-of-the-two-equation-turbulence-state.md)) and F-1455: `rcfd run --restart-from <steady file>`, `[restart] from` and a `[chain]` start `piso` or `pimple` from a steady file on the same mesh. `--continue-from` refuses it, without a word of the other way. What each quantity does in `Simulation::restart_from`:

| Quantity | Taken over | Its old level at the first step |
|---|---|---|
| velocity, face flux | yes | set to the values of the file (`PimpleSolver::reinitialise`) |
| pressure | yes | has none |
| k, epsilon or omega, eddy viscosity | yes | made from the present field by `begin_step`, as a steady file has no levels |
| **temperature**, also in solids | yes | **stays at the initial value of the case**: `EnergySolver::history` is made at construction and never set again |
| scalars, species | no: a steady file does not hold them (ADR 1395) | at their initial values, consistent, but **nothing says that they start anew** |
| temperature, when the file is of a run without the energy equation | no | the same: silent |
| variable density, compressible, VOF | refused: another engine | - |
| porous zones, rotating frames | have no state; their force is evaluated from the velocity | - |
| Spalart-Allmaras and the other models | a steady run writes no file | - |

**The fault in the temperature.** With `T_0` the initial field, `T_s` the steady one and implicit Euler, the first step solves `(T - T_0) / dt + L T = b` in place of `(T - T_s) / dt + L T = b`. As `L T_s = b`, its error is `(1 + dt L)^-1 (T_0 - T_s)`: for a small step the whole field falls back to the initial one. It is no small difference of accuracy, and it does not depend on the scheme.

## Design

- **D1.** `restart_from` gives the temperature a new history from the field of the file. All runs in time that take a temperature over go through this line, the transfer from another mesh included.
- **D2.** A run that starts from a file (`initialised` or `transferred`) and solves for a scalar, a species or a temperature that the file lacks says so: `missing` in the report and one warning of the kind `restart_state_missing`, as the exact restart does.
- **D3.** `--continue-from` with a steady file and a run in time still ends with an error, and the error names `--restart-from`.
- **D4.** The guide: a section on starting a run in time from a steady one.

**Not built, with the reason.** *Spalart-Allmaras*: its steady run writes no file at all, and `r1_` of `turbulent_restart_f1314.rs` holds that; it is a change of an existing test. *Refusing another fluid*: a file does not record the viscosity. Recording it changes the bytes of every restart file, and starting from a run at another viscosity or speed is in use today. The guide says that neither the fluid nor the schemes are compared.

**Existing tests and stored values.** A run changes only if it is a run in time with the energy equation that starts from a file. A search of the tests, scripts, examples and applications for that combination finds none. No golden, hash or case table is touched. The new report field and warning come only where a quantity was missing in silence.

## Checks

"Same" is the largest difference of a field over 50 steps divided by the largest value of that field. Its limit is the row "same discrete problem by two routes" of the [tolerance table](../process/tolerances.md), 1e-8. The cases are chosen so that this row holds: the flow does not change along a periodic channel, so the interpolation of the face velocity, which depends on the time step or the relaxation, drops out and the steady solution is a rest point of the discrete run in time. The steady residual enters as at most `50 dt (a_P / V) r`; with `r` below 1e-11 and `50 dt a_P / V` below 1e3 that is 1e-8 at the most, and about 1e-9 expected.

| | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | laminar periodic channel with a body force and a wall temperature difference: velocity and temperature, `piso` with Euler and with bdf2 | 1e-8 | tolerance table | 1e-9 | 10 | code verification |
| A2 | periodic channel with k-omega SST: velocity, k, omega, `pimple` with bdf2 | 1e-8 | tolerance table | 1e-9 | 10 | code verification |
| A3 | cylinder at Re 100, the case and mesh 90 x 70 of [ADR 0763](0763-f869-registration-the-mesh-converged-mean-drag-of-the-cylinder-at-re-100.md), started from a steady run; Strouhal number over the last 8 periods | within 0.5 % of 0.16169, and in 0.16005 to 0.16995 | ADR 0763, addendum 1 (cold start, same mesh and step) and its published window; tolerance table, published value | 0.1 % | 5 | code verification |
| A4 | refused, with the reason: another mesh with a model, another model, a laminar file for an SST case and the reverse, `--continue-from` with a steady file (names `--restart-from`) | exact | the task | - | - | code verification |
| A5 | a scalar, and a temperature the file lacks, are named in the report and in one warning | exact | D2 | - | - | code verification |
| A6 | everything else keeps its bits | `baseline_hashes` and the existing restart tests pass unedited | rule 3 | - | - | unchanged default output |

**Negative controls.** N1: the time run of A1 whose file gives the temperature of the initial field is off by more than 1e-2, so A1 sees a wrong old level. The commit that holds the tests and not yet the repair is run once by itself: A1 has to fail there, which proves the fault. N2: a fresh SST run differs from the steady state by more than 1e-2 in k, so A2 sees a state that was not taken over.

**Planned mutation, committed**: the state of the turbulence model is not restored; A2 has to fail.

A3 takes about nine minutes and is ignored as a heavy record; it is run once, hosted. The steady run before it is a fixed number of 300 iterations: at Re 100 the steady flow is unstable, so it is not asked to converge.

## Decision rule

Done if A1 to A6 are met. Partial if one is missed, with its cause. The two things not built are named in the note; Spalart-Allmaras is proposed as a follow-up.

## Open questions for the maintainer

Should a restart file record the fluid (viscosity, density) so that a start with another one can be told? It changes the bytes of every new file. Recommendation: record it and report a difference, without refusing. Not done here.

## Amendment 1 (2026-12-27): the brief

Written before any run. The brief is now a file: [docs/adr/briefs/f1620-steady-start-in-time.md](briefs/f1620-steady-start-in-time.md). No limit is changed.

## Amendment 2 (2026-12-27): how the fault is proved, and the fluid

Written before any run. No limit is changed.

- **The fault is proved by a second planted fault, not by a run of an earlier commit.** `steady_start_in_time_f1620.old_level.mutation.patch` takes the repair of D1 away again, which is the code before it, and expects A1 to fail. The checks of the pull request run it. The commit with the tests alone is not run by itself.
- **The fluid is not recorded, for now.** The recommendation under "Open questions" was to record it. It would add keys to the head of every restart file, and `f1_f3_the_kinds_the_keys_and_the_sections` in `turbulent_restart_f1314.rs` holds the exact list of them for a laminar steady file (line 474) and a transient one (line 481). That is a change of an existing test, so it becomes a follow-up. The guide says that the file does not record the fluid.
- **A3 is not part of the normal checks**: it takes about ten minutes and is ignored there. It gets a run of its own later. Until then the item is partial.

## Amendment 3 (2026-12-28): the channel is driven by its wall

Written after the first hosted run of the tests (run 52184600966), in which A1 and A4 stopped before anything was compared: `piso` and `pimple` refuse `physics.body_force`. That was a fault of my cases, and no value of a check had been seen. **No limit is changed.**

- The periodic channel of A1, A2, A4 and A5 is driven by its upper wall, which moves at 1 (`velocity = "moving_wall"`), and has no body force. The reason given under "Checks" holds as before: the flow does not change along the channel, and here the pressure is uniform as well.
- In the row "another model" of A4 the upper wall is at rest, because `k_epsilon` takes no moving wall. The refusal comes before the first step, so the flow does not matter there.
- Every case text of the file, those of A3 included, was validated with a program built from commit df543f191, and the channels were run with it. That program does not have the repair. At the end of 50 steps A1 gives 4e-14 (Euler) and 1e-13 (bdf2) in the velocity, and 9e-3 and 8e-3 in the temperature, which is the fault of this record. A2 gives 6e-11 in the velocity, 2.1e-9 in k and 5.6e-9 in omega. **So the margin of A2 is about 1.8 and not the estimated 10**; the value stays between 5.5e-9 and 5.6e-9 for 5000 to 40 000 steady iterations and for `alpha_u` 0.5 to 0.9. A fresh SST run is off by 1.9 in k (N2 asks for 1e-2). These are local runs and no evidence of the checks, which the hosted run gives.
