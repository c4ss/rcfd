# ADR 1619: F-1490 registration: omega and k do not fall below zero from the old levels of bdf2

Status: **REGISTERED 2026-12-27, written before any library code of F-1490 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1490-sst-bdf2-below-zero.md` ([the brief](briefs/f1490-sst-bdf2-below-zero.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 142537

## The acceptance

The proposal `docs/roadmap/proposals/1616-F-1488.json`, follow-up `sst-bdf2-omega-below-zero`:

> (1) The cause: a control that changes only the old levels of bdf2 in the equation of omega, and one that does it in that of k, each on the eight rows: named by which omega stays at or above zero in every sweep. The known control N2 of ADR 1614 (no old level brings a cell below zero) is one of them. (2) The repair, opt-in, with a published source: a second-order time term for k and omega that falls back to implicit Euler in a cell where the old levels would give a negative right side; bdf2_bounded (ADR 0016), which [mesh.sliding] refuses today, is the first candidate. With it and the bounded wall production all sixteen refined rows and the four bases stay at or below 2 Q in every sweep to t = 3.106, and no cell goes below zero before it is clipped. (3) The order in time: on a smooth case without a cell in the fallback the observed order of k and omega is at least 1.8 over three steps, and the bits are those of bdf2. (4) How many cells fall back is reported per run. Restart gives the bits of the uninterrupted run, on a sliding and on a resting mesh. A planted fault is caught. Without the key every bit stays, and no recorded baseline moves. At most 4 job hours.

The lead adds: the cause before the repair; the smallest repair; if the cause needs a changed default or an existing test changed, stop and report.

## What was read

[ADR 1616](1616-f1488-registration-sst-wall-omega-production-bounded.md), addendum 1, and [ADR 1614](1614-f1486-registration-why-omega-runs-away-with-upwind.md), whose words are used here: a row, a base, `Q`, "cured", "reduced", "runs away", N2, N4. `KOmegaSst::update` and `begin_step` in `sst.rs`, `old_volumes` and `solve_paired` in `sst/moving.rs`, `add_ddt` and `bounded_theta` in `ddt.rs`.

## By hand

**Where a value below zero can come from.** With `upwind` and no gradient the matrix of k and that of omega have a positive diagonal and no positive entry beside it. Every source on the right side is at or above zero: production, the positive part of the cross diffusion, the wall value. The destruction and the negative cross diffusion are on the diagonal. So the exact solution is at or above zero unless the old levels are not. With equal steps they give `(2 q_1 - q_0 / 2) / dt`, which is below zero when `q` fell to less than a quarter in the last step. The mesh of these cases turns rigidly, so the terms of the changed volumes vanish. What is left is the error of the linear solve, whose tolerance is relative to the whole field.

So "omega falls below zero" has two possible causes only, the old levels of omega itself and the linear solve. Old levels of k cannot do it in the same sweep. **"The run runs away" is another question.** k at its limit of 1e-12, or an omega that is small and positive, can still start one, and there the old levels of k may count.

**A first candidate that does not hold by this argument.** `bdf2_bounded` takes the weight of `bdf2` from the ratio of the last two slopes, cut to 0 and 1. For omega = 900, 783, 136 the ratio is 5.5, the weight 1, and the sum is `2 x 136 - 783 / 2 = -120`. It falls back when a fall begins and not when it gets steeper. ADR 0016 calls it project-defined, without a published source.

**What is expected.** Omega: no value below zero with F on omega alone, but for the error of the linear solve. The run: cured in most of the eight rows with F on omega, in all with F on both.

## Design: one control run

A throwaway branch, not merged. Cases, switches and prints are those of ADR 1616, with `turbulence.wall_omega_production = "bounded"` in every row unless it says "without". New is a switch on the time term of each of the two equations, and nothing else of the step:

| Id | What it does in a cell |
| --- | --- |
| F | implicit Euler where the old levels sum below zero, `bdf2` elsewhere |
| E | implicit Euler everywhere |
| C | the sum of the old levels is cut at zero, the diagonal stays (N2 of ADR 1614) |
| B | `bdf2_bounded` |

`wF` is F on omega, `kF` on k. N4 solves both equations to 1e-12. T is the whole run, flow too, with `euler`.

| Rows | Controls |
| --- | --- |
| the eight rows of ADR 1616 that are not cured | none, `wF`, `kF`, `wF kF`, `wC`, `kC`, `wE`, `kE`, `wE kE`, `wB kB`, N4, T, `wF kF` N4, `wF` N4 |
| the eight refined rows that are cured, and the four bases | none, `wF`, `kF`, `wF kF`, `wF kF` N4, `wF` N4 |
| the four bases without the bounded production | `wF`, `wF kF` |

Each sweep prints the largest omega over `Q`, the lowest value of k and omega before the cut, its cell and old levels, and in how many cells the control acts.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A0 | the rows | the eight rows without a control | the verdicts of ADR 1616, addendum 1 | ADR 1616 | the same | exact | code verification |
| A1 | the cause of the value below zero | `wF` and `kF` on the eight rows, both also with N4 | named "old levels of omega" if with `wF` N4 no omega is below zero in any sweep of the eight rows, and with `kF` one is in each | acceptance, by hand | so | none (named) | code verification |
| A2 | the linear solve | `wF` against `wF` N4: sweeps with an omega below zero | reported | by hand | a few without N4, none with it | none (reported) | code verification |
| A3 | the cause of the runaway | which of `wF`, `kF`, `wF kF` keeps all eight rows at or below 2 `Q` in every sweep | named | acceptance | `wF kF` | none (named) | code verification |
| A4 | the candidate `bdf2_bounded` | `wB kB` on the eight rows | reported: cured or not, below zero or not | acceptance | omega below zero in at least one row | none (reported) | code verification |
| A5 | nothing gets worse | the twelve other rows with `wF` and `wF kF` | at or below 2 `Q` | acceptance | cured | - | code verification |
| P1 | the repair, all rows | the sixteen refined rows and the four bases with the key and the bounded production | at most 2 `Q` in every sweep to t = 3.106 | acceptance | below 1 | 2 | code verification |
| P2 | the repair, the sign | P1: lowest k and omega before the cut | at or above 0 in every sweep | acceptance | above 0 | exact | code verification |
| P3 | the order in time | a smooth transient case, k and omega, three steps each half the one before, no cell in the fallback | order at least 1.8 at the finest pair; the bits of `bdf2` | acceptance | 2.0 | 0.2 | solution verification |
| P4 | the count | cells in the fallback per run | reported | acceptance | below 5 % of the cell solves | none (reported) | code verification |
| P5 | restart | stopped, saved and continued, on a sliding and on a resting mesh, with a cell in the fallback after the stop | the bits of the uninterrupted run | acceptance | equal | exact | code verification |
| P6 | the default | key left out and key at its default: bits, case hash, written case; `f286_default_bits`, `f1191_linux_flow_results`, `case_hashes_w48u`, `baseline_hashes`, `sliding_restart_f1452`, unedited | equal; pass | acceptance | equal | exact | unchanged default output |
| P7 | refusals | the key where nothing reads it | refused, and the message names the key | rule 3 | - | exact | code verification |
| P8 | a planted fault | the fallback taken out | a new test fails | acceptance | fails | - | code verification |

## How the repair is chosen, fixed before the run

1. If `wF` meets A3 and A5, the repair is F on omega alone. If only `wF kF` does, it is F on both. The acceptance speaks of both, so in the first case the ADR says that k was not needed and why.
2. If neither does, and `wE kE` or T does, F is the wrong threshold. The next control is registered in an amendment before it runs. Nothing is built.
3. If not even T cures a row, the time term is not the cause of that row's runaway. It is named by its first cell and term, and nothing is built for it.
4. If omega is below zero with `wF` N4, the argument above is wrong. That is said first and the cause is searched again.
5. If P2 fails only by the error of the linear solve, that is a miss of P2 with its size. The limit does not move.

An amendment registers the key, its name, its source and the exact cases of P3 and P5 before the library code. The default stays: a change of it, or of an existing test, is reported and not made.

## Decision rule

**done** when A0 to A5 are answered and P1 to P8 are met. **partial** when P1, P2 or P3 is missed, or a row of A3 stays without a repair. **todo** when no cause is named.

## Not covered

Steady runs; schemes of k and omega with a gradient, whose correction can bring a value below zero by itself; other models; the time term of the flow; a new default.

## Open questions for the maintainer

None yet.

## Addendum 1 (2026-12-27): the control run

Run [52147095619](https://github.com/c4ss/rcfd/actions/runs/52147095619), Linux, one job, 6.5 minutes, 192 cases, none refused. The instrumented code is on no branch that will be merged.

**In short.** The old levels of omega are the cause, of the value below zero and of the runaway on the finer meshes. The Euler step in the cells where they sum below zero (F) cures all eight rows when it is applied to omega alone. k falls below zero in the same way, and only F on k stops that.

The eight rows, all with the bounded production; the number is the largest omega over `Q`:

| Row | none | `wF` | `kF` | `wF kF` | `wB kB` |
| --- | --- | --- | --- | --- | --- |
| ring, `pimple`, x 2 | 113 | 0.46 | 1.3e10 | 0.46 | 0.46 |
| ring, `pimple`, x 4 | 1.7e7 | 0.75 | 1.3e9 | 0.75 | **610** |
| ring, `piso`, x 2 | 1.9e6 | 0.46 | 9.4e5 | 0.46 | 0.46 |
| ring, `piso`, x 4 | 8.8e4 | 0.75 | 6.2e4 | 0.75 | 0.75 |
| ring, `piso`, x 4 and / 4 | 1.4e7 | 0.43 | 6.7e5 | 0.43 | 0.43 |
| sector, `pimple`, x 4 | 1.4e10 | 0.65 | 4.9e5 | 0.65 | **354** |
| sector, `piso`, x 2 | 3.3e5 | 0.39 | 3.3e5 | 0.39 | 0.39 |
| sector, `piso`, x 4 | 1.6e5 | 0.65 | 7.6e22 | 0.65 | 0.65 |

**These rows are not blind evidence for the repair.** The rule that chose it was changed after this run (amendment 1), so the twenty rows chose it and cannot also confirm it. The blind rows are in amendment 2.

`wC`, `wE`, `wE kE` and T cure all eight as well. `kC`, `kE` and N4 cure none.

| Id | Measured | Verdict |
| --- | --- | --- |
| A0 | the verdicts and sizes of ADR 1616 | met |
| A1 | with `wF` N4 no omega below zero in any sweep; with `kF` one in each of the eight rows | the old levels of omega |
| A2 | no omega below zero with `wF` either, with or without N4 | the linear solve plays no part; I expected a few |
| A3 | `wF` and `wF kF`; `kF` in none | the old levels of omega; I expected both to be needed |
| A4 | `wB kB`: six cured, two reduced; omega below zero in three rows, k in all eight | `bdf2_bounded` is no repair |
| A5 | all twelve at most 0.43 `Q` with `wF` and with `wF kF` | met |

**k.** With `wF` alone k is still below zero before the cut in every one of the twenty rows, down to -3.1e-3, and is then set to 1e-12. With `wF kF` neither is below zero in any sweep of any row; the lowest k is 7e-11, the lowest omega 0.062.

**Without the bounded production**, on the four bases: `wF` leaves all four reduced (2.3 to 694 `Q`), `wF kF` cures all four (0.16 and 0.19). So on these meshes it is the old levels of k that take k to its limit, which starts the runaway of ADR 1614. That ADR had it as arithmetic only.

**How many cells.** With `wF kF` at most 4.0 % of the cell solves of omega and 6.2 % of those of k (ring, `piso`, x 4). I expected below 5 %.

## Amendment 1 (2026-12-27, after the control run, before any run of the checks): the repair

This text and the code were written in one sitting, so the key is registered before its checks ran, but not before the code was drafted.

**A conflict in my own rules.** Rule 1 above chooses F on omega alone, since that meets A3 and A5. P2 asks that no k is below zero before the cut either, and the run shows that F on omega alone misses it in all twenty rows. P2 is the acceptance and rule 1 is mine, so **F is built for both equations.** It is one condition applied twice, and it also takes away the start of the runaway on the base meshes.

**D1, the step.** In a `bdf2` step, for k and for omega each by its own levels, a cell where `c1 q0 - c2 q00` is below zero (`2 q0 - q00 / 2` for equal steps, with the volume of each level on a moving mesh) takes the older level from the line through the other two. That is `q1 - q0`, the implicit Euler step. On cells that change their volume this keeps a uniform value uniform, which plain Euler with the fluxes of a `bdf2` step would not. No check here has such cells.

**D2, the key.** `turbulence.time_fallback = "none" | "euler"`, default `"none"`, left out of the case hash and of a written case at its default. Refused by name with another model, a steady algorithm, or a `time_scheme` other than `bdf2`.

**D3, the count.** The model counts the cells that took the Euler step (`KOmegaSst::time_fallbacks`). It is for the library and the tests; no report of a run shows it. A restart file does not hold it.

**Sources.**

- *The remedy.* K. Duraisamy, J. D. Baeder, J.-G. Liu, "Concepts and Application of Time-Limiters to High Resolution Schemes", J. Sci. Comput. 19 (2003) 139-162, doi:10.1023/A:1025395707090: the order in time is dropped locally where the solution does not change smoothly in time. Read: the abstract only. J. Lu, "High Resolution Time-Limiter Schemes for Conservation Laws", MSc thesis, University of Maryland, 2022, read in the parts on this idea: the scheme is switched locally to an unconditionally TVD first-order method, implicit Euler.
- *The condition.* M. Sayyari, N. K. Yamaleev, arXiv:2608.20103 (2026), equation 8 and section 4.3: their proof that a `bdf2` step keeps the density positive assumes that the current iterate plus a multiple of `2 u_n - u_(n-1) / 2` is itself admissible. The iterate makes their condition weaker than the one here. Read: sections 3 and 4.3.
- *What has no source.* The local drop to implicit Euler is published. **The switch, the sign of the sum of the old levels, for k and for omega, is ours and has no source.** Their limiters blend by the smoothness of the solution; this one switches by the sign of the sum alone, so it says nothing about oscillations.

**The checks, as cases.**

| Id | Case |
| --- | --- |
| P1, P2 | the twenty rows in `turbulence_time_fallback_f1490.rs`, read after every step. That each sweep is in range was measured in the control run. A value that was cut shows as the floor itself, 1e-12 or 1e-10. |
| P1b, new | the four bases without the bounded production, same limits |
| L1, new | the closed box of ADR 0199: a first step that takes k and omega to less than a quarter, then one more. Without the option both are at the floor; with it both follow the Euler recursion by hand to 1e-10, in every cell |
| P3 | the same box while omega halves, 40, 80 and 160 steps, against the closed form |
| P4 | the counts above; the tests print theirs |
| P5 | the sliding ring with `pimple`, and a resting channel; stopped after one step, five more; at least one cell of k takes the Euler step after the stop |
| P6, P7 | a resting channel and the sector with `piso`; `k_epsilon`, `simplec`, `euler`, `bdf2_bounded` |
| P8 | two patches: the condition never true (L1 must fail), the key on by default (P6 must fail) |

## State on 2026-12-27

The code, its two test files and two patches are on the branch. **P1 to P8 have not run.** The decision waits for them.

## Amendment 2 (2026-12-27, before any run of the checks): the order where the switch acts, blind rows, and a message

Asked for by the lead. Written before the code of these checks. Two estimates come from a one-dimensional calculation by script: eight cells, no flow, no production, F1 = 1. It is no run of rcfd.

### The order in time

**Where the switch never acts** P3 stays: bits of `bdf2`, order at least 1.8.

**Where it acts.** It acts only when a value falls to less than a quarter in one step. With a finer step a smooth fall is spread over more steps and the switch stops acting, so a smooth case has no series of steps in which it acts in all of them. A real jump has one. P3b therefore multiplies k and omega by 0.2 in half of the cells of the closed box, once, halfway through the run, and leaves the other half alone. The switch then acts in that half, in exactly one step, at every step size.

*The limit, by hand.* The one Euler step costs an error of order `dt^2` and does not lower the order. The other half does. Its cells do not jump, so they keep `bdf2`, but their slope jumps with their neighbours, and `bdf2` carries the old slope over: an error of `dt / 3` times the change of the slope, once. So the case is of **first order**, not second. The limit is 0.8, the same 0.2 below the expected order as in P3. Plain `bdf2` carries the jump itself over, `(q0 - q00) / 3`, which no step size makes smaller: order 0. By script: 0.9 and 1.0 with the switch, 0.1 to 0.2 without. The same script gives plain implicit Euler about half the error of the switch here, so no gain over Euler is claimed for such a case.

### The blind rows

The twenty rows have cells x 1, x 2 and x 4, steps of 0.1553 over 1, 2 and 4, and the start k = 0.01, omega = 5. These five have not been run in any form. Both keys are on; the limits are those of P1 and P2, read after every step to t = 3.106 or the first step after it. If one fails, it is reported as a miss and the switch is not changed for it.

| Row | Case | Cells | Step | Start k, omega |
| --- | --- | --- | --- | --- |
| B1 | ring, `pimple` | x 3 | 0.1553 | 0.01, 5 |
| B2 | sector, `piso` | x 5 | 0.1553 / 2 | 0.01, 5 |
| B3 | ring, `piso` | x 2 | 0.1553 x 1.5 | 0.01, 5 |
| B4 | sector, `pimple` | x 4 | 0.1553 | 0.05, 50 |
| B5 | ring, `piso` | x 2 | 0.1553 | 0.001, 2 |

Each is also run without `time_fallback`, to say whether the row needs it. A row that stays in range without it is weak evidence, and is named so.

### The message

At the first step in which a cell takes the Euler step the run gives one warning, `kind = "time_fallback"`: the step, the cells for k and for omega, and that these cells are of first order in time in that step. It is given once in a run; a continued run gives its own. Later steps can have more cells, and the message says that too. This replaces D3: the model gives the cells of its last solve of each equation, not a sum.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P3b | the order where the switch acts | the case above, 80, 160 and 320 steps against 2560; the mean error of k and of omega | switch in half of the cells, in one step; order at least 0.8 at the finest pair; without the option at most 0.5 | by hand | 1.0; 0.1 to 0.2 | 0.2; 0.3 | solution verification |
| P9 | blind rows | B1 to B5 | P1 and P2 | acceptance | in range | 2 | code verification |
| P10 | the message | the sliding ring with the key, six steps | one warning, at the first step with such a cell, with the counts of the model; none without the key | the lead | step 2 | exact | code verification |

P1 to P10 run in one hosted run on a throwaway branch, because its log keeps the numbers that a passing test prints. The two planted faults run there too.

## Addendum 2 (2026-12-27): P1 to P10

Run [52157258215](https://github.com/c4ss/rcfd/actions/runs/52157258215), Windows, a selected gate of 24 test files: 93 tests passed, none failed, 22 are marked ignored in the files and did not run. The code is commit `c47162bb5` plus a workflow step for the numbers and the planted faults. An earlier dispatch was cancelled before its test job started.

**In short.** Every registered limit is met, all five blind rows among them. Two numbers are weaker than their verdict: the order where the switch acts, and the share of cells that take the Euler step on a coarse step.

| Id | Measured | Verdict |
| --- | --- | --- |
| P1 | twenty rows, read after every step: at most 0.75 `Q` | met; these rows chose the rule |
| P2 | lowest k 7.1e-11, omega 0.062, both above the floors | met; the value before the cut was read in the control run only |
| P1b | four bases without the bounded production: at most 0.20 `Q` | met |
| L1 | 6.9e-15 from the recursion by hand | met |
| P3 | order 1.995 (k), 1.997 (omega); the bits of `bdf2` | met |
| P3b | with the option 1.01 (k) and 0.95 (omega) at the finest pair; without it 0.00 and -0.82 | met, see below |
| P4 | see below | reported |
| P5 | equal bits; after the stop 106 cell steps of k on the sliding ring, 76 of k and 22 of omega on the resting channel | met |
| P6 | equal bits, hash and text; `f286_default_bits`, `case_hashes_w48u`, `baseline_hashes`, `sliding_restart_f1452` pass, unedited | met; the recorded histories in `f1191_linux_flow_results` are ignored tests, so that file shows nothing here |
| P7 | four refusals, each names the key | met |
| P8 | both planted faults caught, by L1 and by P6 | met |
| P9 | B1 0.087, B2 0.62, B3 0.58, B4 0.087, B5 0.46 `Q` | five of five |
| P10 | one warning, step 2, 28 of 352 cells for k and 0 for omega | met |

**P9.** Each of the five leaves the range without the key, at 2.7e4 to 1.1e8 `Q`, so each needs it. They are new in mesh, step and start, but they are the same two geometries as the twenty.

**P3b, how much it shows.**

- The errors are taken against 2560 steps with the option, not against an exact solution. That makes an order look larger. Corrected for it, assuming one power of the step, the orders are about 0.89 (k) and 0.81 (omega). The limit is 0.8, so omega meets it barely. The order still rises with the step made finer (0.81 to 0.95 as measured), so it is not settled.
- Without the option the error is 57 to 100 % at every step size. I expected an order of 0.1 to 0.2; it is no convergence at all, and the number for its order means nothing.

**P4.** Over a whole run few cell solves take the Euler step (addendum 1). In a single step it can be most of the mesh: on the ring with `pimple` and cells x 4 at the coarse step, 3242 of 5632 cells for k and 2480 for omega. It happens in 3 to 11 of the 20 steps there and in 3 to 5 of 80 at the fine step. With a coarse step the start of such a run is therefore largely of first order in time. The message counts the first such step only, not the run.

## Amendment 3 (2026-12-27, before its code): the message in a session

Read in the code after the run: `rcfd run` and `run.headless` hand out the warning, but `run.start` and `run.step` of the service do not, since they pass on their own list of warnings. A session, as Studio and an agent use it, would stay silent, against the purpose of the message. Both now emit the same event and a line in the log.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P11 | the message in a session | the case of P10 by `run.start` and by `run.step` | one `time_fallback` event at step 2 with P10's counts; none without the key | the lead | so | exact | code verification |

P11 has not run. The checks of the pull request are its first run.

## Decision and what is open

**done** by the decision rule: A0 to A5 are answered and P1 to P8 are met. It holds only if P11 passes in the checks of the pull request; if it fails, the item is not done.

- For the maintainer: whether `"euler"` becomes the default. Nothing here proposes it.
- Not shown: cells that change their volume (D1 has a rule for them and no check), other geometries than the ring and the sector, and the effect on forces or losses. The message gives the first step only, not a total per run, which the acceptance asked for as "reported per run"; the lead asked for the message in this form.

### Size

About 0.4 job hours of the 4: 6.5 minutes for the control run and 16 for the gate.

## For the lead: roadmap entries

> F-1490, done, ADR 1619: `turbulence.time_fallback = "euler"` takes the implicit Euler step for k and omega of k-omega SST in the cells whose old levels sum below zero in a bdf2 step; opt-in, the default keeps every bit. With the bounded wall production all sixteen refined runs and the four bases of ADR 1616 stay in range, and five further runs chosen before they ran. Where it acts the order in time is one, not two, and the run says once when that starts.
