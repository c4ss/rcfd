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

## Amendment 1, 2027-01-01, before any code: the row turned by 60 degrees was no possible row

The line "turned by 60 degrees ... 348 times" above is **wrong**. My mesh cut the body off at the straight side instead of letting it go on at the other side. So cells lay where the next body stands, and their distance to it was nearly zero. With the images cut out of the mesh as well (pitch 0.6, side halfway between the bodies):

| Turned by, cells a pitch | More than 1 % too far | More than 10 % | Of those within 0.05 of a body | Largest |
|---|---|---|---|---|
| 45 degrees, 8 | 42 of 2044 | 17 | 6 | 1.50 times |
| 45 degrees, 16 | 171 of 8024 | 64 | 15 | 1.62 times |
| 60 degrees, 8 | 70 of 1934 | 2 | 0 | 1.15 times |
| 60 degrees, 16 | 276 of 7594 | 8 | 4 | 1.19 times |
| 70 degrees, 8 and 16 | none | none | none | 1.01 times |

The distance is far off only where a side runs close along a wall: then the cells beyond the side stand next to the wall and measure to the next one.

**Three flows, written down before they run.** k-omega SST with wall functions, Reynolds number 1e5, `linear_upwind` with `barth_jespersen`, 8 cells a pitch, pitch 0.6, `pimple` with a step of 0.01 to time 25, and every other effect of the side removed: `periodic_scheme = "internal"`, `periodic_ddt_correction = true`, `periodic_partner = "implicit"`, `periodic_seam.diffusivity = "pair"`. Each with the distance of today and with the walls across the side; drag, lift and inlet pressure compared. The flow must stand still to 1e-3 over the last quarter, else the row is reported as not settled.

| Row | Bodies | Side |
|---|---|---|
| A | turned by 60 degrees | straight, halfway, through the bodies |
| B | turned by 45 degrees | straight, halfway, through the bodies |
| C | not turned | close below the body, at 0.12 under its middle; the body reaches to 0.10 |

Expected: below 1 % for A and B, several percent for C. If A and B stay below 1 %, the fault is small for rows as people build them, and C says how bad a poor place of the side can be.

**Result of the three flows, 2027-01-01.** Distance of today against the walls across the side; all three stood still to 1e-3 or better.

| Row | Drag | Lift | Pressure at the inlet |
|---|---|---|---|
| A, 60 degrees | 0.353434 / 0.353450 (0.00 %) | 0.108081 / 0.108083 (0.00 %) | 5.89180 / 5.89198 (0.00 %) |
| B, 45 degrees | 0.082502 / 0.082517 (-0.02 %) | 0.039114 / 0.039113 (0.00 %) | 1.37525 / 1.37550 (-0.02 %) |
| C, side close below the body | 0.002304 / 0.002300 (+0.15 %) | 0.001737 / 0.001690 (+2.8 %) | 0.038990 / 0.038926 (+0.16 %) |

As expected: **the fault is small in rows as people build them, and a few percent of lift where a side runs close along a wall.** One mesh of 8 cells a pitch and one model; not shown for finer meshes, for Spalart-Allmaras, whose destruction goes with the inverse square of the distance, or for models without wall functions.

## Amendment 2, 2027-01-01, before any code

- **How far the images go.** They come in rings: across one side, across two, and so on. The search ends with the first ring that is nearer to no cell. The line from a point to its nearest wall across `n` sides runs through a copy of the mesh where that wall is `n - 1` sides away, so an empty ring means that the next is empty too. This holds for points; for cell centres it could fail only in a pocket smaller than a cell. It also assumes that the line does not leave through an inlet or outlet.
- **How W4 is counted.** On a branch of its own every model takes the repaired distance, and each construction of a model whose distance changes writes a line with the largest ratio. The selected run of all test files that combine a periodic side with a model of the table then gives both lists: where the distance changes, and which stored values fail. Ignored tests are not run and are named as not counted.

## Amendment 3, 2027-01-01, before the code is compiled: a key, no count

- **The lead's decision after the three flows:** the repaired distance comes as a key that is off, so no stored value moves and row W4 is not counted now. The counting of Amendment 2 was not started. **Open step:** whether `across` becomes the default is the maintainer's question, and W4 belongs to it.
- **The key:** `turbulence.periodic_seam.wall_distance = "inside"` (default, every earlier result) or `"across"`, for `k_epsilon`, `k_omega_sst`, `spalart_allmaras`, `smagorinsky`, `wale` and `mixing_length`. The others refuse it. The sliding steps of k-omega SST take `across` always, as before.
- **Corrections to the table of users.** The DES lengths use the distance in Spalart-Allmaras only. `k_omega_wilcox` uses it in none of its terms, only in the results. There is no transition model. The compressible solver has no turbulence model. A restart file does not hold the distance; it is made again from the mesh.
- **No warning in the check of a case.** The check does not build the mesh, and every periodic channel has walls that touch the sides. The docs get a paragraph with the measured rows instead.
- **Fourth flow, D, written down before it runs:** row C (side close below the body) with `spalart_allmaras`, `sa.wall_mode = "auto"`, the default inlet value of `nuTilda`, everything else as in C, `inside` against `across`. Expected: more than with k-omega SST, since the destruction goes with the inverse square of the distance. **Rule:** if drag, lift or pressure loss moves by more than 5 %, the default is worth a question to the maintainer now; otherwise it waits.

