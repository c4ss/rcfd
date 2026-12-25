# ADR 1542: F-1425 registration: the momentum of a cavitating cell without the mass imbalance of the advective transport

Status: **REGISTERED 2026-12-25, written before any code of F-1425 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1425-cavitation-momentum.md) (`docs/adr/briefs/f1425-cavitation-momentum.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1425-cavitation-momentum` at b9fa0f9fc (origin/main), called the base. All runs are hosted, at most two jobs at a time.

Size (agent): done; 0; 0; 1; 76902

## Acceptance (proposal of ADR 1525, word for word)

"With cavitation the phase fraction is transported in advective form and momentum in conservative form, so a cell with a phase change carries a mass imbalance that speeds it up or brakes it (ADR 1525, H2, A4). The imbalance is derived for any number of sub-steps and equals the computed one to a relative 1e-9; a uniform flow through a cell with a prescribed phase change and no force keeps its speed to 1e-9 with an opt-in whose default keeps its bits, and the error without it is recorded; N5 of ADR 0056 and the four starting states of ADR 1525 are run with it; every limit not stated here is registered in the ADR before the run."

## Derivation

One step `dt` has `M` sub-steps `h = dt / M`. `V` is the cell volume, `D = sum_f phi_f` the net volume flux out of the cell, the same in all sub-steps. In sub-step `m` the bounded face fluxes of the fraction are `F_f^m`, and the advective form gives

`a_m = a_{m-1} - h/V (sum_f F_f^m - a_{m-1} D)`.

Summed over the sub-steps, with the mean flux `F_f = (1/M) sum_m F_f^m` that the momentum equation gets:

`(a_M - a_0) V/dt + sum_f F_f = abar D`, `abar = (1/M) sum_{m=1..M} a_{m-1}`.

With `rho = r2 + (r1 - r2) a` and the mass flux `rho_phi = r2 phi + (r1 - r2) F` the imbalance of the cell is

**`I = (rho_M - rho_0) V/dt + sum_f rho_phi_f = rhobar D`, `rhobar` the mean of the densities at the starts of the sub-steps.**

For `M = 1` this is `rho_0 D`, the form that ADR 1525's D2b tried on steps of two sub-steps. Its error is then `(rhobar - rho_0) D = (rho_1 - rho_0) D / 2`. The limiter plays no part, because only sums of the fluxes enter.

**What it does.** Without a force and with a uniform velocity `u` the momentum equation reads `(rho_M V/dt + sum rho_phi) u_new = rho_0 V/dt u`, so `u_new = u / (1 + rhobar D dt / (rho_0 V))`. The phase change itself is applied to the fraction after the solve, at a constant velocity: it changes the mass of the cell, and no one takes the momentum of that mass out again. Physically the mixture keeps its mass, only its volume changes; a phase change without a force must leave the velocity as it is. **Taking `I` off the diagonal gives `u_new = u`.** This is the momentum equation in advective form, `rho (u_t + u . grad u)`, the form that the fraction has already.

The diagonal stays positive: with upwind it is `rho_M V/dt + sum of outflow - I = rho_0 V/dt + sum of inflow`.

## Repair

**D1, `VofSettings::cavitation_momentum_balance`, `false` by default.** With cavitation, `I` as computed from its parts comes off the diagonal of the three momentum matrices, before relaxation. Without cavitation it does nothing: the transport is conservative there.

## Checks

New test file `crates/rcfd-fv/tests/cavitation_momentum_f1425.rs`. **E1 and E2 run first, before D1 is written**; they need no change of the solver, since the transport can be repeated from outside with its public parts.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| E1 | derivation | the last step before the change of R1 to R4 of ADR 1525 (steps 1480, 1485, 1480, 1470), the transport repeated as `M` calls of one sub-step: largest difference of `I` and `rhobar D` over all cells, over the largest `rhobar D` | `<= 1e-9` | acceptance | 1e-13 | 1e4 | code verification |
| E2 | the miss explained | the same steps with `rho_0` in place of `rhobar`: the four values of D2b (1.567e-2, 6.086e-2, 1.765e-2, 1.756e-2) | repeated to 1 %; `M = 2` in each | ADR 1525, hosted run 51662212977; main has moved since, the digests were equal | equal to four digits | 10 | code verification |
| K1 | uniform flow | a duct of 20 x 4 cells, periodic in y, flow 1 m/s in x, one column of cavity cells (10 % vapour) that the outlet pressure closes; velocity 1 m/s in y everywhere at the start and at the inlet. Nothing acts in y, so `u_y` must stay 1. Largest `abs(u_y - 1)` over 20 steps of 1e-3 s, once with `M = 1`, once with at least 2 sub-steps in every step; and the vapour must fall by at least half | with D1 `<= 1e-9`; without D1 `>= 1e-3` | acceptance; without: `D dt / V` is about 5e-3 a step | 1e-14; 5e-2 | 1e5; 50 | code verification |
| K2 | defaults | digests of the wedge venturi of ADR 1493 (two steps, with and without AMG) and of 200 steps of ADR 0056's venturi, base against tip | equal | tolerance table, bit-identity | equal | exact | unchanged default output |
| K3 | N5 | ADR 0056's venturi at 5e-5 s to 0.30 s with band law, chord, flux law and liquid at the outlet, with D1: worst balance after step 10 | `<= 1e-6` | N5 of ADR 0056 | 1e-11 | 1e5 | code verification |
| R1 | unchanged | unedited: `baseline_hashes`; `--lib` of rcfd-fv; `cavitation`, `cavitating_venturi`, `cavitation_stall_f1387`, `cavitation_collapse_f1392`, `cavitation_balance_f1417`, `open_inflow_f1416`, `mixture_cavitation_tree` | 0 failed | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `git apply --check` of all mutation patches | clean | rules 7, 9 | clean | exact | code verification |

"A prescribed phase change" of the acceptance is met by the closing cavity: the pressure at the outlet sets its rate, and the y direction sees it without any force. In x the velocity cannot stay uniform, because the closing cell draws volume in.

### Better or worse (G, decides the recommendation, not the status)

Run side by side, without and with D1:

* **G1:** N5 as in K3, inlet speed as registered, +1e-9, +1e-7 and +1e-5: eight runs.
* **G2:** N5 with the other four switches off: two runs.
* **G3:** the starting states R1 to R4 of ADR 1525, 80 steps on, D1 switched on there: outlet as it was, and liquid at the outlet: sixteen runs.

D1 counts as **worse** if with it, and not without it, a run of G1 or G2 is lost, or misses N5's limit, or has wrong signs (N4'), or a run of G3 passes 35 m/s; or if in any pair the largest speed is more than 10 % higher; or if in a pair of G1 the steps above 1e-9 are more than 24 and more than twice as many. If it is worse in any of these it stays out of every recommendation, whatever it gains elsewhere.

