# ADR 1508: F-1399 registration: the own-frame fringe start on a non-linear flow, with the other options, and the rest of F-369's error

Status: **REGISTERED 2026-12-24, written before any code of F-1399 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1399-fringe-start.md` ([the brief](briefs/f1399-fringe-start.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1399-fringe-start` at e80dda4e8.

Size (agent): done; 0; 2; 1; 300000

## What is asked

[ADR 1500](1500-f1214-registration-the-couplings-own-error-of-a-linear-field-under-translation.md) found that the overset coupling's error of a linear field comes from the value the fringe cells start a step from, and added a repair that is off by default, `OversetSolver::set_own_frame_fringe_start` ("the option" below). It was checked on one linear field, with one translation and implicit Euler. This item asks whether it does harm elsewhere:

- **A** the Taylor-Green case of [ADR 0219](0219-f134-registration-overset-coupling-of-a-moving-component-mesh.md) with the option on and off: error level, order in time and in space;
- **B** the option with BDF2, the geometry corrections, a prescribed fringe flux, quadratic donors and 2D meshes: each checked or refused;
- **C** which part of the coupling holds what the option leaves of the error of the turning case P3 of [ADR 1164](1164-f369-registration-the-couplings-share-of-the-linear-field-error-on-b3.md);
- **D** the cost per step;
- then one recommendation on the default, with the recorded values that would move.

Read beside the brief's list, in parts: ADR 0219 (set-ups T, amendment 2, results), 0238 and [0241](0241-f338-registration-overset-bdf2.md) (time errors), 0347, 0367; the tests `overset_f338.rs`, `overset_f368.rs`, `overset_f445.rs`. Nothing was run. The figures quoted as known are from those records.

## What I expect, from the code

**Where the start value acts.** It enters the explicit part `central - upwind` of the convection, the flux of the faces that do not keep theirs, and with the geometry corrections the start gradients. A second outer iteration takes the explicit part again from new values, so the option matters most with one outer iteration.

**Non-linear flow.** The wrong difference is `(w dt . grad) u`, a first-order time error next to the fringe. Removing it should lower the error where the time error counts: TG_2 with 200 steps (known, off: 6.43e-4, and 3.51e-4 with 800 steps). At TG_1 the error is mostly spatial and should hardly move.

**BDF2.** The explicit part is then taken from an extrapolation of each cell's own two last values. For a cell that has both, the start value is not used, so the option does nothing for most fringe cells. It acts on the first step, which is implicit Euler, and on cells that were holes. Holes are cut in the background only, and the background rests, so the value at the old place is also the one at the new place. A hole in a moving part would need the extrapolated value instead; the solver has no such case.

**A silent case in ADR 1500's code.** Where the neighbours of a donor do not determine its gradient, `donor_shift` returns zero, and nobody is told. This item adds a count of such donors per step, `OversetSolver::own_frame_undetermined_donors()`.

**The rest of P3.** [ADR 0264](0264-f359-registration-linear-shear-flow-on-a-warped-overset-mesh.md) item 6: a turning mesh leaves a forcing per cell and step. On the component alone the pressure takes its gradient part (largest pressure 1.80e-3, against 4.76e-4 in P3). In the overset run the fringe pressure is imposed from the background, which has no such forcing. My guess is that this holds the rest, and that `FringeFlux::PrescribedOwnGradient`, which had a share of 0.23 before the repair, now has more than half.

These are guesses until the runs. If one is wrong it stays here as wrong.

## New code

Everything stays off by default.

1. `own_frame_undetermined_donors()`, the count above for the last step.
2. A refusal in `advance`: the option together with `ExactParts::start_background` or `start_component`, which set the same values.
3. A combination of part B that misses its limit is refused in `advance` with a message that names both settings. This is written after the run and recorded in an addendum; the miss stays on record.

New tests: `crates/rcfd-fv/tests/overset_f1399.rs`.

## Set-ups

