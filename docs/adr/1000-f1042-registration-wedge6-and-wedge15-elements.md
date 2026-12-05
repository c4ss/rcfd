# ADR 1000: F-1042 registration: Wedge6 and Wedge15 elements, prism meshes read through an opt-in entry, pyramids refused with their ids and count

Status: **REGISTERED 2026-12-05, written before any code of F-1042 and before any run of its checks.** Before this text
nothing of F-1042 was written, compiled or run: the files under "What was read" were read and one web search was made
(see "Sources"). Results go in the addenda at the end; nothing above them is changed after a run.

**This registration stops the work after its own commit.** Accepting prisms in the default `from_mesh`, as the acceptance
words it, makes two existing tests fail (section "Existing tests that refuse prisms"). The brief and the lead's note say:
register that, stop after the registration, and report which tests and lines, with options and a recommendation. No code
of F-1042 is written until the maintainer answers question 1; the checks below are fixed now for the recommended option
(a), and any other answer is taken in by an amendment committed before any code.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1042-wedge-elements.md` ([the brief](briefs/f1042-wedge-elements.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1042-wedge-elements`, at the
brief's commit aa4afb99. Scratch folder `E:/projects/cfd/w49i-work/f1042-wedge-elements-scratch`, cargo target folder
`target` in it, used by this work alone. Parent: [ADR 0931](0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md)
(key `fem-wedge-elements`, its answer Q1 (c)); the importer is that of [ADR 0991](0991-f1039-registration-gmsh-shell-and-solid-import.md)
and [ADR 0993](0993-f1039-registration-adr-0991-checks-run-unamended.md).

Size (agent): partial; 1; 0; 3; 140000

## The item

The acceptance of F-1042, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. Wedge6 and Wedge15 elements in rcfd-fem with the checks F-389 made for Hex20, on the reference element and on distorted ones with a registered seed: shape functions sum to 1 and their derivatives to 0 within 1e-14; analytic derivatives against central differences within 1e-7; the stiffness symmetric within 1e-13 with rank 12 (Wedge6) and 39 (Wedge15) and no force for the six rigid motions within 1e-11; the patch test with all six strains within 1e-10; a cantilever of wedges swept through the thickness gives the tip deflection of beam theory within a registered limit. from_mesh and the importer of gmsh-shell-and-solid-import read prisms into them; a pyramid stays refused with the element ids and the count; meshes without prisms keep their bits.

Clauses: **a1** shape functions sum to 1 and derivatives to 0 within 1e-14; **a2** derivatives against central differences
within 1e-7; **a3** stiffness symmetric within 1e-13, rank 12 and 39, no force for the six rigid motions within 1e-11;
**a4** the patch test, six strains within 1e-10; **a5** the cantilever against beam theory within a registered limit;
**a6** `from_mesh` and the importer of F-1039 read prisms into Wedge6 and Wedge15; **a7** a pyramid refused with the
element ids and the count; **a8** meshes without prisms keep their bits.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0931 in full (the reading list); ADR
0991 in full (the registration of the importer, for its design and its rows C6 and D1). The acceptance of F-1042 with a
script. Code, at aa4afb99:

- `crates/rcfd-fem/src/convert.rs` lines 1 to 200: `from_mesh` builds one Tet4 or Hex8 block from the face loops; `cell_nodes`
  (lines 91 to 117) refuses `(5, 2, 3, 6)` faces as `prism` and `(5, 4, 1, 5)` as `pyramid` through
  `FemError::UnsupportedCell { cell, shape, faces }`, naming the first such cell only; a cell of another shape than cell 0
  is refused as mixed.
- `crates/rcfd-fem/src/mesh.rs` lines 1 to 60 (`ElementKind`, `#[non_exhaustive]`, the Hex20 node order);
  `crates/rcfd-fem/src/quadrature.rs` (the rules of ADR 0273: tetrahedron and cube only, each checked by a monomial test);
  `crates/rcfd-fem/src/hex20.rs` lines 1 to 40 and its function list (the form of an element module: `element()`,
  `reference_nodes`, `faces`, `shape_functions`, `shape_gradients`, the `Element` trait).
- The places that match on `ElementKind` (a search): inside `rcfd-fem`; `crates/rcfd-post/src/solid_output.rs` lines 44 to
  62, whose `vtk_from_fem` ends in `other => Err(..)`, so a new kind compiles there and is refused by the VTK output;
  `crates/rcfd-io/src/native_mesh.rs` lines 298 to 304 (a list of kinds, not a match).
- `crates/rcfd-io/src/gmsh.rs` lines 121 to 172 (`nodes_per_type`: 6 is the 6-node prism, 18 the 15-node prism, 13 the
  18-node prism, 7, 14, 19 the pyramids; `classify` maps 6, 13, 18 to `Shape::Prism` with 6 corners);
  `crates/rcfd-io/src/gmsh_solid.rs` lines 1 to 60 and its function list (`SolidImportOptions { shell_groups }`, the
  volume part through `from_mesh`).
- The existing tests named in the next section, at the lines given there, and the header of
  `crates/rcfd-io/tests/calculix_f1037.rs`.
- The [tolerance table](../process/tolerances.md).

## Existing tests that refuse prisms

Rule 2: existing tests are not edited. These assert today that a prism is refused, at aa4afb99:

