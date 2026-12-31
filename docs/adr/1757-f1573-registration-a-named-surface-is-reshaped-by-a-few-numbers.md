# ADR 1757: F-1573 registration: a named surface of any mesh is reshaped by a few numbers

- Status: registered 2026-12-31, before any code of F-1573 and any run of its checks. Results go in addenda; nothing above them is changed after a run.
- Item: F-1573 (ADR 1665, item 4). The common part is `rcfd_mesh::reshape` of F-1662 (ADR 1744).
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1573-reshape](briefs/f1573-reshape.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 0c93c0475, the branch that joins the solid work.
- No vendor code or document was used. Bernstein polynomials and radial functions of compact support (the Wendland kind) are textbook mathematics.

Acceptance, from the roadmap: "A case on a mesh file moves named regions by a lattice of control points or by displacements at given points, in three dimensions; the mesh inside follows and all other regions keep their points bit for bit. A sphere in a box of tetrahedra stretched to an ellipsoid of half axes 1.2, 1 and 0.8 of its radius: the volume of the mesh equals the box less the moved triangles to 1e-12 and that of the ellipsoid within 1 percent, and check_mesh passes. With wall layers the first cell height changes by at most 5 percent where the stretch along the normal is 1. A shape that turns a cell over is refused with cell and place. All numbers zero give the bits of the case without the key. The numbers can be parameters of a study: the ellipse of F-1572 reached by reshaping a round duct gives its loss within 1 percent of the meshed one."

Added by the lead (2026-12-31): a move that would spoil a cell names the place and the largest share of the move that still works; where it can, the move is spread over more cells before it is given up. For flow meshes and solids; the names of the patches and the layers of prisms at walls live through it.

## Design

- **D1, the table,** in the flow case and in the solid case:

  ```toml
  [mesh.reshape]
  surfaces = ["ball"]          # these move: patches or face zones; in a solid case surface sets
  slide = ["inlet", "outlet"]  # flat ones whose points may move within their plane
  method = "lattice"           # or "points"
  box_min = [0, 0, 0]          # lattice: the box; default the bounding box of the surfaces
  box_max = [1, 1, 1]
  counts = [2, 2, 2]           # lattice: control points along x, y and z, each at least 1
  radius = "5 mm"              # points: how far the move of a point reaches

  [mesh.reshape.numbers.width]
  value = "2 mm"               # the number, a length: a study varies mesh.reshape.numbers.width.value
  at = [[0, 0, 0], [1, 0, 0]]  # control points by index from 0, or places
  move = [[-1, 0, 0], [1, 0, 0]] # for each of them the direction and size, times the value
  ```

  The displacement given at a control point or place is the sum over the numbers of `value` times `move`. One number can so move many points, and several numbers one point.
- **D2, lattice:** the displacement at a point is the sum over the control points with Bernstein polynomials in the box. With two control points along an axis it is linear, so stretching and shearing are exact. A point of a moving surface outside the box is refused with its place.
- **D3, points:** the smooth function `sum c_i (1 - r/R)^4 (4 r/R + 1)` within `R` = `radius` of the places that takes the given displacement at each of them. It is zero beyond `R` from every place. A place listed twice is added up.
- **D4, what holds.** Every point of another patch stays with its bits. So do the points of a face zone and of the faces between two cell zones that are not named, or in a solid case between two materials. A point of a `slide` patch moves within its plane; a point on two of them along their edge. A patch that is not flat cannot slide. `Empty` patches of a mesh in two dimensions slide by themselves. A point that a moving surface shares with one that stays must get no displacement; otherwise the case is refused with the patch, the place and the size, since the cell beside it would be crushed. Periodic patches cannot be named.
- **D5, the inside** follows by the Laplace equation on the edges with weights of 1 over the squared length, as in ADR 1744 D7. Thin cells at a wall so move with it almost as a whole, and layers keep their heights.
- **D6, a cell is spoiled** in a flow mesh when its volume, or a pyramid from its middle to one of its faces, is not positive, or when an angle of its faces that the mesh check refuses (above 85 degrees) appears. What a cell already had before the move does not count. In a solid mesh it is the rule of ADR 1744 D8: `det J` below a tenth of its first value.
- **D7, spreading.** If the whole move spoils cells, the edges of these cells get 4 times their weight and the inside is found again, up to 30 times, while the largest share that works grows. Stiffer cells move more as a whole and hand the stretch on to their neighbours. The first inside for which the whole move works is taken. So a move that works at once is not touched by this.
- **D8, refused** when no try works: the message names the cell and its middle, the nearest point of a moving surface, what spoils it, the largest share of the move that still works (found to 0.001 and rounded down), and every number at that share.
- **D9, the names.** Points move; cells, faces, patches, zones and node sets keep their numbers and names. A `box` of a solid case selects on the mesh before the move, as do the sets of `[growth]`.
- **D10, the order.** After `mesh.scale`, periodic pairs, interfaces and `[mesh.exclude]`, before `[mesh.transform]`; so the lengths are those of the scaled mesh, not turned. In a solid case before every load, constraint and `[growth]`.
- **D11.** All values 0 give the mesh as it was read, with its bits. A case without the table keeps its data, text and hash.
- **D12, refused by name:** a mesh that is not read from a file; `[mesh.sliding]`, `[mesh.overset]`, `[mesh.adapt]`; `[bodies]` in a solid case; unknown, empty or doubled names; a surface in both lists; lists `at` and `move` of different lengths; an index outside `counts`; keys of the other method; a radius that is not positive.

Everything runs on one thread in the order of the points.

## Checks

New test files `crates/rcfd-mesh/tests/reshape_f1573.rs`, `crates/rcfd-api/tests/mesh_reshape_f1573.rs`, `crates/rcfd-api/tests/solid_reshape_f1573.rs`; hosted.

| Check | Limit | Source |
| --- | --- | --- |
| E1 sphere to ellipsoid (lattice of 2 x 2 x 2, three numbers), tetrahedra: volume of the mesh against the box less the moved triangles | 1e-12 relative | acceptance |
| E2 the volume left out against `4/3 pi 1.2 * 1 * 0.8 r^3` | 1 % | acceptance |
| E3 `check_mesh` | no error | acceptance |
| E4 points of the other patches | equal bits | acceptance |
| E5 points of the sphere against the linear map | 1e-12 of the radius | D2 |
| W1 the same with layers of prisms: height of the first cell where the stretch along the normal is 1 within 1 % | changes by at most 5 % | acceptance |
| W2 the prisms are still prisms, patch names and zones as before, `check_mesh` | equal; no error | lead |
| P1 points method: displacement at the places; beyond the radius | 1e-12 relative; equal bits | D3 |
| T1 a move that turns a cell over: refused with cell, place and share | the named cell exists and lies within 2 cells of the surface | acceptance, lead |
| T2 the same case with 0.999 of the named share; with 1.05 of it | runs; is refused | lead |
| T3 a move for which the plain follow fails: its largest share without spreading, and with it | below 1; whole move works, `check_mesh` has no error | lead |
| Z1 all values 0: every point, and a short run of a flow case | equal bits | acceptance |
| D1 a study over reshaping a round duct to the ellipse of half axes 1.25 and 0.8 of the radius: loss against the ellipse meshed directly with the same number of cells | 1 % | acceptance |
| D2 the same against the closed form of the ellipse, `(a^2 + b^2) / (2 a b)` times the round duct on its mesh | 2 % | the formula |
| S1 a bar of Tet10 stretched by the lattice: places of the nodes, and the displacement under a pull, against the bar meshed with these lengths | 1e-12; 1e-9 | exact for the discrete problem |
| S2 a solid case: sets as before, a turned cell refused with its share | equal; as T1 | lead |
| X1 every refusal of D12 and of D4 at its key | all | D4, D12 |
| B1 the reshaped mesh twice | equal bits | one thread |
| K1 the existing tests, unedited | 0 failed | rule 3 |

Planted faults, a patch each: (1) the points of other patches are not held: E4 must fail. (2) no spreading: T3 must fail. (3) the share is not looked for and 1 is told: T2 must fail.

## Decision

E, W, P, Z, D1, S, X or B missed: not merged as it is. T2, T3 or D2 missed: partial with the value. All met: partial until Linux and the whole test list have run in the pull request, then done.

## Not covered

- A study over a Gmsh script (F-1572, not begun); so D1 has its ellipse from a mesh made in the test.
- New cells where a move is too large; gradients (F-137); surfaces that slide on curved faces.
- A move that turns a wall by much: the layers move with it and lean by the angle.

## Amendment 1 (2026-12-31, before any code was run)

Reading the code the design is laid on changed five details; no limit changes.

- D12: the mesh may come from any source, since the table acts on the finished mesh as `[mesh.exclude]` does. Refused besides the three named: `dynamic_mesh.enabled` and `[cosim]`, which go on moving the mesh and were not looked at here.
- D7: which cells are made stiffer must not depend on the size of the move; otherwise a case run with the named share could take another way and fail. So they are the cells that are spoiled at 1.25 times the largest share found with the present weights, and shares are looked for on steps of the mesh's size halved again and again. An edge gets at most 4^8 times its weight. The search ends too when three turns in a row bring nothing.
- D7 and D8: the largest share is found by halving, so it is the first border met from below on those steps, not a proof that every smaller share works.
- D4: for a solid mesh "between two materials" is between elements that the element sets of `[materials]` and `[orthotropic_materials]` tell apart.
- D4: a point of a moving surface and of a `slide` one takes the part of the displacement in the plane.

## Amendment 2 (2026-12-31, before any test was run)

Tried with a small program on the ball in a box (two boxes, with and without layers, three moves) and a bar: the search of D7 finds larger shares when it is gentler. With the factor 4, cells spoiled at 1.25 times the share and an end after three idle turns, the ball in the narrow box can be stretched by 0.49 of its radius and grown by 0.44; with the factor 1.5, 1.05 times the share and ten idle turns by 0.55 and 0.53. So D7 takes 1.5, 1.05 and ten. No limit changes. The moves of T1 and T3 were chosen with this program too, so that T1 is one that no spreading saves and T3 one where the first try fails.

## Addendum 1 (2026-12-31, first hosted run)

Run 52914489135 (Windows, 964917e5e with the three planted faults beside it). The three faults were caught, each at the assertion it was planted for. The run itself was red, by a fault of this item:

- **A flow case without the table was refused** at `mesh.reshape.surfaces` and `mesh.reshape.numbers`. The check asked `Case::get` for the table, which gives the defaults of an optional table that is not there. This breaks D11, and nearly every existing test that reads a flow case failed with it, as did D1, D2, W2 and Z1 of this item, whose cases without the table are the comparison. The table is now looked for in the data of the case.
- E, P, S, T, X and W1 (1.3 % against 5 %) were met.
- After the correction the program accepts the 24 flow case files of the repository. D1, D2, W2 and Z1 have no result yet.
- `j2_the_memory_of_a_layout_is_that_of_its_own_solver` (F-1663) also failed in this run, on its limit of memory. It reads a solid case without the table; its cause has not been looked for.

No limit changes.

## Addendum 2 (2026-12-31, second hosted run on Linux)

Run 52920490047 (Linux, 76db1ca8d, by name). All 12 tests of this item passed, D1, D2, W2 and Z1 among them. The run keeps no output of a test that passes, so no values are given. K1 was missed:

- **`l1b`, `l2b` and `l3c` of `feature_toggle_f1115` failed.** This item had added an entry `reshaped_surfaces` to the feature registry, and these tests hold the number of features at 74 (73 names in `l3c`). All 75 could be switched on and off as they should; only the number was wrong. They had failed in the first run too, where addendum 1 does not name them.
- An existing test is not edited for this, as in ADR 1281. **The entry is taken out;** the registry file is that of the base again. Its list of tables that are not features covers `mesh`. What is lost: `list_features` and `set_feature` do not know the table, and `validate_case` has no rule VC250 for its conflicts. The check of the case refuses those as before, at the key. With the maintainer's word for the three numbers the entry can come back.
- `j2_the_memory_of_a_layout_is_that_of_its_own_solver` (F-1663) failed again. It does not come from this item and is corrected on another branch.

After this change no test has run yet. No limit changes.

## Addendum 3 (2026-12-31, the pair of runs on the last code)

Runs 52928432888 (Windows) and 52928449796 (Linux), 4351b64d4, by name. On each 325 tests passed and one failed: `j2_the_memory_of_a_layout_is_that_of_its_own_solver` (F-1663), as in the runs before. It is not from this item and is corrected on another branch. All 12 tests of this item passed on both, and so did `l1b`, `l2b` and `l3c` of `feature_toggle_f1115` without the registry entry. The runs keep no output of a test that passes. The three planted faults were caught in run 52914489135 and were not run again.

What is left for "done" is the whole test list in the pull request. No limit changed.
