# ADR 1648: F-1542 registration: a symmetry plane through a closed volume

Status: **REGISTERED 2026-12-27, written before any code of F-1542 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1542-symmetry-plane.md` ([the brief](briefs/f1542-symmetry-plane.md)). Rules: `docs/process/agent-rules.md`, version 10. The branch starts from that of [ADR 1644](1644-f1539-registration-a-body-that-stands-on-a-side-of-the-box.md) (F-1539), whose results are not in yet. The item is not on the roadmap on main yet.

Size (agent): done; 0; 0; 0; 45000

## The acceptance

My reading of the message, for the lead to correct:

> 1. The closed volume of a surface file is cut by one to three planes along the axes and one side of each is kept: half or a quarter of a valve chamber.
> 2. The plane becomes a patch of its own that a case can make a symmetry patch.
> 3. What cannot be cut cleanly is refused with its place.
> 4. Without the parameter nothing changes.

## Design

**D1. The parameter `symmetry`:** `{"x": {"at": 0.0, "keep": "above"}}`, with one entry for each of `x`, `y` and `z` that has a plane. `at` is the place of the plane in metres, `keep` is `above` or `below`. One plane for each axis: a slab between two planes is a periodic or a two-dimensional case, which this is not. In the recipe it is recorded only when given.

**D2. The patch** is `symmetry_x`, `symmetry_y` or `symmetry_z`. The mesh does not say what kind of wall it is, as with every patch of this family; the case does. A region of the file with one of these names is refused.

**D3. The cut** is that of ADR 1644 D3 and D4, on the surface of the fluid itself: turned outward, cut and closed at each plane in the order x, y, z. Vertices within `size_min / 100` of a plane are put onto it (D5 there), and the caps are divided (D6 there).

**D4. Refused** at `/params/symmetry/<axis>`: a plane that leaves less than `size_min` of the volume on either side, with the bounds; contact and rims as in D7 of ADR 1644. So a file that is a half already is refused too, since its flat side has its own region. **With `box`** the parameter is refused at `/params/symmetry`: a side of the box with `"cut": true` is that plane.

**D5. The volume is not checked for symmetry.** A file whose two halves differ is cut all the same. The answer gives the volume before and after, so that 0.5 or 0.25 can be read; a valve chamber with one port is no half, and its share says nothing. The page says so.

**D6. The answer** has `surface.cut` as in ADR 1644 D8, with the names of the planes as sides, and `volume_before`.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | 1 | the surface after the cut: a duct of 2 x 1 x 1 m at one, two and three planes, both sides kept: volumes and the areas of the caps | 1e-12 relative | exact geometry | round-off | 1000 | code verification |
| K2 | 1 | a hollow sphere (radii 0.5 and 0.3) at three planes through its centre: an eighth of the volume, each cap less than the quarter ring of the circles by the polygon's share only: the two kept sides together make the whole | 1e-12 relative | the parts make the whole | round-off | 100 | code verification |
| K3 | 2 | `build_mesh`: a cylinder of radius 0.3 and length 1 as a quarter, size 0.1: patches, volume against a quarter of the remeshed circle's prism, quality; verify | names equal; 2 %; 85 degrees and 2 %; equal bytes | geometry | 1 %; 80 degrees, 0.5 % | 2; 4 | code verification |
| K4 | 3 | refused: a plane outside, one that leaves `size_min / 2`, one along a flat side, an unknown axis, no `at`, a wrong `keep`, an empty object, with `box`, a region named `symmetry_x` | 1003 at the place of D4, folder unchanged | D1 to D4 | as stated | exact | code verification |
| K5 | 4 | the tests of ADR 1623, 1631 and 1644 unedited | pass | rule 3 | pass | exact | unchanged default output |
| G1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

**Mutation,** committed: `keep` is read the wrong way round. K3 must fail. The faults in the cut itself are those of ADR 1644.

**Tests:** `crates/rcfd-mesh/tests/symmetry_cut_f1542.rs` (K1, K2), `crates/rcfd-workspace/tests/symmetry_plane_f1542.rs` (K3, K4). **Pages:** `docs/meshing.md`, `docs/mcp-tools.md`.

## Decision rule

**Done** if every row holds and the fault is caught. **Partial** if only the quality of K3 misses. Else **not done**.

## Not covered

Planes that are not along the axes, a sector between two planes at an angle, periodic pairs, and a look whether the volume is symmetric.

## Cost

Within the checks of the pull request, about 2 minutes of tests; my own bound, the lead gave none.

## Amendment 1 (2026-12-27, while the code is written, before any run)

Row K3, said exactly: the parameter `curvature_angle` is 0.2, and the volume is compared with a quarter of the volume of the file (a prism over 48 corners). An edge that spans 0.2 rad loses 0.7 % of the circle; with the default of 0.5 and the size 0.1 it would be 1.9 %, too near to the limit of 2 % to say anything.