Recorded beside them: largest vapour volume and its step, re-linearisations, time.

### Mutations

MA the imbalance is put on the diagonal in place of taken off: K1. MB the imbalance is `rho_0 D`, the form that ADR 1525 missed with: K1 with sub-steps, and only there. **MA is committed beside the test.**

## Decision rule

**done** when E1, E2, K1, K2, R1 and Q are met, the runs of K3 and G are made and reported, and both mutations are caught. K3 missed: **done** as well, with the miss named and no recommendation, because the acceptance asks for the run and not for its result. **partial** if E1 or K1 is missed. A differing bit in K2 stops the change.

## Not covered

The thermal phase change (`mass_transfer`) and a prescribed `volume_source`, whose transport is another; energy; the conservation of momentum over the whole domain, which the advective form does not give cell by cell; other cavitation numbers, meshes and 3-D cases; the change of a default (F-1426).

## Amendment 1: the rules and a place (2026-12-25, before any code and any run)

The rules in force are **version 8** of `docs/process/agent-rules.md`, not version 7 as the head and the brief say; I read it before any code. Nothing in the design or the checks changes by it. The acceptance's reference to H2 and A4 (ADR 1525, section "What was read, and what it suggests" for H2, table of arms for A4) and the four values of D2b (ADR 1525, addendum 2, table of results) have these places.

