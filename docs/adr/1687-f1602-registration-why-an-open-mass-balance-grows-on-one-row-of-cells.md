# ADR 1687: F-1602 registration: why an open mass balance grows on one row of cells

Status: **PARTIAL 2026-12-27** (addenda 1 and 2); registered on the same day before any code and any run of F-1602. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1602-coupled-growth.md` ([the brief](briefs/f1602-coupled-growth.md)). Rules: `docs/process/agent-rules.md`, version 10. The branch is based on that of F-1491 ([ADR 1620](1620-f1491-registration-the-rows-of-the-coupled-solver-get-one-unit.md)).

Size (agent): done; 0; 0; 0; 70000

## The question

On one row of cells the coupled solver can stop its linear solve with the mass balance open, because the norm it stops by adds two units. In tall cells the error then grows until the run blows up. In flat cells it dies away at any viscosity. ADR 1620 could not say why, and its key was not delivered for that reason.

## The amplification

**One row in the code.** Closed box, `n` cells `h` long and `H = a h` high, depth 1, viscosity so large that convection does not matter. Read from `coupled.rs`, with `alpha` the relaxation factor `alpha_u`:

- The momentum matrix `M` has the diagonal `d = nu (2 a + 4 / a) / alpha` and `-nu a` for each neighbour. The `4 / a` is the friction at the two long walls, half a cell away.
- Pressure gradient and divergence are both `(H / 2)(next - previous)`. The long walls take the cell's own pressure on both sides, so the velocity across the row does not feel the pressure and drops out.
- At the ends the wall rows act as mirror images: `u` changes sign, `p` does not. The modes are therefore `u = sin(t (j - 1/2))` and `p = cos(t (j - 1/2))` with `t = k pi / n`, `k = 1 .. n - 1`. Two things break this. The diagonal of an end cell is `nu (3 a + 4 / a) / alpha`, not what the mirror gives, because the relaxation acts on the friction of the end wall too. And the row of the reference cell fixes the pressure instead of the mass balance. Both are neglected.

**The preconditioner.** On one row `M` is tridiagonal, so ILU(0) solves it exactly. The pressure part replaces `M` by its diagonal in the Schur matrix. Its AMG solves directly up to 150 cells. Per mode, with `c = cos t`, `s2 = sin^2(t / 2)`, `kappa = alpha a^2 / (a^2 + 2)`:

- true over approximate Schur matrix: `sigma = s2 + g`, with `g = (1 - s2) / (1 - kappa c)`;
- what the relaxation hands to the next iteration: `rho = (1 - alpha) / (1 - kappa c)`.

**The iteration, when GMRES stops after one step with the momentum rows solved.** The step then has the length 1. With `s` the mass residual that the preconditioner sees and `q` the divergence of the velocity change that the momentum residual asks for:

    s' = (1 - sigma - rho g) s - rho q
    q' = rho g s + rho q

The amplification of a mode is the larger absolute eigenvalue `x` of this 2 by 2 matrix. **The viscosity does not occur in it.** It depends on the shape `a`, on `alpha` and on `t`. For the longest mode of a long row `|x| < 1` if and only if

    (g - 1)(1 + 2 (1 - alpha) g) < 1,  g = 1 / (1 - kappa).

**In words.** The pressure correction is computed with the diagonal of the momentum matrix alone. That makes the fluid seem stiffer than it is, by `g`, and the correction too large by the same factor. In flat cells the friction at the long walls dominates the diagonal, and `g` is near 1. In tall cells the neighbours dominate, `g` exceeds about 1.74, and each correction overshoots by more than it repairs. The limit for `alpha` 0.9 is **`a` = 1.34**.

**Where the viscosity comes in.** Only in whether GMRES stops after one step. For the growing mode it does so if the mass residual left is at most the linear tolerance times the whole residual before: `(sigma - 1)|s| <= tol |(m q / (H sin t), s + q)|`, `m = d (1 - kappa c)`. That gives a viscosity `nu*` for each box, below which a second GMRES step repairs the balance. It takes both: `|x| > 1`, and `nu > nu*`.

No number in this is fitted.

## What it says about the boxes already run

These outcomes were known when this was written, so they decide nothing. The default tolerance 1e-3, `alpha` 0.9, straight closed boxes of one row, from [ADR 1608](1608-f1482-registration-the-coupled-solver-on-a-mesh-one-cell-deep.md), [1613](1613-f1485-registration-the-coupled-solver-holds-the-mass-balance-one-cell-deep.md), [1615](1615-f1487-registration-res-p-of-the-coupled-solver-in-a-closed-box-without-flux.md), [1617](1617-f1485-registration-the-hold-of-the-mass-balance-judged-on-new-shapes.md) and 1620:

| Cells | `a` | largest `|x|` | `nu*` | Settled at `nu` | Blew up at `nu` |
|---|---|---|---|---|---|
| 8 | 0.16 | 0.10 | none | 30, 300, 1e4 | - |
| 12, 24 | 0.5 | 0.18, 0.19 | none | 200, 2000, 2e4 | - |
| 10, 32 | 0.8 | 0.37, 0.40 | none | 5, 500, 5e4 | - |
| 12, 24 | 1 | 0.56, 0.58 | none | 200, 2000, 2e4 | - |
| 16 | 1.5 | 1.17 | 18 | 1 | 100, 500, 5000, 1e4 |
| 40 | 1.5 | 1.22 | 3.1 | 1 | 100, 500, 5000, 1e4 |
| 8 | 1.6 | 1.13 | 74 | 1, 10 | 100, 1000 |
| 12, 24 | 2 | 1.85, 2.00 | 78, 22 | - | 200, 2000, 2e4 |
| 10, 32 | 2.5 | 2.5, 3.0 | 191, 23 | 5 | 500, 5e4 |
| 16 | 3 | 3.7 | 123 | 1, 100 | 500, 5000, 1e4 |
| 40 | 3 | 4.0 | 24 | 1 | 100, 500, 5000, 1e4 |
| 16, 40 | 5 | 7.2, 8.2 | 207, 50 | - | 500, 5000 |
| 8 | 8 | 6.4 | 511 | 30, 300 | 1e4 |

All 64 combinations of box and viscosity agree. One growth rate is on record: amendment 2 of ADR 1613 has 15 % per iteration for the box of 8 cells with `a` 1.6; the formula gives 13 %.

**What it does not explain.** Rows with several cells across, where ILU(0) is not exact. Stretched, skewed or turned boxes, plates and rods, and the exact iteration at which a run blows up.

## The boxes that decide

None of them has been run. Closed boxes 1 m long, one row, the upper side at 1 m/s, `central`, from rest, 400 iterations at the default linear tolerance, on the solver as it is. The reference is the same run at 1e-10.

T1, the shape, at `nu` 1e5, with 20 and 50 cells. `alpha_u` 0.5 was never run; it moves the limit from 1.34 to 1.68.

| `alpha_u` | `a` | largest `|x|`, 20 and 50 cells | Prediction |
|---|---|---|---|
| 0.9 | 1.1 | 0.69, 0.70 | settles |
| 0.9 | 1.25 | 0.86, 0.88 | settles |
| 0.9 | 1.45 | 1.12, 1.15 | blows up |
| 0.9 | 1.7 | 1.49, 1.53 | blows up |
| 0.5 | 1.55 | 0.89, 0.91 | settles, where 0.9 blows up at 1.45 |
| 0.5 | 1.95 | 1.13, 1.16 | blows up |
| 0.5 | 2.6 | 1.44, 1.48 | blows up |

T2, the viscosity, `alpha_u` 0.9: each box at a third of `nu*` (settles) and at three times `nu*` (blows up).

| Cells | `a` | `nu*` |
|---|---|---|
| 10 | 3.5 | 335 |
| 14 | 6 | 184 |
| 20 | 2.75 | 72.7 |
| 28 | 4.5 | 78.2 |
| 20 | 2.2 | 40.8 |
| 12 | 1.7 | 47.4 |

A box **settles** if its velocity after 400 iterations is within 1e-8 of the reference, over 1 m/s. It **blows up** if it is more than 1e-3 away or no number. Anything between is neither, and counts against the prediction.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T0 | the references of the 26 boxes stand: in the last 10 iterations the velocity changes by at most 1e-10 m/s | all | as in ADR 1620 | all | exact | code verification |
| T1 | the 14 boxes of T1 end as predicted | all 14 | the derivation | 14 | exact | code verification |
| T2 | the 12 runs of T2 end as predicted | all 12 | the derivation | 12 | exact | code verification |
| T3 | the growth of T1's eight boxes that blow up: mean factor of `max_du` per iteration, over the iterations in which it rises from 1e-9 to 1e-3 m/s, against `|x|` | within 10 % of `|x|` | the known box is 2 % off (1.15 against 1.13); five times that for the neglected end rows | 3 % | 3 | code verification |
| T4 | in those iterations GMRES takes one step each | reported | the derivation assumes it | 1 | none (reported) | code verification |

T3 is the sharpest. An explanation that only sorts the boxes could pass T1 by luck; the rate has no free number.

**Negative control:** the same table computed with the exact Schur matrix (`sigma = 1`) predicts that all 14 boxes of T1 settle. T1 must reject it.

**Decision rule.** The cause is shown if T0 to T3 hold. If one box of T1 or T2 ends otherwise, or T3 misses, the derivation is not complete, the item stays open, and no repair is built on it. A repair is not part of this registration. If the cause is shown, what it points at is written down for the lead: solve until the mass balance is met by itself, or take a better diagonal in the Schur matrix. Both change bits where they act, so the default is the maintainer's decision.

**Runs.** One, after the lead has read this. New code is one test file and no change of the solver.

## Cost

One job of at most 30 minutes on ubuntu-24.04, 0.5 job hours.

## Amendment 1 (2026-12-27, before any code and any run): the window of T3

T3 measures the growth while `max_du` rises from 1e-9 to 1e-3 m/s. That window can be empty. The lid drives the flow with 1 m/s from the first iteration, and the boxes of ADR 1620 that blew up at 500 m2/s were told from iteration 3 on, so `max_du` may never fall to 1e-9. The window is therefore taken higher; the limit of 10 % and the predictions stay.

- **End:** the first iteration in which `max_du` is above 1e4 m/s, or the last iteration if there is none. At `nu` 1e5 the convection is then still below 1 % of the friction between cells.
- **Start:** the last iteration before the end in which `max_du` is at most 1 m/s, or, if there is none, the one with the smallest `max_du` before the end.
- The rate is the mean factor per iteration between the two. If `max_du` rises by less than 100 times, the rate counts as not measured, and T3 is missed for that box.

T4 counts the GMRES steps in this window. Every box prints its predicted and its observed outcome, and both rates, before anything is asserted. There is no mutation patch, because no solver code is new; the negative control takes its place.

## Addendum 1 (2026-12-27): results

[Run 52153098640](https://github.com/c4ss/rcfd/actions/runs/52153098640) on ubuntu-24.04, the test of `96daa0e58`, 74 seconds. It ended red by T0.

| Row | Measured | Limit | Met |
|---|---|---|---|
| **T0** | **25 of 26 references stand** | all | **missed** |
| T1 | 14 of 14 end as predicted | all | yes |
| T2 | 12 of 12 end as predicted | all | yes |
| T3 | 8 of 8; the farthest is 2.6 % off | 10 % | yes |
| T4 | one GMRES step in every iteration of the windows | reported | - |
| Negative control | an exact Schur matrix: `|x|` between 0.065 and 0.39, all 14 would settle; T1 rejects it by its 8 boxes that blow up | rejected | yes |

T1, `nu` 1e5:

| Cells | `a` | `alpha_u` | Predicted | Seen | From the reference, m/s | Told at | Reference stands | Rate predicted | Rate seen, iterations |
|---|---|---|---|---|---|---|---|---|---|
| 20 | 1.1 | 0.9 | settles | settles | 1.6e-15 | - | yes | 0.6852 | - |
| 50 | 1.1 | 0.9 | settles | settles | 2.9e-14 | - | yes | 0.6992 | - |
| 20 | 1.25 | 0.9 | settles | settles | 5.6e-15 | - | yes | 0.8593 | - |
| 50 | 1.25 | 0.9 | settles | settles | 1.2e-14 | - | yes | 0.8784 | - |
| 20 | 1.45 | 0.9 | blows up | blows up | 3.7e78 | 5 | yes | 1.1197 | 1.1225 (+0.3 %), 81 |
| 50 | 1.45 | 0.9 | blows up | blows up | 3.5e78 | 5 | **no** | 1.1475 | 1.1510 (+0.3 %), 67 |
| 20 | 1.7 | 0.9 | blows up | blows up | 2.5e78 | 3 | yes | 1.4864 | 1.5257 (+2.6 %), 24 |
| 50 | 1.7 | 0.9 | blows up | blows up | 4.3e78 | 3 | yes | 1.5288 | 1.5640 (+2.3 %), 23 |
| 20 | 1.55 | 0.5 | settles | settles | 3.1e-15 | - | yes | 0.8941 | - |
| 50 | 1.55 | 0.5 | settles | settles | 6.7e-15 | - | yes | 0.9118 | - |
| 20 | 1.95 | 0.5 | blows up | blows up | 2.9e72 | 22 | yes | 1.1328 | 1.1338 (+0.1 %), 74 |
| 50 | 1.95 | 0.5 | blows up | blows up | 2.4e78 | 21 | yes | 1.1571 | 1.1599 (+0.2 %), 64 |
| 20 | 2.6 | 0.5 | blows up | blows up | 1.1e78 | 9 | yes | 1.4438 | 1.4486 (+0.3 %), 26 |
| 50 | 2.6 | 0.5 | blows up | blows up | 1.9e78 | 9 | yes | 1.4778 | 1.4840 (+0.4 %), 24 |

T2, `alpha_u` 0.9. The rates of T2 have no limit and are reported:

| Cells | `a` | `nu` | Predicted | Seen | From the reference, m/s | Told at | Reference stands | Rate predicted | Rate seen, iterations |
|---|---|---|---|---|---|---|---|---|---|
| 10 | 3.5 | 111.7 | settles | settles | 2.3e-13 | - | yes | 3.9939 | - |
| 10 | 3.5 | 1005 | blows up | blows up | 7.8e77 | 3 | yes | 3.9939 | 4.1912 (+4.9 %), 7 |
| 14 | 6.0 | 61.33 | settles | settles | 3.7e-13 | - | yes | 8.0956 | - |
| 14 | 6.0 | 552 | blows up | blows up | 8.7e77 | 3 | yes | 8.0956 | 8.4318 (+4.2 %), 5 |
| 20 | 2.75 | 24.23 | settles | settles | 1.2e-12 | - | yes | 3.3770 | - |
| 20 | 2.75 | 218.1 | blows up | blows up | 2.5e78 | 3 | yes | 3.3770 | 3.7005 (+9.6 %), 8 |
| 28 | 4.5 | 26.07 | settles | settles | 1.6e-12 | - | yes | 7.0367 | - |
| 28 | 4.5 | 234.6 | blows up | blows up | 2.6e78 | 3 | yes | 7.0367 | 7.4647 (+6.1 %), 5 |
| 20 | 2.2 | 13.6 | settles | settles | 2.7e-13 | - | yes | 2.3322 | - |
| 20 | 2.2 | 122.4 | blows up | blows up | 1.6e78 | 3 | yes | 2.3322 | 2.6077 (+11.8 %), 11 |
| 12 | 1.7 | 15.8 | settles | settles | 1.6e-13 | - | yes | 1.4012 | - |
| 12 | 1.7 | 142.2 | blows up | blows up | 5.9e47 | 3 | yes | 1.4012 | 1.5426 (+10.1 %), 25 |

**The miss.** The reference of the box with 50 cells and `a` 1.45 still changes by more than 1e-10 m/s in one of its last ten iterations. The test did not print by how much. Its box is 3.5e78 m/s away from it, and its rate is 0.3 % from the prediction, but the row asks for a reference that stands, and this one does not.

**What follows, by the decision rule.** "The cause is shown if T0 to T3 hold." T0 does not, so **the cause does not count as shown, the item stays open and no repair is built on it.** The rule calls the derivation incomplete for a miss of T1, T2 or T3; there is none. So the run gives nothing against the derivation, and does not complete the proof as registered.

**Guesses, not results.**

- *The miss.* It is the box of 50 cells that grows slowest at `alpha_u` 0.9. At 1e-10 the solve needs more than one step as long as the residual is large. Near rounding it may stop after one step again, and the same overshoot would then keep rounding errors alive. That would be a property of the reference, not of the derivation. The derivation has no rounding in it.
- *The rates.* All 14 lie above the prediction: 0.1 to 2.6 % in T1, 4.2 to 11.8 % in T2. In T2 the viscosity is lower, and at the end of the window, at 1e4 m/s, convection between cells is no longer small. The printed first iterations fit that: with 20 cells and `a` 2.2, `max_du` grows by 2.39 per iteration from 4.9 to 380 m/s (predicted 2.33) and by 2.9 to 3.6 above 2300 m/s. So the neglected part this points to is convection. The neglected end rows may account for the small rest in T1.

**Not proven.** What the registration lists under "What it does not explain". Windows.

**Existing tests edited:** none. In the new test T0 is now a test of its own, ignored as a known miss with its limit unchanged; T1 to T3 stay asserted. That split was checked by the compiler only, not run. Hosted time: 0.02 of 0.5 job hours.

Size (actual): partial; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1602: partial. No follow-up is proposed; how T0 is settled, and whether a repair may start before, is for the lead to decide.

> ADR 1687, 2026-12-27, partial: on one row of cells the pressure correction of the coupled solver uses only the diagonal of the momentum matrix and overshoots by a factor set by the cell shape, not the viscosity. The closed form named the end of 26 of 26 new boxes in advance and the growth of 8 of 8 within 2.6 % (limit 10 %). Missed: T0, one reference of 26 still moves by more than 1e-10 m/s, so by the registered rule the cause does not count as shown. Solver unchanged; no repair.

## Amendment 2 (2026-12-27, before its code and its run): the reference that does not stand

The lead asked for this check. The limit of T0 and its recorded miss stay as they are, whatever comes out.

**What runs.** The reference (linear tolerance 1e-10, `nu` 1e5, `alpha_u` 0.9, 50 cells) of the box with `a` 1.45, and of its two nearest neighbours in shape, `a` 1.25 and 1.7, whose references stood. Each for 1200 iterations, three times as many as before. Every iteration prints the largest change of the velocity, `max_du`, the largest speed in the cells, and the GMRES steps.

**The floor I expect, from the pressure and the cell.** The lid pushes each cell with `2 nu U / a`, and in one row only the pressure holds against that. So the pressure rises by `2 nu U / (a H)` from cell to cell. For `a` 1.45, `H` 0.029 m, that is 4.8e6 m2/s2 for each cell and 2.3e8 at the far end. A pressure of this size is rounded by 1.1e-16 of itself, which is 7.5e-10 m4/s2 in a momentum row. How large the noise of the velocity then is depends on what the linear solve does with the mass balance:

- Mass balance solved to its own rounding: about 1e-14 m/s, far below the limit of T0.
- The one norm of the solve cannot see a mass residual below the rounding of the momentum rows. The mass residual may then stay as large as that, and the noise reaches `7.5e-10 / H`, **2.6e-8 m/s**. For `a` 1.25 this bound is 3.5e-8, for 1.7 it is 1.9e-8.

The recorded miss is above 1e-10, so for this box I expect a level between 1e-10 and 2.6e-8 m/s. This is an estimate, made after the miss was known.

**What each outcome means.** The peak is the largest `max_du` in a block of iterations: A is 201 to 400, B is 601 to 800, C is 1001 to 1200. The first line that fits counts.

| Outcome | When | Meaning |
|---|---|---|
| growing | C at least 100 A, or any `max_du` after iteration 200 above 1e-3 m/s, or no number | the derivation misses something: at 1e-10 it says that no error grows below `nu*` = 1.8e7. No repair is built on it |
| decaying | C at most 1e-10 m/s and at most A / 100 | the window of T0 was too short for this box; its miss says nothing against the derivation |
| level at the floor | C at most the bound above | the reference stands as well as its rounding allows, and the limit of T0 was below that; the miss says nothing against the derivation |
| level above the floor | anything else | not explained. The cause does not count as shown, and no repair is built on it |

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T5 | each of the three references is decaying or level at the floor | all 3 | the estimate above | level at the floor | none stated: the bound is an upper one | code verification |
| T6 | the split of T0 made in addendum 1, so far only compiled: T1 to T3 pass, and the ignored T0 fails by the one known box and no other | exact | addendum 1 | as stated | exact | code verification |

**If T5 and T6 hold,** the miss of T0 is explained and stays recorded, F-1602 stays partial as registered, and the lead decides whether a repair may be registered. **If T5 misses,** no repair is built on the derivation.

**Run.** One job on ubuntu-24.04, at most 20 minutes. No solver code changes.

## Addendum 2 (2026-12-27): the reference is level, not growing

[Run 52155395054](https://github.com/c4ss/rcfd/actions/runs/52155395054) on ubuntu-24.04, the tree of `d6c999df2` and the workflow file. An earlier push of the same tree was cancelled before it gave a result.

| `a` | Peak of `max_du`, m/s, iterations 201-400 | 601-800 | 1001-1200 | Bound of amendment 2 | Outcome |
|---|---|---|---|---|---|
| 1.25 | 9.23e-14 | 1.04e-13 | 1.07e-13 | 3.48e-8 | level at the floor |
| 1.45 | 1.05e-10 | 1.05e-10 | 1.03e-10 | 2.59e-8 | level at the floor |
| 1.7 | 8.17e-11 | 7.89e-11 | 7.85e-11 | 1.88e-8 | level at the floor |

The largest speed keeps all seven printed digits from iteration 51 on in each of the three.

| Row | Measured | Limit | Met |
|---|---|---|---|
| T5 | 3 of 3 level at the floor | all 3 | yes |
| T6 | T1 to T3 pass; T0, run on its own, fails by the box of 50 cells with `a` 1.45 and no other | exact | yes |

**The size of the miss of T0,** now known: in its last ten iterations that reference moves by at most **1.008e-10 m/s, limit 1e-10**. T0 stays missed, 25 of 26, and its limit stays. From iteration 20 to 1200 the box is above 1e-10 in 25 iterations, so whether it passed was a matter of which ten were looked at.

**By the meaning registered,** the reference stands as well as its rounding allows, and the miss says nothing against the derivation.

**How good the estimate was: poor.** The bound holds, but it is 230 to 330,000 times above what was seen, and it puts the noisiest box last: `a` 1.25 has the largest bound and the smallest noise. It limits the noise and does not explain it. The noise is about 1000 times larger in the two boxes with `|x|` above 1 (1.15 and 1.53) than in the one below (0.88). In iterations 201 to 1200 GMRES took a second step in 62 and 178 of 1000 iterations there, and in none at `a` 1.25. That fits the guess of addendum 1, that the overshoot keeps rounding alive until a second step removes it. Three boxes do not prove it.

## What may be claimed about the cause

In these words:

> On one row of cells at large viscosity, the pressure correction of the coupled solver overshoots, because its Schur matrix uses only the diagonal of the momentum matrix. If GMRES stops after one step, the error is multiplied each iteration by a factor that depends on the shape of the cell and on `alpha_u`, not on the viscosity. A closed form without fitted numbers named the end of 26 of 26 new boxes in advance, and the growth of 8 of 8 within 2.6 %. One of 26 references missed its own limit, by 0.8 %; it is level, not growing.

Not to be claimed: that the cause is "shown as registered", since that needed T0. That it holds for several rows, for stretched or turned cells, or where convection matters. That the floor is explained.

## Proposal: the repair, as a registration on paper

This is a draft. It has no number, no code and no run, and it binds nobody until the lead gives it an item and an ADR of its own.

**The change.** The Schur matrix of the preconditioner is `C - sum_k D_k diag(M_k)^-1 G_k`. In it, and only there, `diag(M_k)` is replaced by the row sum of `M_k`: the diagonal minus the sizes of the other entries. This is what SIMPLEC does to SIMPLE. The flux, `rAU`, the equations and the stop of GMRES stay, so the solution of each linear system is the same; only the way there and the point of the stop move.

**Published source.** Elman, Howle, Shadid, Shuttleworth and Tuminaro, *A taxonomy and comparison of parallel block multi-level preconditioners for the incompressible Navier-Stokes equations*, [report SAND2007-2761](https://www.math.ttu.edu/~vhowle/publications/SAND2007-2761.pdf), section 3.1.2, read for this: the Schur matrix is built with "the absolute value of the row sum" of the momentum matrix. They also use the row sum in the velocity correction; here that keeps its ILU(0), as today. The idea goes back to Van Doormaal and Raithby, *Numerical Heat Transfer* 7 (1984) 147-163, which I have not read.

**What the closed form says.** On one row the row sum is `(1 - kappa) d`. Then `sigma` and the `g` in `rho g` are both multiplied by

    theta = 1 / (s2 + (1 - s2) / (1 - kappa))

For the longest modes `theta sigma` goes to 1, so the overshoot is gone. In a scan of 2 to 400 cells and `a` from 0.05 to 1e5 the largest `|x|` is 0.50 for `alpha_u` 0.5, 0.81 for 0.9 and 0.98 for 0.99: below 1 everywhere, where today it reaches about 18 for 0.9. This is evaluated, not proven for all `a`, and not run.

**The key.** `solver.coupled_schur = "diagonal"` (default, today's bits) or `"row_sum"`. Left out of the case hash at its default. An error that names the key with any algorithm but `coupled`, and with `alpha_u` 1, where the row sum of an inner cell can be 0. Below 1 it is positive, because the relaxation divides at least the sum of the other entries by `alpha_u`. The library-only mode of ADR 1097 refuses it.

**The boxes that decide,** none run: 1 m long, one row, lid at 1 m/s, `nu` 1e5, 400 iterations from rest at the default linear tolerance, 18 and 45 cells. The reference is the solver without the key at 1e-10.

| `alpha_u` | `a` | `abs(x)` today, 18 and 45 cells | Prediction today | `abs(x)` with the key | Prediction with the key |
|---|---|---|---|---|---|
| 0.9 | 0.5 | 0.18, 0.19 | settles | 0.09, 0.09 | settles |
| 0.9 | 1.6 | 1.32, 1.37 | blows up | 0.29, 0.29 | settles |
| 0.9 | 2.3 | 2.49, 2.61 | blows up | 0.45, 0.45 | settles |
| 0.9 | 4 | 5.72, 6.22 | blows up | 0.65, 0.65 | settles |
| 0.9 | 7 | 9.91, 11.2 | blows up | 0.75, 0.75 | settles |
| 0.9 | 20 | 14.1, 16.7 | blows up | 0.80, 0.80 | settles |
| 0.5 | 2.3 | 1.30, 1.34 | blows up | 0.37, 0.37 | settles |
| 0.5 | 4 | 1.83, 1.89 | blows up | 0.40, 0.40 | settles |

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R0 | the 16 references stand: in the last 10 iterations the velocity changes by at most 1e-9 m/s | all 16 | a tenth of R2's limit; not 1e-10, which this ADR found to lie in the noise | 1e-10 | 10 | code verification |
| R1 | without the key the 16 boxes end as predicted | all 16 | the closed form | 16 | exact | code verification |
| R2 | with the key, velocity from the reference | all 16; `<= 1e-8` m/s | [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-10 | 100 | code verification |
| R3 | with the key, iterations until `max_du` stays at most 1e-6 m/s | at most `1.5 ln(1e-6) / ln(abs(x))`, for `a` 4, 7 and 20 | the closed form; half as much again for a start above 1 m/s and the neglected end rows | the formula without 1.5 | 1.5 | code verification |
| R4 | the 84 shapes and 149 boxes of F-1485, its test unedited, on a scratch copy whose default is `row_sum` | all within 1e-8 or told; how many are told is reported | as R1 of ADR 1620 | none told | exact | code verification |
| R5 | the 88 boxes of ADR 1620 with the key, 40 of them with 4 rows | every judged box `<= 1e-8` of `U` | as S1 of ADR 1620 | 1e-10 | 100 | code verification |
| R6 | the key with `simple`, `simplec`, `piso`, `pimple`, and with `alpha_u` 1 | an error at `solver.coupled_schur` | the message must name the key | error | exact | code verification |
| R7 | the existing coupled tests and `baseline_hashes`, unedited, at the default | pass | the default keeps its bits | pass | exact | unchanged default output |
| R8 | GMRES steps of the existing coupled cases with several rows, with the key and without | reported | - | not known | none (reported) | code verification |

**Mutation:** the row sum is replaced by the diagonal. R2 must fail.

**Decision rule.** Done if R0 to R7 hold and the mutation is caught. If R1 misses, the closed form is wrong for new boxes and the key is not delivered. If R2, R4 or R5 misses, the key is not delivered. If only R3 misses, partial. A change of the default is the maintainer's decision; R8 gives the numbers for it.

**What could go wrong.** With several rows ILU(0) is not exact, and the closed form says nothing; R4 and R5 test it. Where `alpha_u` is near 1 and no wall is near, the row sum is a small share of the diagonal. The Schur matrix is then dominated by its wide part, which couples every second cell. The AMG may handle that badly, and GMRES may need more steps. And the solve may still stop with the mass balance open; the repair only keeps that from growing. The key of ADR 1620 treats the stop instead. It is the other candidate, and passed its boxes.

**Cost.** One job of at most 60 minutes on ubuntu-24.04.

## Not proven, tests, size

The largest `|x|` in the proposal come from the closed form and no solver run. Windows was not run. Existing tests edited: none. No solver code changed. The test of amendment 2 stays in the branch, and T0 stays an ignored known miss.

Size (actual): partial; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1602: partial, because T0 was missed. This replaces the entry of addendum 1. One follow-up is proposed, without a number: the repair above.

> ADR 1687, 2026-12-27, partial: on one row of cells the pressure correction of the coupled solver uses only the diagonal of the momentum matrix and overshoots by a factor set by the cell shape. The closed form named the end of 26 of 26 new boxes in advance and the growth of 8 of 8 within 2.6 % (limit 10 %). Missed: T0, one of 26 references moves by 1.008e-10 m/s (limit 1e-10). Over 1200 steps it stays level, so the miss does not speak against the form. Solver unchanged; a repair is proposed.