**Before flow D ran:** `solver.periodic_partner = "implicit"` is refused with Spalart-Allmaras, so D takes the default there, in both runs.

## Result, 2027-01-01

**Flow D, Spalart-Allmaras, `inside` / `across`:** drag 0.0022913 / 0.0022897 (+0.07 %), lift 0.0014856 / 0.0014705 (+1.0 %), inlet pressure 0.038974 / 0.038947 (+0.07 %). Less than with k-omega SST, so my expectation was wrong. By the rule (5 %) the default is no question for now. Row C repeated with the key gives the numbers of Amendment 1 again.

**By hand** (the program's `wall_distance` against a search over all images in a script of its own, after one iteration):

| Mesh | `across`, largest difference | `inside`, largest difference |
|---|---|---|
| bent bricks, a shift, side beside the block | 2.7e-15 | 7.3e-2 |
| the same, side through the block | 2.7e-15 | 5.6e-3 |
| 90 degree sector, side beside the block | 2.4e-15 | 0.28 |
| the same, side through the block | 2.7e-15 | 2.7e-15 |

| Row | State |
|---|---|
| W1 | held by hand for a shift and a turn; two pairs at once and a wall several periods away are in the tests only |
| W2, W3, W5 | in the tests; they run with the checks of the pull request |
| W4 | not counted (Amendment 3), nothing stored moves; **open** until the default is asked about |
| W6 | drag, lift and pressure loss the same in all digits written (below 2e-4) by hand, limit 1e-3; k-omega SST, 8 cells |

**Planted faults** `one_ring` (only the images across one side) and `no_turn` (a turn taken as a shift) have not run here.

## Amendment 4, 2027-01-01: the sliding steps keep their range

Amendment 3 says that the sliding steps of k-omega SST take `across` always, "as before". That was not right. They looked one period to each side of each pair, while `across` looks over any number of sides. A case with a wall more than one period away could have changed without a setting.

- **Without the key** the sliding steps keep the old search, the unchanged function `wall_distance_periodic`. **With `across`** they take the full search, now a function of its own, `wall_distance_across`.
- **Row W7** (added before it has run): `KOmegaSst::moved_wall_distance`, which every sliding step asks, is bit-equal to the old search without the key and agrees with a search of the test's own over one period to each side within 1e-12. With the key it is bit-equal to the full search. In the mesh of the test, a strongly leaning block, the two differ by more than 1e-3.

## Amendment 5, 2027-01-01: a wrong control in the tests, and two equally near walls (F-1754)

**The checks of the pull request were red** in `a_turn_straight_and_slanted_cells`, and they were right. The test asks in each row that the distance without the sides is off by more than 1e-3, so that the row shows something. With straight cells it is not off when the side lies exactly halfway between two bodies, nor when it cuts one in the middle: I had put the sides at just these two places. The same holds for the straight shift. Counted in a script of its own: 0 at both places, 0.38 (shift) and 0.46 (turn) with the side beside the body. The first place is now beside the body, and the control is asked for there only. W1 and W2 and their limits are as registered.

**With F-1754 (ADR 1810).** `turbulence.corner_wall = "faster"` takes of two equally near walls the one with the greater speed along it. The two meet in two ways:

- **Models with a law of the wall** (`k_epsilon`, `k_omega_sst`, `spalart_allmaras`) choose among the wall faces of the cell itself. A wall across a side belongs to another cell, so nothing is to be added.
- **The damping by distance** (`smagorinsky`, `mixing_length`) takes the friction velocity of the nearest wall for every cell, halfway between two walls too. With `wall_distance = "across"` a wall seen across the side is a candidate there like any other, by the same measure of 1e-6. The order in which the two keys are set does not matter. With `"inside"` only walls inside the mesh count, as before.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| W8 | straight bricks, a body 3 cells long with 5 free cells to its image, different shear on its two ends; `faster` with `across`, the sides at four places, the keys in both orders: `y+` of every cell the same, and in the middle cell that of the greater shear | 1e-9 | rounding | not stated | code verification |
| W8c | the same with `faster` alone | differs by more than 1e-3 | shows that W8 can fail | not stated | code verification (control) |

**Planted fault, added:** the sides do not count among the equally near walls (W8 must fail).
