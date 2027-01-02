# ADR 1919: F-1863 registration: the gradient of a layer cell leaves out the neighbour round a sharp edge

- Status: REGISTERED 2027-01-02, written before any code of F-1863 in the program and before any run with the values below
- Item: F-1863, the cure for what ADR 1917 (F-1861) describes, for temperature and carried scalars
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`, version 10
- Branch `f1863-one-sided-gradient`, on top of `f1861-inner-corner-walls`

Size (agent): partial; 1; 1; 1; 90000

Brief: [docs/adr/briefs/f1863-one-sided-gradient.md](briefs/f1863-one-sided-gradient.md)

## Why

The gradient of a cell is a fit to its face neighbours. Beside a sharp turn of a wall one of them lies round the turn. In thin layers the temperature goes up from each wall separately, and one linear field cannot be right on both sides. The fit then has a slope along the wall that is not there, and with leaning cells it takes heat away, at the wall face and between the layers (ADR 1917).

On a user's large case the temperature was solved again on the unchanged flow with this slope removed. The wall face alone gave a small part of the change, the layers the rest. So the cure changes the gradient of the cell, and not one face. That trial set the whole slope along the wall to zero, which is not a cure for walls of uneven temperature.

## The rule

A key `solver.gradient_edges`, `all` (default, today's fit) or `one_sided`. The name can still change before the code.

With `one_sided`, the fit of a cell leaves out a neighbour when all of this holds:

1. Both cells stand in columns of layers on wall faces, and the two cells are not in the same column.
2. The normals of their two wall faces differ by **more than 25 degrees**.
3. The centre of the cell is **lower than half the width** of its wall face. Width is the root of the area; on a mesh one cell thick, the length of the face in the plane.
4. The neighbours that stay still fix a slope in every direction along the wall. Measure: the unit vectors to the neighbours that stay beside the cell, laid into the plane of the wall, summed as products of each with itself; the smaller eigenvalue is at least 0.1. Otherwise the cell keeps all its neighbours.

Nothing else changes: weights, wall values, faces, matrix. Cells without such a neighbour are not computed again, so they keep every bit.

**Where the values come from.** They were chosen from the exact fields of ADR 1917 and by hand, and not from the heat of any real case.

- *25 degrees.* By the estimate of ADR 1917, a corner whose cells lean only as its own bisector asks (5/6 of the tangent of half the turn) is wrong by 0.7 % at 15 degrees, 1.3 % at 20, **2.0 % at 25**, 2.8 % at 30, 6 % at 45, 25 % at 90. 2 % is the limit of the rows with an exact field. A round shaft of 24 sides turns by 15 degrees. With more lean the fault below 25 degrees is larger: 8 % at 20 degrees and a lean of 1. That remains.
- *Half the width.* For `T = x y` the neighbour round the corner contradicts the slope of the cell by the share `1 - h/s`: `h` the height, `s` the distance from the corner along the wall, which is half a width in the first column. So the contradiction is there through all thin layers and ends at half a width. Above, the neighbour is a normal one.
- *0.1.* Two neighbours less than 18 degrees off one line give this value. Below it a slope rests on hardly anything.

## Checks

"Held", "solved", the meshes and the fields are those of ADR 1917. The key acts through the program's own code here, not through a formula in the test.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| A1 | held, first cell, `one_sided`: corner, edge, uneven, step | 2 % | K1 of ADR 1917 | 1 % | code verification |
| A2 | the same four, program against the formula in the test of ADR 1917 | 1e-9 | same formula | rounding | code verification |
| A3 | solved, first cell: corner | 2 % | K3 | not known | code verification |
| A4 | solved, first cell: edge; beside `all` and the exact gradient | reported | K4 | not known | solution verification (question, no limit) |
| A5 | held, edge and corner with turns of 10, 20, 30, 45, 60, 90 degrees, both keys, lean of the bisector | `one_sided`: 2.5 % at every turn | 2 % at 25 degrees, and the 0.5 % that the centres lie apart | 0.5 % | code verification |
| A6 | solved, corner with the exact *heat* given on both walls: temperature of the first wall face over the difference to its cell; both keys and the exact gradient | reported | the wall value the program makes from a given heat has an error of its own on leaning cells | not known | solution verification (question, no limit) |
| B1 | round shaft of 24, 48 and 96 sides with layers, `T = ln r`: gradient of every cell, `one_sided` against `all` | same bits | the largest turn is 15 degrees | none needed | code verification (control) |
| B2 | flat wall, all lines leaning by 1: the same | same bits | no turn | none needed | code verification (control) |
| B3 | strip one cell wide between two turns of 90 degrees: the same | same bits | rule 4 | none needed | code verification (control) |
| B4 | key absent: the recorded hashes of the cases | unchanged | default | none needed | code verification |
| B5 | 1 thread and 4 threads, `one_sided` | same bits | each cell alone | none needed | code verification |

**Planted fault:** rule 2 takes 120 degrees instead of 25. A1 must fail.

**Decision rule.** A1, A2, A3, A5 or any B missed: the key does not go in, and the miss is recorded here. Limits and the three values above do not move afterwards. If K1 or K3 of ADR 1917 is missed, no code is written at all. All met: the key goes in, off. A change of the default is the maintainer's.

**Order.** ADR 1917's run first. Then the formula on a saved state, outside the program. Then the code with rows A and B. Then one solved case with flow, whose row is added here before it runs.

## Not covered

- **Coupled walls** (heat through a solid). The wall value comes from both sides. The key is refused there with a located error until it has a row.
- **Partitioned runs.** The neighbour round the edge can belong to another part. Refused in the same way, until tested.
- **Given heat** has A6, a question without a limit. Nothing more is claimed.
- Turns below 25 degrees with strongly leaning cells; cells between two sharp turns (rule 4); tetrahedra, which have no columns.
- Green-Gauss gradients, used for the production of turbulence.

## Friction, `k` and `omega`: a step of its own

Nothing of it is in this item. What is expected, written before any run:

- **Friction.** The same error, of the same size. In thin layers the neighbour's value hardly matters: the difference over the long distance to it is almost 0 whatever it is, and that is what bends the fit. So each part of the velocity has it, although the flow turns at the edge. Friction beside an edge should be too low today by about what the heat is, where the diffusion of momentum has a slanted part, and the key should raise it there.
- **Separation.** At a sharp edge the shape fixes where the flow leaves the wall, so the place should hardly move. What can change is the layer that leaves: more friction on the last cells before the edge slows the lowest gas a little more. Whether the bubble behind becomes longer or shorter is not predicted. On a shallow or rounded turn nothing changes, by rule 2.
- **`k`.** Like the temperature where its wall value is given, if its convection scheme has a gradient.
- **`omega`.** It falls so steeply from the wall that no linear fit is good there. Only the faces between the layers count, as the wall law often sets the wall cell. Sign not predicted.
- **Value carried to a face** by `linear_upwind`: uses the same gradient. If the key acts on diffusion only, this stays as today. In this item the key acts on the gradient of the equation as a whole, so on both, for temperature and scalars.

The heat after that step is not the sum of the two: friction and eddy viscosity change the flow beside the edge.

## Amendment 1 (2027-01-02): the formula on a saved state, and a row that decides rule 4, before any code

**What was tried.** The rule as registered, outside the program, on the unchanged flow of the user's large case of ADR 1917. Beside it stood the trial that sets the whole slope along the wall to zero in the lowest layers. On the patch with the largest effect both give almost the same heat. Another height (0.2 widths, or none) changes little there. On one group of outer edges the rule gives only half of the other trial.

**Why.** In half of the cells of that group rule 4 keeps all neighbours. They are triangles: one neighbour lies round the edge, and the other two stand almost opposite each other, 15 degrees off one line. Their measure is 0.064, below the 0.1. These cells keep the false slope, and it is largest there.

The 0.1 was set by hand, without an exact field behind it. Lowering it because a real case then gives more heat would be the wrong reason. So an exact field decides, by a rule fixed here.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| T1 | held, edge of 270 degrees, each wall face cut into triangles, layers of prisms, the cells at the edge with a measure of 0.03, 0.06, 0.1 and 0.3; `T = r^(2/3) sin(2 t / 3) + 0.02 z`, `z` along the edge; heat of these cells with the neighbour left out and with it kept | both reported | | | solution verification (question, no limit) |
| T2 | the value of rule 4 is the smallest of the four measures from which on leaving out stays within 2 % in every cell | as A1 | 2 %, as A1 | | code verification |

If leaving out misses 2 % at 0.3 too, rule 4 stays at 0.1 and the key is refused on layers of triangles. If it holds at 0.03, the value is 0.03 and not less, as less was not tried. T1 and T2 run with a formula in the test, before the code in the program. The angle and the height stay as they are.

## Amendment 2 (2027-01-02): a rule that flips, one more risk, and the plan of the code; before any run

**The flip.** On the saved state the angle was also set to 10 degrees, to see how much hangs on it. Almost nothing moved, but in one small inner corner, where a thin shaft meets a surface, the heat jumped from far higher to about today's. The likely reason is rule 4, which is all or nothing. Such a cell has one sharp turn (to the surface) and two shallow ones (to the next sides of the shaft). At 25 degrees only the sharp neighbour goes. At 10 degrees all three go, one neighbour stays, that is too few, and the cell takes all of them back, the sharp one too.

So rule 4 changes in one point, for this reason and not for a heat: **if too few stay, the neighbours come back in the order of their turn, the smallest first, those within 1 degree of each other together, until enough stay.** Only then is the rule without such a flip. A cell with one left-out neighbour and a strip between two equal turns behave as before.

**One more risk.** Where the remaining neighbours stand almost on one line, a wall temperature that *bends* along this line gives a false slope across it. The smaller the measure, the larger. T1 has an even change only, so T3 looks at this.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| T1, T2 | as above; each with two shapes, the tip of the triangle over the middle of its edge and over the end of it | as above | | | as above |
| T3 | T1 with `0.02 z` replaced by `(0.01 / b) (z^2 - y^2)`, `b` the length of a cell along the edge, so the slope along the edge changes by 0.02 over a cell | reported | | | solution verification (question, no limit) |
| T4 | held, inner corner of a shaft of 24 sides with a plane, `T = x y` in each side with `x` the distance from that side: heat of the cell of the shaft in the corner, at 25 degrees, and at 10 degrees with the first and with the new form of rule 4 | reported; by hand -2 %, -25 %, -2 %, and the 0.8 % of the cell centre | the two shallow neighbours stay and cost 2 % | | solution verification (question, no limit) |
| T5 | T4, the new form at 10 degrees against 25 degrees | 1e-12 | the same neighbours stay | rounding | code verification |

Test: `crates/rcfd-fv/tests/one_sided_triangles_f1863.rs`. It holds the whole rule as a formula. A2 later compares the program with it.

**Plan of the code**, to follow when K1, K3 and T2 are read:

| Point | Plan |
|---|---|
| The list | A module of its own in `rcfd-fv`. From every wall face up its column of layers, by the opposite face of each cell; then the four rules. Result: for each cell that changes, its faces that stay. It depends on the mesh and the patches only and never on a field |
| The gradient | After `least_squares` in `scalar.rs` the cells of the list get a new fit over the faces that stay, in ascending order of the faces, as ADR 1131 has it. All other cells keep their bits |
| Same gradient everywhere | The heat reports (`cht.rs`) have to use the same one, or the report is not the flux that was solved (ADR 1862) |
| Convection | `linear_upwind` can take a gradient over the point neighbours instead. That one is not touched. So the sentence above, "on both", holds only for schemes without it |
| Option | One more field in `GradientOptions`, off; `solver.gradient_edges`. The selectors of `solver.gradient_equations` do not pass it on, so momentum, pressure and turbulence stay as they are |
| Gas of variable density | `varden.rs` has fits of its own. Refused with a located error in the first step |
| Moving mesh | The list follows from the mesh of the moment. A cell can then enter or leave it between two steps, with a jump. Refused until there is a row |
| Restart | Nothing to store, as the list follows from the mesh |
| Threads | Each cell reads old values and writes its own; B5 |
| Partitioned run, coupled wall | Refused with a located error |
| Scheme without a gradient | Refused, as for the other gradient options |
| Key | Schema, generated document, one row in the Studio inventory |
