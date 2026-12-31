# ADR 1655: F-1549 registration: the partner faces of a periodic pair found through a grid

Status: **REGISTERED 2026-12-27, before any code of F-1549 and before any run of its checks.** Results go in an addendum at the end.

There is no brief file: the lead gave the task as a message. Rules: [agent-rules.md](../process/agent-rules.md), version 10.

Size (agent): done; 0; 0; 0; 40000

## Today

`periodic_map` in `crates/rcfd-fv/src/geometry.rs` finds the partner of each face of a periodic patch. It compares the face with every face of the
partner patch, and for each face it adds up the volume of all cells again for the tolerance. With 5000 faces a side and a million cells that is 5e9
additions and 2.5e7 distances for each of the two patches.

## Design

1. The tolerance, `1e-6` of the larger of the shift and the cube root of the volume, is the same for all faces of a patch. It is calculated once for each patch.
2. A partner farther away than the tolerance is refused, so only faces within it matter. The centres of the partner patch go into a grid of cubes, and a face
   looks into its own cube and the 26 around it. The edge of a cube is twice the tolerance, or `2^-40` of the largest coordinate if that is more, so
   that rounding cannot put a centre within the tolerance two cubes away.
3. Of the faces found the nearest counts, and of equal distances the first in the order of the patch, as today. The distance is calculated by the same expression.
4. The search is a public function of points, `nearest_within`, so that a test can give it equal distances, which are hard to get exactly from a mesh.

The map, both error texts and the order of the checks stay. Nothing else in the solver changes and there is no option. No new crate, no unsafe code.

## Checks

`crates/rcfd-fv/tests/periodic_map_f1549.rs`. The old search is written out there as the comparison. In E1 and E2 the map or the text of the error is compared for every
periodic patch.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| E1 | meshes that match: hexahedra (box, graded box, sector, sector of one cell around, whose cell is its own partner) and tetrahedra (box, sector), pairs by shift and by rotation | same map as the old search, every face used once | the task | equal | exact | code verification |
| E2 | planted faults on hexahedra and tetrahedra: one point of a side moved by 1e-3, by a rotation 0.1 degree too large, layers thinner than the tolerance on one side so that a partner is taken twice, other face counts | same error text as the old search; each is refused | the task | equal | exact | code verification |
| E3 | points alone: random ones around the borders of the cubes, near and far from the origin, tolerances from 1e-12 to 1; a lattice with targets halfway, so at equal distances; points that coincide | same partner or none as the old search for every target | design 2, 3 | equal | exact | code verification |
| T1 | the time for 5000 faces a side at a million cells, old and new | reported, no limit | the lead | 10 s; below 0.1 s | none | measured, not a check |
| B1 | the existing tests, unedited, `baseline_hashes` among them; the hosted checks of the pull request | pass | rule 3 | pass | exact | unchanged default output |

**Mutation,** committed: a face looks into its own cube only. E3 must fail.

**Done** if E1 to E3 and B1 hold and the mutation is caught; any miss is **not done**.

**Not covered:** `solver_tolerance` in `crates/rcfd-api/src/periodic_pairs.rs`, the check of named pairs in a case, is a function of its own with its own search. It is not changed.
