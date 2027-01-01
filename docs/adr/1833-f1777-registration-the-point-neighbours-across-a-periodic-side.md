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