| Test | File and lines | What it asserts | What a prism read by default does to it |
|---|---|---|---|
| `c7_prism_pyramid_polyhedron_and_mixed_refused` (ADR 0413, F-371) | `crates/rcfd-fem/tests/sb_convert.rs` lines 255 to 274, the call `expect_cell("prism", from_mesh(&prism), 0, "prism")` at line 274 | `from_mesh` of one prism is `Err(UnsupportedCell { cell: 0, shape: "prism" })` | fails: `expect_err` on an `Ok` |
| `d1_old_path_digests` (ADR 0991 and 0993, F-1039) | `crates/rcfd-io/tests/gmsh_shell_solid_f1039.rs` lines 858 to 878, with rows 24 to 27 of `crates/rcfd-io/tests/data/gmsh_f1039_old_path_digests.tsv` (`prism_v2.2_ascii.msh`, `prism_v2.2_bin.msh`, `prism_v4.1_ascii.msh`, `prism_v4.1_bin.msh`, second digest `cb50675c86036b0d`, the `Debug` text of the refusal) | the digest of `from_mesh` of each of 32 files equals the recorded one | fails: the 4 prism files (336 cells of Gmsh type 6 each, counted in the file) give a SolidMesh, so 28 of 32 equal |
| `r1_other_types_and_bad_decks_are_refused` (ADR 0954, F-1037) | `crates/rcfd-io/tests/calculix_f1037.rs` lines 288 to 304 | a `C3D6` deck is refused naming `C3D6` and `line 8` | fails if the CalculiX reader reads C3D6 |
| `n3_every_other_type_keeps_its_refusal` (ADR 0959, F-1135) | `crates/rcfd-io/tests/calculix_same_shape_f1135.rs` lines 136 to 180, the names `C3D6` and `C3D15` (also `F3D6`, `DC3D6`, `DC3D15`) at line 140 | each is refused with `TYPE=<t> is not read` | fails if the CalculiX reader reads C3D6 or C3D15 |

The F-1039 row `c6_new_reader_without_shell_groups_gives_the_old_path` (lines 815 to 856) compares the new reader with
`from_mesh`; with both reading prisms it would still pass, so it is not in the list. The two CalculiX rows bind only if the
CalculiX reader takes wedges; the acceptance does not name CalculiX (only the brief's list of owned files does), so this
registration leaves the CalculiX reader unchanged (question 2). The pyramid line of `c7` (line 291) binds the default path
too: a pyramid refusal "with the element ids and the count" in the default `from_mesh` must keep `UnsupportedCell
{ cell: 0, shape: "pyramid" }` and the words `cell 0` and `pyramid`, and every refusal's `Debug` text of the D1 files; the
new diagnostic is therefore on the opt-in path only.

Option (a) of question 1 is fixed here, as the recommendation. It is not taken on the standing instruction: it changes the
wording of an acceptance clause (a6: an opt-in entry beside `from_mesh` in place of `from_mesh` itself), which is a
question of scope (rule 6), and the lead's note asks to stop. The rows below are those of option (a).

## Sources

One web search (a query for the 15-node wedge's shape functions in open lecture notes) returned no open text that gives
the wedge's functions; none of its results was read or is used. No published source is used: the element is derived below
from first principles, and every property the work relies on is a registered check (the Kronecker property, the sum and
the completeness that the patch test needs). No vendor documentation, code or manual was read. The node order is this
registration's own convention, written out in D1; no format description is used for it (the importer matches mid-edge
nodes by geometry, ADR 0991 D4).

## Design

**D1, the reference wedge and its nodes.** Coordinates `(xi, eta, zeta)` with `(xi, eta)` in the triangle `xi, eta >= 0`,
`xi + eta <= 1` and `zeta` in `[-1, 1]`; area coordinates `L1 = 1 - xi - eta`, `L2 = xi`, `L3 = eta`. Nodes 0, 1, 2 are the
triangle's corners `(0,0)`, `(1,0)`, `(0,1)` at `zeta = -1`, nodes 3, 4, 5 the same at `zeta = 1` (so the bottom triangle is
counter-clockwise seen from `+zeta` and `det J > 0` for the reference). Wedge15 adds the mid-edge nodes 6, 7, 8 on the bottom
edges (0,1), (1,2), (2,0); 9, 10, 11 on the top edges (3,4), (4,5), (5,3); 12, 13, 14 on the vertical edges (0,3), (1,4),
(2,5). Faces: the triangles (0,2,1) and (3,4,5) and the quadrilaterals (0,1,4,3), (1,2,5,4), (2,0,3,5), each outward, with
their mid-edge nodes after the corners for Wedge15.

**D2, Wedge6.** `N_a = L_i(a) (1 + zeta_a zeta) / 2`, `i(a)` the triangle corner of node `a` and `zeta_a = -1` or `1`. The
space is `span{1, xi, eta} x span{1, zeta}` (6 functions), which contains every linear polynomial, so a linear displacement
is reproduced exactly (the patch test, a4) and the six rigid motions give no strain (a3). At node `b`: `L_i(a)` is 1 at the
corners of column `i(a)` and 0 at the others, and `(1 + zeta_a zeta_b)/2` is 1 for `zeta_b = zeta_a` and 0 otherwise, so
`N_a(x_b) = delta_ab`.

