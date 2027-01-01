# ADR 1833: F-1777 registration: the point neighbours across a periodic side

- Status: registered 2027-01-01, before any code of this item
- Item: F-1777
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): one search through the mesh and its use in four solvers; 0; 0; 0; 23831

Brief: [docs/adr/briefs/f1777-point-neighbours-across-a-periodic-side.md](briefs/f1777-point-neighbours-across-a-periodic-side.md)

## The fault

`solver.linear_upwind_gradient = "point_neighbours"` ([ADR 1670](1670-f1570-registration-why-steady-flow-on-tetrahedra-does-not-settle.md)) fits the gradient to all cells that share a point with a cell. The search for them goes through internal faces only. A cell at a periodic side gets the value on the periodic face, but not the cells that it touches across an edge or a point of that side. Its set is one-sided, and a profile that is curved across the flow gives a slope along it.

Found while F-1766 was checked, before this item:

- Bricks of size 1, `u = y^2/2`: the slope along x in a cell at the periodic side is 0.219. The right value is 0.
- Turbulent channel of bricks, 8 cells across, periodic along the flow: mean speed 19.8991. `upwind` and `face_neighbours` give 19.7928, which is right for this mesh, since nothing changes along the flow. `periodic_gradient = "partner_cell"` does not change it.

ADR 1670 had written down that a cell at the seam does not see these cells. That it makes the slope wrong was not seen there.

## The repair

- The search goes through periodic faces too. A cell behind one counts at the place of its image: moved by the shift, or turned by the angle of the pair. Behind several sides (the edge of a box that is periodic in two directions, cells around the axis of a sector) the moves add up.
- A velocity found across a turned side is turned with it. Scalars are taken as they are.
- A periodic face no longer gives its interpolated value to this fit. The cell behind it is in the set, as for an internal face. So `periodic_gradient` has no effect on this fit any more.
- On a moving mesh the images are found again at each step.
- `point_fit::neighbours` stays as it is: two reports of `rcfd-post` use it, and they work inside the mesh.

**Results change** for a case that has the key and a periodic pair. There is no further setting, because the slope of today is plainly wrong there. The key is off by default, so no default changes. The maintainer is asked before this goes to main.

## What it does not do

The convected value on the periodic face itself stays what it is: interpolated between the two cells, not `linear_upwind`. `periodic_scheme = "internal"`, which would change that, is still refused together with `point_neighbours`. So in a general flow the place of the seam still has an effect on the result, and "the same flow with the seam elsewhere" cannot agree to the tolerance of the solver. It is checked for the slope, where it must hold, and measured for a flow.

## Checks

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| P1 | distorted bricks, periodic in two directions, a field of products of sines: the slope in every cell against the same cells with both seams elsewhere | 1e-11 of the largest slope | rounding; the sums have up to 26 terms in another order | not stated | code verification |
| P2 | a quarter of a ring, a linear velocity field that does not change when it is turned: the slope of each component in every cell | 1e-11 of the exact slope | rounding | not stated | code verification |
| P3 | the same ring, a curved field that does not change when it is turned: the slope against half a ring, where the seam of the quarter lies inside | 1e-11 of the largest slope | rounding | not stated | code verification |
| P4 | bricks, `u = y^2/2`: the slope along x in cells at the side | 1e-13 | rounding | not stated | code verification |
| P5 | the turbulent channel of bricks, residuals at 1e-9: mean speed against `upwind` | 1e-6 | nothing changes along the flow, so convection does nothing | not stated | solution verification |
| P6 | a mesh without a periodic side | the same bits | no image is found, the sums are the same | exact | unchanged default output |
| P7 | P2 and P3 after the mesh has moved | as P2 and P3 | as above | not stated | code verification |

Measured without a limit: a row of bodies with the seam between and through them (the meshes of F-1774), and a sector with swirl, each with today's program and the new one.

P5 is also the acceptance of row K5 of F-1766.

Planted faults: the velocity across a turned side is not turned (P2 must fail); the search stops at periodic faces (P4 must fail).

## Amendment 1, 2027-01-01, before any result: one more check

Asked for by the lead. Row W2 of ADR 1816 (F-1760, not in main yet) failed with `point_neighbours`, on meshes with periodic sides, so it may contain this fault.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| P8 | row W2 of ADR 1816 again with the repair: the mean speed of turbulent channels of tetrahedra against bricks | 5 %, that of W2 | ADR 1816 | not stated | solution verification |

The result is recorded whichever way it falls. It says whether this fault explains the miss of W2; the repair does not depend on it.

## Results by hand, 2027-01-01

**P5, the channel** (bricks 16 x 8 x 2, residuals asked for at 1e-9, up to 6000 iterations, `periodic_seam.diffusivity = "pair"`), mean speed:

| Scheme | Before | With the repair |
|---|---|---|
| `upwind` | | 19.7927969206 |
| `linear_upwind`, `face_neighbours` | 19.7927969206 | the same file, bit for bit |
| `linear_upwind`, `point_neighbours` | 19.9648846587 | 19.7927969206 |
| the last with `periodic_gradient = "partner_cell"` | | 19.7927969206 |

The repaired run differs from `upwind` by 1.2e-12. The value before is higher than the 19.8991 given above, since that was measured with another setting of omega at the walls, which is not in main.

**P6:** a laminar channel with inlet and outlet and `point_neighbours`, 150 iterations: the result file is the same, bit for bit.

