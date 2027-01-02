# ADR 1850: F-1794 registration: the omega solve of SST stops before the interior is solved

Status: **REGISTERED 2027-01-01, before any code of this item.** What had been seen by then is under "Seen before".

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1794-omega-rows-of-wall-cells.md` ([the brief](briefs/f1794-omega-rows-of-wall-cells.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 0; 0; 1; 69454

## Suspicion

`k_omega_sst` with `wall_omega = "automatic"` gives omega in a wall cell above y+ 5 the value of the law of the wall. It does so by making the diagonal of that row 1e8 times larger (`crates/rcfd-turb/src/sst.rs`). The linear solve stops when the norm of the residual over **all** rows has fallen to 1e-6 of its start. When the imposed values change, the scaled rows are nearly all of that norm. So the solve can stop once they are met, with the interior hardly solved.

The same was found for epsilon in [ADR 1481](1481-f1280-registration-near-wall-treatments-of-the-k-epsilon-family.md): "the old penalty rows let the linear solver stop too early". Its remedy is the key `turbulence.wall_epsilon_rows = "exact"`. SST has no such key.

## Seen before

From F-1789 ([ADR 1845](https://github.com/c4ss/rcfd/blob/f1789-bend-in-time/docs/adr/1845-f1789-registration-full-bend-steady-mean-against-a-run-in-time.md)): a bend that is its own mirror image, full model, 4 cells over the height, 22 wall layers, momentum and pressure solved to 1e-10. Relative unevenness, rms over the cells, after **one** iteration:

| | wall distance | omega | k | velocity, in inlet speeds |
|---|---|---|---|---|
| `automatic` | 5e-13 | 0.11, largest 0.76 | 4.8e-3 | 1.2e-3 |
| `low_re`, which scales no row | 5e-13 | 1.4e-3 | 4.9e-6 | 9.9e-5 |

Without a turbulence model the velocity is even to 2e-10. This fits the suspicion and does not prove it.

**What it cannot explain.** Only wall cells above y+ 5 are held. The bends of ADR 1803 and ADR 1845 have a first cell at about y+ 1. There rows are held in the first iterations at most, so their swing in the late ones is not expected to change.

## Where the code does this

Searched in all crates for diagonals that are multiplied or set to a large number:

| Place | Rows | Way |
|---|---|---|
| `rcfd-turb/src/sst.rs`, `update` | omega in wall cells above y+ 5 | 1e8 times the diagonal, always |
| `rcfd-turb/src/kepsilon.rs`, `impose_rows` | epsilon in wall cells | 1e8 by default, exact with `wall_epsilon_rows = "exact"` |
| `rcfd-turb/src/sa.rs`, `update` | nu-tilde in wall cells that the law of the wall holds | 1e8 times the diagonal, always |
| `rcfd-fv/src/scalar.rs`, `impose_fixed` | scalars and temperature in fixed cells | exact: row replaced, column moved to the right-hand side |

The search found nothing of the kind in the Wilcox model, the Reynolds stress model, the compressible and the variable-density solver. It is a search by pattern, not a proof.

## Plan

**D1, the key.** `turbulence.wall_omega_rows` = `"penalty"` (default, the form of today) or `"exact"`: the imposed value alone, no neighbours, and the start vector of the solve has it already, as `impose_rows` does for epsilon. `k_omega_sst` with `wall_omega = "automatic"` only; a located error elsewhere. Left out of the hash and of the written case at its default.

**D2, the measurement.** A run-only copy prints for each omega solve the residual of the held rows and of the free rows, before and after.

SA is listed and left as it is; so is the default of epsilon.

## Rows

Bend 10 and bend 20: the full bend of ADR 1845 in bricks, y+ about 1. Bend W: the same bend as a half model with 20 equal cells over the height and no layers, so that every wall cell is held.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | free rows after one solve with moved wall values, over their start: `exact` at most, `penalty` above | 1e-6 | the tolerance of that solve, as in ADR 1481 | 5e-7 and 1e-2 | 2 | code verification |
| R2 | held omega against the imposed value with `exact` | 1e-12 | tolerance table, rounding only | 0 | none | code verification |
| R3 | without the key, and with `"penalty"`: bits, hash and written case of SST cases | equal | rule 3 | equal | none | unchanged default output |
| R4 | settled loss with `exact` against `penalty`, bend 10 and bend W, both stopped at a velocity and pressure residual of 1e-6 | 1e-4 of the loss | the settled equations are the same; a hundred times the residual | 1e-5 | 10 | solution verification |
| R5 | unevenness of omega after one iteration on the tiny mesh, `exact` over `penalty` | 0.1 | `low_re` above gave 0.012 | 0.02 | 5 | solution verification |
| R6 | free rows when the solve stops, over their start: iterations 1 to 10, and the last 10; bend 10, bend 20, bend W | reported | no limit | large in the first, small in the last | none | solution verification |
| R7 | iterations to a velocity residual of 1e-3, 1e-4, 1e-5, both ways, bend 10 and bend W | reported | no limit | `exact` a little fewer | none | solution verification |
| R8 | bend 20, 2500 iterations with `exact`: residual and swing of the last 500 against the stored run | reported | no limit | unchanged | none | solution verification |

If R4 is missed, it is said by how much and which of the two runs is nearer to one with a tolerance of 1e-12 in the omega solve.

**Decision.** R1 held for `exact` and broken by `penalty`: the suspicion is confirmed. A change of the default is not part of this item; the numbers for that question to the maintainer are R3, R4 and R7.

**Mutation planned.** The start vector and the cut of the neighbours left out: R1 must fail.

## Not covered

Runs in time, where the wall values move in every step and the free rows may stay behind each time. Wall functions on tetrahedra. SA. Whether any validation case moves with `exact`.

## Amendment 1, 2027-01-01, before any result of this item: a run in time

On the lead's word one case in time with wall functions: a channel of 8 by 1 heights, 40 by 20 equal cells, `nu` 1e-5, inflow `1 + 0.5 sin(2 pi t / 2)`, `pimple`, `bdf2`, 40 steps a period, 6 periods, every wall cell held. Each step is run with 1, 2 and 5 outer passes, and with `outer_tolerance` 1e-3 and 1e-5 (cap 50), both ways. The reference is `exact` with 1e-6.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R9 | largest distance of `penalty` from `exact` in the last period, both with `outer_tolerance` 1e-5: pressure loss, wall force, mean eddy viscosity, mean omega | 0.1 percent of the swing of each | the settled step has the same equations; a tenth of the 1 percent at which a user would see it | 0.01 percent | 10 | solution verification |
| R10 | distance from the reference with 1, 2 and 5 passes, and passes a step with 1e-3 and 1e-5, both ways | reported | no limit | `exact` nearer with 1 and 2 passes | none | solution verification |

Seen before this was written: the script was tried with the program of today, so `penalty` alone. With 1 pass the mean eddy viscosity was 40 percent of its swing away from its settled course, with 2 passes 13 percent, with 5 passes 0.001 percent. How much of that is the splitting of the step and how much the early stop, only the comparison can say.

**Nu-tilde of `sa`.** The law of the wall holds it by the same scaled rows (table above). It stays as it is here and is not measured.

## Note, 2027-01-01: one more place

#1572 (F-1503), not on `main` when the table above was made, brings k-omega SST into the variable-density solver. `rcfd-turb/src/sst/variable_density.rs` holds omega in wall cells with the same 1e8 times the diagonal. So once it is on `main` the gas solver belongs to the table too, and the key of this item does not reach it.

## Results, first hosted study, 2027-01-01

[Run 53153169062](https://github.com/c4ss/rcfd/actions/runs/53153169062) (Linux). "Left" is the residual of the free rows when the solve stops, over its start.

| Row | Result | Limit | Verdict |
|---|---|---|---|
| R1, R2 | only the program with the planted fault ran here: R2 reads 0.60 and the test fails, so the fault is caught, by R2 and not by R1. The test without it is in run 53152797313 | 1e-6, 1e-12 | open |
| R4, bend 10 | the same loss, 0.421050; no cell is held | 1e-4 | passed, and says nothing |
| R4, bend W | 0.323562 with `penalty`, 0.322612 with `exact`: 0.29 percent apart | 1e-4 | **missed** |
| R5 | 0.110 both ways, ratio 1.0; no cell is held | 0.1 | **missed** |
| R6, bend W | left with `penalty` 4 to 6 percent in the first iterations, 2 percent from iteration 100 to the end; with `exact` 1e-7 to 1e-6 throughout | reported | |
| R6, tiny mesh, bends 10 and 20 | no cell held, left 1e-7 to 1e-6 both ways | reported | |
| R7, bend W | velocity residual below 1e-4 after 2849 iterations with `penalty`, 166 with `exact`. Neither reaches 1e-5 in 8000 | reported | |
| R8, bend 20 | the last 500 iterations: loss 0.4291 to 0.4348, mean 0.4319, residual 5.0e-3, as before | reported | |
| R9 | 0.0000 percent in all four quantities; the 80 wall cells are held in every step | 0.1 percent | passed |
| R10 | 1, 2 and 5 passes: both ways equally far off (mean eddy viscosity 39.7 and 39.9, 13.1 and 12.9, 0.001 percent); with a tolerance the same number of passes, 3.80 and 4.76 | reported | no gain |

**What is shown.** Where cells are held, the solve with the scaled rows does stop early: it leaves a few percent of the free rows. Where none are held, as in the bends of ADR 1845, the key cannot change anything, and it did not.

**The guess behind R5 was wrong.** The unevenness of omega on the tiny mesh after one iteration has another source. No cell is held there and the solve is good to 1e-7. That `low_re` makes it a hundred times smaller is still unexplained.

**Why R4 is missed on bend W is open.** Neither run came to rest, so the two states compared are not settled ones, as the row requires. In 45 of 50 iterations the number of held cells changes (4186 to 4202 of them with `penalty`, 4200 to 4207 with `exact`), because a cell is held only above y+ 5 and some lie near it. From iteration 200 each run circles in a band of its own, 0.32346 to 0.32369 and 0.32260 to 0.32270. The bands do not touch. Two readings are possible: the rows that stay unsolved shift the result, or the switch has more than one cycle and the start decides.

## Amendment 2, 2027-01-01, before the runs

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R11 | bend W, 2000 iterations, `penalty` with a relative tolerance of 1e-12 for k and omega (a trial build, not for main) against `exact`: mean loss of the last 500 | 3e-4 of the loss | a tenth of the 0.29 percent, and the width of the band with `exact` | 1e-5 | 30 | solution verification |
| R12 | steady channel of R9 with a constant inflow, every wall cell held, both ways to a velocity and pressure residual of 1e-6: loss and mean eddy viscosity | 1e-4 | as R4 | 1e-6 | 100 | solution verification |

If R11 holds, the unsolved rows shift the result on bend W, and the answer of `penalty` there is the less accurate one. If it is missed, the switch at y+ 5 decides, and the key is no cure for that. R12 is R4 on a case that can settle. The question of the default waits for both.

## Results, the list of 67 test files, 2027-01-01

[Run 53152797313](https://github.com/c4ss/rcfd/actions/runs/53152797313) (Windows, commit d42e08b1d, key at its default): 67 files, 333 tests passed, 0 failed, 79 ignored as before; `baseline_hashes` and the case hashes among them, unedited. **R3 passed.** The new tests of this item in `wall_omega_rows_f1794.rs` passed too, among them a short steady channel that settles to the same flow both ways. The library test of R1 and R2 is not in this list, so those two rows stay open.

## Results, amendment 2, 2027-01-01

[Run 53165584773](https://github.com/c4ss/rcfd/actions/runs/53165584773) (Linux).

| Row | Result | Limit | Verdict |
|---|---|---|---|
| R11 | mean loss 0.322639 with `exact`, 0.322639 with `penalty` solved to 1e-12, 0.323576 with `penalty` as it is: tight against exact 2.4e-7 | 3e-4 | passed |
| R12 | all 80 wall cells held, at rest after 79 and 78 iterations: loss 2.5e-8 apart, mean eddy viscosity 6e-10 | 1e-4 | passed |

**So the unsolved rows shift the result on bend W.** Solved tightly, the scaled rows give the answer of `exact`, also the same band and the same 166 iterations to 1e-4. The 0.29 percent of R4 are the error of stopping early, and `penalty` is the less accurate one. R4 stays missed as registered: it asked for equal results, and they are not.

**Where a run comes to rest, both ways agree** (R9, R12), since the omitted part goes to zero with the changes from one iteration to the next. On bend W it does not go to zero, because the run never rests.

**It never rests because of the switch at y+ 5, and the key is no cure for that.** With `exact` and with tightly solved rows too, the number of held cells changes in 462 of 499 iterations, and the velocity residual stays at 6e-5. That is the matter of F-1807, ADR 1863.

**Correction, same day.** The heading sentence "It never rests because of the switch at y+ 5" says more than was measured. Measured is that cells keep changing sides and that the run does not rest, with the free rows solved well or badly. Which causes which is open; ADR 1670 has a trial that speaks against the switch. ADR 1863 registers the runs that decide it.