Named again in the form the report reads: the momentum imbalance (ADR 1525, table D1, arm A4).

## Record of E1 and E2 (2026-12-25, hosted run 51732344928, before D1 is written)

| Start | Sub-steps | E1: `rhobar D`, limit 1e-9 | E2: `rho_0 D` | D2b of ADR 1525 |
| --- | --- | --- | --- | --- |
| R1 | 2 | 2.3e-15 | 1.5673e-2 | 1.567e-2 |
| R2 | 2 | 4.6e-15 | 6.0858e-2 | 6.086e-2 |
| R3 | 2 | 2.5e-15 | 1.7646e-2 | 1.765e-2 |
| R4 | 2 | 3.9e-15 | 1.7560e-2 | 1.756e-2 |

**E1 and E2 are met. The miss of ADR 1525 is explained:** its formula took the density at the start of the step, and each of the four steps had two sub-steps. With the mean over the starts of the sub-steps the imbalance is exact to rounding.

## Amendment 2: another set-up for K1 (2026-12-25, before its code and its run)

K1 made no step in hosted run 51734069465: the VOF solver does not support periodic patches, and says so when it is built. The two mutations failed for the same reason, which proves nothing. The limits stay.

**K1 now:** a duct of 20 x 1 x 1 cells of 0.05 m, flow 1 m/s in x, symmetry planes in y, and a uniform velocity of 1 m/s in **z** that enters through `zmin` and leaves through `zmax`, both with the fixed velocity (1, 0, 1). The 19th cell holds 10 % vapour at `p_sat`, the other cells are liquid at `p_sat + 1e4 Pa`, the outlet lies at `p_sat + 2e4 Pa`. In z the two faces of a cell balance: the same volume, the fraction of the cell itself on both, no pressure difference, no shear. So `u_z` must stay 1. 20 steps of 1e-3 s; once with the solver's own limit on the sub-steps, which gives one, once with a limit of 0.005 on their Courant number, which gives several. As before: with D1 `<= 1e-9`, without it `>= 1e-3`, at most half of the vapour left. MA and MB are run again on it.

The first set-up is in commit 8b0492c3f and is not kept as an ignored test: it cannot make a step.

## Addendum 1: results (2026-12-25)

Hosted runs: 51732344928 (E1, E2), 51734069465 (G, K2, K3, R1, `docs_site`), 51738519674 (K1, mutations). Run 51734034132 was cancelled by me before it gave a result, because its workflow named `docs_site` in the wrong crate.

| Id | Measured | Limit | Met |
| --- | --- | --- | --- |
| E1 | 2.3e-15 to 4.6e-15 | 1e-9 | yes |
| E2 | the four values of D2b to three digits, two sub-steps in each | 1 % | yes |
| K1 | change of `u_z`: without D1 9.998e-2 (one sub-step) and 1.000e-1 (several); with D1 2.2e-15 in both; 7.8 % of the vapour left | `>= 1e-3`; `<= 1e-9`; `<= 50 %` | yes |
| K2 | eight digests equal, b9fa0f9fc and tip | equal | yes |
| K3 | worst balance of N5 1.027e-11, step 228 | 1e-6 | yes |
| R1 | library tests 123, the six named files, `mixture_cavitation_tree`, `baseline_hashes`: 0 failed; `docs_site` 2 passed | 0 failed | yes |
| MA | K1: 2.1e-1 with the switch | caught | yes |
| MB | K1: 3.1e-5 with sub-steps, 2.2e-15 without | caught, with sub-steps only | yes |

**The error without the switch is as large as the vapour that goes:** a cell that loses its 10 % vapour changes a velocity on which nothing acts by 10 %.

### G: better or worse

