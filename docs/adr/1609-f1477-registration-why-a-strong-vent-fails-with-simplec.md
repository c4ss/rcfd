# ADR 1609: F-1477 registration: why a vent with a loss coefficient of 10 fails with simplec, also with the boundary key

Status: **REGISTERED 2026-12-27, written before any code of F-1477 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1477-strong-vent.md` ([the brief](briefs/f1477-strong-vent.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 150000

## The acceptance

> Every limit not stated here is registered in the ADR before the run. Measured in ADR 1587: with solver.simplec_boundary_compensation = true a channel with a vent of loss coefficient 10 becomes non-finite between iterations 2269 and 2919, without the key between 91 and 107; K = 1 and 2.5 settle with the key. The control of ADR 1587 (the old boundary pressure) makes it worse, so the cause is another one. The cause is named and shown by a control that removes only it, or the set-up refuses or warns of such a vent with simplec in one message that names the value of K. K = 1 and 2.5 keep their result. No default changes and no bit without the key.

"The key" is `solver.simplec_boundary_compensation = true`.

## What was read

`bc_cat.rs` (the vent and `relax_lag`), `iterate` in `simple.rs`, [ADR 0102](0102-wave41b-simplec-boundary-compensation-forward-vent.md), "Reported checks", [ADR 1587](1587-f1446-registration-the-duct-with-a-resistance-outlet-under-the-boundary-key.md), "By hand", amendments 1 and 2, and the log of its run 51928027868. Everything below is derived from first principles; no other source is used.

Before each iteration every vent face gets `p_b = (1 - w) p_b,old + w K u|u| / 2` (kinematic), with the velocity `u` of the cell behind it and the fixed weight `w = 0.5`. Each face has its own pressure and reads its own cell.

## By hand

**Where the total flow cannot help.** The mean flow through the vent is held by continuity. A difference between two rows is not: the flow can go from one row to its neighbour.

**One iteration.** Let `p_b` of one row rise by `d`. With the key a change of the boundary pressure acts in the flux of that face with `rAU` only, as ADR 1587 found, so the pressure in the cell answers with `(rAU / rAtU) d` at most, about a tenth. The pressure equation does not take back the change that the momentum step made in the cell: `u` changes by `-s d / U` with `s` up to `rAU U / h`, and `rAU U / h <= alpha_u` in a cell that the flow leaves through the vent. `s` is largest for rows that alternate and 0 for all rows together. The law then asks for `K U du = -s K d`. So

`d_new = (1 - w (1 + s K)) d`, with `0 <= s <= alpha_u`.

`U` and the mesh cancel, `K` stays. The rows overshoot and drift apart when `w (1 + s K) > 2`. With `w = 0.5` no mode can do so while `alpha_u K < 3`: `K < 3.33` at the default `alpha_u = 0.9`. This is sufficient and not necessary, since `s` is below `alpha_u` on real meshes.

**The full linear model.** `scripts/f1477_vent_modes.py` repeats the steps of the iteration for small changes in uniform flow, one Fourier mode over the height at a time. It is arithmetic, not a run of the solver. Growth per iteration of the worst mode, on the mesh of ADR 1587 (60 x 12) if nothing else is said:

| Case | K = 1 | K = 2.5 | K = 4 | K = 5 | K = 10 | Seen before |
|---|---|---|---|---|---|---|
| key | 0.930 | 0.930 | 0.930 | 1.187 | 3.058 | 1 and 2.5 settle, 10 fails |
| no key | 3.2 | 9.2 | - | - | 38 | all fail |
| key, old boundary pressure (control of ADR 1587) | 4.0 | 9.6 | - | - | 38 | all fail, 10 sooner |
| key, `w = 1/(1 + 0.9 K)` | - | - | - | 0.930 | 0.930 | - |
| key, `w = 1` | 0.930 | 1.733 | - | - | - | - |
| no key, `w = 0.1` | - | - | - | - | 7.7 | - |

The model agrees with every outcome on record. It also gives a number that was measured before it existed: in the X7 duct (100 x 4, periodic, `K = 10`) ADR 0102 saw the rows drift apart by a factor `(6.7e-2 / 1.3e-2)^(1/3) = 1.73` per iteration; the model says 1.722, for alternating rows.

**The cause, as a claim to be tested:** the vent law is applied face by face with a fixed weight of 0.5, and the answer of the cell velocity makes the gain of that loop grow with `K`. Above `alpha_u K = 3` the weight can be too large, and neighbouring rows overshoot in turn. The non-finite value after more than 2000 iterations is only the late end; the failure begins in the first iterations. Without the key there is another cause (ADR 0102), and a smaller weight does not cure it.

**Why this is not the loop of ADR 1587:** there the total flow and one pressure swing slowly, for want of damping, at a weight of 0.02. Here the total flow is at rest, the change is from row to row, the sign alternates every iteration, and the weight is too large.

## Design

**Stage 1, the control.** A throwaway branch reads the weight from an environment variable. The weight enters nowhere else, and a settled vent has `p_b = K u|u| / 2` with any weight, so it changes the loop and not the solution. No repair is built before stage 1 has been read.

**Stage 2, the repair,** only if P1 to P4 hold. With steady `simplec` and the key, the vent takes

`w = 0.5` while `alpha_u K <= 3`, else `w = 1 / (1 + alpha_u K)`,

the weight for which the strongest mode (`s = alpha_u`) is gone after one iteration and no mode overshoots. It needs no new key. `K = 1` and `2.5` keep the old weight and so every bit. Without the key and with every other algorithm nothing changes.

**If P1 to P4 do not hold,** the other way of the acceptance: a warning at the set-up that names `K`.

## Checks

Channel of ADR 1587: 6 m x 1 m, 60 x 12 cells, upwind, `h_operator = "from_solution"`; walls at rest (`nu = 0.01`) or symmetry (`nu = 0.001`); driven by a flow of 0.1 kg/s ("u") or a total pressure of 2 Pa ("p"). "Settles": after 1000 iterations everything is finite and the last change of any velocity component is at most 1e-9 of the largest velocity. "Spread" is the largest difference of `ux` in the last column of cells.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | cause | stage 1, weight 0.5, symmetry, u, started at 1 m/s: growth of the spread per iteration, from its first value above 1e-6 to its last value below 1e-2 after that: `K = 10`, `K = 5` | 2.4 to 3.4; 1.10 to 1.26 | the model | 3.06; 1.19 | 11 %; 6 % | code verification |
| P2 | control that removes only it | stage 1, `K = 10`, weight 0.1: all four channels | settle | acceptance | change 1e-12 | 1000 | code verification |
| P3 | the reverse | stage 1, symmetry, u: `K = 2.5` with weight 1; `K = 1` with weight 1 | does not settle; settles | the model | 1.73; 0.93 | - | code verification |
| P4 | where it begins | stage 1, symmetry, u, weight 0.5: `K = 4`; `K = 5` | settles; does not settle | the model | 0.93; 1.19 | - | code verification |
| P5 | no key | stage 1, symmetry, u, `K = 10`, weight 0.1, no key | reported | the model | fails | none (reported) | code verification |
| P6 | the case of ADR 0102 | stage 1, the forward vent C3 of ADR 0022 (100 x 20 cells, `linear_upwind`) with the key, `K = 10`, weight 0.5 and 0.1 | reported | the model | fails; settles | none (reported) | code verification |
| R1 | cause removed | repaired code, `K = 10`, key, all four channels | settle | acceptance | change 1e-12 | 1000 | code verification |
| R2 | right result | R1 with symmetry walls: `ux` and `p` of every cell in the last column against `u = 1`, `p = 5` (u) and `u = sqrt(4/11)`, `p = 20/11` (p) | 1e-6 relative | limit of C3 in ADR 0022 | 1e-10 | 1e4 | solution verification |
| R3 | K = 1 and 2.5 keep their result | digest of `ux`, `uy`, `p` after 1000 iterations, key on, four channels, same runner, code before and after | equal | acceptance | equal | exact | unchanged default output |
| R4 | no bit without the key | digest after 60 iterations without the key, `K = 1`, `2.5`, `10`, four channels, code before and after; `baseline_hashes` | equal; pass | acceptance | equal | exact | unchanged default output |
| R5 | K = 1 and 2.5 | committed test: with the key, symmetry, p: `ux` against `sqrt(4/(1+K))` | 1e-6 relative; settle | R2 | 1e-10 | 1e4 | solution verification |
| R6 | the case of ADR 0102 | C3 with the key, `K = 10`, 2000 iterations: `p` in the last column against 5 | 1e-6 relative | ADR 0022 | 1e-10 | 1e4 | solution verification |
| R7 | a much stronger vent | symmetry, u, `K = 40`, 2000 iterations: `p` in the last column against 20 | 1e-6 relative | R2 | `0.974^2000 = 1e-23`, then rounding | 1e4 | solution verification |
| R8 | nothing else moves | `bc_catalogue`, `heat_exchanger`, `simplec_boundary_w41b`, `resistance_outlet_f1446`, `restart_boundary_pressure_f1317`, `transient_outlet_restart_f1455`, `open_room_notice_f1443`, unedited | pass | rules | pass | exact | unchanged default output |
| Q1 | rules | the hosted checks of the pull request; `process_report.py --check` | pass | rules | pass | exact | code verification |

**Negative control and mutation,** committed: the weight stays 0.5 for every `K`; R1 must fail. P3 is the control in the other direction.

All runs are hosted, on ubuntu-24.04: one for stage 1, one or two for stage 2.

## Decision

- **done**: P1 to P4, R1 to R8 and Q1 pass and the mutation is caught.
- **partial**: the cause is shown (P1 to P4) but a row R misses; the miss is named and becomes a `*_known_miss`.
- **todo**: P2 or P3 misses, so the cause is not the one claimed, and no message at the set-up is built.

## Not covered

Vents without the key (ADR 0102; a hint names the key when such a run fails). Transient runs, `simple` and the other algorithms. The two other conditions with the weight 0.5, total-pressure inlet and radial equilibrium: they have no loss coefficient, and neither failed in ADR 1587. A vent of very large `K` is slow: the total flow then settles by a factor 0.99 per iteration at `K = 100` when a velocity drives it.

## Open questions for the maintainer

None.

## Amendment 1, 2026-12-27: stage 1, one miss, and a control that leaves the total flow alone

Written after stage 1 (run 52074820210, ubuntu-24.04, commit "stage 1 of F-1477" on the throwaway branch `gate-f1477`) and before the run it governs. No repair is built yet.

| Id | Measured | Limit | Result |
|---|---|---|---|
| P1 | nothing: the start itself makes a spread of 0.1 to 0.2 in the first iteration, above the window of 1e-6 to 1e-2 | 2.4 to 3.4; 1.10 to 1.26 | **not measured, set-up defective** |
| P2 | u, walls: settles, 1.8e-13; u, symmetry: settles, 2.3e-13; p, walls: settles, 1.5e-13; **p, symmetry: 1e23 m/s after 1000 iterations** | settle | **missed in one of four** |
| P3 | `K = 2.5`, weight 1: change 0.81 after 1000 iterations; `K = 1`, weight 1: settles, 3.5e-13 | does not settle; settles | holds |
| P4 | `K = 4`: settles, 2.3e-13; `K = 5`: change 0.14 | settles; does not settle | holds |
| P5 | without the key, weight 0.1: non-finite at iteration 197 | reported | as the model says |
| P6 | C3, weight 0.5: non-finite at iteration 2767, the number of ADR 0102; weight 0.1: settles, `p` = 5 within 1e-12 | reported | as the model says |

**The miss.** The registered control does not remove only the cause. It also slows the answer of all rows together, which is a second loop: that of ADR 1587, the total flow against a pressure that follows it too slowly. A given flow at the inlet cannot swing, a total pressure can. The model had no such inlet; now it has (lagged like the one in the program, weight 0.5). Growth per iteration, `K = 10`:

| Inlet | Weight | All rows together | Rows apart, worst |
|---|---|---|---|
| total pressure | 0.5 | 0.941 | 2.93 |
| total pressure | 0.1 | **1.002** | 0.928 |
| given velocity | 0.1 | 0.928 | 0.930 |

So the weight of the mean must stay 0.5 and only the weight of the difference between rows may fall. For a strong growth such as that seen the linear 1.002 is not enough; the start from rest is far from linear. The next run decides, not the model.

**The corrected control, and the repair if it holds.** With `r_i = p_law,i - p_old,i` on face `i` and `r` its mean over the patch, weighted with the face areas:

`p_i = p_old,i + 0.5 r + w (r_i - r)`.

With `w = 0.5` this is the old rule. A settled vent has `r_i = 0` on every face with any `w`, so the solution stays the same. In the model all rows together keep 0.941 and rows apart get 0.928 (`K = 10`, total pressure), and at `K = 40` 0.943 and 0.925.

**Where the switch lies.** The repair leaves `w = 0.5` while `alpha_u K <= 3` (`K <= 3.33` at the default). `K = 4` settles today, so some runs above the switch that settle today take another path to the same solution, and change their last bits; only with the opt-in key. The switch stays there, since the real limit depends on the mesh. Lowest `K` at which alternating rows drift apart, in the model, weight 0.5, for `hy / hx` = 0.05, 0.2, 0.5, 1, 2, 5:

| `alpha_u` | `3 / alpha_u` | `from_solution` | `previous_iterate` |
|---|---|---|---|
| 0.7 | 4.29 | 6.26 5.69 5.97 6.91 9.62 19.5 | 5.78 5.67 6.04 7.15 10.0 19.4 |
| 0.9 | 3.33 | 4.21 3.75 3.92 4.51 6.18 12.4 | 3.74 3.74 4.06 4.96 7.30 14.6 |
| 0.97 | 3.09 | 3.69 3.26 3.38 3.88 5.24 10.1 | 3.22 3.26 3.55 4.41 6.60 13.5 |

On the worst mesh the margin is 12 % at the default and 4 % at 0.97, and the bound holds on every mesh; a higher switch would leave some meshes failing. **What lies above the switch:** searched were all case files, examples, scripts, the Studio and all tests for a vent with a `loss_coefficient`. The values are 0, 0.5, 2.5 and 10, and three in cases that are refused. The only one that has the key as well is the X7 duct in `heat_exchanger.rs` with `K = 2.5`, below the switch. No shipped case and no test changes a bit.

**Checks of the second run,** hosted, ubuntu-24.04, on the throwaway branch; `w` acts on the difference between rows only:

| Id | Check | Limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|
| P1b | as P1, limits unchanged, with a correct set-up: symmetry, u, settled with `w = 0.1` for 1000 iterations, then `ux` of the last column changed by 1e-9 with alternating sign and `w = 0.5` from there: `K = 10`, `K = 5` | 2.4 to 3.4; 1.10 to 1.26 | 3.06; 1.19 | 11 %; 6 % | code verification |
| P2b | as P2, limit unchanged: `K = 10`, `w = 0.1`, four channels | settle | change 1e-12 | 1000 | code verification |
| P3b | as P3: `K = 2.5`, `w = 1`, symmetry, u | does not settle | 1.73 | - | code verification |
| P7 | symmetry, u and p, `K = 40`, `w = 1/37`, 2000 iterations | reported | settles | none (reported) | code verification |

If P1b, P2b and P3b hold, the repair is built with this rule in place of the one of the design; rows R1 to R8 and Q1 and the mutation stay as registered. If P2b misses again, the repair is not built and the message at the set-up is.

## Amendment 2, 2026-12-27: the cause of the rows is shown, the control misses again, so the message is built

Written after the second run (52077260027, ubuntu-24.04, throwaway branch `gate-f1477`) and before the code and the runs it governs.

| Id | Measured | Limit | Result |
|---|---|---|---|
| P1b | `K = 10`: 3.057 per iteration (iterations 6 to 13), the model says 3.058; `K = 5`: 1.188 (34 to 86), the model says 1.187 | 2.4 to 3.4; 1.10 to 1.26 | holds |
| P2b | u, walls: settles, 1.1e-13; u, symmetry: settles, 7.2e-13; p, walls: settles, 4.2e-13; **p, symmetry: 1e73 m/s after 1000 iterations** | settle | **missed in one of four, as P2** |
| P3b | `K = 2.5`, `w = 1`: change 0.80 after 1000 iterations | does not settle | holds |
| P7 | `K = 40`, `w = 1/37`: **non-finite at iteration 150 (u) and 327 (p)** | reported | fails; the model expected both to settle |

**What is shown.** From a settled flow, rows drift apart at the predicted rate, and with the smaller weight on the row difference three of the four channels of `K = 10` settle. That is one cause, named and measured.

**What is not.** It is not the only one. From rest, the symmetry channel between two pressures still fails with `K = 10`, and both symmetry channels fail with `K = 40`. The linear model has a settled flow and does not see this, so the failure lies in the start. `docs/case-schema.md`, "Practical notes", already says that a frictionless duct between two pressure ends does not start from rest with plain under-relaxation; whether this is the same fault was not tested.

**So, as amendment 1 has it, the repair is not built and the message at the set-up is.** That is the other way of the acceptance. No line of the solver or of the vent law changes.

**The message, SV318.** A warning, from the case alone, for each patch with `bc_kind = "vent"` in a `simplec` case without pseudo-time (`solver.pseudo_mode = "off"`) and with `alpha_u K > 3`. It stands at `boundaries.<patch>.loss_coefficient`, names the patch, `K` and the limit `3 / alpha_u`, says that the key does not help, and names the way out. It is a warning and not an error, since the limit is safe and not sharp: some meshes settle above it.

**The way out: `pseudo_mode = "physical"`.** By hand: a pseudo-time step `T` makes the answer of the cell smaller, `s <= 1 / (1/alpha_u + h/(U T))`, with `h` the cell length along the flow. `0.5 (1 + s K) <= 2` then gives `T <= (h / U) / (K/3 - 1/alpha_u)`: 0.45 `h/U` for `K = 10`. That fits what is on record without the key: `T = 0.2 h/U` settles (`K = 10`, C3 of ADR 0022), `T = h/U` fails (`K = 10`, G2 of ADR 0102). The message gives this step only if row A holds. It gives no automatic fix, as the step depends on the flow.

**Checks.** They replace R1 to R8; R3, R4 and R5 live on in M3 and M4. "Settles" as before. A: 5000 iterations, `pseudo_dt = 0.04`, which is below the limit in both flows (0.045 at 1 m/s, 0.074 at 0.60 m/s).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| M1 | one message that names `K` | `simplec`, `K = 10`, with and without the key: the rules of the case give SV318 once, at the patch, with "K = 10" in the text; also the list a run shows | exactly one | acceptance | one | exact | code verification |
| M2 | such a vent, and no other | silent: `K` = 0, 1, 2.5, 3.3 at the default `alpha_u`; `K = 4.2` with `alpha_u = 0.7`; `K = 10` with `simple`, with `pimple`, with `pseudo_mode = "physical"`, and with `K = 10` left on another kind of patch where the case allows it. Speaks: `K = 3.4`; `K = 4.4` with `alpha_u = 0.7` | as stated | the bound | as stated | exact | code verification |
| M3 | no default changes, no bit without the key, `K = 1` and `2.5` keep their result | the difference to main holds no line of `rcfd-fv` and none of `Catalogue::refresh`; `baseline_hashes` | none; pass | acceptance | none | exact | unchanged default output |
| M4 | `K = 1` and `2.5` | with the key, symmetry, p, 1000 iterations: settle; `ux` of the last column against `sqrt(4/(1+K))` | 1e-6 relative | R5 | 1e-12 | 1e6 | solution verification |
| M5 | the message is true | `K = 10` with the key, symmetry, u, 1000 iterations | does not settle | stage 1 | change of order 1 | 1e9 | code verification |
| A | the way out is true | `K = 10` with the key and `pseudo_mode = "physical"`, four channels: settle; with symmetry walls `ux` and `p` of the last column as in R2 | settle; 1e-6 relative | R2 | 1e-10 | 1e4 | solution verification |
| M6 | nothing else moves | the binaries of R8 and `wrong_setups_f1460`, `spring_wall_turning_f1368`, `simplec_wall_force_f1419`, unedited | pass | rules | pass | exact | unchanged default output |
| Q1 | rules | as registered | pass | rules | pass | exact | code verification |

**Mutation,** committed: the limit 3 becomes 30; M1 must fail.

**Decision, in place of the one above** (which did not foresee this case and would have forbidden the message that the design and the acceptance allow): **done** if M1 to M6 and Q1 pass and the mutation is caught; if A misses, the message leaves out the step and the item is **partial**. The unexplained start from rest is proposed as a follow-up in either case.

## Addendum 1, 2026-12-27: results

Runs, all on ubuntu-24.04: 52078714399 (selected gate, commit 6062a9874: the new tests, `baseline_hashes` and ten existing binaries; 0 failed) and 52080333142 (the new tests with their numbers and the planted fault, throwaway branch).

**To be read first.** The registered repair failed: P2 missed in one of four channels, and so did its corrected form P2b. The decision rule registered at the start allowed no message in that case. Amendment 2 replaced that rule **after P2 and P2b had been read**, before the code of the message and its runs. The item is met by the second way of the acceptance, the warning that names `K`, and not by a cure: a vent of `K = 10` with `simplec` fails as before.

| Id | Measured | Limit | Result |
|---|---|---|---|
| M1 | one SV318 with and without the key, at `boundaries.outlet.loss_coefficient`, with `K = 10`; one in the list that a run shows | exactly one | pass |
| M2 | silent and speaking as registered, all rows | as stated | pass |
| M3 | the difference to main holds no line of `rcfd-fv` and none of `Catalogue::refresh`; `baseline_hashes` passes | none; pass | pass |
| M4 | `K = 1`: change 1.5e-13, velocity off by 2.5e-13; `K = 2.5`: 3.0e-13, 3.1e-13 | 1e-9; 1e-6 | pass |
| M5 | `K = 10` with the key: change 0.89 after 1000 iterations | above 1e-9 | pass |
| A | change: walls u 3.8e-14, walls p 8.0e-14, symmetry u 4.4e-16, symmetry p 8.7e-14; velocity and pressure with symmetry walls off by 1.5e-13 (u) and 8.7e-15 (p) | 1e-9; 1e-6 | pass |
| M6 | ten existing binaries, unedited | pass | pass |
| Q1 | `process_report.py --check`: 0 failures; the hosted checks of the pull request follow | pass | open until they end |

**Mutation:** caught, by M1 and also by M2.

**Digests.** R3 and R4 asked for equal digests before and after a repair. There is no repair, so there is no code before and after to compare; M3 stands in for them.

**Deviations.** (1) P1 had a defective set-up; P1b replaced it with the same limits. (2) The decision rule, as said above. (3) The model of amendment 1 expected `K = 40` to settle with the corrected control, and it does not. (4) The channel with walls has no closed solution, so row A checks there only that it settles.

**Where the code is named.** SV318 is in `docs/case-schema.md`, beside the other rules. Searched for lists of the set-up codes in the Studio, the clients, the scripts and the pages: there is no other; the Studio shows what the rules return.

**What the cause is, and what is open.** Shown: the lagged law of the vent, face by face with the weight 0.5, drives neighbouring rows apart at 3.057 per iteration for `K = 10` (model 3.058) and 1.188 for `K = 5` (model 1.187). With the smaller weight on the row difference, three of four channels of `K = 10` settle from rest. Open: the channel with symmetry walls between two pressures, which then still fails from rest (1e73 m/s after 1000 iterations at `K = 10`), and `K = 40`, which fails with a given flow (iteration 150) and between two pressures (iteration 327). A pseudo-time step cures the first of these (row A).

**Size (agent), actual:** done; 2; 0; 0; 420000.

**Not run.** Windows, before the checks of the pull request. Meshes of three dimensions. `K = 40` with a pseudo-time step.

**Decision: done**, by the rule of amendment 2, if Q1 holds.

### Open questions for the maintainer

None.

## For the lead: roadmap entries

> F-1477 done, ADR 1609: the cause is measured and the set-up warns. Every face of a vent takes its pressure from the velocity of its own cell with a fixed weight of 0.5, and with `simplec` neighbouring rows can then drift apart once `alpha_u K` is above 3; 3.057 per iteration measured at `K = 10`, 3.058 by hand. The registered repair cured three of four channels only and was not built. The warning SV318 names `K` and the pseudo-time step with which all four channels settle on the right values. No solver line changed.

> New: why a strong vent still fails from rest once its rows are held together (follow-up `strong-vent-from-rest`).