**D3, Wedge15.** The space is `V = P2(xi, eta) x span{1, zeta} + span{zeta^2, xi zeta^2, eta zeta^2}`, 12 + 3 = 15
functions; it contains every polynomial of total degree 2. The functions, with `zeta_a` the node's `zeta`:

- corner `a` (column `i`): `N_a = L_i (1 + zeta_a zeta) (2 L_i - 1) / 2 - L_i (1 - zeta^2) / 2`;
- mid-edge node on the triangle edge `(i, j)` at `zeta_a`: `N_a = 2 L_i L_j (1 + zeta_a zeta)`;
- mid-edge node on the vertical edge of column `i`: `N_a = L_i (1 - zeta^2)`.

Each lies in `V` (`L_i^2 zeta` and `L_i L_j zeta` are in `P2 x zeta`, `L_i zeta^2` in the last span). The Kronecker
property, by hand: a corner at its own node gives `(1/2)(1)(2)(1) - 0 = 1`; at the other corner of its column
`(1 + zeta_a zeta) = 0` and `1 - zeta^2 = 0`; at the vertical mid-edge node of its column (`L_i = 1`, `zeta = 0`)
`(1/2)(1)(1) - (1/2)(1) = 0`; at a triangle mid-edge node of its level (`L_i = 1/2`) `(1/2)(1/2)(2)(0) - 0 = 0`; at nodes
of other columns `L_i = 0`. A triangle mid-edge function is 0 at every corner (`L_i L_j = 0`), at the other level
(`1 + zeta_a zeta = 0`), at the vertical mid-edge nodes (`L_i L_j = 0`) and at the other triangle mid-edge nodes (one of
`L_i`, `L_j` is 0), and `2 (1/2)(1/2)(2) = 1` at its own. A vertical mid-edge function is 0 at `zeta = +-1` and at the
other columns, 1 at its node. Fifteen functions of a 15-dimensional space with `N_a(x_b) = delta_ab` are its nodal basis,
so `sum N_a = 1` (1 is in `V` and is interpolated exactly) and the derivatives sum to 0; checks W1 and W2 confirm it in
floating point.

**D4, quadrature, from first principles.** A rule on the triangle by the collapse of the square: `xi = u`,
`eta = v (1 - u)`, `(u, v)` in `[0, 1]^2`, `d xi d eta = (1 - u) du dv`. A polynomial of total degree `p` in `(xi, eta)`
becomes one of degree at most `p + 1` in `u` and `p` in `v`; the `n`-point Gauss-Legendre rule (the points and weights of
`quadrature.rs`, ADR 0273, mapped from `[-1, 1]` to `[0, 1]`, weights halved) is exact to degree `2n - 1`, so the product
rule is exact for `p <= 2n - 2`. The wedge rule is that triangle rule times the `n`-point Gauss rule in `zeta`: Wedge6 uses
`n = 2` (8 points; exact to total degree 2 in `(xi, eta)` and degree 3 in `zeta`), Wedge15 `n = 3` (27 points; degree 4 and
5). On an undistorted wedge the integrand of the stiffness is of degree 2 and 2 (Wedge6) and 4 and 4 (Wedge15), so both
rules integrate it exactly; the mass uses the same rules. Exact values for check Q0: `int_T xi^a eta^b = a! b! / (a + b
+ 2)!` (the Beta integral) and `int zeta^c = 2 / (c + 1)` for even `c`, 0 for odd `c`. The ranks follow from the point
counts: 8 points of 6 strains each can give rank 12 = 18 - 6, and 27 points rank 39 = 45 - 6 (a3 counts them).

**D5, the element module.** `crates/rcfd-fem/src/wedge.rs` (new): `ElementKind::Wedge6` and `ElementKind::Wedge15` added to
the `#[non_exhaustive]` enum with their corner counts, faces and edges (D1); the `Element` implementations (D2, D3, D4)
used by the assembly as the other solids are; the strain and stress recovery at the quadrature points; consistent face
loads of a uniform traction for the cantilever (Wedge6: on a planar quadrilateral face of area `A` one quarter at each
corner when the face is a parallelogram, else by the face rule; Wedge15: the 8-node face functions of `hex20.rs`).
`upgrade_to_wedge15` gives a Wedge15 mesh from a Wedge6 mesh with one node per edge at `0.5 (p_a + p_b)`, as
`upgrade_to_hex20` does. Nothing that exists calls any of it: the match arms added inside `rcfd-fem` for the new kinds
are reached only by a mesh that holds a wedge block.