| Run | Lost | Largest speed, m/s | Worst balance | Steps above 1e-9 | Wrong signs | Most vapour, m^3, at step | Re-linearisations |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G1, inlet as registered, without | no | 20.46 | 1.157e-11 | 4 | 0 | 7.608e-7, 1166 | 147195 |
| with D1 | no | 15.84 | 1.027e-11 | 3 | 0 | 6.283e-7, 1073 | 120694 |
| G1, +1e-9, without | no | 20.29 | 1.052e-11 | 4 | 0 | 7.608e-7, 1166 | 146560 |
| with D1 | no | 15.84 | 1.027e-11 | 3 | 0 | 6.283e-7, 1073 | 120696 |
| G1, +1e-7, without | no | 20.49 | 9.677e-12 | 6 | 0 | 7.607e-7, 1166 | 141886 |
| with D1 | no | 15.84 | 1.026e-11 | 3 | 0 | 6.283e-7, 1073 | 120641 |
| G1, +1e-5, without | no | 22.93 | 9.473e-12 | 12 | 0 | 7.604e-7, 1167 | 150233 |
| with D1 | no | 15.91 | 1.020e-11 | 2 | 0 | 6.283e-7, 1073 | 121043 |
| G2, other switches off, without | no | 21.68 | 4.888e-6 | 1541 | 19 | 7.608e-7, 1167 | 341825 |
| **with D1** | no | 15.87 | **1.934e-5** | 1074 | 4 | 6.283e-7, 1073 | 245320 |

| G3, largest speed in 80 steps, m/s | R1 | R2 | R3 | R4 |
| --- | --- | --- | --- | --- |
| outlet as it was, without | 12490 | 16770 | 80220 | 96.0 |
| with D1 | 54.7 | 59.4 | 51.8 | 23.8 |
| liquid at the outlet, without | 20.4 | 25.2 | 22.4 | 22.7 |
| with D1 | 20.2 | 22.0 | 20.4 | 23.3 |

By the registered rule D1 is worse in no pair. **That rule was too soft in one place:** it counts a balance only when a run newly misses N5's limit. In G2, where the other switches are off, N5 is missed without D1 and is missed by four times more with it. So with the defaults otherwise, D1 makes N5's own number worse, although steps above 1e-9, wrong signs and speed all fall. The cause of that number was not looked for.

**What D1 changes most is the solution:** the largest vapour volume falls by 17 % and comes 93 steps earlier, the largest speed by a quarter. A relative change of 1e-9 or 1e-7 in the inlet speed no longer shows in the largest speed. Which cavity is nearer to a measured one is not known; there is no measurement of this case. K1 says only that the equation is now consistent.

**No recommendation to switch it on.** Alone it worsens N5's number. With the other four switches it is better or equal in every quantity that G compares by its rule; the item on the defaults (F-1426) should run it as an arm of its own before anybody decides.

**Decision by the rule: done.** E1, E2, K1, K2, R1 and Q are met, K3 and G are made and reported, both mutations are caught. Deviation: the first set-up of K1 could not make a step (amendment 2). Size, actual: done; 0; 0; 0; as registered.

Not proven: other cavitation numbers and meshes, 3-D cases, agreement with a measurement, the balance over a whole domain.

### For the lead: roadmap entries

Proposed status: done. The same entries are in `docs/roadmap/proposals/1542-F-1425.json`.

> ADR 1542, 2026-12-25, done: with cavitation the momentum equation carried a mass imbalance, the mean density at the starts of the sub-steps times div phi; the derivation holds to 5e-15 and explains the 1.6 to 6.1 % that ADR 1525 missed, which took the density at the start of the step. A cell that lost 10 % vapour changed a velocity on which nothing acts by 10 %; with the opt-in VofSettings::cavitation_momentum_balance by 2e-15. The defaults keep their bits. With the switches of ADRs 1493, 1498, 1525 and 1526 N5 of ADR 0056 stays at 1.0e-11, the largest speed falls from 20.5 to 15.8 m/s and the largest vapour volume by 17 %; no starting state of ADR 1525 gets worse. With those switches off N5's balance gets worse, 1.9e-5 against 4.9e-6, so the switch is not recommended alone.
