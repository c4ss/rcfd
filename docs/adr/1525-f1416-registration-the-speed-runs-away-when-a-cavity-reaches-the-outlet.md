# ADR 1525: F-1416 registration: the speed runs away when a cavity reaches the outlet

Status: **REGISTERED 2026-12-24, written before any code of F-1416 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1416-cavity-at-the-outlet.md) (`docs/adr/briefs/f1416-cavity-at-the-outlet.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1416-cavity-at-the-outlet` at 2df3de559 (f1392-collapsing-cell), called the base. All runs are hosted, one job at a time.

Size (agent): done; 0; 0; 2; 71775

## Acceptance (written by the agent, as the lead asked)

"On the venturi of ADR 0056 at its time step of 5e-5 s, the cause of the run-away of the speed in the last column of cells before the outlet (ADR 1498, G2) is shown by continuing the four lost runs from the same state with one thing changed at a time; with the repair, an opt-in whose default keeps its bits, the runs with the inlet speed as registered and larger by a relative 1e-9, 1e-7 and 1e-5 all finish their 6000 steps, with and without cavitation_collapse_chord; one recommendation on the defaults of cavitation_band_law and cavitation_collapse_chord follows; every limit not stated here is registered in the ADR before the run."

## What was read, and what it suggests

ADR 1498 G2: four of eight runs at 5e-5 s are lost. In each the speed starts to grow in the last column before the outlet, at a Courant number of 0.5 to 0.6, in a cell that is 97 % vapour or is losing its vapour. The coupling is closed then.

**H1, what flows back in.** The outlet holds 9000 Pa; the vapour lies near 2339 Pa. So the outlet pushes fluid back into the cavity. The phase fraction there is zero gradient: what comes in has the composition of the cell, 97 % vapour. A real outlet would let liquid in, and the cell would fill and slow down. Here it stays light (about 25 kg/m^3), and 6700 Pa over half a cell can speed it up by some 10 m/s in a step.

**H2, momentum out of condensation.** With cavitation the transport is advective, `alpha_t + div(alpha phi) - alpha div phi` (ADR 0056), and the momentum equation is conservative, `rho u / dt - rho_old u_old / dt + div(rho_phi u)`. Put together, the two leave a mass imbalance in every cell:

`(rho - rho_old) / dt + div(rho_phi) = rho div phi`.

Without any force and with a uniform velocity one step then gives `u_new = u (1 - dt div phi)` in place of `u`. A condensing cell has `div phi < 0` and is sped up in its direction of motion; an evaporating one is braked. In the cell of ADR 1498's table, where the vapour fraction falls by 0.0022 to 0.006 a step, this alone is a factor of 1.1 to 1.2 per step; the speed grew by 1.3 to 1.8. **It is an error of the equation whether or not it causes the run-away.**

**H3, the time step.** At half the step three runs of three finish. That fits H1 and H2 as well as a plain stability limit.

## Runs that change one thing (diagnosis)

Each of the four lost runs of ADR 1498 is repeated bit for bit up to a step shortly before its speed grows, one thing is changed there, and it goes on for 80 steps.

| Run | Chord | Inlet speed | Changed after step |
| --- | --- | --- | --- |
| R1 | yes | as registered | 1480 |
| R2 | no | +1e-9 | 1485 |
| R3 | yes | +1e-9 | 1480 |
| R4 | yes | +1e-5 | 1470 |

All with the band law.

| Arm | Changed | Tests |
| --- | --- | --- |
| A0 | nothing | the run-away is there within the 80 steps |
| A1 | inlet speed larger by a relative 1e-7 from that step on | control: a small change so late does not stop it |
| A2 | what enters through the outlet is liquid (`alpha` = 1 on its inflow faces, zero gradient on the others) | H1, density there |
| A3 | velocity on the outlet's inflow faces normal to the face | outlet condition |
| A4 | the imbalance `rho div phi` taken off the momentum diagonal | H2 |
| A5 | half the time step, 160 steps | H3 |
| A6 | a tenth of the time step, 800 steps | H3, Courant number about 0.05 |
| A7 | three outer iterations a step, without relaxation of u and p | the lag of the splitting |
| A8 | A2 and A4 together | |

**Reading.** An arm *stops* a run if the run stays finite and its largest speed after the change stays `<= 35 m/s` (finished runs of ADR 1498 reach 25.8). An arm is a **cause** if it stops all four; it has a part if it stops some. If A0 or A1 stops any of the four, that run is not used and this is said; if fewer than three are left, the table does not decide, and other starting steps are registered. A5 and A6 stopping a run while A2 to A4 do not would speak for H3 alone.

Recorded for A0, for each step after the change: for the fastest cell its speed with sign, vapour fraction, density, pressure, the flux of its outlet face, `dt div phi`, and the factor by which it grew; and the total inflow through the outlet.

## Repair

Only what the table names. For H1: an opt-in that gives the inflow through an open boundary a stated phase fraction. For H2: an opt-in that takes the imbalance off the momentum equation. Names and details are registered in an amendment after the table and before the code. A cause in the time step alone allows no repair in the equations; then the result is the reason and a stated limit for the time step.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D1 | cause | the table above | at least one of A2 to A7 stops all four runs, A0 and A1 none | acceptance | | | code verification |
| D2 | H2's derivation | the largest difference, over all cells of R1 at the starting step, between the imbalance computed from its parts and `rho div phi`, over the largest `rho div phi` | `<= 1e-9` | derivation; tolerance table, rounding | 1e-13 | 1e4 | code verification |
| K1 | repair | the eight runs (chord yes and no; inlet speed as registered, +1e-9, +1e-7, +1e-5), 6000 steps, with the repair from the start | all finish; largest speed `<= 50 m/s` (Courant number 1) | acceptance | 25 | 2 | code verification |
| K2 | defaults | digests without the repair of the wedge venturi of ADR 1493 (two steps, with and without AMG) and of 200 steps of ADR 0056's venturi, base against tip | equal | tolerance table, bit-identity | equal | exact | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes`; `--lib` of rcfd-fv; `cavitation`, `cavitating_venturi`, `cavitation_stall_f1387`, `cavitation_collapse_f1392`, `mixture_cavitation_tree`, `vof_tree` | 0 failed | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean | rules 7, 9 | clean | exact | code verification |

**Recorded, not judged:** N5's worst balance and N4' in the runs of K1; the end state of K1 against the runs without repair that finished (largest vapour volume and its time), because a repair changes the solution.

### Mutations

At least two on the repair, registered with it: one that switches its effect off, one that gives it the wrong sign or side.

## Decision rule

**done** when D1, K1, K2, R1 and Q are met and the mutations are caught. **done** without a repair as well if D1 shows the time step alone and the documentation states the limit. **partial** if the cause is shown and K1 is missed, or if D1 does not decide after one further registered table. A differing bit in K2 stops the change.

## Not covered

F-1417, the volume balance; a longer channel behind the diffuser, which changes the mesh and so cannot start from the same state; other cavitation numbers and meshes; 3-D cases; the change of a default.

## Addendum 1: the table (2026-12-24, hosted run 51633144512)

Largest speed after the change, m/s; **bold** = the run is stopped (finite and at most 35). "lost" = above 1e4 m/s or worse.

| Arm | R1 | R2 | R3 | R4 |
| --- | --- | --- | --- | --- |
| A0 nothing | lost, 25 steps | lost, 36 steps | lost, 25 steps | 96.0 |
| A1 inlet speed +1e-7 | lost, 27 steps | lost, 35 steps | lost, 32 steps | 96.0 |
| A2 liquid flows in at the outlet | **20.4** | **25.2** | **22.4** | **22.7** |
| A3 inflow normal to the outlet | 268 | 39.4 | 345 | 58.7 |
| A4 imbalance off the diagonal | 54.7 | 59.4 | 51.8 | **23.8** |
| A5 half the time step | 105 | **20.9** | 101 | **27.1** |
| A6 a tenth of the time step | 77.0 | **21.1** | 76.1 | **22.9** |
| A7 three outer iterations | 8265 | lost, 17 steps | lost, 49 steps | 80.8 |
| A8 A2 and A4 | **20.2** | **22.0** | **20.4** | **23.3** |

**D1 is met. A2 is a cause by the registered reading: it alone stops all four runs, and A0 and A1 stop none.** H1 holds: vapour that enters through the outlet keeps the last cells light. In R1 the fastest cell is 97 % vapour, moves inward at 26 m/s and is replaced by its own mixture, at 28 to 37 kg/m^3; its speed grows by 1.5 to 1.6 a step to 161 m/s.

H2 has a part (A4 stops one run; in the other three the speed stays at 50 to 60 m/s and does not run off to 1e4). H3 has a part (two of four). A tenth of the step does not cure R1 and R3, so this is not a plain stability limit in the time step. The three finished runs at half the step in ADR 1498 were not proof of one.

**D2 is missed: 4.7 %, 22 %, 5.3 % and 5.2 % against 1e-9.** The derivation above has an error. The advective transport takes `alpha div phi` with the fraction at the **start** of its sub-step, so the imbalance should be `rho_old div phi`, not `rho div phi`. A4 is not touched by this: it removed the imbalance as computed from its parts.

## Amendment 1: the repair (2026-12-24, before its code and its runs)

**D1, `VofSettings::open_inflow_alpha: Option<f64>`, `None` by default.** The fraction of phase 1 in what flows in through an open boundary face. Open is a face whose velocity is not fixed and whose own condition on the phase fraction follows the cell; a fixed velocity (inlet, wall) or a fixed fraction keeps its own condition. Outflow and periodic faces are not touched. A value outside [0, 1] is an error. It acts in the transport of the phase fraction, and through its flux in the mass flux of the momentum equation. A cavitating case takes 1 with the liquid as phase 1.

Only H1 is repaired. H2 is left for an item of its own: its change acts in every cell with a phase change, not at the outlet only.

New test file `crates/rcfd-fv/tests/open_inflow_f1416.rs`. Added checks:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K3 | the switch | a duct of 20 cells filled with phase 2 (1 kg/m^3; phase 1 1000), velocity 1 m/s, 20 steps of Courant number 0.25, no phase change; gained volume of phase 1 over the volume that flowed in: (a) backflow through an open outlet, without the switch and with 1; (b) the same with a fixed fraction of 0.3 there and the switch at 1; (c) flow the other way, in through the inlet of fixed velocity, switch at 1; (d) the switch at 1.5 | (a) 0 and 1, (b) 0.3, (c) 0, each to 1e-9; (d) an error | exact: the sum of the boundary flux; tolerance table, rounding of 1e-12 solves | 1e-12 | 1000 | code verification |
| D2b | H2's derivation, corrected | D2 with `rho_old div phi`, in R1 to R4 | `<= 1e-9` | derivation, one sub-step | 1e-13 | 1e4 | code verification |

K1 runs with `open_inflow_alpha = Some(1.0)`; the digests of K2 and all else stay as registered.

Mutations: **MA** the switch gives the cell's own fraction: K3 (a). **MB** a face of fixed velocity is taken as open: K3 (c). **MC** a fixed fraction is overridden: K3 (b). MA is committed beside the test.

## Addendum 2: the checks of the repair (2026-12-24, hosted run 51662212977)

**K1 is met: all eight runs finish their 6000 steps, the fastest speed is 22.9 m/s against the limit of 50.**

| Chord | Inlet speed | Largest speed, m/s | Courant | Worst balance after step 10 | Steps above 1e-9 | Wrong signs | Without the repair (ADR 1498) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| no | as registered | 20.59 | 0.447 | 5.507e-6 | 177 | 18 | finished, 23.0 m/s |
| no | +1e-9 | 20.71 | 0.448 | 1.340e-5 | 167 | 19 | lost at 1523 |
| no | +1e-7 | 20.77 | 0.447 | 1.216e-5 | 182 | 13 | finished |
| no | +1e-5 | 22.88 | 0.485 | 4.407e-6 | 188 | 10 | finished |
| yes | as registered | 20.46 | 0.440 | 1.157e-11 | 4 | 0 | lost at 1508 |
| yes | +1e-9 | 20.29 | 0.437 | 1.072e-11 | 4 | 0 | lost at 1506 |
| yes | +1e-7 | 20.49 | 0.445 | 9.677e-12 | 6 | 0 | finished |
| yes | +1e-5 | 22.93 | 0.483 | 9.473e-12 | 12 | 0 | lost at 1705 |

**With the chord, N5 of ADR 0056 meets its limit of 1e-6 at its own time step**, in all four runs. That is a record here: the flaw of F-1417 did not show in these four runs, and can in others. The largest vapour volume is 7.604e-7 to 7.608e-7 m^3 at step 1166 or 1167 in all eight runs. The planned comparison of vapour volume with the finished runs without the repair was not made: ADR 1498 did not record it.

| Id | Result |
| --- | --- |
| K2 | met: eight digests equal, base (baede2eba) and tip |
| K3 | met: 0, 1, 0.3 and 0 to 12 digits; 1.5 is an error |
| **D2b** | **missed: 1.6 %, 6.1 %, 1.8 % and 1.8 % against 1e-9** |
| R1 | met: the library tests of rcfd-fv (120), the six named files and `baseline_hashes`, 0 failed |
| MA, MB, MC | each caught by K3, in the row registered for it |

D2b fails because each of these steps has two sub-steps of the phase fraction, and the derivation holds for one: the second sub-step takes the fraction after the first. This reading is not shown by a run. What stands without it is A4: taking the imbalance off as computed changes the run-away and stops one run of four.

**Recommendation on the defaults.** `cavitation_band_law` and `cavitation_collapse_chord` are sound together with `open_inflow_alpha = Some(1.0)`: no run is lost, the coupling closes and N5 is met. All the evidence is one 2-D venturi at one cavitation number and one mesh. So they stay opt-ins now, and one later item switches them on together, for a case with cavitation only, after a second case and a second mesh, with the maintainer's yes, because recorded values move.

The branch has merged origin/main at 34ac1badb after these runs. The checks of the merged state are in the pull request.
