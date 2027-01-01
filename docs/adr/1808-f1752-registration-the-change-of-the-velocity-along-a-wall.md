# ADR 1808: F-1752 registration: the change of the velocity along a wall

- Status: registered 2026-12-31, before any code of F-1752 and before the runs named "by hand" below at 16 and 24 cells with a turbulence model were read
- Item: F-1752
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1752-change-along-the-wall`, on `f1747-velocity-at-the-face-centre` (ADR 1803), because the turbulent rows need both

Size (agent): large, one pull request

Brief: [docs/adr/briefs/f1752-change-along-the-wall.md](briefs/f1752-change-along-the-wall.md)

## The error

Where the centre of a wall cell does not lie above the centre of its wall face, the slope at the wall is `(u_f - u_c)/dn - (e/dn . grad) u`, with `e` the part of the way from cell to face that lies along the wall ([ADR 1583](1583-f1447-registration-the-wall-shear-of-skewed-wall-cells.md)). The momentum equation takes `grad u` from the wall cell, as soon as its diffusion has a gradient (`linear_upwind`, the default, or a non-orthogonal corrector).

In a straight channel the velocity does not change along the wall and the part is zero. The gradient of a tetrahedron, fitted to four neighbours in a curved profile, is not. The part is then multiplied by the viscosity of the face, which with a wall function is many times the molecular one.

**Measured without the solver, before this record.** An exact profile on the cells; the part in percent of the friction:

| mesh | log profile, wall function | parabola, laminar |
|---|---|---|
| bricks split into six tetrahedra, 8 cells across | -14.2 | -1.1 |
| the same, 16 | -14.1 | -0.5 |
| the same, 20 | -14.4 | -0.4 |
| free mesh, 20 | -11.6 | -0.4 |

A finer mesh does not cure it with a wall function.

**In the solver, before this record.** Channel of height 1, periodic, k-omega SST, half-height Reynolds number 1000, body force 2, split bricks with 8 cells across, `linear_upwind` with `point_neighbours`; mean speed:

| | part as today | part left out |
|---|---|---|
| without the cure of F-1747 | 22.58 | 21.24 |
| with it | 20.04 | 19.21 |

Bricks give 19.79 (8 cells), 19.65 (16 cells, the same y+ as the tetrahedra above) and 20.60 (y+ 1). So at 8 cells today's value with F-1747 is nearer to the bricks than the cured one. **This speaks against the cure or for two errors that cancel, and this record has to tell which.** Laminar with F-1747, exact 1: 0.9852 as today, 0.9831 left out (8 cells); 0.9886 and 0.9880 (16 cells).

The force balance alone decides nothing: it closes with the part and without it.

## The cures considered

| Cure | channel, log profile | a flow that doubles over the length of the mesh, rms error per face at 8 and 16 cells |
|---|---|---|
| molecular viscosity for the part | 3 to 6 % of the friction stay wrong | not better than today |
| **the wall's own velocity** gives the change along the wall | exact | 2.2 and 1.1 %, mean zero |
| the wall stress of the neighbouring faces gives it | exact | 0.55 and 0.14 % |

Taken: the second, as the simplest that is exact in the channel. The third is the reserve if a limit of V2 to V5 is missed. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Design

- **D1.** The change along the wall is `(e . grad_w) u_w`, with `grad_w` a least-squares fit to the velocities of the neighbouring faces of the same patch, those that share a point. It is zero on a wall at rest or in translation, and has to be exact for a wall that turns as a rigid body, also a curved one.
- **D2.** On the faces of walls the momentum equation takes D1 in place of the cell's gradient, whatever the convection scheme and the correctors. Inlets and all other faces stay as they are.
- **D3.** Key `solver.change_along_wall` = `"cell"` (default, as today) or `"wall"`. It enters the hash and the written case only when it is set. With `"cell"` no operation is added.
- **D4.** `solver.wall_loads.cell_offset = "corrected"` takes the same change as the equation, so that the reported force stays the applied one. What is reported by default is F-1751 (ADR 1807) and does not move here.
- **D5.** Served: the steady constant-density solver, `simple` and `simplec`, with and without a turbulence model. Refused at the key elsewhere, as untried, and together with `gradient_boundary` for the momentum equation, which rules the same term.

## Checks

"Split bricks" and "free mesh" are the two kinds of tetrahedra. Rows with a turbulence model use `face_velocity = "face_centre"`, `point_neighbours` and the seam key `pair`.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V1 | log profile held, wall-function viscosity, split bricks 8 and 16, free mesh: the part with the key, over the friction | 1e-12 | exact by D1 | 0 | not stated | code verification |
| V1c | the same as today | at least 0.10 on split bricks, 0.05 on the free mesh | shows that V1 can fail | 0.14, 0.12 | not stated | code verification (control) |
| V2 | a flow that doubles over the length held: rms error at 8 cells; ratio 8 to 16 | 3e-2; at least 1.8 | first order with a third to spare; first order | 2.2e-2; 2.0 | not stated | code verification |
| V3 | rigid rotation about an oblique axis held, on a warped box and on tetrahedra between two cylinders: error of the wall slope over the largest | 1e-10 | exact for a linear field | 1e-13 | not stated | code verification |
| V3c | V3 with the part left out | at least 1e-2 | shows that the part is needed there | 1e-1 | not stated | code verification (control) |
| V4 | laminar flow between cylinders, the inner one turning, tetrahedra, solved: rms error of the velocity with the key over that of today | 1.1 | "does not harm" | 1.0 | not stated | solution verification |
| V5 | a plate that slides, linear profile, split bricks, solved: largest error over the speed of the plate | 1e-6 | exact solution; the runs stop at 1e-9 | 1e-8 | not stated | code verification |
| V6 | laminar channel with F-1747: mean speed with the key against today, split bricks 8 and 16, free mesh 8 | 5e-3, 2e-3, 1e-2 | twice what is known, rounded; free mesh not known | 2.1e-3, 6e-4 | not stated | solution verification (no harm) |
| V7 | turbulent channel with the key: reported friction (`stress = "wall_velocity"`) against the force, split bricks and free mesh, 8 cells | 5e-3 | what the seam and the settling left before | 1e-3 | not stated | code verification |
| V8 | y+ 1, prism layers and tetrahedra: mean speed with the key against today | 2e-3 | must vanish where the cells stand upright | 1e-4 | not stated | solution verification (no harm) |
| V9 | default against the written default: hash, text, fields; every refusal of D5 at the key | same; an error | D3, D5 | same | not stated | unchanged default output (behaviour) |
| V10 | `baseline_hashes`, the case hashes, schema and inventory tests | unedited, green | D3 | green | not stated | unchanged default output |

**The proof, by hand with the program, 8, 16 and 24 cells across on split bricks.** The distance of the mean speed from bricks with twice as many cells (the same y+), with the key and as today. The cure counts as proven in the solver if

- P1: with the key the distance at 24 cells is at most half of that at 8, and
- P2: at 24 cells the distance with the key is smaller than as today.

If either fails there is a third error. It is then named as open, with the numbers, and the item is partial whatever the other rows say.

**Planted fault:** the sign of D1 reversed. V3 must fail.

**Decision rule.** Done when every row, P1 and P2 hold. A miss of V1, V3, V5, V9 or V10 leaves the item todo; any other miss makes it partial.

**Not claimed:** transient, coupled and compressible solvers; `k`, `omega` and heat at slanted wall cells; the speed that the wall function itself takes at the cell centre (left out by name in ADR 1583); a validation against experiments.

## Amendment 1, 2026-12-31, before the first run of the code

- **D1, curved walls.** The fit also takes the slope across the wall as an unknown where the neighbouring faces lie beside the plane of the face; without it a turning cylinder would not be exact.
- **D4, one report stays out.** `total_second_order` draws a parabola through two cells and is not the force that the equation applies, with the key or without; it keeps the correction of ADR 1583.
- **Meshes of the tests** (`crates/rcfd-api/tests/change_along_wall_f1752.rs`). Split bricks are written by the test. V1 takes the free mesh of ADR 1803 with 8 cells; V6 and V7 a free mesh of the same kind whose ends are periodic. V3 on tetrahedra uses the walls of a quarter of the gap between the radii 1 and 2.
- **V7** also prints the mean speed; no limit is set for it. The mean speed is judged by P1 and P2.

## Amendment 2, 2026-12-31: a third error, before any run at 24 cells

Mean speed at 8 and 16 cells, F-1747 on, from a trial build of F-1747 in which the part was left out by `gradient_boundary = "dropped"` (the same as the key on walls at rest). Bricks at the same y+: 19.647 (16 cells), 19.411 (32), 19.216 (48).

| | 8 cells | 16 cells |
|---|---|---|
| part as today | 20.041 (+2.0 %) | 21.099 (+8.7 %) |
| part left out | 19.211 (-2.2 %) | 20.848 (+7.4 %) |

Both move away from the bricks. **P1 is therefore expected to miss, and there is a third error**, as this record provided for. Suspected: the equations of `k` and `omega` leave out the part of their diffusion that belongs to slanted cells, because their convection is `upwind` by default and brings no gradient (F-1746). `turbulence.convection = "linear_upwind"` brings it, and a better convection too, which counts for nothing in this flow. With it:

| | 8 cells | 16 cells |
|---|---|---|
| part as today | 20.393 (+3.8 %) | 19.954 (+2.8 %) |
| part left out | 19.365 (-1.4 %) | 19.259 (-0.8 %) |

The runs also settle better (velocity residual 2e-7 in place of 4e-6 at 16 cells).

P1 and P2 stay as they are and are run as registered. Added, before their runs at 24 cells:

- **P3, P4:** P1 and P2 with `turbulence.convection = "linear_upwind"`, same limits: the distance at 24 cells at most half of that at 8, and smaller than as today.

If P1 or P2 is missed and P3 and P4 hold, the third error is F-1746 and not open. The item stays partial until F-1746 has its cure, as the rule above says.

## Amendment 3, 2026-12-31: the free mesh and a second Reynolds number, before their runs

Same channel, same keys as P3, with the real keys. Reference: bricks at the same mean y+, between two brick meshes by a straight line in the logarithm of y+. "All" means `face_velocity = "face_centre"`, `change_along_wall = "wall"` and `turbulence.convection = "linear_upwind"`.

- **P5**, free mesh, 16 and 24 cells, half-height Reynolds number 1000: with all, within 3 percent of the bricks, and nearer than with `change_along_wall = "cell"`.
- **P6**, half-height Reynolds number 5000, split bricks and free mesh, 16 cells: the same.

The limit is twice what split bricks showed at 8 cells (-1.4 percent), rounded up, since the free mesh is less regular. A miss is written down as such and makes the item partial.

## Amendment 4, 2027-01-01: P5 is missed at 16 cells; four rows that separate the possible causes, before their runs

**P5, free mesh, as far as it has run** (half-height Reynolds number 1000, all three keys, given force, settled, friction within 0.03 percent of the force):

| Cells | Mean y+ | Mean speed | Bricks at that y+ | Off |
|---|---|---|---|---|
| 8 | 60.75 | 20.237 | 19.64 | +3.0 % |
| 16 | 30.85 | 20.793 | 19.41 | +7.1 % |

The limit was 3 percent, so **P5 is missed at 16 cells**. The distance grows when the mesh gets finer. On split bricks with the same keys it was -1.6 percent at 8 cells (19.325). The three keys together do not cure the free mesh, and the item is partial at best.

**A correction to amendment 2.** It said that a better convection of `k` and `omega` counts for nothing in this flow. That is wrong on tetrahedra: the flow along the channel crosses slanted faces. The work on F-1746 separated the two at 8 cells on split bricks. With `upwind` the slanted part changes the mean speed from 19.182 to 19.185, with `linear_upwind` from 19.311 to 19.325. So the gain of `linear_upwind` there comes from the convection, not from the slanted diffusion. From here on the switch is called "convection scheme and slanted part together". "The third error is F-1746", as amendment 2 puts it, no longer follows from P3 and P4.

**What could be the cause.** At 16 cells the mean y+ is about 31, and the cells of a free mesh differ in height. Part of them then lie below y+ 30, where a wall law is weak on every mesh. Bricks of even height may hide that. Before looking for another error in the equations, these rows are run:

| Row | Case | Limit | What it says |
|---|---|---|---|
| S1 | turbulent, half-height Reynolds number 5000, free mesh, 8 and 16 cells, all keys | within 3 % of bricks at the same y+ at both, and at 16 no further off than at 8 | if it holds and every first cell lies above y+ 30: the cause at 1000 is the wall law at low y+, not the slanted cells. If it fails: it is not |
| S2 | no turbulence model: the viscosity is given as a + 0.4 y (1 - y), with a = 0.05 and 0.02, force 2, free mesh, 8 and 16 cells, all keys | error against the exact mean speed (2.01911 and 3.45949) at 16 cells at most twice that of bricks with 16 cells plus 5e-3, and smaller than at 8 | tests the momentum equation alone, without `k`, `omega` and the wall law |
| S3 | laminar, free mesh, 8 and 16 cells: mean speed with all keys against none | 1e-2, 5e-3 | as V6 |
| S3e | the same against the exact value 1, with all keys | 3e-2, 2e-2 | twice what split bricks showed, rounded |
| S4 | lowest, mean and highest y+ of the first cells beside every turbulent row | none | shows whether S1 may be read as above |

"Against none" in S3 also holds the change that F-1747 makes, which is wanted; if S3 is missed, the row with `change_along_wall` alone left out decides which key it was.

The rows run on GitHub with the program of this branch (run 53061048864, queued when this was written).

## Amendment 5, 2027-01-01: results of amendment 4 on 8 and 16 cells, and three rows about the cells beside the wall, before they are looked at

**Results (run 53061048864, part "small").**

| Row | Result | Verdict |
|---|---|---|
| S1 | 24.914 (+4.1 %) at 8 cells; above 26.26 (+9.8 %) at 16, still rising, friction 0.8 % below the force. Lowest first cell at y+ 194 and 90 | **missed**. The wall law at low y+ is not the cause |
| S2 | a = 0.05: +2.9 % at 8, +0.9 % at 16 (bricks +14.1 %, +3.8 %). a = 0.02: +7.0 %, +3.0 % (bricks +33.7 %, +10.1 %) | holds. The momentum equation alone converges on the free mesh |
| S3 | all keys against none: +4.8 %, +5.6 % | **missed** as written. It is the gain from F-1747; `change_along_wall` alone makes 0.2 % and 0.05 % |
| S3e | 1.0 % and 0.5 % below the exact value | holds |
| S4 | half-height Reynolds number 1000: lowest, mean, highest y+ 40, 61, 105 at 8 cells and about 20, 32, 51 at 16 | recorded |

What is left is `k`, `omega` and the wall function on slanted cells. Without any key the free mesh is 10.1 % too fast at 8 cells. With F-1747 alone it is 17.1 % too fast: two errors cancel in part today.

**A suspicion from reading `sst.rs`.** The law of the wall gives shear, production and `omega` only to cells with a face on the wall. On tetrahedra other cells touch the wall with an edge or a corner. They lie nearly as close to it and get none of that. Their shear comes from a Green-Gauss gradient with plain interpolation, which is not exact on slanted cells even for a linear field.

Classes: **F** has a face on the wall, **E** touches it with an edge or a corner only, **I** is the rest.

| Row | What is done | Expected | How it is read |
|---|---|---|---|
| T1 | the free mesh inside, one layer of prisms on each wall, its cell centre at the mean y+ of the free mesh's first cells. 8 and 16 cells, half-height Reynolds number 1000, with all keys, with none, and with F-1747 alone. Against bricks at that y+ | with all keys the distance falls to half or less | at 16 cells a third or less of +7.1 % left: the error sits in the cells at the wall. Two thirds or more left: it sits in `k` and `omega` in the slanted inside. Between: both |
| T2 | the settled runs with all keys on the free mesh, 8 and 16 cells: `k`, `omega` and the eddy viscosity against the distance from the wall, by class, over those of bricks at the same distance | E: `omega` at least 10 % too high, eddy viscosity at least 10 % too low. F and I within 10 % | the class that is off most carries the error |
| T3 | no solver: the log profile held at the cell centres, production `nu_t S^2` summed by class, with the gradient of the code and with least squares, over the exact sum | E: the gradient of the code is off by 20 % or more, least squares by less | says whether the gradient can be the cause in E |

T1 also takes the slant away from the cells that have a wall face, so it cannot tell E from F. T2 does that.

## Amendment 6, 2027-01-01: T2 and T3, and what was found in print

**T2**, all keys, given force, settled. Geometric mean over the cells of each class, over bricks with 64 cells at the same distance (interpolated in log-log, the velocity against the logarithm). The last block shows what coarse bricks do by themselves.

| Mesh, class, distance in wall units | `k` | `omega` | eddy viscosity |
|---|---|---|---|
| free 8, F | 0.86 | 0.79 | 0.97 |
| free 8, E | 0.94 | **1.49** | **0.61** |
| free 8, I, 150 to 300 | 1.06 | **1.75** | **0.58** |
| free 8, I, 300 to 600 | 1.32 | 1.38 | 0.82 |
| free 8, I, 600 to 1000 | **1.93** | 0.72 | **2.49** |
| free 16, F | 0.91 | 0.83 | 1.01 |
| free 16, E | 1.02 | **1.41** | **0.70** |
| free 16, I, below 150 | 1.19 | **1.64** | **0.62** |
| free 16, I, 150 to 300 | 1.38 | 1.44 | 0.78 |
| free 16, I, 300 to 600 | 1.61 | 0.83 | 1.70 |
| free 16, I, 600 to 1000 | **1.89** | 0.87 | **2.17** |
| bricks 16, first cell | 1.10 | 0.79 | 1.25 |
| bricks 16, second cell | 1.12 | 1.05 | 1.07 |
| bricks 16, above | 1.02 to 1.05 | 1.03 to 1.04 | 1.00 |

- **E is as expected**: `omega` 41 to 49 % too high, eddy viscosity 30 to 39 % too low. F agrees with what bricks of this size do themselves.
- **I is not as expected.** The same fault goes on above E, with no smaller size, up to about 300 wall units. So it is not a matter of the cells with an edge on the wall alone. Too little eddy viscosity there makes the profile steeper, and the channel too fast.
- Further in, `k` is up to 1.9 times and the eddy viscosity more than twice that of bricks. That slows the channel down. Two errors cancel in part here too.

**T3**, log profile held, production over the exact one:

| Mesh | E: gradient of the code | E: least squares | I: gradient of the code | I: least squares |
|---|---|---|---|---|
| free 8 | 1.08 | 1.24 | **1.27** | 1.05 |
| free 16 | 1.12 | 1.22 | **1.28** | 1.04 |
| free 24 | 1.10 | 1.21 | **1.27** | 1.04 |
| split bricks 8 | 1.01 | 1.15 | **1.31** | 1.06 |

- **The expectation for E is missed**: the gradient of the code is off by 1 to 12 %, less than the 20 % registered, and least squares is worse there. The gradient is not the cause in E.
- **In the inside it is off by 27 to 31 %, and a finer mesh does not help.** That is the plain interpolation in the Green-Gauss sum, which is not exact on slanted cells. It produces too much `k` and fits the surplus of `k` in the middle. T3 was computed by a separate script that follows the formula of the code, not by the code itself.

**Reading so far.** Two faults, neither of them in the momentum equation: `omega` too high near the wall, in E and in the cells above, and the shear of slanted cells too large everywhere else. Curing only the second would take away `k` in the middle and make the channel faster still. The cause of the first is open. T1 is queued.

**In print.** No publication was found that treats cells touching the wall with an edge only. The general rule found is that `omega` is not solved but set in the cells at the wall, without a word on which cells these are on tetrahedra. Mukha, Bensow and Liefvendahl (arXiv:2009.00295, wall-modelled large-eddy simulation) call prisms at the wall the standard practice and find the shape of their base of secondary importance. One report of NASA on a cell-centred solver for tetrahedra and mixed meshes (NTRS 20140000342) could not be reached.

## Amendment 7, 2027-01-01: the omega equation term by term, registered before it is computed

T2 leaves open why `omega` comes out 1.4 to 1.75 times too high near the wall. The lead named two candidates: the shear (T3), because the source of `omega` is `gamma S^2` in the code too, and the diffusion, because `omega` falls like 1/y and a straight line between two cell centres lies above such a curve. The third is the convection: the flow crosses slanted faces, and what goes in and out of a cell must cancel there exactly.

**T4, no solver, by a separate script after the formulas of the code.** Held are the exact fields of the layer where the law of the wall is logarithmic: `u = ln(E y+)/kappa`, `k = 1/sqrt(beta*)`, `omega = 1/(sqrt(beta*) kappa y)`, `nu_t = kappa y`, inner constants of SST. They satisfy the `omega` equation within 0.3 percent: source 3.31, diffusion 1.67, destruction 4.96, in units of `1/y^2`. Convection is zero.

- **T4a:** each term of the discrete equation, by class of cell, over the destruction. Only cells below 0.3 of the channel height count, where the other wall plays no part. Beside it, bricks of 8 and 16 cells.
- **T4b:** the discrete `omega` equation solved alone with `u`, `k` and `nu_t` held, the cells with a wall face fixed as the code does, cells above 0.3 held. Then again with one term at a time put to its exact value. The term whose exchange takes away most of the surplus is the cause.

Settings as in the rows with all keys: `linear_upwind` with the gradient over the point neighbours, diffusion with its slanted part; and the shipped ones, `upwind` without the slanted part.

| | Expected |
|---|---|
| shear | raises `omega` by 4 to 6 % in E and about 13 % above, by T3. Not enough for what T2 shows |
| diffusion | the lead expects this term to be the cause. On bricks the same straight line gives only 4 to 5 % too much from the second cell on (T2) |
| convection | my own expectation: the largest imbalance, because the speed times the slope of `omega` is large against the other terms: about `u+ / (kappa y+)` times the cell's own share of slant |
| T4b with all terms as in the code | 1.3 to 1.8 in E and just above. If it stays below 1.15, the surplus comes from the coupling with `k` or the speed and not from this equation |

## Amendment 8, 2027-01-01: T4 and the first half of T1; a question about the cure, registered before it is computed

**T4b.** The `omega` equation solved alone, `u`, `k` and `nu_t` held. Mean of `omega` over the exact value, 8 cells. Cells above E are split at 300 wall units (0.15 of the height):

| | free mesh: E, above, 300 to 600 | split bricks: the same |
|---|---|---|
| all keys, as in the code | **1.65, 1.70, 1.29** | 1.33, 1.41, 1.17 |
| shear exact | 1.64, 1.67, 1.26 | 1.31, 1.36, 1.12 |
| diffusion exact | 1.68, 1.71, 1.23 | 1.31, 1.35, 1.08 |
| **convection left out** | **1.02, 1.09, 1.06** | 1.02, 1.15, 1.09 |
| shear exact and convection left out | 1.00, 1.02, 1.01 | 1.01, 1.05, 1.03 |
| shipped (`upwind`, no slanted part) | **1.87, 2.04, 1.72** | 1.49, 1.47, 1.28 |
| shipped, convection left out | 1.07, 1.12, 1.08 | 1.09, 1.14, 1.10 |

**The convection of `omega` is the cause.** Nothing changes along the channel, so it should be zero. In the single cells it is 11 to 24 times the destruction (T4a, rms over each class), with either sign. The flow is fast, it crosses slanted faces, and `omega` falls so steeply from one cell to the next that the value rebuilt at the face is wrong. The sizes 1.65 and 1.70 fit T2, which found 1.49 and 1.75 in the solver. Both guesses of the lead are answered: the shear explains 1 to 5 percent, the diffusion nothing to speak of. T4b as a whole came out as expected (1.3 to 1.8), and the order of the causes as in the third row of the table of amendment 7.

**T1 at 8 cells.** One layer of prisms: all keys 20.243, none 21.709; without the layer 20.237 and 21.637. **It does not help at all.** That fits T4: the error sits in the slanted cells above. The rows at 16 cells decide, as registered.

**T5, the same script.** Near the wall `1/omega` is a straight line in y. If the face value for the convection is rebuilt from `1/omega` with its gradient, in place of `omega`, a linear fit is exact there. In the layer next to the wall, where the flow is resolved, `omega` goes like `1/y^2`; a fit of the logarithm is the middle way, and solving for `ln omega` is known in print. Only the rebuilt face value changes, not the equation.

| | Expected, all keys otherwise, T4b on the free mesh and split bricks at 8 cells |
|---|---|
| rebuilt from `1/omega` | E and above within 1.15, like convection left out |
| rebuilt from `ln omega` | between that and today |

**T5, result.** Mean of `omega` over the exact value, 8 cells, as in T4b:

| Face value of the convection rebuilt from | free mesh: E, above, 300 to 600 | split bricks: the same |
|---|---|---|
| `omega` (all keys, today) | 1.65, 1.70, 1.29 | 1.33, 1.41, 1.17 |
| `ln omega` | 1.45, 1.41, 1.18 | 1.22, 1.25, 1.13 |
| **`1/omega`** | **1.06, 1.06, 1.03** | **1.06, 1.11, 1.07** |
| `1/omega`, gradient over the face neighbours only | 1.24, 1.20, 1.11 | 1.17, 1.12, 1.11 |
| `1/omega`, shear exact as well | 1.04, 1.02, 1.01 | 1.02, 1.04, 1.02 |

Both expectations hold: with `1/omega` the surplus goes from 65 to 70 percent down to 6 on the free mesh, about as far as without any convection. What is left is mostly the shear.

This is a test of one equation with the rest held. It does not say how the coupled flow answers, nor what happens in a flow where `omega` really is carried along, at inlets, in separation, or with layers from y+ 1, where `1/omega` is a square and not a line. That belongs to an item of its own, with its own limits.

**Sources for `1/omega`.** Two-equation models that solve for `tau = 1/omega` are in print: NASA 1990 (NTRS 19900016954) and the k-tau form of SST, used for example in arXiv:2410.05561. The latter reports false structures far from walls, where `tau` grows without bound. That solving for `ln omega` is known in print, as amendment 8 says, was written from memory; the search made for this record did not find a source.

**T1 at 16 cells, read on 2027-01-01.** One layer of prisms, mean y+ 30.8, bricks 19.411: all keys 19.884 (+2.4 percent, settled), none 22.632 (+16.6, settled). Without the layer all keys gave +7.1, none more than +23. Here the layer takes two thirds of the error away with the keys and a part of it without them. So "it does not help at all", written above, holds for 8 cells only.

The last row of T1, F-1747 alone at 16 cells: 22.497 (+15.9 percent, settled).

## Amendment 9, 2027-01-01: why V5 missed, and a fault of symmetry planes

V5 is a plate that slides over split bricks with a linear profile. It missed its limit of 1e-6 by far: 1.04e-2. Largest speed across the gap, which should be zero, over the speed of the plate:

| Keys | `zmin`, `zmax` symmetry planes | `zmin`, `zmax` with the exact speed given |
|---|---|---|
| neither | 5.2e-3 | 4.4e-3 |
| `change_along_wall` alone, the set-up of V5 | 5.5e-3 | 4.4e-3 |
| `face_velocity` alone | 1.4e-3 | 1e-12 |
| both | 1.4e-3 | **1e-12** |

So the miss does not come from this key. It has two other causes: the mass flux without `face_velocity` (F-1747), and the symmetry planes. A symmetry plane gives its face the speed of the cell. On tetrahedra the centre of that face does not lie straight beside the centre of the cell but higher or lower, where the speed is another. The convection scheme and point-neighbour fit make no difference.

**The set-up of V5 is changed, its limit is not:** it takes `face_velocity = "face_centre"` as well, and the exact speed on `zmin` and `zmax`. As registered it would have tested these two faults and not the key. This was decided after seeing the result, and the first result stays on record as a miss.

**Open:** the fault of the symmetry planes is not part of this item. All channel rows here have two symmetry planes, so it is in their numbers too; how much it adds is not known.

## Amendment 10, 2027-01-01: the percentages on split bricks are doubtful

All bricks of the split meshes here are cut the same way, so these meshes have a preferred direction. Made periodic across, in place of the two symmetry planes, the flow in them drifts: at 8 cells, width 8, all keys, 21.744 along and -3.515 across. The planes turn that drift back into a roll. **So every mean speed of a turbulent channel on split bricks in this record, and the verdicts S1 to S3 and P that rest on one, is doubtful, with planes as well as without.** The held profiles (V1, V2, T4, T5) and the laminar rows with an exact solution do not drift from turbulence and are not concerned by this remark.

The free mesh has no such direction. Periodic in both directions, 8 cells: three keys 20.682 along and -0.09 across, none 21.566 and -0.08, against 20.237 and 21.637 with planes on another free mesh. The percentages on free meshes stay, give or take about 2 percent.

**24 cells, read from the hosted run 53061048864.** Free mesh, half-height Reynolds number 1000: with all three keys, also without F-1752 or with `tvd_van_leer`, `omega` runs away in the 4th or 5th iteration. Without keys 24.33 and with F-1747 alone 29.27, both still moving. Reynolds number 5000: all keys above 27.08, none above 28.59, both still moving. Split bricks, Reynolds number 1000, doubtful as said: all 19.687, without F-1752 20.226, both settled; F-1747 alone above 23.23, none 21.70. Split bricks, 16 cells, Reynolds number 5000, doubtful too, none settled: all 22.43, without F-1752 23.46, without F-1746 23.36, F-1747 alone 24.04, none 26.76.

## Note on the form, 2027-01-01

The lines "Size (agent)" and "Brief", the column "Margin" and the wording of the column "Kind" were brought into the form of `docs/process/agent-rules.md` after the registration. No check, limit, source or expectation was changed. The margins were not stated when the rows were registered.

Addendum on a source: Mukha, Bensow and Liefvendahl (arXiv:2009.00295) was read in its abstract. Both statements given above are made there; the body of the paper was not read for them.

## Amendment 11, 2027-01-01: V5 on moved points

The numbers of amendment 9 came from split bricks whose inner points were not moved. The mesh of the test moves them by 0.1 of a cell. Agent `aaa157c8fa58fb259` (F-1762) found that 2.8e-5 is left there, and my run gives the same. Both keys and the exact speed on the sides, largest speed across:

| viscosity | 0.02 | 0.1 | 10 |
|---|---|---|---|
| moved points | 1.1e-4 | 2.8e-5 | 2.9e-7 |

It falls with the viscosity, so it belongs to the convection. My explanation: each face carries the product of two speeds, both taken at its centre. Both are linear in y and exact there, but their product is a square, and the centre of a face gives its mean only to second order. On points that are not moved these errors cancel. So the profile is no exact solution of the scheme on moved points, and the expectation of 1e-8 in the registration was wrong for the mesh it named. That this error shrinks with the cells was not checked.

V5 now uses the points as they stand. The limit of 1e-6 stays. This is the second change of this set-up after a result.

## Sources read (2027-01-01)

Written by Claude, the background agent of F-1752; nothing above this heading was changed.

| citation | status | where | finding |
| --- | --- | --- | --- |
| That solving for `ln omega` is known in print (amendment 8, written from memory) | `read` | Hartmann, Held and Leicht, "Adjoint-based error estimation and adaptive mesh refinement for the RANS and k-omega turbulence model equations", section 2, the text below equation 1, at `elib.dlr.de/67469/1/HHL11.pdf` (the author's file, first 6 of 21 pages read) | agrees: the equations are written for `ln omega` "for a more moderate near-wall behaviour of the variable", and this keeps `omega` positive. The paper does this for a discontinuous Galerkin scheme and says nothing about tetrahedra or wall functions. |

## Addendum, 2027-01-01: results, and the item is parked

**State: partial, and parked together with F-1747.** The code is not on `main`. It stays on GitHub in the branch `f1752-change-along-the-wall`; its last commit with code is ad0c7453e. This record was copied to `main` without the code, and the link to ADR 1803 became a plain mention, since that file is not there.

Two hosted runs of `crates/rcfd-api/tests/change_along_wall_f1752.rs` (ubuntu): 53056747324 at 42571d2fc and 53092122751 at 75319b2bb. In between, the set-ups of V1c, V4 and V5 were corrected (amendments 6, 9 and 11); no limit was changed.

| Row | First run | Second run |
|---|---|---|
| V1, V1c | the control failed on its sign | hold |
| V2, V3, V3c | hold | hold |
| V4 | failed, the set-up gave the wrong wall velocity | holds |
| V5 | failed, 1.04e-2 | holds, with the set-up changed twice after a result |
| V6, V7, V8, V9 | hold | hold |
| V10 | holds | not run again |
| P1, P2 | the mean speed on split bricks is doubtful (amendment 10), so neither is judged | |
| P5 | missed on the free mesh with 16 cells (amendment 4) | |
| S1, S3 | missed (amendment 5) | |
| S2, S3e | hold | |
| Planted fault | **not run** | |

**What this says.** The key does what its design says: the slope at the wall is right, and the reported friction carries the force. It does not make the turbulent channel right. The large error there is the convection of `omega` (F-1760, ADR 1816), and the mass flux beside the centre of the face (F-1747, ADR 1803; shown again in ADR 1825).

**If somebody takes it up again:** V4 to V8 need a new registration. V4 to V7 were run together with F-1747, which is being repaired (F-1773), so their numbers will move. V5 was changed after results. P1 and P2 need a mesh without a preferred direction. The planted fault has still to run.
