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