**D6, the opt-in readers (option (a)).** `rcfd_fem::convert::from_mesh_with(mesh, &ConvertOptions)` with
`ConvertOptions { prisms: bool }` (`Default`: `false`, which is `from_mesh` exactly, by the same code path). With
`prisms = true` a cell of faces `(5, 2, 3, 6)` becomes a Wedge6: the bottom triangle is the first triangular face loop
reversed (outward loops are clockwise seen from inside, as `cell_nodes` reverses face 0 of a tetrahedron), the top node of
each bottom corner is its neighbour along the quadrilateral faces that is not in the bottom; a mesh whose cells are all
prisms gives one Wedge6 block; a mixed mesh is refused as today (the shape of cell 0 decides). Pyramids on this path are
refused together: `FemError::InvalidValue { key: "mesh", reason: "<n> pyramid cells (cells <ids>): pyramids are refused
(ADR 1000)" }`, every id listed, before any prism is converted. `rcfd_io::gmsh_solid::read_bytes_with_prisms(data,
&SolidImportOptions)` and `read_file_with_prisms` call the same steps as `read_bytes` with `from_mesh_with(.., prisms:
true)`; Gmsh type 18 (15-node prism) gives Wedge15 by `upgrade_to_wedge15` and the file's mid-edge nodes matched by
geometry (ADR 0991 D4), type 13 (18-node prism) is refused naming the type and its count. `SolidImportOptions` gains no
field: the existing test builds it by a struct literal (`gmsh_shell_solid_f1039.rs` lines 41 to 44), which a new field
would break.

Why the geometric match holds for the sample files (D7): in the box of cells `h = 0.5` swept by `t = 0.5`, the least
distance between two mid-edge points of a wedge is `h / 2 = 0.25` (two legs' midpoints are half the hypotenuse apart,
`0.354`; a leg's midpoint and the hypotenuse's, `h / 2`), so by ADR 0991 D4's triangle inequality a displacement below
`0.125` is matched; the script's is at most `sqrt(3) 0.01 = 0.0173` (margin 7.2).