- **TG_L**: ADR 0219's Taylor-Green vortex, `nu = 0.1`, to `t = 0.5`, a component that translates and turns at 1 rad per unit time, two-dimensional, central convection. `e` is its largest velocity error at the end over the decay factor; `d_N` the largest difference of the runs with `N` and 800 steps, both with the same options.
- **L3**: the run RT of ADR 1164 (three-dimensional linear shear, translation, 40 steps). `E` is its largest error over all steps, over `abs(U0)`.
- **L2**: the same in two dimensions: `u = U0 + 0.5 a (b . (x - x0))`, `a = (1, 1)/sqrt 2`, `b = (1, -1)/sqrt 2`, `U0 = (1, 0.5)`, `nu = 0.01`, exact on every side; background `24^2`, component `14^2`, cells of 0.1, hole and in-plane motion as L3; 40 steps of 0.005.
- **P3**: L3 with the component turning; **PC1** the component alone, turning, as ADR 1164.
- **G1**: background `24 x 24 x 1` and component `14 x 14 x 1` with ordinary boundary patches in `z`, the hole of L2, a uniform flow `(1, 0.5, 0)`. A donor there has no neighbour in `z`, so its gradient is not determined.

"on" and "off" name the option.

## Part A: runs and checks

One outer iteration unless stated. TG_1 with 200 steps; TG_2 with 200, 400 and 800, each on and off. The same six TG_2 runs with BDF2 and three outer iterations.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | set-up | off: `e(TG_1)`, `e(TG_2, 800)`, `d_200` against 1.0785e-3, 3.514e-4, 4.4936e-4 | relative <= 5e-3 | tolerance table, published value; ADR 0219, 0238 | 1e-4 | 50 | unchanged default output |
| A1 | level | `e(on) / e(off)` for TG_1 and TG_2 with 200, 400, 800 steps, each | <= 1.02 | tolerance table, 2 % agreement with a known result, taken here as the size at which harm counts | 1.00, 0.7, 0.9, 1.00 | 1.02 | solution verification |
| A2 | level | on: `e(TG_1)` and `e(TG_2, 800)` over the background alone | <= 2 | ADR 0219 T2c | 1.4, 1.8 | 1.1 | solution verification |
| A3 | order, space | on: `log2(e(TG_1, 200) / e(TG_2, 800))` | >= 1.5 | tolerance table, within 0.5 of the formal order 2; ADR 0219's 1.7 is printed, off it is a known miss at 1.618 | 1.62 | 1.08 | solution verification |
| A4 | order, space | the same, on minus off | >= -0.1 | tolerance table, order less 0.1 | 0 | - | solution verification |
| A5 | order, time | on: `d_200 / d_400`; first order gives 3 | in [2.5, 3.5] | ADR 0238 H13 | 3.0 | - | solution verification |
| A6 | time error | `d_200(on) / d_200(off)` | <= 1.02 | as A1 | 0.6 | 1.7 | solution verification |
| A7 | BDF2 | A1 at 200, 400, 800 steps and A6 for the BDF2 runs | <= 1.02 | as A1 | 1.00 | 1.02 | solution verification |
| A8 | all | continuity, every step of every run | <= 1e-9 | ADR 0219 T3 | 6e-14 | 1e4 | code verification |
| X1 | control | TG_1 on, every stencil weight times 1.001: `e / e(off)` | > 1.02 | the row of A1 | 5 | 5 | code verification |

## Part B: the combinations

For every row: on L3 with the option, `E <= 1e-10` (B1); on TG_1 with 200 steps, `e(on) / e(off) <= 1.02` with the row's setting in both (B2). A dash means the check cannot be made there, with the reason.

