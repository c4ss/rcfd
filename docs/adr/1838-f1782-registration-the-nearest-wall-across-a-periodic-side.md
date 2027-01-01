# ADR 1838: F-1782 registration: the nearest wall across a periodic side

- Status: registered 2027-01-01, before any code of this item
- Item: F-1782
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): one search and its use in six models; 0; 0; 0; 30419

Brief: [docs/adr/briefs/f1782-the-nearest-wall-across-a-periodic-side.md](briefs/f1782-the-nearest-wall-across-a-periodic-side.md)

## The fault

The turbulence models measure the distance of a cell to the nearest wall inside the mesh. A wall behind a periodic side is not seen, although the flow is the same as if it stood there. So the distance is too large in cells whose nearest wall lies across the side. **This is a fault and not a choice.** Only the sliding-mesh path of k-omega SST asks `wall_distance_periodic`, which adds the walls one period away.

That function itself looks one period to each side of each pair only. It misses the images over the corner of two pairs, and a body that reaches further than one period (a strongly staggered blade between straight sides).

| User of the distance | Where |
|---|---|
| k-omega SST: blending, limiter of the eddy viscosity, DES lengths | `sst.rs` |
| Spalart-Allmaras: destruction, DES lengths | `sa.rs` |
| k-epsilon: two-layer and low-Reynolds branches | `kepsilon.rs` |
| k-omega of Wilcox | `komega_wilcox.rs` |
| mixing length and the algebraic LES models | `les.rs`, `zeroeq.rs`, there also the choice of the nearest wall face |
| `wall_distance` in results, expressions and scalars | the distance the model holds |

Wall functions and roughness use the height of the cell at its own wall face, not this distance. Transition and the gas solver, and what a restart file holds, are still to be read before the code.

## How large it is, measured before this registration

The row: ellipses (chord 1, thickness 0.2, turned by 10 degrees, pitch 0.6), k-omega SST with wall functions, Reynolds number 1e5, free triangles, 8 cells a pitch. The same cells each time, only the place of the periodic sides differs: between the bodies or straight through them.

Distance alone, by hand against all images:

| Row of bodies, place of the side | Cells more than 10 % too far | Largest |
|---|---|---|
| turned by 10 degrees, between | 72 of 2139, none near a body | 1.5 times |
| turned by 10 degrees, through | 235 of 2139 | 2.2 times |
| turned by 60 degrees, straight side halfway, which then cuts the bodies | 234 of 1875, 63 of them near a body | 348 times |

On the flow, with every other effect of the seam removed (`pimple`, `periodic_scheme = "internal"`, `periodic_ddt_correction`, `periodic_partner = "implicit"`, `periodic_seam.diffusivity = "pair"`):

| | Drag | Lift | Pressure at the inlet |
|---|---|---|---|
| distance over the side, side between / through | 0.003865 / 0.003865 | 0.007198 / 0.007198 | 0.065233 / 0.065233 |
| distance of today, side between | 0.003865 | 0.007198 | 0.065236 |
| distance of today, side through | 0.003869 (+0.1 %) | 0.007240 (+0.6 %) | 0.065295 (+0.1 %) |

So it is small on this row, and next to nothing with the side between the bodies. The turned row with 60 degrees has not been run as a flow. I first suspected this fault behind a difference of 16 % in drag; that was wrong, see F-1784.

## The repair

One search for all users: the walls and their images under every pair and every combination of pairs, as many periods as can still hold a nearer wall. Whether it comes as a key follows from row W4.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| W1 | the distance of every cell against a search by hand over all images: shift and turn, straight and slanted cells, two pairs at once, a body that reaches over two periods; the sides at two places | 1e-12 of the period | rounding | not stated | code verification |
| W2 | the same cell with the side at two places | 1e-12 of the period | rounding | not stated | code verification |
| W3 | every model in the table holds this distance, and the results show it | exact | one search | exact | code verification |
| W4 | every existing test with a periodic pair and a model of the table: does any distance change, and how far does its result move | a count and a list, no limit | asked for by the lead | not stated | solution verification |
| W5 | a mesh without a periodic pair | the same bits | the same search | exact | unchanged default output |
| W6 | the row above with the side at two places and the other effects removed | 1e-3 of drag and lift | 1e-4 by hand | 10 | solution verification |

**Decision rule:** if W4 finds stored values that move, the repair is a key that is off, the check of a case warns when a wall is nearer across the side than inside, and the default is the maintainer's question. If nothing moves, it is a plain repair with "Results change". Planted fault: images of one pair only (W1 must fail).
