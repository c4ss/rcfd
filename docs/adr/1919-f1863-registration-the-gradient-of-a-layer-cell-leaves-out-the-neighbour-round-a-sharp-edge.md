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