| Row | Setting | B1 | B2 |
|---|---|---|---|
| 1 | BDF2, one outer iteration | yes | yes |
| 2 | BDF2, three outer iterations | yes | yes |
| 3 | implicit Euler, two outer iterations | yes | yes |
| 4 | geometry corrections | yes | yes |
| 5 | geometry corrections, least-squares pressure gradient | yes | yes |
| 6 | consistent geometry corrections | yes | yes |
| 7 | `FringeFlux::Prescribed` | yes | yes |
| 8 | `FringeFlux::PrescribedOwnGradient` | yes | yes |
| 9 | row 8 with the second-order ring gradient | yes | yes |
| 10 | quadratic donors | yes | yes |
| 11 | continuous donors | yes | yes |
| 12 | `MassMode::Interpolated` | yes | yes |
| 13 | `rhie_chow_step_consistent` | yes | yes |
| 14 | upwind convection | - (does not keep a linear field) | yes |
| 15 | blended convection, 0.5 | - (the same) | yes |
| 16 | BDF2, `PrescribedOwnGradient`, quadratic donors together | yes | yes |
| 17 | quadratic donors and geometry corrections together | yes | yes |

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 | combinations | the column B1 | <= 1e-10 | ADR 1500 W1 | 1e-14 | 1e4 | code verification |
| B2 | combinations | the column B2 | <= 1.02 | as A1 | 1.00 | 1.02 | solution verification |
| B3 | 2D | `E(L2)`, on | <= 1e-10 | ADR 1500 W1 | 1e-14 | 1e4 | code verification |
| B4 | 2D | `E(L2)`, off, so that B3 can fail | >= 1e-5 | far above B3's limit; the same estimate as ADR 1500's guess | 2e-4 | 20 | code verification |
| B5 | silent case | undetermined donors summed over the steps: all runs of A, B1 to B3 | = 0 | the definition of the count | 0 | exact | code verification |
| B6 | silent case | G1: the count summed over the steps; the velocity error of the uniform flow | >= 1; <= 1e-10 | the definition; ADR 0219 U1 | 50; 1e-14 | - | code verification |
| B7 | refusals | the option with each `ExactParts` start flag; the pairs with the corrections that ADR 0367 refuses, the option on | `Err` naming the setting | acceptance | refused | exact | code verification |

Other pairs and triples are not run. They are listed as such in the addendum.

## Part C: the rest of P3

W3 is P3 with the option. The rest is `X = E(W3) - E(PC1)`, known as about 1.04e-4. The share of a run is `s = (E(W3) - E(run)) / X`. Each run is W3 with one part changed.

| Run | The part made exact, or taken out |
|---|---|
| S | start value of all fringe cells `u_ex` at the old centre (the option off) |
| V | fringe velocity, predictor and correctors |
| H | `HbyA` of the fringe cells |
| A | `rAU` of the fringe cells |
| K | values of the cells that change kind |
| RF | fringe pressure 0 |
| RK | flux of the faces that do not keep theirs |
| G | the fringe pressure acting on the calculated cells, by `PrescribedOwnGradient` |
| O2 | nothing exact: two outer iterations |
| GV | G and V together, the one registered pair |

The mass offset is not in the list: ADR 1164 showed that it cannot be taken out of this closed domain. W3 and PC1 are also run with half the step (80 steps), and the ratio of the two rests is printed.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C0 | set-up | `abs(E(W3) - 3.1667e-4)`; `abs(E(PC1) - 2.1267e-4)` | <= 5e-9 each | tolerance table, published digits; the run of ADR 1500 and ADR 1164 | 1e-15 | 5e6 | unchanged default output |
| C1 | cause | the largest share among S, V, H, A, K, RF, RK, G | >= 0.5 | ADR 1164, branch C | 0.8 (G) | 1.6 | code verification |
| C2 | shares | each run made, share and `E` per class printed | all | acceptance | all | exact | code verification |
| C3 | all runs | continuity, every step | <= 1e-9 | ADR 0264 A3 | 2e-14 | 5e4 | code verification |

If C1 misses and GV reaches 0.9, the rest is given to the two together, and the clause counts as answered but C1 stays a miss. `E` is a maximum, so shares need not add up to 1. A negative share means the error grew.

## Part D: cost

P3, 40 steps, on and off in turn, five pairs in one process; the time of `advance` alone.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| D1 | cost | median of the five ratios on / off of the time per step | <= 1.05 | tolerance table, run-time budget, with the estimate beside it | 1.00 | 1.05 | unchanged default output |
| D2 | defaults | `baseline_hashes`, `overset_fingerprints_adr0748`, `overset_f1214`, `overset_f369`, `overset_f338`, `overset_f445`, `overset_f368` | pass, files unchanged | rule 3 | pass | exact | unchanged default output |

Pressure iterations of both are printed. The machine is shared, so the hosted run is the one that counts for D1.

## The list for the default

On a gate branch only, one commit sets the option on by default, and the hosted gate runs every test binary that uses the overset solver. The tests that fail are the list. Tests that are ignored are not run there; those with a recorded overset value are listed from reading. Nothing is edited, and the commit never enters this branch.

**Rule for the recommendation.** On by default is recommended if A1 to A8 and D1 are met and every combination of B is checked or refused. If a check of A misses, the recommendation is to leave it off. The maintainer decides.

## Runs