**D7, the script and files.** `crates/rcfd-io/tests/data/gen_wedge_samples_f1042.py` (Python 3.9; header naming ADR 1000
and F-1042) writes by hand, coordinates by `repr`: the box `[0, 2] x [0, 1] x [0, 1]` in 4 x 2 x 2 cells, each square of the
`(x, y)` grid split into 2 triangles by its diagonal from its lowest corner and swept through `z` (32 prisms); files
`gmsh_f1042_wedge6_v4.1.msh`, `gmsh_f1042_wedge15_straight_v4.1.msh`, `gmsh_f1042_wedge15_curved_v4.1.msh` with
`gmsh_f1042_wedge15_curved.nodes` (mid-edge nodes at `m + d(m)`, `d` the function of ADR 0991 D7, in an order shuffled by
`random.Random(1042)`), and `gmsh_f1042_prism_pyramid_v4.1.msh` (one prism and two pyramids on its quadrilateral faces, the
pyramids' apexes outside). Physical volume `solid`, physical surface `xmin`.

**D8, the topic page.** The section "Model, meshes and solid elements" of `docs/structural-solver.md` gains one line on
Wedge6 and Wedge15 and the opt-in readers, outside any generated section.

No new crate or dependency; no file of another crate than `rcfd-fem` and `rcfd-io`; no golden, schema, hash table or
`Cargo.toml`; no existing test changed. The VTK output of `rcfd-post` refuses the new kinds through its existing `other`
arm (not covered).

## Checks

Every check runs in the release profile, once, as registered, on the commit that adds the code, with `CARGO_TARGET_DIR`
the scratch folder's `target`. New test files: `crates/rcfd-fem/tests/sb_wedge_f1042.rs` and
`crates/rcfd-io/tests/gmsh_wedge_f1042.rs` (headers naming ADR 1000 and F-1042); each test prints its numbers and `met` or
`MISSED` per row before one assertion. "Distorted" elements: 5 per kind, corners of the reference wedge (scaled to edge 1)
moved by vectors with components uniform in `[-0.15, 0.15]` from `rand`-free xorshift64 seeded 1042, Wedge15 mid-edge nodes
at the moved edges' midpoints plus components in `[-0.05, 0.05]`; each kept only with `det J > 0` at every quadrature point
and node (draws discarded in order, the count printed). Evaluation points: the nodes, the quadrature points and 50 points
of the same generator in the reference wedge.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Q0 | a3, a4 | the two wedge rules against `int_T xi^a eta^b int zeta^c` (D4) for every monomial of the stated degrees (`q0_wedge_rules_integrate_their_degrees`) | relative error `<= 1e-14` | the tolerance table, row "Same discrete problem by two routes" (rounding only), tightened to the acceptance's 1e-14 | 2e-16 | 50 | code verification |
| W1 | a1 | `sum N_a - 1` and `sum dN_a/dxi_k` at the evaluation points, both kinds, reference and the 5 distorted elements (physical gradients) (`w1_sum_to_one_and_zero`) | `<= 1e-14` absolute | the acceptance (a1) | 2e-15 | 5 | code verification |
| W2 | a1 | `N_a(x_b) - delta_ab` at the reference nodes, both kinds (`w2_kronecker_at_the_nodes`) | `<= 1e-14` absolute | the acceptance (a1, the property the sum rests on, D3) | 0 | unbounded (estimate 0) | code verification |
| W3 | a2 | analytic `dN_a/dxi_k` against central differences of step `1e-5` at the evaluation points, both kinds (`w3_derivatives_against_central_differences`) | `<= 1e-7` absolute | the acceptance (a2) | 1e-10 (truncation `h^2` times third derivatives of order 1, rounding `1e-16 / 1e-5`) | 1000 | code verification |
| W4 | a3 | stiffness of the reference and 5 distorted elements per kind, E = 2e11, nu = 0.3: `max abs(K - K^T) / max abs(K)`; rank = eigenvalues of `K` above `1e-10` times the largest (cyclic Jacobi in the test); `max abs(K r) / (max abs(K) max abs(r))` for the 3 translations and 3 rotations about the centroid (`w4_stiffness_symmetry_rank_rigid_motions`) | `<= 1e-13`; rank 12 and 39; `<= 1e-11` | the acceptance (a3) | 1e-16; 12 and 39; 1e-15 | 1000; 1; 1e4 | code verification |
| W5 | a4 | patch test: the cube `[0, 1]^3` as 2 x 2 x 2 cells, each split into 2 prisms (16 per kind), interior nodes moved by components in `[-0.1, 0.1]` (seed 1042; Wedge15 mid-edge nodes at their edges' midpoints), boundary nodes given `u = A x + c` with `A = [[1, 2, 3], [4, 5, 6], [7, 8, 10]] 1e-3`, the interior solved by `solve_static`; the six strains at every quadrature point against those of `A` (`w5_patch_test_six_strains`) | `max abs(eps - eps_A) / max abs(eps_A) <= 1e-10` | the acceptance (a4) | 1e-13 (the solver residual) | 1000 | code verification |
| W6 | a5 | cantilever `L = 10`, thickness `h = 1` in `z`, width `b = 1` in `y`, E = 1, nu = 0 (G = 0.5), clamped (all components) at `x = 0`, a total shear force `P = 1e-3` in `z` on the face `x = L` as consistent loads of a uniform traction; triangles in the `(x, y)` plane swept through `z`: Wedge15 20 x 1 cells by 2 layers, Wedge6 80 x 2 cells by 4 layers; the mean `u_z` of the tip face's nodes against Timoshenko's `P L^3 / (3 E I) + P L / (kappa G A)`, `I = b h^3 / 12`, `kappa = 5/6` (= 4.024; derivation below) (`w6_cantilever_against_beam_theory`) | relative `<= 2e-2` (Wedge15), `<= 5e-2` (Wedge6) | this registration's estimate (question 3): no row of the tolerance table covers a continuum-against-beam comparison | 1e-2 (Wedge15), 3e-2 (Wedge6) | 2; 1.7 | code verification |
| R1 | a6 | `from_mesh_with(.., prisms: true)` of the four `prism_*.msh` files read by `gmsh::read_file`: one Wedge6 block of 336 elements, node `i` at point `i` bit for bit, every element accepted by `add_block` (`det J > 0`), the volumes summing to 2, the surface sets those of the patches with areas as the patches' (`r1_prism_files_read_as_wedge6`) | 4 of 4; volume and areas relative `<= 1e-12` | the acceptance (a6); the tolerance table, row "Same discrete problem by two routes" | 4 of 4; 1e-15 | 1000 | code verification |
| R2 | a6 | `gmsh_solid::read_file_with_prisms`: the Wedge6 file gives the SolidMesh of `from_mesh_with` of its flow mesh (equal); the straight Wedge15 file gives `upgrade_to_wedge15` of the Wedge6 file's mesh bit for bit; the curved Wedge15 file gives every node at the `.nodes` coordinates bit for bit, as ADR 0991 C1 (`r2_gmsh_wedge_files`) | 3 of 3 equal, 0 differing nodes | the acceptance (a6); ADR 0991 C1 and C2 (bit for bit) | 3 of 3 | 1 | code verification |
| R3 | a7 | refusals on the opt-in path, each with the words stated: the prism-and-pyramid file by `read_file_with_prisms` (`2 pyramid cells`, both cell ids); a cube of 6 pyramids about its centre by `from_mesh_with` (`6 pyramid cells`, ids 0 to 5); negative controls: a 15-node and an 18-node prism mixed (`type 13`), a prism and a hexahedron in one mesh (the mixed refusal of today) (`r3_pyramids_refused_with_ids_and_count`) | 4 of 4 refused with their words | the acceptance (a7) | 4 of 4 | 1 | code verification |
| B1 | a8 | the existing tests unedited: `cargo test -p rcfd-fem --release --test sb_convert`, `-p rcfd-io --test gmsh_shell_solid_f1039`, `--test calculix_f1037`, `--test calculix_same_shape_f1135`, `--test gmsh_samples`, the `--lib` tests of `rcfd-fem` and `rcfd-io` | 0 failed | the acceptance (a8); rule 2; rule 3 | 0 failed | 1 | unchanged default output |
| B2 | a8 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |
| G1 | a8 | `git diff --name-status aa4afb99 <head>` names only the files of D5 to D8, the two test files and the mutation patch, this ADR and `docs/roadmap/proposals/1000-F-1042.json` (fixed commits, never `origin/main`) | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |

The beam value of W6, from first principles: the bending deflection of a cantilever with an end load is `P L^3 / (3 E I)`;
with the shear stress of the section `tau = (3 V / (2 A)) (1 - 4 z^2 / h^2)`, the shear strain energy per length
`int tau^2 / (2 G) dA = (6/5) V^2 / (2 G A)` defines `kappa = 5/6`, and the shear deflection is `P L / (kappa G A)`.
With the values above: `1e-3 1000 / (3 / 12) = 4.0` and `1e-3 10 / ((5/6) 0.5) = 0.024`. With `nu = 0` the width has no
Poisson coupling, so a solid of width `b` is the beam of the theory apart from the clamp, which holds the section plane at
`x = 0`; that end effect and the discretisation make the estimates of W6.

Then, as the goal of the brief asks: fmt and clippy of `rcfd-fem` and `rcfd-io`, `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check --start 1144` on the proposal and `python scripts/process_report.py
--check`.

## Negative controls and mutations (rule 16)

Negative controls are R3's last two rows. Mutations, each run once on a `git archive` copy of the code commit in the
scratch folder with `--target-dir target/mutation`, the diff checked with `git diff --stat`, the named test files run once
each. The reach of each, and its catcher:

| Id | Mutation | Data that reaches the line | Expected to be caught by |
|---|---|---|---|
| M1 | Wedge15 corner function: the term `- L_i (1 - zeta^2) / 2` given the sign `+` | every Wedge15 evaluation | W1, W2, W4, W5 |
| M2 | Wedge6 `dN/dzeta` without its factor `1/2` | every Wedge6 evaluation | W3, W4, W5 |
| M3 | the collapsed triangle rule without its Jacobian `(1 - u)` | every wedge integral | Q0, W5, W6 |
| M4 | D6: the top nodes taken in the order of the reversed loop (top triangle rotated by one) | every prism of the R1 files | R1 (refused by `add_block` or the volume) |
| M5 | `ConvertOptions::prisms` ignored (prisms refused as today) | the R1 and R2 files | R1, R2 |
| M6 | the pyramid refusal lists the first id only and counts 1 | R3's pyramid meshes | R3 |
| M7 | the Wedge15 mid-edge nodes taken in the file's order, not by geometry | the curved Wedge15 file (shuffled) | R2 |
| M8 | `from_mesh` given `prisms: true` by default | the existing `c7` and `d1` | B1 (`sb_convert` and `gmsh_shell_solid_f1039`): the conflict this registration stops on |

M1 is committed as `crates/rcfd-fem/tests/sb_wedge_f1042.mutation.patch` (made with `git diff`), its first line
`# expect-fail: cargo test -p rcfd-fem --release --target-dir target/mutation --test sb_wedge_f1042 --
w2_kronecker_at_the_nodes`.

## Decision rule

Done for F-1042 if every clause holds in its registered run with no amendment, the defaults are bit-identical (B1, B2, G1)
and each mutation is caught by a registered check; partial otherwise. Clause a6 is read in the words of option (a) (an opt-in
entry beside `from_mesh`); if the maintainer's answer to question 1 takes option (a), that reading is the acceptance's;
if it takes another option, the amendment that follows makes the item partial by this rule unless the lead rules
otherwise.

## Not covered

- The CalculiX reader's C3D6 and C3D15 (question 2); Exodus `WEDGE6` (refused by `exodus_f1036`, not touched).
- Pyramid elements; 18-node prisms; wedges in the VTK output (`rcfd-post` refuses them), in the solid case file (no key)
  and on the shell, cyclic, rotating, contact and nonlinear paths beyond what the `Element` trait gives the linear static
  solve.
- Mixed meshes of prisms with tetrahedra or hexahedra (refused as today).

## Open questions for the maintainer

1. **How prisms reach `from_mesh` and the importer (the stop).** Read by default, two existing tests fail:
   `crates/rcfd-fem/tests/sb_convert.rs` line 274 (`c7`, ADR 0413) and `crates/rcfd-io/tests/gmsh_shell_solid_f1039.rs`
   `d1_old_path_digests`, lines 858 to 878, through rows 24 to 27 of `gmsh_f1039_old_path_digests.tsv` (ADRs 0991 and
   0993).
   - (a) Opt-in entries: `convert::from_mesh_with(.., ConvertOptions { prisms: true })` and
     `gmsh_solid::read_file_with_prisms`; `from_mesh` and `gmsh_solid::read_file` keep refusing prisms; no existing test
     changes; a case key that switches the solid case to them is a later item (beside F-1040).
   - (b) Default: `from_mesh` and `gmsh_solid` read prisms; the maintainer allows the edit of `c7`'s prism line (to
     "a prism reads as one Wedge6") and the re-recording of the four digest rows, as an exception to rule 2.
   - (c) Elements only now (D1 to D5, W rows), the readers in a further item once (a) or (b) is chosen.
   - Recommendation: (a). It meets rules 2 and 3 without an exception, everything new stays opt-in as the brief asks, and
     the cost is one word of the acceptance (`from_mesh_with` in place of `from_mesh`) and a later case key.
2. **CalculiX C3D6 and C3D15.** Reading them fails `calculix_f1037.rs` `r1` (lines 288 to 304) and
   `calculix_same_shape_f1135.rs` `n3` (line 140). (a) Leave CalculiX refusing wedges in this item and scope an opt-in
   CalculiX wedge entry as a follow-up; (b) read them by default with the maintainer's word to edit those two tests.
   Recommendation: (a), the acceptance does not name CalculiX.
3. **The cantilever limits of W6** (2e-2 for Wedge15, 5e-2 for Wedge6) have this registration's estimate as their only
   source (rule 15). (a) Accept them; (b) name a published cantilever solution of the 3D clamped beam to take the limit
   from. Recommendation: (a), with the miss, if any, recorded as a known miss with its number.

None is taken on the standing instruction: question 1 changes the wording of a clause and is the stop the brief names,
question 2 the scope, question 3 a limit's source.

## Addendum 1 (2026-12-05): the maintainer's answer to question 1, the new base, the set-up

Written before any code of F-1042 and before any run of its checks.

**Question 1.** The maintainer's answer of 2026-12-05, recommended option taken: (a), wedge reading is opt-in. A mesh with
wedges is read only when the case or call asks for it (`convert::from_mesh_with(.., ConvertOptions { prisms: true })`,
`gmsh_solid::read_bytes_with_prisms` and `read_file_with_prisms`, D6); every existing import and the existing tests that
refuse prisms by default stay as they are. Option (a) names no edit of an existing test, so none is approved and none is
made. Clause a6 is read in the words of option (a), as the decision rule says.

Questions 2 and 3 have no answer yet. The registration already does what their recommendations say (the CalculiX reader is
left unchanged; the W6 limits stay as registered, a miss recorded as a known miss), so the work goes on as registered and
both stay open for the maintainer.

**New base.** The branch was brought up to date with `git merge origin/main` (not a rebase): the merge commit
`41fab0a0f6defa428ff4238e451b0bce39dfc936` is the base of the code. Between the registration's commit and that base, main
changed none of the files the design reads or the checks name, except `crates/rcfd-fem/src/mass.rs` (F-1068, additive) and
the generated list of `docs/structural-solver.md`; every path, function, test and line range named above exists as written.
Checks of the files changed are taken against fixed commits, this base and the head: G1 reads
`git diff --name-status 41fab0a0f6defa428ff4238e451b0bce39dfc936 <head>` (in place of `aa4afb99`, which main's 259 commits
would now fill). The proposal check runs as `python scripts/roadmap_proposals.py check --start 1154` with the full base sha,
as the lead now asks (in place of `--start 1144`).

**Set-up, registered.** Before the checks: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` with the scratch
folder's `target`. It is a set-up, not a check: a failure of it is recorded and stops the run.

## Addendum 2 (2026-12-05): results

The code is commit `715478f209b29af09ab8d96b1071f669fa5a98a9`, the committed mutation `8d03c7a9114d7e2d45bf68ea0d6b8c68150d90c3`;
every check below ran once on `8d03c7a9`, in the release profile, with the scratch folder's `target`. The registered
set-up of Addendum 1 (`cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`) finished with exit 0 before the
checks. Logs are in the scratch folder (`run/`, `mut/`).

| Id | Limit | Measured | Met |
|---|---|---|---|
| Q0 | relative error `<= 1e-14` | `wedge_2` 4.996e-16 (24 monomials); `wedge_3` 5.204e-16 (90 monomials) | met |
| W1 | `<= 1e-14` | sum N: 2.22e-16 (Wedge6), 2.22e-16 (Wedge15); sum of gradients: 2.84e-16, 1.78e-15 | met |
| W2 | `<= 1e-14` | 0 (Wedge6), 0 (Wedge15) | met |
| W3 | `<= 1e-7` | 9.36e-12 (Wedge6), 1.41e-11 (Wedge15) | met |
| W4 | `<= 1e-13`; rank 12 and 39; `<= 1e-11` | symmetry at most 1.96e-16; rank 12 on 6 of 6 Wedge6 and 39 on 6 of 6 Wedge15; rigid motions at most 6.32e-16 | met |
| W5 | `<= 1e-10` | 9.91e-16 (Wedge6), 6.32e-15 (Wedge15) | met |
| W6 | `<= 2e-2` (Wedge15), `<= 5e-2` (Wedge6) | beam 4.024000; Wedge15 4.023744, 6.35e-5; Wedge6 3.994820, 7.25e-3 | met |
| R1 | 4 of 4; `<= 1e-12` | 4 of 4: 336 Wedge6 each, nodes bit for bit, volume error at most 3.33e-16, area error at most 1.11e-16 | met |
| R2 | 3 of 3, 0 differing nodes | Wedge6 file equal; straight Wedge15 equal (165 nodes); curved Wedge15 0 differing nodes, 120 mid-edge nodes | met |
| R3 | 4 of 4 with their words | `2 pyramid cells (cells 1, 2)`; `6 pyramid cells (cells 0, 1, 2, 3, 4, 5)`; `type 13`; `UnsupportedCell` naming the prism | met |
| B1 | 0 failed | `sb_convert` 8 passed; `gmsh_shell_solid_f1039` 8; `calculix_f1037` 6; `calculix_same_shape_f1135` 3; `gmsh_samples` 1; `rcfd-fem --lib` 17 (1 ignored, as before); `rcfd-io --lib` 38 | met |
| B2 | pass | `baseline_hashes` 3 passed (1 ignored, as before) | met |
| G1 | as stated | 19 files against `41fab0a0`: the files of D5 to D8, the two test files, the patch and this ADR (the proposal follows in the next commit) | met |

Distorted elements: 5 per kind kept, 0 draws discarded. W5 moved 1 interior node (the 2 x 2 x 2 grid has one); its
material is E = 1, nu = 0.3 and its constant `c = (1e-3, -2e-3, 3e-3)`, which the registration left open, fixed in the
test before the run; the solve is `solve_static_with` with the boundary values as prescribed values (the static solve the
row names, with its per-node values). Also run: fmt (`scripts/fmt_check.py`) and clippy `-D warnings` of `rcfd-fem` and
`rcfd-io` (clean), `docs_site` 2 passed, `solid_case_fan_blade_f593` 4 passed (it reads `docs/structural-solver.md`).

**Mutations**, each on a fresh `git archive` copy of `8d03c7a9` with `--target-dir target/mutation`, the mutated text
checked present, compiled, then the named test file run once:

| Id | Caught by | As expected |
|---|---|---|
| M1 | W1 (2.0), W2 (1.0), W3 (2.0) | W1 and W2 as registered; W4 and W5 did not see it (they use the derivatives, which M1 leaves) |
| M2 | W3 (0.5), W6 Wedge6 (0.504) | W3 as registered; W4 and W5 passed, W6 caught it instead |
| M3 | Q0 (3.0 and 5.0), W5 Wedge15 (0.72), W6 (0.35 and 0.50) | yes |
| M4 | R1 (4 of 4 refused as polyhedra), R2, R3 | yes |
| M5 | R1, R2, R3 | yes |
| M6 | R3 (`1 pyramid cells (cells 1)`) | yes |
| M7 | R2 (the straight and the curved file refused) | yes |
| M8 | B1: `sb_convert` `c7`, `gmsh_shell_solid_f1039` `d1` (28 of 32) and also `c6` | yes; the registration said `c6` would pass, it fails because `gmsh_solid::read_file` keeps refusing prisms |

The committed patch `crates/rcfd-fem/tests/sb_wedge_f1042.mutation.patch` is M1; its named test `w2_kronecker_at_the_nodes`
failed in that run.

**Deviations.** (1) The consistent tip loads of W6 come from the existing `Load::traction` path (`loads.rs` face functions of
3, 4, 6 and 8 nodes), not from new functions in `wedge.rs` as D5 said; nothing else needed them. (2) The wedges have no
nodal stress extrapolation (`recover::extrapolation_matrix` returns none for them) and no error estimate; strains and
stresses are recovered at the quadrature points as D5 says. (3) `ElementKind::face_corners` gives 4 for a wedge; a new
`ElementKind::corners_of_face` gives 3 or 4 per face and `face_incidence` uses it (the same value as before for every other
kind). (4) A defect found in the run's output, not fixed after it: the type-13 refusal of `gmsh_solid.rs` (line 297) holds a
run of spaces in the middle of its text (a line continuation lost in the edit); R3 checks only `type 13` and is not
affected. (5) Addendum 1 replaced G1's fixed commit and the proposal check's `--start` on the lead's instruction; no limit,
test or set-up of a check was changed.

**Not run:** nothing registered was left out.

Size (actual): done; 0; 0; 3; 260000.

**Decision by the registered rule.** Every clause held in its registered run, the defaults are bit-identical (B1, B2, G1) and
each mutation was caught by a registered check: **done**, with clause a6 read in the words of option (a), as the
maintainer's answer of 2026-12-05 takes. Addendum 1 changed no check; if the lead counts it as an amendment, the rule
gives partial.

## Open questions for the maintainer

1. **CalculiX C3D6 and C3D15** (question 2 of the registration, unanswered). (a) Leave the CalculiX reader refusing wedges
   and scope an opt-in CalculiX wedge entry as a follow-up; (b) read them by default, with the maintainer's word to edit
   `calculix_f1037.rs` `r1` and `calculix_same_shape_f1135.rs` `n3`. Recommendation: (a), proposed below as a follow-up.
2. **The W6 limits** (question 3, unanswered) have this registration's estimate as their only source (rule 15). (a) Accept
   them (both were met with margins 315 and 6.9); (b) name a published solution of the clamped 3D beam. Recommendation: (a).

## For the lead: roadmap entries

> Status of F-1042: done.

> Note: ADR 1000, 2026-12-05, done: Wedge6 and Wedge15 in rcfd-fem met every registered check (shape sums 2e-16, rank 12 and 39, patch test 6e-15, cantilever 6e-5 and 7e-3 of Timoshenko) and prisms are read through the opt-in from_mesh_with and gmsh_solid::read_file_with_prisms (the maintainer's answer (a)), pyramids refused with ids and count, defaults unchanged and 8 of 8 mutations caught.

> Follow-up: "Opt-in CalculiX C3D6 and C3D15 reading into Wedge6 and Wedge15"; deps F-1042; acceptance: An opt-in entry of the CalculiX reader reads C3D6 and C3D15 decks into Wedge6 and Wedge15 (mid-edge nodes matched by geometry); the default reader keeps refusing them, so calculix_f1037 r1 and calculix_same_shape_f1135 n3 pass unedited; a deck of prisms gives the mesh of the Gmsh file of the same prisms bit for bit; limits not stated here are registered in the ADR before the run.

> Follow-up: "Solid case key that reads prism meshes through the opt-in wedge entries"; deps F-1042; acceptance: A solid case key, off by default, makes the solid case read its Gmsh mesh with gmsh_solid::read_file_with_prisms; a case without the key keeps its bits (baseline_hashes); a case of prisms with the key solves the cantilever of ADR 1000 W6 within that row's limits; limits not stated here are registered in the ADR before the run.
