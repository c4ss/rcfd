# ADR 1863: F-1807 registration: the switch of omega at y+ 5, and steady runs that do not settle

Status: **REGISTERED 2027-01-01, before any code and any run of this item.** What had been seen by then is under "Seen before". The lead reads it before code is written.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1807-omega-switch-at-y-plus-5.md` ([the brief](briefs/f1807-omega-switch-at-y-plus-5.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 0; 0; 1; 180223

## The problem

`k_omega_sst` with `wall_omega = "automatic"` gives omega in a wall cell the value of the law of the wall when its y+ is above 5. At or below 5 the cell solves its own omega equation. The two values differ, so a cell near y+ 5 can go back and forth and the run never rests. Strain and production of the wall cell come from the law at every y+ and have no step; omega is the only thing that switches.

## Seen before

**For the suspicion.** F-1794 ([ADR 1850](https://github.com/c4ss/rcfd/blob/f1794-omega-rows/docs/adr/1850-f1794-registration-the-omega-solve-stops-before-the-interior-is-solved.md)), bend W: a bend of 90 degrees in bricks, half model, 20 equal cells over the height, wall functions, Reynolds number 50,000. Some 4200 wall cells are held. Their number changes in 462 of 499 iterations, the velocity residual stays at 6.4e-5 for thousands of iterations (target 1e-6), the loss swings by 0.03 percent. That is so with the omega rows solved exactly too. SA had the same fault at the same place, and a continuous passage ended it ([ADR 1541](1541-f1420-registration-sa-wall-mode-without-the-step-at-y-plus-5.md)).

**Against it.** [ADR 1670](1670-f1570-registration-why-steady-flow-on-tetrahedra-does-not-settle.md) named the same switch as the likeliest cause of a residual of 2e-5 to 8e-5 on tetrahedra. Then `relax_nut` 0.1 made the change of the eddy viscosity six times smaller and left the velocity residual where it was. No trial removed the switch itself. **So it is not shown that the switch keeps the run from resting**: cells may change sides because the flow moves for another reason. F-1612 (open) asks for the cause on tetrahedra and names this trial among others; part A here is that trial on bricks.

## Part A: is it the switch?

Bend W with the omega rows solved exactly, 3000 iterations, from the same start, in a trial build that is not for main. Each run changes one thing. Each prints, over its last 500 iterations, both residuals, the number of cells that change sides, and the cell with the largest velocity residual: place, y+, held or not.

- **A0**: nothing changed.
- **A1**: the set of held cells stays as it is from iteration 500 on.
- **A2**: omega held in every wall cell at every y+. The law's value is a smooth function of y+, so there is no switch. This is the form of Menter and Esch as the head of `sst.rs` states it.
- **A3**: the eddy viscosity as a whole stays as it is from iteration 500 on.
- **A4**: as A1, from iteration 1000 on. It tells how much the moment of the freeze decides the answer.

**Reading, fixed now.** "At rest" is a median of both residuals over the last 500 iterations of at most 1e-6.

| A1 | A2 | Meaning |
|---|---|---|
| at rest | at rest | the switch is the cause; part B is built |
| at rest | not | the switch is the cause on this path, and the law's value below y+ 5 brings a trouble of its own; part B is built |
| not | at rest | the values near y+ 5 matter, not the change of sides; no code, the lead is asked |
| not | not | the switch is not the cause; part B is not built, the result goes to F-1612. If A3 does not rest either, the cause is not in the turbulence model |

## Part B: a passage without a step

**B-D1, the key.** `turbulence.wall_omega_switch` = `"step"` (default) or `"blend"`, left out of the hash and of the written case at its default. With another model or with `wall_omega = "low_re"` it is an error at the key. The gas solver refuses it at first.

**B-D2, the form** is that of ADR 1541 as corrected there by its amendment 1. Over y+ 5 to 30 a wall cell gets the mean of the value its own equation gives and the value of the law, `(1 - w) N/D + w v`. `D` is the diagonal of the steady equation before relaxation, time term and limiters of the matrix. `w` is the turbulent share of the stress in the law, stretched from 0 at y+ 5 to 1 at 30 (`sa_blend_weight`). Below 5 and from 30 on nothing changes. No new constant.

**Why not frozen cells.** The answer would hang on the iteration at which they freeze, and on the path to it; a run that is continued or that follows a changing flow would need a rule to thaw them. A4 puts a number to the first. Freezing stays the second choice if `blend` fails.

**What may get worse.** Between y+ 5 and 30 a cell is no longer held at the law's value. So friction and heat there can change, in either direction (B6).

## Rows

Channel: developed flow between walls, 40 equal cells across unless said, one wall cell at the y+ named.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A0-A4 | part A | reported, read by the table above | no limit | A1 and A2 at rest | none | solution verification |
| B1 | channel, `blend`: change of the settled omega of the wall cell between y+ (1 - 1e-6) and y+ (1 + 1e-6), at 60 places from y+ 1 to 40 and at 5 and 30 | 1e-4 | C1 of ADR 1541 | 2e-5 | 5 | code verification |
| B1c | the same with `step` at y+ 5 | at least 0.01 | the step is the fault | 0.3 | 30 | code verification |
| B2 | channel at y+ 1, 4.99, 30.01 and 60, `blend` against `step`, every field | equal bit for bit | tolerances.md, "Bit-identity" | equal | none | code verification |
| B3 | channel at y+ 6, 10 and 20, `blend`, relaxation 0.7 and 0.35 | 1e-8 | C4 of ADR 1541 | 1e-10 | 100 | code verification |
| B4 | bend W with `blend`: velocity and pressure residual | 1e-6 within 3000 iterations | acceptance of F-1612, used here for bricks | 600 iterations | 5 | solution verification |
| B5 | bend W at rest with `blend`, from two starts (at rest, and the end of A0): loss | 1e-4 | as R4 of ADR 1850 | 1e-6 | 100 | solution verification |
| B6 | friction of the channel with the first cell at y+ 1, 3, 5, 6, 8, 10, 12, 15, 20, 30 and 60, both settings, against the finest grid of the same model (y+ 1, twice the cells) | reported: "worse" if the error grows by more than 0.5 percentage points | the reading of P1 in ADR 1541 | worse at some of them by up to 5 points | none | solution verification |
| B7 | no key, and `"step"`: bits, hash and written case; `baseline_hashes` and the SST tests unedited | equal | rule 3 | equal | none | unchanged default output |

**Planted faults.** `w` is 1 everywhere above y+ 5: B1 must fail. `D` is taken after the relaxation: B3 must fail. The key does not reach the model: B7's companion, that `blend` changes a channel at y+ 10, must fail.

**Decision.** The item is done if B1 to B5 and B7 hold and B6 is reported. If B4 is missed although part A named the switch, that is a miss, and the record says what still moves. The default stays `step`; whether `blend` should replace it is a question to the maintainer, with the numbers of B6.

**Not covered.** Tetrahedra (F-1612), runs in time, rough walls, the gas solver, heat transfer, other models.

**Order.** Part A needs `turbulence.wall_omega_rows` of F-1794 in its trial build. Part B is written on `main` once F-1794 is there.

## Amendment 1, 2027-01-01, before the runs of part A

The lead has read the registration and released part A. One thing is printed differently: not the cell with the largest velocity residual but the cell whose velocity changes most from one iteration to the next, which the turbulence model can see. The limits and the reading of part A stay.

## Results of part A, 2027-01-01

[Run 53181974699](https://github.com/c4ss/rcfd/actions/runs/53181974699) (Linux, trial build on branch `gate/f1807-a`). "Loss" is the loss coefficient in the last iteration.

| Run | Changed | Ended | Residuals of velocity and pressure at the end | Iterations in a row below 1e-6 at the end | Loss |
|---|---|---|---|---|---|
| A0 | nothing | at the cap of 3000 | 4.3e-5, 4.1e-5 | 0 | 0.3226, swings from 0.32260 to 0.32270 |
| A1 | held set frozen from 500 | by itself after 633 | 3.1e-8, 1.1e-8 | 45 | 0.322101 |
| A2 | omega held at every y+ | by itself after 221 | 3.5e-8, 1.2e-8 | 45 | 0.321471 |
| A3 | eddy viscosity frozen from 500 | by itself after 562 | 9.9e-7, 4.1e-7 | 1 | 0.322590 |
| A4 | as A1, from 1000 | by itself after 1113 | 2.8e-8, 9.8e-9 | 42 | 0.322869 |

**The measure as registered could not be read.** It asks for a median over the last 500 iterations. A1 to A4 converged and stopped before 500 settled iterations existed, so that median holds iterations from before the change and is 6e-5 to 1.5e-4. The script printed "at rest" because the run ended itself (exit 0). That rule stood in the script and not in this record. In A1, A2 and A4 the residual falls by about ten every 20 iterations and is still falling at the end, while A0 stays at 4e-5 to 6e-5 to the end. They are read as at rest on that ground. A3 only just got below 1e-6 and is not needed for the table.

**Reading:** A1 and A2 at rest, so by the table **the switch at y+ 5 is the cause**, here with one mesh and one flow. In A0 cells change sides in each of the last 500 iterations, 5 of about 4200 in the median.

**Freezing is no cure.** A1 and A4 differ only in the moment of the freeze, and their loss differs by 0.24 percent. That is more than the whole swing of A0 (0.03 percent).

**Without a switch the loss moves:** A2 is 0.36 percent below the mean of A0. Which is closer to the truth is not known.

The lines "against A0" and "A4 against A1" in the log compare means over the last 500 iterations. For A1 to A4 these hold the start or the time before the change, so they are not used.

Part B waits for the lead.

## Amendment 2, 2027-01-01, before any code of part B: two more rows

The lead has released part B: `blend` as registered, off by default, once F-1794 is in `main` and after the work on F-1745 and F-1764. Two rows are added.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B8 | full bend of radius 1, tetrahedra inside and layers of prisms at the walls, 20 cells over the height, first layer 1e-3 of the height thick so that y+ of the wall cells is about 5: with `blend` the run ends by itself with both residuals at most 1e-6 | within 3000 iterations | as B4 | 600 iterations | 5 | solution verification |
| B9 | bend W with 20 and with 28 equal cells over the height: loss of `step` (A0), of omega held at every y+ (A2, trial build) and of `blend` | reported | no limit | `blend` between the two | none | solution verification |

**B8, how it is read.** `step` runs on the same mesh beside it. The row counts only if at least 10 percent of the wall cells lie below y+ 5 and at least 10 percent above, in the last iteration. If not, the first layer is made thicker or thinner once by the ratio that puts the median at y+ 5, and this is said. If `step` rests too, the row shows only that `blend` does no harm there. Tetrahedra can have other causes of unrest (F-1612). So a miss of B8 does not say by itself that the blend is at fault; the record then names where the flow still moves.

**B9, how it is read.** For each mesh the distance of `blend` to A0 and to A2. "Goes to" one of them means that its distance to that one shrinks from 20 to 28 cells and is the smaller one at 28. Anything else is reported as no answer. A run that does not rest counts with the mean of its last 500 iterations and its swing is given; if the swing is as large as the distance, that is no answer either. The y+ of the wall cells changes with the mesh, so the shares below 5, between 5 and 30 and above are given for both. This does not say which loss is true.

**"At rest" from here on:** the run ends by itself because both residuals met 1e-6, or the median of both over the last 500 iterations is at most 1e-6. Part A could not be read by the second alone.