TG_2, part C and part D are long and `#[ignore]`d. They run hosted, on a gate branch where one commit takes the `ignore` attributes off. A fast test on the same path stays: L2 on and off, TG_1 on and off, B6, B7.

## Mutations

Each alone on a scratch copy; the named check must fail.

| Id | Mutation | Must fail |
|---|---|---|
| M1 (committed) | the option keeps the interpolant for a component fringe cell | B3 |
| M2 | the gradient term for a cell that was a hole with the wrong sign | B3 or B1 row 1 |
| M3 | with BDF2, a cell without two old values starts from the interpolant although the option is on | B1 row 1 |
| M4 | the count of undetermined donors is never raised | B6 |

## Decision rule

Done if every clause of A, B, C and D has its number, C1 is met (or GV answers it), every combination is checked or refused, and the recommendation and the list are given. A harm found in part A does not make the item partial: it is the answer, and its row is kept as a known miss. Partial if C stays without a cause, or a listed run could not be made.

## Not covered

One vortex, one motion each, Reynolds numbers of these set-ups, no turbulence, no walls in the overlap. Parts whose holes move. Linux beyond what the tests do by themselves. The default does not change here.

# Amendment 1 (2026-12-24, before any run)

Two settings that the overset solver accepts are missing from the table of part B. They are added with the same checks and limits.

| Row | Setting | B1 | B2 |
|---|---|---|---|
| 18 | `component_diagonal` | yes | yes |
| 19 | `pressure_lag_check` with one pressure corrector | yes | yes |

The error of the background alone in A2 is taken from the record of ADR 0219: 7.682e-4 at level 1 (1.0785e-3 over 1.404) and 1.930e-4 at level 2.

# Amendment 2 (2026-12-24, after the first run of the fast tests, before any corrected run)

The fast tests ran once. TG_1, its control X1 and the refusals B7 met their limits. B3 and B6 failed, both by faults of my set-ups.

**B3, `E(L2)` on: 1.83e-2, missed; the same off.** The flow of L2 is not a solution at constant pressure. `(u . grad) u = 0.5 a (b . U0)`, and `b . U0 = 0.35`, so it needs a pressure gradient that the initial field and the exact solution do not have. The largest error is in the corner cell of the background, far from the component. ADR 0264's flow has `b . U0 = 0`. Corrected set-up **L2c**: `a = (2, 1)/sqrt 5`, `b = (1, -2)/sqrt 5`, all else as L2; now `a . b = 0` and `b . U0 = 0`.

**B6, G1 does not run.** `prepare` refuses the mesh: "no donor for the background fringe cell 227 at (1.150000, 0.950000, 0.050000): ... degenerate stencil". The donor weights need the same neighbours as the gradient, so a mesh one cell thick cannot reach the silent case. On hexahedral meshes at least two cells thick every component cell has a neighbour in each direction, so the count should stay 0 there. The count is a guard for general cells, and it is checked on the function itself.

The registered tests stay as ignored records. Corrected checks:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B3c | 2D | `E(L2c)`, on | <= 1e-10 | as B3 | 1e-14 | 1e4 | code verification |
| B4c | 2D | `E(L2c)`, off | >= 1e-5 | as B4 | 2e-4 | 20 | code verification |
| B6c | silent case | G1 is refused by `prepare` | `Err` with the cell and its place | acceptance: a located error | refused | exact | code verification |
| B6d | silent case | unit test of `own_frame_start` for a cell that was a hole, one donor: box of 3 x 3 x 1 cells, count and value; box of 3 x 3 x 3 cells, linear field, count and error | 1 and the interpolant unchanged; 0 and <= 1e-12 | the definition; tolerance table, rounding only | exact; 1e-15 | - | code verification |

M1 and M2 must fail B3c (M2: B3c or B1 row 1), M4 must fail B6d.

# Amendment 3 (2026-12-24, before the corrected run of B6c)

Amendment 2 says that `prepare` refuses G1. It is `OversetSolver::new`, with the same message. The first run of B6c failed for that reason: the solver was never built, and the test expected it to be. B6c now reads: G1 is refused by `OversetSolver::new`, with the cell and its place. Its first form is not kept as a test, since it asked for the same refusal in the wrong function.

# Amendment 4 (2026-12-24, after the first hosted run 51574552868, before any further run)

