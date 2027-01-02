# ADR 1917: F-1861 registration: heat and friction in wall cells at sharp edges and corners

- Status: REGISTERED 2027-01-02, written before any code of F-1861 and before any run of its checks. Everything below is read from the code or worked out by hand
- Item: F-1861, first stage: is there a fault, how large, and where
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`, version 10
- Branch `f1861-inner-corner-walls`, from main

Size (agent): partial; 1; 0; 1; 60000

Brief: [docs/adr/briefs/f1861-inner-corner-walls.md](briefs/f1861-inner-corner-walls.md)

## The suspicion

In a user's large case the solved wall heat looks too low on leaning layer cells in inner corners, and the plain slope from wall to first cell looks too high. Nobody has checked this against an exact answer.

The heat through a wall face with a given temperature has two parts: the temperature difference over the normal distance, and a part for the way from cell to face that runs along the wall. The second part needs the slope of the temperature *along the wall*. The code takes it from the gradient of the wall cell, a least-squares fit to the face neighbours.

In an inner corner one of these neighbours lies round the corner, at the other wall. By symmetry it has nearly the same temperature, although it is much further from this wall. One linear slope for all neighbours then gives the cell a slope along the wall that the wall does not have. If the cell leans away from the corner, this takes heat away. The same gradient is in the matrix, so this is about the solution and not only about the report.

Only the slope along the wall counts: the vector that multiplies the gradient lies in the plane of the face, so a normal part of the gradient, right or wrong, drops out.

## Estimate by hand

Right angle, bricks, two walls of temperature 0. The corner cell has four neighbours of equal weight after the weighting with 1/distance²: the wall, the cell above, the next cell along the wall, and the one round the corner. `A` is the true slope at the wall, `L` the lean (way along the wall over normal distance). The fit gives

    along / normal = (1 + L) / (3 + L),   A / normal = 1 + L (1 + L)/(3 + L) + (1 + L²)/(2 (3 + L))

and the heat is too low by `L * along / A`. The key `corrected` replaces the part of the gradient along the line from cell to face by the difference between the two. The slope along the wall then becomes `(along + L (A - normal)) / (1 + L²)`.

| Lean | `owner` | `corrected` | `dropped` |
|---|---|---|---|
| 1/2 | -15 % | -18 % | 0 |
| 5/6 | -25 % | -30 % | 0 |
| 1 | -29 % | -36 % | 0 |

So **`corrected` is not expected to cure this**; by this estimate it is worse than today. `dropped` is right here only because the wall has one temperature.

**The wall face is not the only one.** The faces between the layers take the mean of the gradients of their two cells, and these cells have neighbours round the corner too. A key that acts on wall faces leaves them as they are. Where most of the resistance lies in the layers, a cure of the wall face alone should change the solved heat little. The rows S1 to S4 ask this.

## Which equations share the formula

Read at c608ab420, nothing run. "Options" means that `solver.gradient_boundary` can act there.

| Equation | Part along the wall from the cell's gradient | Options |
|---|---|---|
| heat at constant density, carried scalars, `scalar.rs` | with `linear_upwind` and the limited schemes | yes |
| heat of a gas, `varden.rs` | the same | no, the plain operator |
| melting and freezing, `solidification.rs` | always | no |
| electric potential | with its non-orthogonal correction | if selected |
| momentum, `simple.rs`, `pimple.rs` | with such a scheme or a corrector; also with `wall_loads.cell_offset = "corrected"` | if selected |
| momentum, `fractional.rs`, `varden.rs`, `vof.rs` | with a gradient | no |
| momentum, `coupled.rs` | only its segregated form, or with `cell_offset` | no |
| `k`, `omega`, `nuTilda` | only if `turbulence.convection` has a gradient; the default `upwind` has none. `k` has a given wall value only without a wall function; `omega` has one on every wall, but the wall law then often sets the wall cell itself | if selected |
| radiation, Reynolds stresses | never | |

For momentum the fault is known on flat walls too: ADR 1808 (F-1752, parked, not on main) found 14 % of the friction on tetrahedra in a logarithmic profile, with no corner. Its key took the slope along the wall from the velocities of the wall itself. So on tetrahedra a corner is not needed. On bricks it seems to be, and F2 below checks that.

**Heat first.** The other equations get rows of their own after this stage.

## Candidate cure, not more than that

The slope along the wall comes from the given values of the wall faces around, as in ADR 1808, and the wall cell's own gradient is not used. This is exact for a wall of even temperature and for one whose temperature changes evenly. Three points are open: the faces round the corner must not enter that fit when both walls are one patch; a wall with a given heat or a coupled wall has no given values; and it does nothing for the faces between the layers. Any cure comes behind a key and its default is the maintainer's.

## Cases

- **Corner.** Two walls, y = 0 and x = 0, from the corner to 0.5, one cell thick. Only the layers are meshed: 8 of them, first height 0.0005, growth 1.3 (together 0.0119), 10 cells of 0.05 along each wall. The line from the corner runs along the diagonal; the next two lean by 2/3 and 1/3, all others stand upright. So the cells lean by 5/6, 1/2 and 1/6, and the first is the *corner cell*. Exact field `T = x y`, conductivity 1, no source. The walls are at 0 and the exact values are given on all other boundaries. Exact heat through a wall face: its area times x at its centre.
- **Flat, uneven wall.** One flat wall, the same layers, all lines lean by 1, `T = y + 0.2 x`.
- **Flat, curved profile.** The same mesh, wall at 0, `T = 1 - exp(-y / 0.002)`. The first and last cell of each layer do not count.

"Held" means that the exact values stand in the cells and the heat is that of the operator. "Solved" means that the equation was solved with the exact values on the boundaries, without flow, `linear_upwind`, until the heat changes by less than 1e-9. All deviations are relative to the exact heat.

## Checks

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| C1 | held, corner mesh, cells that stand upright, `owner` | 1e-9 | exact there | rounding | code verification |
| C2 | held, corner cell, `owner` | reported; "shown" if 10 % or more too low | less would not explain the case | expected 25 % | solution verification (question, no limit) |
| C3 | held, corner cell, `corrected` | reported | | expected 30 % too low | solution verification (question, no limit) |
| C4 | held, corner cell, `dropped` | 2 % | the cell centre lies 0.8 % further from the corner than the face | 1.2 % | code verification |
| C5 | held, second cell (lean 1/2, no neighbour round the corner), `owner` | 2 % | 0.2 % from the same cause | 1.8 % | code verification (control) |
| F1 | held, flat uneven wall: `owner` and `corrected`; and `dropped` | 1e-9; `dropped` at least 10 % off | linear field; 0.2 times the lean | rounding; expected 20 % | code verification (control) |
| F2 | held, flat wall, curved profile, `owner`: the part along the wall over the straight part | 1e-6 | the two neighbours along the wall cancel | rounding | code verification (control) |
| F3 | the candidate, its formula in the test only: corner cell, and flat uneven wall | 2 %; 1e-9 | as C4 and F1 | as there | code verification |
| S1 | solved, corner cell, `owner` | reported; "shown" if 10 % or more too low | as C2 | expected 15 to 30 % | solution verification (question, no limit) |
| S2 | solved, corner cell, `corrected` and `dropped` | reported | | expected within 5 points of S1 | solution verification (question, no limit) |
| S3 | solved with the exact gradient given to every face | 2 % | the gradient is the only approximation left that matters | not known | code verification |
| S4 | for S1 to S3: plain slope at the wall, and temperature difference over normal distance between layers 1-2, 2-3, 3-4 | reported | | | solution verification (question, no limit) |

**Planted fault:** the operator treats `owner` as `dropped`. F1 must fail.

**Decision rule.**

- C1, C4, C5, F1, F2 or S3 missed: the case or the explanation is wrong. The item stays todo and no cure is proposed.
- C2 not shown: the explanation is wrong, and that is said.
- C2 shown, S1 not shown: the operator is wrong in the corner cell, but the heat hardly changes, because the temperature of the cell moves until the heat fits. Then what the user sees is a slope that is too high, and not a heat that is too low.
- C2 and S1 shown, and `dropped` in S2 within 5 %: a cure at the wall face is enough, and the candidate gets a registration of its own before its code.
- C2 and S1 shown, and `dropped` in S2 not within 5 %: the gradient of the cells at the corner needs the cure and not the wall face alone. The candidate is then not enough.

In every case the item is partial after this stage, as momentum and turbulence are not tested.

**Not covered:** other angles than a right one, tetrahedra, flow and turbulence, outer corners (the heat has no finite value at their edge), walls with a given heat, coupled walls. The size seen in the user's case is not explained by this record.

## Where this comes from

This case takes the place of one planned in ADR 1862 (F-1806, not on main) and never run. That one had cells of 0.05 along a wall where the temperature changed over 0.02, so the wall heat would have been about 10 % off even with a perfect gradient. It also had most of its resistance outside the layers, where a fault in the layers can hardly be seen in the heat.

## Amendment 1 (2027-01-02): the balance layer by layer, before any run

Asked for by the lead, to tell "the heat is too low" from "the slope is too high and the heat is right".

For every face between two layers and for the wall face, the test prints the heat towards the wall as the equation has it, in its two parts: the *straight* one from the difference of the two values, and the *slanted* one from the gradients. All are over the exact heat. It also prints what comes into each cell through its other faces. If the heat is right and only the slope is off, the sum is 1 and the straight part is above 1. If the heat is too low, the sum is below 1.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| S5 | solved (S1 to S3): the printed heats of all faces of a cell add up to zero, over the heat at the wall | 1e-6 | they are the heats of the equation that was solved; the runs stop at 1e-9 | 1e-3 | code verification |

"Solved" now also asks for a residual below 1e-10. "The heat" in the rule for stopping is that of the corner cell.

**Can the same balance be read from a saved state?** Read from the code: yes, from a restart file together with its case file, for a steady run with k-omega SST and the energy equation (ADR 1852, not on main).

| Needed | Where |
|---|---|
| mesh with the names of the patches, temperature, mass flux of every face, eddy viscosity, y+ of every wall face | restart file |
| temperature or heat given at the walls, viscosity, conductivity, density, heat capacity, turbulent Prandtl number, convection scheme, gradient keys | case file |
| conductivity at the wall faces | not stored, but it follows from y+ and the law of the wall |

Two limits. The state must be settled, or the balance is open by what still changes. And a file of results (`.vtu`) is not enough by itself: it has no patches and no mass flux. A reader has a check of its own: its heat through each patch must be the value of the report `heat_flow`.

Test: `crates/rcfd-fv/tests/inner_corner_f1861.rs`, with the planted fault beside it.

## Amendment 2 (2027-01-02): the outer edge, before any run of the test

The list above said that outer corners are not covered, because the heat has no finite value at their edge. That was the wrong reason to leave them out. At the centre of the wall face beside the edge the exact heat is finite, and the fault should be there too: the neighbour round an *outer* edge lies behind the plane of the wall, and by symmetry it has the same temperature again. The layers at an outer edge lean out over it, so the lean has the other sign, and so has the false slope. The product is the same.

The fit by hand, as above, for two walls with the angle `a` between them on the side of the fluid. The direction to the neighbour round the corner is `(-sin(a/2), cos(a/2))`, and each wall has one even temperature. Error of the heat at the wall face, for cells that lean along the bisector of a symmetric corner:

| Angle on the side of the fluid | Lean | `owner` | `corrected` |
|---|---|---|---|
| 90 degrees (inner) | 5/6 | -25 % | -30 % |
| 270 degrees (outer) | -5/6 | -25 % | -30 % |
| 270 degrees | -3/2 | -38 % | -49 % |
| 200 degrees (shallow, outer) | -1 | -9 % | -9 % |
| 200 degrees | -1/6, the lean of its own bisector | about -1 % | about -1 % |

So the two corners are alike, and a shallow turn matters only if its cells lean far more than its own bisector does.

**Case "edge".** The mesh of the corner with the walls at 270 degrees: the first line leans by -1, the next two by -2/3 and -1/3. Exact field `T = r^(2/3) sin(2 t / 3)`, `t` the angle from the wall y = 0, both walls at 0, exact values on all other boundaries. Exact heat through a wall face: its area times the slope at its centre, `(2/3) x^(-1/3)`.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| E1 | held, edge cell, `owner` | reported; "shown" if 10 % or more too low | as C2 | expected 25 % | solution verification (question, no limit) |
| E2 | held, edge cell, `corrected` | reported | | expected 30 % too low | solution verification (question, no limit) |
| E3 | held, edge cell, `dropped` | 2 % | the cell centre lies 0.8 % nearer to the edge than the face, which is 0.3 % of the slope | 1.7 % | code verification |
| E4 | solved, edge cell: `owner`, `corrected`, `dropped`, and the exact gradient given to every face, with the columns of S4 | reported | the slope grows without limit at the edge, so this coarse mesh has an error of its own; the exact gradient shows it | not known | solution verification (question, no limit) |
| E5 | S5 for the runs of E4 | 1e-6 | as S5 | as there | code verification |

The limits above stay. The decision rule stays too, and E1 adds to it: if E1 is shown, the item is about every sharp turn of a wall and not only about inner corners, and a cure has to work at both. E3 missed means that this explanation is wrong for the edge.

Still not covered: a shallow turn with strongly leaning cells. The estimate above is all there is for it.

## Amendment 3 (2027-01-02): a cure for the general case, before any run of the test

The title said "of inner corners" until today. The file keeps its name.

**What a cure has to stand.** A wall temperature that changes along the wall, a wall beside one of another temperature, a wall with a given heat, and the faces between the layers. `dropped` fails the first. The candidate above takes the slope from the wall values, so it has nothing for a given heat or for the faces between the layers.

**Second candidate, one-sided fit.** The fit of a cell in the layers leaves out the neighbour on the other side of a sharp turn of the wall. Everything else stays as it is, with the wall's own value and with every neighbour on the same side. The idea: a linear field on one side of the turn is then reproduced, whatever the other wall does.

| Case | Why it should hold |
|---|---|
| temperature changes along the wall | the neighbour on the same side carries the slope, as in C5 |
| another temperature round the corner | that value does not enter |
| given heat | the wall face itself has no slanted part then; the faces between the layers take the gradient of the fit, and it uses the wall value that the program works out as today |
| faces between the layers | the gradient of the cell is changed, and not the wall face alone |

It leaves open: from which turn on a neighbour is left out (the estimate says 9 % at 20 degrees and lean 1); up to which height; and a cell between two sharp turns, as in a strip one cell wide. Such a cell has no neighbour along the wall left, and then it has to keep both. A coupled wall is not tested. The key would be off by default, and it gets a registration of its own before its code in the program. Here the formula is in the test only.

**Fields added.** On the corner mesh: *uneven*, `T = x y + 0.02 x`, so the wall y = 0 changes along its length; exact heat as before. *Step*, `T = 2 t / pi` with `t` the angle, so one wall is at 0 and the other at 1; exact heat `2 / (pi x)`.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| K1 | held, first cell, one-sided fit: corner, edge, uneven, step | 2 % | as C4 and E3; for the step the cell centre is 0.8 % further out, and so is its heat | 1 % | code verification |
| K2 | held, first cell, uneven: `dropped` | at least 10 % off | 0.02 times the lean over the slope 0.025 | expected 67 % | code verification (control) |
| K3 | solved, first cell, one-sided fit: corner | 2 % | as S3 | not known | code verification |
| K4 | solved, first cell, one-sided fit: edge | reported, beside the exact gradient of E4 | as E4 | not known | solution verification (question, no limit) |
| K5 | S5 for the runs of K3 and K4 | 1e-6 | as S5 | as there | code verification |

K1 or K3 missed: this candidate is not proposed.

**Which other terms use this fit near an edge.** Read at c608ab420, nothing run.

| Term | Same fit | Expected |
|---|---|---|
| friction: diffusion of momentum, when it has a slanted part (table above) | yes | the velocity is 0 on both sides of the edge, as the temperature is the same there, so the error should be of the same kind and sign |
| diffusion of `k` and `omega`, when `turbulence.convection` has a gradient | yes | `k` the same where its wall value is given; `omega` mostly between the layers, as the wall law often sets the wall cell |
| convection with `linear_upwind` and the limited schemes | yes | the value carried to a face uses the false slope; small in the lowest layers, where little flows |
| production of turbulence and the cross term of SST | no, `green_gauss` | not this fault; whether that gradient is good at an edge is not examined here |
| slopes of the pressure | yes | the pressure hardly changes across the layers, so no false slope of this kind is expected |

None of this is tested here. Friction gets its own rows after the heat.