**A ring with a turning inner wall**, measured without a limit. Laminar, 8 cells across, moment on the inner wall for a full turn, from a quarter and from half a ring with the same cells:

| Solver, cells in a quarter | Fit | Quarter | Half | Difference |
|---|---|---|---|---|
| `simplec`, 6 | `face_neighbours` | 0.017490 | 0.017514 | 0.14 % |
| `simplec`, 6 | `point_neighbours`, before | 0.017697 | 0.017796 | 0.55 % |
| `simplec`, 6 | `point_neighbours`, repaired | 0.017783 | 0.017838 | 0.31 % |
| `simplec`, 12 | `face_neighbours` | 0.017334 | 0.017336 | 0.01 % |
| `simplec`, 12 | `point_neighbours`, before | 0.017480 | 0.017499 | 0.11 % |
| `simplec`, 12 | `point_neighbours`, repaired | 0.017492 | 0.017506 | 0.08 % |
| `piso` with `bdf2`, 6 | `face_neighbours` | 0.017581 | 0.017605 | 0.13 % |
| `piso` with `bdf2`, 6 | `point_neighbours`, before | 0.017789 | 0.017886 | 0.54 % |
| `piso` with `bdf2`, 6 | `point_neighbours`, repaired | 0.017874 | 0.017928 | 0.30 % |

The moment after the repair depends less on the place of the seam than before, but still depends on it. Part of that is expected: the convected value on the periodic face is interpolated, on an inner face it is `linear_upwind`. That this is all of it was not shown here; P2 and P3 check the slopes themselves. `simple` at its default factors diverged on this ring with every fit, `face_neighbours` included. The coupled solver refuses periodic sides, so it is left as it was.

P1 to P4 and P7 are tests and run on GitHub only.

**Row K5 of F-1766** (run by the agent of that item, its branch with this repair, residuals at 1e-9): the mean speed is 19.79279692 with `barth_jespersen_points`, without a limiter and with `upwind`. Before it was 19.79681230, 19.89906961 and 19.79279692. The limit of 1e-6 of that row holds. Three cases without this fault (`upwind` everywhere on the periodic bricks, and a box without a periodic side with and without the limiter) gave the same files bit for bit.

**A row of cylinders** (row S1 of ADR 1830, F-1774): pitch 1.5 diameters, Reynolds number 40, free triangles, 8 cells a pitch, `simple`. The same cells, only the place of the seam differs; the reference has three pitches. Largest difference of a force, the pressure loss or the heat flow with `point_neighbours`:

| Seam | Before | With the repair |
|---|---|---|
| between the cylinders | 1.33 % | 0.02 % |
| through them | 1.13 % | 0.03 % |

## What is left of the effect of the seam

With the repair, moving the seam still changes the row of cylinders by up to 0.03 % and the ring by 0.08 to 0.3 %, less on finer cells. The convected value on a periodic face is interpolated between the two cells, while an inner face takes `linear_upwind`. `face_neighbours` has that too. `periodic_scheme = "internal"` is the setting for it, and is refused together with `point_neighbours`. That the whole rest comes from there is likely, but was not measured.

**Existing tests that move: none.** Three test files of main use `point_neighbours`; none of them runs it on a mesh with a periodic pair.

## Row P8, 2027-01-01: W2 of ADR 1816 again

Run by the agent of F-1760 with its branch and this repair. Mean speed in percent of bricks at the same y+, limit 5 %. "up" and "lu": `turbulence.convection` `upwind` and `linear_upwind`. At most 10000 iterations.

| Mesh, cells | Reynolds number | up, before | up, now | lu, before | lu, now |
|---|---|---|---|---|---|
| free, 8 | 1000 | -3.41 | -3.51 | -2.84 | -3.08 |
| free, 16 | 1000 | -1.07 | -1.12 | -0.31 | -0.41 |
| free, 8 | 5000 | -1.80 | -1.96 | -1.39 | -1.70 |
| free, 16 | 5000 | +0.75 | +0.74 | +1.70 | +1.63 |
| mirrored bricks, 8 | 1000 | +13.02 | +12.92 | +14.27 | +14.10 |
| mirrored bricks, 16 | 1000 | +11.61 | +11.59 | +13.68 | +13.64 |
| mirrored bricks, 8 | 5000 | +13.89 | +13.82 | +14.83 | +14.71 |
| mirrored bricks, 16 | 5000 | +13.01 | +13.02 | +14.74 | +14.73 |

**P8 is held on the free mesh and missed on mirrored bricks, as before.** The repair moves these speeds by 0.3 % at most. So this fault does not explain the miss of W2. The four pairs with 16 cells at Reynolds number 5000 still moved by 0.1 to 0.4 % over the last quarter of the run, with and without the repair; the small differences there say nothing.

## Hosted run 53105795303 (Linux, 2027-01-01)

Everything passes: P1 to P5 and P7, the three test files of F-1570, and `baseline_hashes`. The two planted faults run with the checks of the pull request.

| Row | State |
|---|---|
| P1 to P5, P7 | held |
| P6 | held (by hand one case with the key, in the hosted run `baseline_hashes`) |
| P8 | held on the free mesh, missed on mirrored bricks, as without the repair |

**State:** done, once the maintainer has agreed that results change. P8 was added to learn whether this fault explains the miss of W2; it does not, and that miss stays with F-1760.