From this day tests run on GitHub only (the maintainer's word). The first hosted run of all parts gave this:

- **B1: all rows met but row 7.** `FringeFlux::Prescribed` reaches `E = 3.6e5`. In B2 the same mode diverges with the option **off** too, at step 9. It is the mode that ADR 0347 keeps for its record only and calls unstable. By the rule of the registration it is now refused together with the option. The miss stays as an ignored test.
- **B2 stopped at row 7**, since the diverged run ended the test. Rows 1 to 6 are met; rows 8 to 19 have not run. They run now for the first time, with the registered limit.
- **Rows 4 to 6 showed nothing.** Their digits equal those of the solver without corrections: on these planar, orthogonal meshes the corrections are zero. The registration overlooked it. Check B8 below replaces them.
- **Parts A, C and D passed, but the gate prints the output only of tests that fail**, so I have not seen their numbers. They run once more on the same code, to be read. Rows 1 to 6 of B2 and all of B1 are not judged a second time.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B8 | geometry corrections | P3 on the warped meshes B3d of ADR 0264, option on over off, with rows 4, 5, 6 and 17, and row 6 with quadratic donors: `E(on) / E(off)` | <= 1.02 each | as A1 | 0.95 | 1.07 | solution verification |
| B9 | set-up of B8 | the corrections act: `abs(E - E(no corrections)) / E(no corrections)`, option on, rows 4 and 6 | >= 1e-3 | far above rounding; ADR 0367 saw a change of the order of 1 | 0.5 | 500 | code verification |

Known beforehand: the last case of B8, from the run that lists what a new default would move (3.29e-3 off, 3.09e-3 on, a ratio of 0.94).

# Addendum 1: results (2026-12-24)

Size (actual): done; 0; 3; 1; 420000

**The option does no harm in any of these runs, and one mode is refused with it.** On a linear flow it keeps the error at rounding with every other option. On the vortex it changes the error by between -10 % and +0.5 %. On the warped meshes, with the corrections on, the error falls to 0.4 times. What it leaves of F-369's error comes from the fringe pressure acting on the cells next to it.

Runs, all on GitHub (Windows) but the first fast tests and the mutations, which ran here before the maintainer's word of this day:

| Run | What | Result |
|---|---|---|
| 51574552868 | all parts, first time | amendment 4 |
| 51574570168 | the option on by default, 42 test binaries | 215 passed, 23 failed: the list below |
| 51581326139 | all parts after amendment 4, with seven existing test files | all passed |
| 51581330531 | the committed mutation | B3 fails, as it must |

## Part A: the Taylor-Green vortex

| Run | `e`, off | `e`, on | on / off |
|---|---|---|---|
| TG_1, 200 steps | 1.0785e-3 | 1.0655e-3 | 0.988 |
| TG_2, 200 steps | 6.426e-4 | 6.458e-4 | **1.005** |
| TG_2, 400 steps | 3.834e-4 | 3.830e-4 | 0.999 |
| TG_2, 800 steps | 3.514e-4 | 3.512e-4 | 0.999 |
| TG_2, BDF2 and three outer iterations, 200, 400, 800 steps | 3.170e-4, 3.174e-4, 3.179e-4 | the same to five digits | 1.000 |

| Id | Measured | Limit | Met |
|---|---|---|---|
| K1 | 3.6e-5, 6.1e-5, 5.4e-6 | 5e-3 | yes |
| A1 | largest 1.005 | 1.02 | yes |
| A2 | 1.387, 1.819 | 2 | yes |
| A3 | 1.601 (off 1.618) | >= 1.5 | yes; ADR 0219's 1.7 is missed with and without the option |
| A4 | -0.016 | >= -0.1 | yes |
| A5 | 3.043 (off 3.061) | 2.5 to 3.5 | yes |
| A6 | 0.968 (`d_200` 4.350e-4 against 4.494e-4) | 1.02 | yes |
| A7 | 1.000 in all four | 1.02 | yes |
| A8 | 6.0e-14 | 1e-9 | yes |
| X1 | 1.192 | > 1.02 | yes |

**My guess was wrong here.** I expected the error of TG_2 with 200 steps to fall to 0.7 and its time error to 0.6. They are 1.005 and 0.97. The start value is not what makes the vortex's time error with one outer iteration. The option is no gain on this flow, only no harm.

## Part B: the combinations

| Row | Setting | B1: `E` on L3 | B2: on / off on TG_1 |
|---|---|---|---|
| 1 | BDF2 | 1.7e-14 | 1.000 |
| 2 | BDF2, three outer iterations | 1.7e-14 | 1.000 |
| 3 | two outer iterations | 9.6e-15 | 0.999 |
| 4, 5, 6 | geometry corrections, three forms | 9.0e-15 | 0.988 (corrections are zero there) |
| 7 | `Prescribed` | **3.6e5, missed** | diverges with the option off too; **refused** |
| 8 | `PrescribedOwnGradient` | 2.1e-14 | 0.971 |
| 9 | with the second-order ring gradient | 1.4e-14 | 0.957 |
| 10 | quadratic donors | 7.9e-15 | 1.000 |
| 11 | continuous donors | 8.6e-15 | 0.997 |
| 12 | `MassMode::Interpolated` | 1.3e-14 | 0.898 |
| 13 | `rhie_chow_step_consistent` | 7.9e-15 | 0.994 |
| 14, 15 | upwind; blended 0.5 | - | 1.000; 1.000 |
| 16 | BDF2, `PrescribedOwnGradient`, quadratic donors | 3.7e-14 | 1.000 |
| 17 | quadratic donors, corrections | 7.5e-15 | 1.000 |
| 18 | `component_diagonal` | 8.4e-15 | 0.988 |
| 19 | `pressure_lag_check`, one corrector | 7.5e-15 | 0.974 |

B8, the warped meshes with a turning component:

| Setting | `E`, off | `E`, on | on / off |
|---|---|---|---|
| row 4 | 9.97e-4 | 3.86e-4 | 0.388 |
| row 5 | 9.85e-4 | 3.91e-4 | 0.397 |
| row 6 | 9.85e-4 | 3.91e-4 | 0.397 |
| row 17 | 1.005e-3 | 3.91e-4 | 0.389 |
| row 6, quadratic donors | 9.93e-4 | 3.95e-4 | 0.398 |

B9: 0.971 and 0.971 against 1e-3. B3c: 3.8e-15 on; B4c: 7.7e-4 off. B5: no undetermined donor in any run. B6c, B6d, B7: met. B3 and B6 as registered were defective set-ups (amendment 2).

## Part C: the rest of P3

`E(W3) = 3.1667e-4`, `E(PC1) = 2.1267e-4`, rest `X = 1.040e-4`. C0 met (3e-10, 4e-9), C3 met (3.4e-13).

| Run | What is exact or taken out | `E` | Share of `X` |
|---|---|---|---|
| S | start value of the fringe cells | 3.151e-4 | 0.016 |
| V | fringe velocity | 2.947e-4 | 0.211 |
| H | `HbyA` | 3.164e-4 | 0.003 |
| A | `rAU` | 3.167e-4 | -0.000 |
| K | cells that change kind | 3.171e-4 | -0.005 |
| RF | fringe pressure set to 0 | 3.201e-4 | -0.033 |
| RK | flux of the faces that change | 3.167e-4 | -0.000 |
| **G** | the fringe pressure no longer acts on the calculated cells | **2.82e-5** | **2.77** |
| O2 | two outer iterations | 9.85e-5 | 2.10 |
| GV | G and V | 2.83e-5 | 2.77 |

**C1 is met by G.** S shows that the option already gives the start value its exact effect. The guess held in kind: the pressure imposed from the other mesh holds the rest. RF does not help, because it imposes a pressure from outside as well.

Three things the numbers say beyond the check:

- A share above 1 means that G goes below PC1. So `E(PC1)` is not a floor, and the rest `X` is only a convenient yardstick.
- With half the step the rest halves (0.503). It is a first-order time error. O2 says the same: a second iteration takes out more than all of `X`.
- G swaps more than the pressure. It prescribes the flux through the fringe faces and drops the mass offset. The run cannot tell these apart from the pressure's action.

G is no candidate for a default: on TG_1 with linear donors its error is 3.5e-3 against 1.07e-3.

## Part D: cost

D1: median ratio of the time per step 0.959 (0.924 to 0.971), limit 1.05, met. The option itself costs next to nothing. The pressure needs fewer iterations with it. The runner is shared hardware, so I would read this only as "not slower". D2: all seven files pass, unchanged, `baseline_hashes` among them.

## Mutations

| Id | Failing check |
|---|---|
| M1 (committed as `overset_f1399.mutation.patch`) | B3c: 7.3e-4 |
| M2 | B3c: 5.8e-5; B1 row 1: 1.6e-5 |
| M3 | B1 row 1: 1.1e-5; rows 2 and 16 too |
| M4 | B6d: count 0 instead of 1 |

M1 does not fail the vortex test at level 1, so that test alone would not protect the option.

## What a new default would move

From run 51574570168. Nothing is edited. 23 tests in 5 files under `crates/rcfd-fv/tests`:

| File | Tests |
|---|---|
| `overset_fingerprints_adr0748.rs` | 18: `t1` to `t9`, each under the default and under the old order: `f487::t1_d1c`, `f472::t2_d1b`, `f335::t3_r2b`, `f335::t4_r2_prime`, `f442::t5_f0`, `f338::t6_r2e`, `f450::t7_b1`, `f368::t8_d1`, `f479::t9_a6` |
| `overset_f335_records.rs` | `r2a_uniform_flow_record`, `r2c_moving_cylinder_record` |
| `overset_f369.rs` | `k0_reference_runs_reproduce_adr_0264` (8.72e-4 becomes 3.17e-4) |
| `overset_f445.rs` | `b1_without_the_opt_in_every_bit_is_kept` |
| `overset_f487.rs` | `a1_a2_error_ratios`: the ratio of the errors on warped and planar meshes 2.074 against a limit of 2. Both errors fall, 3.29e-3 to 3.09e-3 and 2.33e-3 to 1.49e-3, the planar one more |

To these come `np_variant_p_re_level_1` and `_2` of `overset_f445.rs`, which use `FringeFlux::Prescribed`: the refusal, written after that run, would stop them if the option were on by default.

Not run with the new default: the ignored tests. From reading, those with recorded numbers of a moving component are in `overset_f134`, `f314`, `f335`, `f338`, `f353`, `f359`, `f369`, `f450`, `f468`, `f472`, `f479`, `overset_motion_f442`, `ale_bdf2_f345` and `bdf2_remainder_f344`. No test of `rcfd-api`, `rcfd-cli` or `rcfd-mcp` moved, and `baseline_hashes` did not.

## Decision

**Done**, by the registered rule. B1 row 7 is a miss on record; the rule answers it with the refusal.

## Not proven

- Any gain on a flow like the vortex. The gain is on flows with a strong linear part.
- Other pairs and triples of options than rows 16 and 17 and the last case of B8.
- Turbulence, walls in the overlap, a full case such as the cylinder TR, parts whose holes move.
- Linux.
- Rows 4 to 6 of B2 say nothing about the corrections; B8 does, on the linear flow only.

## Open questions

1. **Should the option become the default?** By the registered rule: **yes**. It removes a first-order error of the coupling, harms nothing measured here and costs nothing. Two conditions: `FringeFlux::Prescribed` keeps the old start instead of being refused, and the 23 tests above are restated with the maintainer's word, the ratio test of `overset_f487.rs` among them. Against it: it changes the results of every case with a moving overset part, and the vortex gains nothing. This changes a default, so it stays open.

### For the lead: roadmap entries

> status: done

> note: ADR 1508, 2026-12-24, done: the own-frame fringe start (opt-in of ADR 1500) does no harm on the Taylor-Green vortex across a turning component: error on over off 0.988 to 1.005, order in space 1.60 against 1.62, in time first order as before, BDF2 unchanged. With 18 of 19 option settings it is met; FringeFlux::Prescribed diverges by itself and is refused with it. With the geometry corrections on warped meshes the error falls to 0.4 times. The rest of F-369's error (1.04e-4) comes from the fringe pressure acting on the cells next to it: with PrescribedOwnGradient E falls to 2.8e-5, and the rest halves with the time step. Not slower. Recommended as the default, which would move 23 tests in 5 files; the maintainer decides. Defaults unchanged.

> Follow-up: "Overset: the own-frame start of the fringe cells as the default", deps F-1399. Acceptance: Only after the maintainer's yes to question 1 of ADR 1508. OversetSolver starts the fringe cells from their own old time and place unless it is told otherwise, FringeFlux::Prescribed keeps the old start, the way back gives every recorded value of today bit for bit, and each test that moves is one that ADR 1508 lists or is named with its old and new value; the ratio limit of overset_f487.rs is not moved without the maintainer's word.
