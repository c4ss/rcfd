# Meshing: surfaces, volume meshes, adaptation and fan passages

This page explains how each mesh generator and mesh tool of rcfd builds its mesh, what it assumes and what quality was
measured. It is for users who generate a mesh inside rcfd or from code, and for anyone judging the fan passage meshes.
Most tools are partial and several exist in the library only. Many sections record registered quality gates that were
missed, and none of the fan meshes is validated for fan performance prediction.

For the case keys of the generators, read [case-schema.md](case-schema.md). For the quality report and the meaning of its
measures, read [mesh-quality.md](mesh-quality.md). For a first mesh and run, read the tutorial
[tutorials/quick-start-cli.md](tutorials/quick-start-cli.md). The [glossary](glossary.md) defines wave, registered limit,
known miss, MISSED and FAN-01.

Surface meshing and tetrahedral volume meshing (wave 19B, ADR 0030) are library-level tools in `rcfd-mesh`; there is no CLI or
case-file hook for these yet. The OBJ and glTF surface readers (F-280, ADR 0184) feed the same pipeline; the plan that connects
it to a case is the [M-FAN-B design](designs/m-fan-b.md). F-232, F-131 and F-132 are `partial`.
All literature attributions below are from memory and unverified (see the ADR).

## Pipeline

```text
STL / OBJ / glTF file + unit    ->  TriSurface with named patches   (rcfd_io::stl, obj, gltf; F-119, F-280)
TriSurface (soup or generator)  ->  diagnose / repair   (surface.rs, F-232)
                                ->  remesh with a size field   (surface_remesh.rs, F-131)
                                ->  tetrahedralize   (tetmesh.rs, F-132)
                                ->  TetMesh::to_mesh  -> rcfd_mesh::Mesh  (check_mesh, solver)
```

## Surfaces and diagnostics (`rcfd_mesh::surface`)

* `TriSurface { points, tris, tags }` with `from_soup`, `area`, `enclosed_volume`, `euler`, `append`, `set_tag`, `flip_all`.
  Triangle tags become patches later. Generators: `icosphere`, `box_surface`, `cube`, `torus`, `cylinder`.
* `diagnose(&surface, &DiagOptions)` returns `Diagnostics`: free, non-manifold and misoriented edges, duplicate and degenerate
  triangles, slivers, small edges, open loops, multi-connected vertices, component count, enclosed volume, area, and
  `is_closed_manifold()`.
* `repair(&surface, &RepairOptions) -> (TriSurface, RepairReport)` removes degenerate and duplicate triangles, orients
  consistently by flood fill (optionally flipping closed components outward), fills holes by ear clipping and compacts the
  vertex array.
* Not done: self-intersection detection, wrapping of leaky models, spike removal.

## Size fields and surface remeshing (`rcfd_mesh::surface_remesh`)

* `SizeField`: `Uniform(h)`, `Curvature { theta, h_min, h_max }` (size theta/kappa), `Proximity` (thickness based), `Box`
  (region of influence) and `Min` (combination). `curvature`, `thickness`, `feature_edges` and `vertex_sizes` expose the pieces;
  sizes are smoothed with a gradient limit (`RemeshOptions::gradient`).
* `remesh(&surface, &field, &RemeshOptions)` does split / collapse / valence flip / tangential smoothing, projecting vertices
  on the input surface (vertices stay on it to 1e-9). It preserves feature edges (dihedral angle above `feature_angle_deg`,
  and tag boundaries) and corners. `edge_ratios` gives edge length over target size for checking.
* `RemeshOptions::refuse_collinear` (F-1383, ADR 1477), off by default. On a flat face an edge flip can leave a triangle whose
  three points lie in a line, which `diagnose` counts as degenerate. With the switch on such a surface is remeshed again
  without those flips; a surface that holds none is the same as with it off.
* Inscribed-polygon effect: a curvature size with angle theta loses about `1 - sin(theta)/theta` of the volume of a round tube.
* Closest-point queries are brute force: suitable for a few thousand triangles.
* Not done: anisotropic sizes, geodesic size fields, hard/soft controls, wrapping.

## Tetrahedral meshing (`rcfd_mesh::tetmesh`, `rcfd_mesh::predicates`)

* `predicates::orient3d` and `insphere` are exact (floating-point filter, expansion arithmetic fallback).
* `tetrahedralize(&closed_surface, &TetOptions) -> Result<TetMesh>` runs Bowyer-Watson Delaunay triangulation, boundary
  recovery by Steiner points on missing surface edges, interior classification, Delaunay refinement (radius-edge bound
  `max_radius_edge`, default 2.0, and optional `size`), then bistellar improvement (`sliver_q`) and a flat-boundary-tetrahedron
  fix. The report (`TetReport`) counts Steiner points, flips and splits. The input must be a closed manifold: otherwise an
  error such as "3 free edge(s)", "N non-manifold edge(s)" or "N misoriented edge(s)" is returned.
* `TetOptions::split_boundary` (default false) lets refinement split surface edges; it can exhaust the Steiner budget on small
  angles and is experimental. With it off, tetrahedra whose circumcentres encroach on the surface are left (see T5 torus).
* `TetMesh::to_mesh(&names)` builds an `rcfd_mesh::Mesh`: cells are tetrahedra, boundary patches follow the triangle tags (tag 0
  is "wall", tag k "wall<k>" unless named). `tet_quality` reports the radius-edge fraction, minimum dihedral angle and minimum
  volume.
* Measured: sphere and cube meshes have all tetrahedra within radius-edge 2.0; the coarse anisotropic torus does not (0.634 of
  tetrahedra, known miss); after surface remeshing it does. Cylinder in a box: 0.927, min dihedral 3.3 degrees (slivers remain).
* Opt-in quality pass (ADR 0104): `TetOptions::quality_sweeps` (default 0, output unchanged) runs three operations per sweep.
  Circumcentre insertion acts on tetrahedra over the radius-edge bound, with a cavity kept inside the domain and never crossing
  a surface face. Smoothing of interior vertices keeps a move only if every incident cell stays positive under exact
  `orient3d` and the worst incident quality improves; surface vertices never move. Flips act on interior cells below volume
  quality 0.06. The surface and the volume are unchanged. With `quality_sweeps: 10` the curvature-remeshed cylinder in a box
  gives minimum dihedral 17.7 degrees and radius-edge fraction 1.0 from the STL file, 16.3 degrees and 0.997 from the in-code
  surface.
* The 85 degree limit (F-1328, ADR 1405). `check_mesh` rejects a mesh with a face above 85 degrees non-orthogonality; its error
  names the worst face, its cells or patch, and its centre. By default `tetrahedralize` repairs such a mesh; `false` in
  `TetOptions::limit_face_angle` or `[dynamic_mesh.remeshing] limit_face_angle` of a case switches that off. A refined mesh that
  misses the limit is repaired: it is refined again without points that crowd a vertex, and the cells round each face above
  the limit are filled again from one point. The surface stays as it is, and a mesh within the limit is not touched.
  Where no filling keeps the volume quality `sliver_q`, one that gives up as little of it as the limit needs is taken; where
  the first refinement ends without a mesh, for example out of points, the second is used (F-1342, ADR 1444).
  `TetReport::angle_changes` counts the regions filled again and `angle_left` the faces that stay above the limit.
  The repair is on since 2026-12-23. A mesh that had such a face before can therefore differ from one built by an older program, in
  its cells and their number, from the same input; its case keeps its hash. `limit_face_angle = false` gives the old mesh. A
  restart file of the old mesh is refused on the new one.
* A second try for the surface (F-1377, ADR 1468). The boundary recovery halves edges of the surface that are missing in the
  tetrahedral mesh. On a flat face whose diagonals are not the Delaunay ones it could go on without end, and the mesher refused
  a face with three points in a line. By default such a surface is now meshed with the Delaunay diagonals of its flat faces;
  points, tags and shape stay. With `limit_face_angle: false` both stay errors. A surface that crosses itself is still
  refused, but takes several times as long as with `false`, since the ways are tried in turn.
* A third try for the surface (F-1663, ADR 1745 D32): `TetOptions::nearly_flat`, in degrees, off by default. When the recovery
  adds more than 2 points for each point of the surface and 10000, the diagonals of faces that are only nearly flat are turned too. The points stay, but between them the surface can
  move a little. `volume_mesh`, and with it `build_mesh` of a closed surface, uses 40 degrees; the notes of the mesh say when
  edges were turned.
* The same geometry can give different tetrahedra on Windows and Linux: `sin` and `cos` of the two C libraries differ in the
  last digit, so `cylinder` and `torus` give different points. Equal points give equal meshes (ADR 1405).
* The remesher depends on the input vertex numbering (equal-length edges are split in vertex-id order), so the same geometry
  welded from an STL file and built in code remeshes to different surfaces; the tetrahedral mesher does not depend on the
  numbering (ADR 0104 D0 to D2).
* Solver smoke (T10): a Laplace problem with Dirichlet data on a 1277-cell unit-sphere tetrahedral mesh gives relative L2 error
  1.1e-2; a linear field on a cube mesh is reproduced to 5e-14.
* Not done: sliver exudation or optimisation with guarantees (the quality pass is heuristic), boundary layers on the
  tetrahedral mesh, size fields inside the volume beyond a uniform `size`. Polyhedral dual conversion is in `polydual` (F-102).

## Prism layers around any closed surface (`rcfd_mesh::boundary_layers`, F-1523, ADR 1627, part 1)

`tetrahedralize_with_layers` meshes the inside of a closed surface with prism layers of a given first height, growth and count
on the regions you name, and tetrahedra elsewhere, joined face to face. All regions of one connected shell get layers or none: a
body in a box can have them while the box has none, but not one side of the box alone. `layers_on_groups` and `layers_on_mesh`
(F-1749, ADR 1805) lift that: each group has its own stack, and a plane group beside a wall stays plane; `build_mesh` offers them as
[`layers`](#prism-layers-on-named-walls-f-1749-adr-1805).

- The wall keeps its shape, area and region names.
- Where there is no room (a narrow gap, a concave corner) the growth gives way first, down to 1; then all heights shrink
  together, the first one too. The count stays.
- At an edge sharper than about 40 degrees the layers stop, because each point has one direction. Over the row of wall triangles
  beside such a point one cell is as high as all layers; thin cells there would break the limit of 85 degrees at the wall.
- The report gives for every region the area with the full layers, the smallest and largest heights, and for each reason the
  number of points and the place with the lowest layers.

[ADR 1627](adr/1627-f1523-registration-prism-layers-around-any-closed-surface.md) has the method, its sources and the limits.

## Sweep, thin-volume and multizone hex meshing (F-235, ADR 0047)

`rcfd_mesh::sweep` sweeps a quad base mesh with named boundary edge groups along `Path::Line`, `Path::Revolve` (closed when
the angle is 2 pi) or `Path::NormalOffset`, with prescribed layer counts and grading. `thin_volume` offsets a shell along its
vertex normals. Results are all hex, oriented and positive volume (`Mesh::validate`). A base touching the revolve axis and an
unassigned boundary edge are rejected with located errors.

Bases are `rect_base`, `annulus_base`, `disc_base` (n x n core + four ring sectors that are exact 90 degree rotations, shared
nodes identified structurally) and `cylinder_shell_base`; `pipe_mesh` is the case-tree entry (`pipe_sweep`).

* Inscribed-polygon deficit: an N-gon section has volume `(N/2) sin(2 pi/N) R^2 L`, wall area `N 2 R sin(pi/N) L`; the relative
  deficit is about `(2 pi)^2 / (6 N^2)`, so volume converges at order 2 (measured 1.99-2.00 for Pappus and annulus).
* Pipe (R = 1, n = 17, 12 rings, 8 layers, 8840 cells): non-orthogonality 35.4 degrees, skewness 0.45, aspect 5.1, face angles
  50-135 degrees. Annulus (2560 cells): non-orthogonality ~0, skewness 2.1e-2 (the registered 1e-6 limit was a derivation
  error; kept as ignored `s8_annulus_skewness_known_miss`).
* Poiseuille: derived `u_c = G R^2 / (4 nu)`, `U_b = G R^2 / (8 nu)`. See the ADR 0047 addendum for the measured errors.

## Cartesian-core fill with snapped prism layers (F-234, ADR 0047, status partial)

`rcfd_mesh::octree::fill` builds a 2:1 balanced octree (integer lattice, refinement within `band * h_f` of the surface, balance
over the 26-neighbourhood) and keeps leaves whose eight corners are fluid at distance >= `margin * h_f`. A face next to finer
leaves is split into four and hanging nodes are inserted into every face loop, so transition cells are polyhedra and the mesh
is conforming. Ray-cast parity along three irrational directions (majority vote) decides inside and outside.

* Boundary layers: each core-interface polygon is extruded to its closest surface point (`T = |S(P) - P|`), sharing the core's
  inner nodes, so the interface is conforming (no non-conformal join). Layer heights (wall first, rescaled to sum to `T`):
  uniform `T/N`; aspect ratio `h1 = s/a`, growth from `sum h1 g^i = T` by bisection; last ratio `h_N = r s`,
  `T/h_N = (1 - q^N)/(1 - q)`, `q = 1/g`. Layer cells form cell zone `layers`.
* Sphere (r = 0.5) in [-2,2]^3, Lmax 3: 12656 cells (hex fraction 0.889), non-orthogonality 77.4 degrees (limit 70, known miss),
  skewness 0.61, aspect 11.4; volume error 4.2e-3 (Lmax 3), 1.2e-3 (Lmax 4), order 1.84.
* Cavity on a generated mesh matches Ghia within 0.008 (limit 0.03). Not attempted: flat-plate y+/Cf. Not run: sphere drag.

## Adaptation criteria, conforming refinement and polyhedral dual (F-102, ADRs 0054 and 0242)

`rcfd_mesh::adapt` is used from a case file by the optional table `[mesh.adapt]`, for steady laminar runs on a uniform box mesh,
the generator's or a file of `build_mesh` that records its lattice (F-342, ADR 0262; F-1095, ADR 1364; the keys and limits are in [the case schema](case-schema.md), "Solution-adaptive steady runs"). The polyhedral
dual below is library only. `AmrMesh` is a forest of octrees (quadtrees along an unrefined axis)
over a tensor box with arbitrary monotone base coordinates; children are exact halves on a finest-level integer lattice. A face
next to finer leaves is replaced by the finer leaves' faces and every face loop includes all existing lattice vertices on its
edges, so cells are hanging-node polyhedra, every cell is closed and every face is shared by two cells for any level
distribution. The 2:1 face balance is optional and measured with `max_face_level_jump`.

* Criteria on a cell field: `gradient_indicator` (least-squares gradient magnitude, optionally scaled by cell length),
  `hessian_indicator` (Frobenius norm of the least-squares Hessian), `zz_indicator` (`eta = |g* - g| sqrt(V)`, `g*` the
  volume-weighted patch mean of the gradient), `region_indicator` (box, sphere, slab, distance to a `SurfaceIndex`).
* `MarkSpec` turns an indicator into `Coarsen/Keep/Refine` with a dead band (`coarsen_below < refine_above`, the hysteresis) and
  min/max level limits; `combine_marks` takes the finest request. A parent merges only when all children are leaves marked
  Coarsen (and, with balance, no neighbour ends more than one level finer).
* `AmrMesh::adapt(&marks, balance)` returns the new mesh, a `Transfer` and an `AdaptReport`. `transfer_field` supports `Injection`
  (conservative) and `Linear` (least-squares gradient reconstruction in the parent; exact for linear fields, conservative);
  coarsening is the volume-weighted mean. Measured: linear-field transfer error 6.7e-16; face level jump <= 1 with balance.
* Solve test (`rcfd-fv/tests/amr_solve.rs`): manufactured tanh-front diffusion problem. Adapted beats the coarse mesh with fewer
  cells than the fine mesh, but the registered "adapted within 3x of the uniform fine error" missed (3.71, ignored
  `a4_adapted_vs_fine_known_miss`); a wider-band set-up registered afterwards passes (`a4b`). The acceptance, "adapted
  cavity matches fine uniform", was met later on the Re 100 cavity (ADR 0242): 2799 adapted cells against 9216 uniform ones.
* `rcfd_mesh::polydual::tet_to_polydual` builds one polyhedron per tet vertex (edge rings through tet centroids, boundary rings
  closed through boundary-triangle centroids and edge midpoints, boundary quads carry the triangle tag). Volume agrees with the
  tet mesh to about 1e-15 and patch areas are exact (Kuhn box 80 cells up to 16 faces, tetrahedralised icosphere 163 cells).
  Merge-based conversion and precoarsening for multigrid are NOT done. Target cell count and edge-length weighting came with
  F-343 (ADR 0247), directional refinement with F-348 (below).
* Solver use: the adapted mesh is a general polyhedral `Mesh`, so FV solves run on it; non-orthogonal correction needs deferred
  iterations (ADR 0054 addendum 1).

## Directional refinement: a lattice with per-axis levels (F-348, ADR 0267)

`rcfd_mesh::adapt::aniso::AnisoMesh` is a second lattice type beside `AmrMesh` (which is unchanged): a leaf `AxisLeaf` has one
refinement level per axis, so a cell can be split along x only, y only, or any set of axes (`AxisMark::refine(axes)`). Library
only, with no case key.

* Faces: the face between two leaves is the intersection of their sides. With different levels along the two tangential axes
  that rectangle can be a proper part of both sides (four faces around a point that is a corner of no leaf); the vertex set is
  the corners of all leaves and of all face rectangles, and every loop contains all vertices on its edges, so every cell is
  closed for any tiling by dyadic boxes. On isotropic states `AnisoMesh::to_mesh` returns the mesh of `AmrMesh::to_mesh` bit for
  bit (`AnisoMesh::from_amr` converts).
* Balance (optional): face neighbours differ by at most one level along every refined axis, normal and tangential; a side then
  carries at most 2 faces in a slab and 4 in 3-D. `max_axis_level_jump` measures it per axis.
* `AnisoMesh::adapt(&marks, balance)` returns the `Transfer` of `AmrMesh`, so `transfer_field` moves fields unchanged
  (conservative; exact for linear fields with `Linear`). Coarsening merges a leaf with its buddy along one axis per call. In a
  slab repeated coarsening returns to the base; with three refined axes pair merges can leave a five-box tiling of a cell that
  they cannot merge further (a valid mesh, ADR 0267 amendment 1).
* Box merge (F-439, ADR 0341, opt-in): `AnisoMesh::adapt_with(&marks, balance, Coarsening::Box)` merges, for each cell marked
  `coarsen` along axes `C`, the smallest dyadic ancestor box (levels lowered only along `C`) that is exactly tiled by leaves
  of the mesh, every one of them marked along each axis on which it is coarsened (and, with balance, kept within one level of
  its face neighbours). The base cell is always an admissible ancestor under all-axes marks, so every call merges something
  and repeated all-axes coarsening without balance returns any tiling (the five-box one included) to the base, with
  `sum V q` conserved and linear fields kept exact. Measured: 26 states on two 3-D lattices back to the base in at most 6
  calls; with balance the return is not derived (one recorded run reached the base). `adapt` (`Coarsening::Pair`) is unchanged.
* Criterion (`rcfd_fv::adaptive`): `axis_variations` gives `E_a = |dU/dx_a| h_a` per axis; `directional_axes` splits the axes
  with `E_a >= theta max_b E_b` (`theta = 1/2` keeps the per-axis variations within a factor two);
  `directional_target_marks` ranks cells by the edge-length-weighted indicator and counts `2^|S| - 1` new cells per split;
  `run_adaptive_simple_directional` and `run_adaptive_simple_directional_target` are the adaptive SIMPLE loop on this lattice.
* Measured on the suction layer of ADR 0247 (`R = 80`, 16 x 16 base): the directional run with 1547 cells has error 0.00298;
  the isotropic adapted mesh has 0.01159 with 3841 cells; a directional run held at the isotropic run's finest size reaches
  0.01158 with 960 cells. With the axis choice inverted the error is 1.18.
* Coarsening in the loop (F-441, ADR 0343, opt-in): `run_adaptive_simple_directional_coarsen_target(.., phi)` marks a cell to
  coarsen along axis `a` when `E_a < phi max_b E_b` and its level along `a` is above 0 (`directional_coarsen_marks`); each
  cycle first box-merges (`Coarsening::Box`) and then refines on the coarsened lattice towards the scheduled count
  (`directional_coarsen_refine_step`, the merged cells ranked by the volume-weighted mean of their children's gradients). A
  merged cell takes the volume-weighted mean of the values it replaces. `phi <= theta / 4` (`1/8` with `theta = 1/2`) is
  required: a just-split axis is then not coarsened back and an axis merged by one or two levels is not split again, for an
  unchanged gradient. `phi = 0` gives the loop without coarsening bit for bit. Measured on the suction layer (6 cycles, target
  1280): 1292 cells, error 0.0029776, 413 leaves split along x, against 1283 cells, 0.0029752 and 494 without coarsening at
  the same target (and 704 for the 1547-cell run); 62 merges, all in the last three cycles, no alternation. Marking every cell
  to coarsen along every axis gives 0.48.

## Turbomachinery post-processing (F-123, ADR 0054, status partial)

`rcfd_post::turbo` is library only and works in a cylindrical frame `TurboAxis` (origin, axis, theta reference). Its checks are
geometric and algebraic (closed forms to 1e-13 to 1e-14; cylinder area error 8.8e-5 at 48 and 2.1e-5 at 96 sectors). NO
turbomachinery flow solution was computed, and nothing was compared with published pump or compressor data, so the roadmap
acceptance (public case, literature values) is not met. The registered plane-area expectation missed (ignored
`t2_plane_area_polygon_known_miss`, corrected test compares with the circular annulus).

* `span_surface` / `span_surface_cylinder`: marching-tet cut of `r - R_s(z)`, then every vertex moved radially to the exact radius;
  `SpanFamily::Curves` revolves `R_h + s (R_t - R_h)` (hub and shroud need strictly increasing z, so radial impellers are not
  supported and give an error). `streamwise_surface`: revolved hub-to-shroud segment (plane, cone or cylinder) clipped between hub and
  shroud and snapped in the meridional plane; normals point downstream. `reconstruct_360` rotates a passage surface.
* Averages: `circumferential_mean` (arithmetic mean over equispaced angles of a pitch or the circle; aliases a harmonic when the
  sample count divides it), `StationGrid::average` (Simpson in span times `r dl`): area-weighted `sum f A / sum A` and
  mass-flow-weighted `sum rho(u.n) f A / sum rho(u.n) A`; zero net mass flow is an error.
* Performance: pump head `dp0/(rho g)` and `eta = rho g H Q/(T omega)`, compressor `PR`, `tau`, `eta_is = (PR^k-1)/(tau-1)`,
  `eta_p = k ln PR/ln tau`, head and flow coefficients, `torque_on_fluid` from `wall_force_and_moment`, `PerformanceReport` CSV
  (17 digits) and escaped HTML.

## Exact annular sector (`gen::annulus_3d_sector`, ADR 0116)

This generator takes the hexahedra of `annulus_3d` over `n_theta` chords of `angle / n_theta`, opened at theta = 0 and
theta = angle, with the rotationally cyclic pair `theta_min` / `theta_max`. It has no blade, so it does not open MRF on the fan
passage. Every face is planar, so volume and areas equal the polygonal closed forms and an MRF zone with cyclic seams is exact
per cell; see the ADR 0116 addendum for the measured values. Case tree: `mesh.generator = "annulus_3d_sector"` with
`mesh.sector_angle` (docs/case-schema.md).

## Axial-fan blade geometry and periodic-sector hex mesh (F-133 partial, ADR 0065)

This generator builds a lower-fidelity mesh of one blade passage. It is NOT validated for accurate fan performance prediction:
nothing was compared with a published fan, and the registered quality gates are missed (below). The code is `rcfd_mesh::fan`
(geometry) and `rcfd_mesh::fan_mesh` (mesh); the case hook is `mesh.generator = "axial_fan_sector"` (docs/case-schema.md).

**Parameters** (`AxialFan`, validated by `validate()` which returns every problem as `FanError { path, message }`, for example
`stations[1].chord`): blade count `n_blades`, `r_hub`, `r_tip`, `tip_clearance` (shroud radius `r_tip + tip_clearance`),
`axial_extent`, `z_le_root`, a section family and a table of radial stations (first at `r_hub`, last at `r_tip`, linear
interpolation) with `chord`, `stagger`, `camber`, `camber_pos`, `thickness`, `sweep` (axial shift of the leading edge) and `lean`
(tangential shift of the leading edge). Sections lie on cylinders and are described in the unrolled plane (z, s = r theta). The
chord frame is `e_c = (cos g, -sin g)`, `e_v = (-sin g, -cos g)`, and `v > 0` is the suction side (smaller theta). Positive
stagger turns the trailing edge toward -theta. Rotation is about +z and the rotor turns toward +theta.

**Section families.** NACA 4-digit with the closed-trailing-edge coefficient (`yt = 5 t (0.2969 sqrt x - 0.1260 x - 0.3516 x^2 +
0.2843 x^3 - 0.1036 x^4)`, camber `yc = m/p^2 (2 p x - x^2)` before and `m/(1-p)^2 ((1-2p) + 2 p x - x^2)` after the maximum-camber
point, the thickness added along the camber normal); and a double circular arc (camber arc of radius `R = (1/4 + m^2)/(2 m)`,
thickness arc of radius `Rt = (1/4 + h^2)/(2 h)`, `h = t/2`, same normal offset). The section area is
`int 2 yt sqrt(1 + yc'^2) dx` (the curvature terms of the normal offset cancel) and the blade volume `int A(r) dr` exactly
(`dV = dr ds dz` on cylinders).

**Blade surface** (`AxialFan::blade_surface(n_chord, n_span)`): closed, oriented triangulation; checks `check_watertight` (every
directed edge once and its reverse once, Euler characteristic 2). Measured (ADR 0065 addendum): area and volume converge with order
1.96 and 2.00 (80/24 to 320/96 points: volume error 7.3e-4, 1.8e-4, 4.6e-5; area 6.4e-5, 1.6e-5, 4.2e-6).

**Mesh** (`build_sector_mesh(fan, spec)`): one structured hex index space (i axial, j pitchwise, k radial), an H-grid with a slit.
Each radial layer is a 2-D grid in (z, s). The lower seam follows the camber line inside the chord range and is axial outside.
The upper seam is the lower seam translated by the pitch `2 pi r / N` (so it is the lower seam rotated by exactly `2 pi / N`,
matched to round-off, 1.1e-16 m measured). Axial planes at chord fractions `trunc_le` and `trunc_te` cut the blade, so its
leading and trailing faces are flat and blunt (the mesh is for a thin blade with blunt edges, not a sharp-edge or rounded-edge
resolution). Cells inside the footprint are deleted; the blade patch is the set of faces next to deleted cells. The patches are
`inlet`, `outlet`, `hub`, `shroud`, `blade` (both sides, both end faces, tip cap) and the rotational pair `seam_lo`, `seam_hi`
(`set_periodic_rotation(seam_lo, seam_hi, 0, +z, 2 pi / N)`); cell zone `rotor` = all cells. The tip gap is `n_gap` radial layers
without a slit. Section sheets must be monotone in z (located error otherwise) and the blade must fit between its seams.

**Boundary-layer stack.** `n_bl` cells of exact geometric growth `h1 g^m` on the hub, the shroud, the tip cap, both end faces and
both blade sides; the first cell height is given or from a target y+: `h1 = 2 y+ nu / u_tau`, `u_tau = U sqrt(Cf / 2)`,
`Cf = 0.0576 Re_c^(-1/5)` (a flat-plate estimate at the mid-span chord). On the blade sides the offset in the unrolled plane is
`h1 / cos(alpha)` so that the wall-normal distance there equals `h1`; the 3-D normal differs by the twist and lean rates. Measured
first-cell and growth deviation: 4.5e-13 relative (y+ 30 set-up) and 9.9e-12 (y+ 1 set-up, limited by the f64 coordinate
resolution, a spacing of 7.3e-6 at coordinates of 0.3).

**Quality (registered gates are missed).** Maximum values for the two set-ups:

| Set-up | Cells | Non-orthogonality | Skewness | Aspect ratio |
|---|---|---|---|---|
| A (y+ 30) | 138 192 | 73.4 deg (gate 70) | 7.57 (gate 2.0) | 810 (gate 300) |
| B (y+ 1) | 239 472 | 89.8 deg | 66 | 19 123 (gate 3000) |

Set-up A also has mean non-orthogonality 12.5, 99th percentile 47.1, 2 707 faces above 50 deg and 23 above 60.

The worst cells of set-up A are the first columns directly downstream of the trailing plane, in the band behind the blunt
trailing face at mid-span (aspect 810, skewness 7.6, non-orthogonality 73 deg). The band is only the trailing-face thickness
high there while the axial spacing is the boundary-layer first cell, and the axial columns are sheared by about the stagger
angle against the blade seams. The cause was located by cell index; a topology that turns the grid lines with the blade (O-grid
or C-grid) is the likely remedy and was not attempted.

With a single cell across the blunt edge faces (`n_mid = 1`) set-up A reaches 68.3 deg and skewness 0.75 (both inside the gates)
and aspect ratio 405 (gate 300 missed); more cells across the blunt faces make the shear worse. Two generator fixes (smoothing of
the pitchwise line displacement, opening of the band toward the inlet and outlet) reduced aspect from 2 562 and
non-orthogonality from 88 deg but not below the gates.

**Capped span cells (`mesh.fan.span_grading = "capped"`, [ADR 1365](adr/1365-f1266-registration-capped-span-cells-of-the-h-slit-fan-passage.md)).**
The skewness has one cause: the two span cells at mid-span are 37 mm long, and the centre of a band cell whose height `h`
changes along the span lies `L^2 h' / (12 h)` off its middle, 0.56 mm for cells that are 0.058 mm apart. The key caps the span
cells between the wall layers at 1.5 times their mean (14.8 mm here), as the C-grid does. The first ratio beside the wall
layers rises from 1.60 to 2.25; cell count, wall layers and smallest cell stay. It does not lower the angle that a strongly
staggered blade gives an h_slit mesh: a 120 mm fan with 40 to 78 degrees of stagger stays near 80 degrees.

**A hub that ends, and a diffuser (`mesh.fan.rear_z`, [ADR 1563](adr/1563-f880-registration-fan01-with-the-hub-end-and-the-diffuser-of-the-rig.md)).**
Behind any passage of this generator, `h_slit` or `c_grid`, the faces of the outlet are drawn on along the axis with the casing
through given points; behind the hub a block of `n_shaft` layers goes down to the shaft. The nodes and cells of the passage stay
as they are. The hub is closed by a flat wall `hub_end`; a shaft is needed, since the block has no cells on the axis.
FAN-01 with the rear of its rig and `offset_seam_settled` has 128 424 cells, 58.0 degrees, skewness 1.75 and aspect ratio 121, the
first mesh of that fan within all three gates. Beside a thin shaft the skewness grows with the square of the radial cell length
over the radius: with twice the cells across the passage it needs more `n_shaft`. **An outlet in the wake of the hub is a weak
place**: on that mesh the flow settled only with `solver.simplec_boundary_compensation = true`, and 11 % of it came back through the
outlet; with 0.3 m of pipe behind (without that key) the pressure rise read at the same place was 29 Pa higher.

**Solver use.** `FvGeometry::new` accepts the sector (the existing rotational periodicity). The absolute-formulation `mrf`
source is refused on it (the blade and seam faces are not surfaces of revolution; located diagnostic on `sources.<name>.zone`),
so smoke solves use the relative-frame `rotating_frame` source (cases/axial_fan_sector). Measured: an empty passage with walls
moving at the inflow reproduces uniform flow to 1.2e-12 of the speed; mass over all patches is conserved to 1e-14 in the rotating
passage, but the mass flows of the two seam patches do not cancel exactly (relative 3.5e-6 to 2.7e-5), so `m_in + m_out` alone
shows 2e-6 to 7e-5 of `m_in`.

## Axial-fan C-grid passage mesh (ADR 0068)

`rcfd_mesh::fan_cgrid::build_cgrid_mesh(fan, spec)` builds this mesh; the case hook is `mesh.fan.topology = "c_grid"`
(docs/case-schema.md). The default `h_slit` topology of ADR 0065 is kept. Each radial layer has three blocks in the unrolled
(z, s = r theta) plane:

* a C block around the blade and its wake (the wake cut is a set of shared interior nodes);
* an F block from the inlet to the front edge;
* a core block inside the blade (used only in the tip gap; the leading and trailing columns collapse, the trailing-edge wedge
  is one polyhedral cell per layer).

The blade keeps its true edges. Boundary-layer stacks are exact: `n_bl` cells of `h1 g^q` along the central-difference wall
normal; beyond the stack, pursuit lines run to targets on the seams and the front edge. The upper seam is the lower seam shifted
by the pitch with an identical node list, so the pair is rotated by exactly 2 pi / N.

Measured (ADR 0068 addendum has the full list). Periodicity: node rotation mismatch 1.1e-16 m,
area vectors |S_hi + R S_lo| / |S_lo| 3.9e-13, closure 8e-16, stacks 3.2e-13 (A') and 1.7e-11 (B', limit 4.9e-11). Quality:

| Set-up | Cells | Non-orthogonality | Skewness | Aspect |
|---|---|---|---|---|
| A' (y+ 30) | 134 766 | 81.6 deg (gate 70, missed) | 0.86 (gate 2.0, met) | 177 (gate 300, met) |
| B' (y+ 1) | 593 250 | 83.7 deg (missed) | 4.85 (gate 2.0, missed) | 2651 (gate 3000, met) |

The small case mesh (11 536 cells) has 79.7 deg.

**Limits of the generator.** It is not robust against changes of the controls: of 144 combinations of `n_chord`, `n_nose`,
`n_side` scanned (unregistered), 44 built. The others fold in the leading-edge fan (located error on `front_gap`) or tangle in a
way the fold check does not see (located by the mesh validation). The registered refinement studies (envelope and blade volume,
blade area) could not be run for that reason. The causes of the misses were isolated in ADR 0072 (next paragraph): the facet
sagitta guess of wave 33A was falsified (the worst B' skewness sits on the thin wake-stack cut faces in every layer).
Not validated for fan performance prediction.

**Smoothed construction (ADR 0072, `mesh.fan.c_grid_construction = "smoothed"`, `CGridOptions { radial_remap, smoothing }`).**
ADR 0072 G1-G5 attribute the 33A misses. The A'/S non-orthogonality maximum is in-plane, in the oblique leading-edge fan (92 % of
the A' faces above 70 deg). The B' maximum and skewness are 3-D. Thin layers whose in-plane grid rotates between layers become
wedges (relative thickness variation `(d theta/dr) L`). Thin blade-stack cells spanning thick radial layers have wall faces
warped by about `L (d phi/dr) Delta r`, comparable to the y+ = 1 first height (a floor of flat-faced hexes on a twisted blade at
those counts).

The smoothed construction relaxes each layer with Winslow's equations (control functions from the algebraic grid, exact near the
stacks; periodic free seams; front edge interior; stacks held exactly), takes the far grid of the thin end-wall layers from a
remapped radius, extrudes the tip gap radially, and falls back through a fixed chain of weaker settings if anything folds
(`CGridMesh::construction_step` records the step; A' and B' were built by the full smoothing, step 0). Measured once on the
registered set-ups:

* A': 61.4 deg, skewness 0.86, aspect 395 (gate 300 MISSED: cells at the irregular seam corner in the end-wall layers).
* B': 78.2 deg, skewness 7.1, aspect 8532 (all three MISSED, predicted).
* Envelope volume order 2.0 and blade volume / area orders 3.1 / 1.7 are now measurable.
* 107 of 117 scan combinations build (33A: 38), but many built meshes are poor (median 74.5 deg).

The default stays the 33A construction.

**Taking the angle below 70 degrees, and where that ends ([ADR 1367](adr/1367-f1267-registration-c-grid-fan-passage-angle-and-its-lower-bound.md)).**
On the default passage and the shipped example the faces above 70 degrees are all in the fan of lines from the nose to the front
edge, which is 0.3 chords ahead of the blade and a whole pitch wide; `smoothed` relaxes them (79.6 to 56.7 and 79.7 to 53.8
degrees, skewness below 1), at the price of a larger aspect ratio (177 to 436 and 77 to 129). On a strongly staggered blade there
is a lower bound: the seams match node by node, so a walk along the grid lines from one blade to the next ends one pitch further
round without moving downstream, and some face on the way has at least the stagger as its angle when the seams follow the blade. A
120 mm fan with 70 to 78 degrees of stagger therefore cannot get below 70 on this topology, whatever the cell count; it needs
seams that match with an offset, the construction below.

**Offset seams for a strongly staggered fan (F-1300, [ADR 1368](adr/1368-f1300-registration-fan-passage-seams-that-match-with-an-offset.md), `mesh.fan.c_grid_construction = "offset_seam"`).**
Suction node `u_s + x` meets pressure node `u_p + x` on the seam, with `u_p = n_nose` and `u_s` taken from pitch and stagger. A walk
from blade to blade then also moves along the blade, by the offset `D`, and must lean by `atan(|P sin g - D| / (P cos g))` only,
less the turning of the lines it crosses (`P` the pitch, `g` the stagger). The lines behind the trailing edge form a strip of
`n_down / 2` cells that ends in a cap inside the domain; an outlet block of the other half takes the offset up. Every seam node
still has one exact rotation image, so the solver sees an ordinary periodic pair. The nodes minimise a cell shape energy; the wall
stacks `h1 g^q` are exact. Things to know:

* It is for blades with a large positive stagger, such as a 120 mm fan. On the default passage take `smoothed`. A blade on which
  the offset cannot bring the lean below 70 degrees, or on which none is needed, is refused with the number.
* The result depends on the counts (F-1319, [ADR 1417](adr/1417-f1319-registration-counts-for-the-offset-seam-fan-passage.md)). Start
  from `n_up` 14, `n_chord` 40, `n_down` 20, `n_side` 14, `n_nose` 4, `n_core` 2, `n_span` 30, `n_gap` 12, `n_bl` 4 with a first
  cell of 5e-5 m. For a coarser or finer mesh multiply all counts by one factor and divide the first cell by it. At 21 factors from
  0.70 to 1.20, both 120 mm fans of the library stay below 70 degrees, with one exception: at 0.88 `n_side` rounds down to 12
  and `ComputerFan::default()` has 70.2; with 13 it has 66.3. So round `n_side` up. At 1.3 times that fan is at 70.2 again.
* What breaks the limits is one count that is too small beside the others: `n_side` 12 or `n_down` 12 with `n_chord` 40.
* For a mesh study take these three; each is 1.41 times as fine as the one before, and both fans stay below 70 degrees and a
  skewness of 4 on all of them:

  | `n_up` | `n_chord` | `n_down` | `n_side` | `n_nose` | `n_core` | `n_span` | `n_gap` | `n_bl` | first cell |
  |---|---|---|---|---|---|---|---|---|---|
  | 10 | 21 | 14 | 10 | 3 | 1 | 21 | 8 | 3 | 7.07e-5 m |
  | 14 | 30 | 20 | 14 | 4 | 2 | 30 | 12 | 4 | 5e-5 m |
  | 20 | 42 | 28 | 20 | 6 | 3 | 42 | 17 | 6 | 3.54e-5 m |

* Another blade needs its own look: run `rcfd check-mesh` on yours.
* `rcfd check-mesh` measures internal and boundary faces, not the angle across a periodic pair. That holds for every periodic mesh.
* One offset serves the whole span: it is too long at the hub and too short at the tip.
* The largest angle grows as the mesh is refined. For a new study take `offset_seam_settled`, below.
* `offset_seam` can give another largest angle on another operating system: a layer whose cells
  have only just come unfolded may be left as it is, and that hangs on the last digit. The coarsest mesh of the table above has
  62.8 degrees on Windows and 68.1 on Linux on the default fan.

**Offset seams for refinement (F-1347, [ADR 1422](adr/1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md), `mesh.fan.c_grid_construction = "offset_seam_refinable"`).**
The same topology, seam and wall stacks as `offset_seam`, with four changes: the free rows are graded where the nodes are placed
instead of being divided again afterwards; cells near the upstream end of the seam, where six cells meet at a point, weigh more in
the energy; the offset never overshoots a square crossing; the layers are placed from the tip to the hub. Both 120 mm fans have 52
to 57 degrees and a skewness below 3 on these meshes, from 43539 to 1165069 cells:

| `n_up` | `n_chord` | `n_down` | `n_side` | `n_nose` | `n_core` | `n_span` | `n_gap` | `n_bl` | growth | first cell |
|---|---|---|---|---|---|---|---|---|---|---|
| 11 | 30 | 16 | 11 | 3 | 2 | 23 | 9 | 3 | 1.2752 | 6.67e-5 m |
| 15 | 42 | 22 | 15 | 4 | 2 | 32 | 13 | 4 | 1.1876 | 4.71e-5 m |
| 21 | 60 | 30 | 21 | 6 | 3 | 45 | 18 | 6 | 1.1292 | 3.33e-5 m |
| 30 | 85 | 42 | 30 | 8 | 4 | 64 | 25 | 8 | 1.0897 | 2.36e-5 m |

Each is 1.41 times as fine as the one before. The growth falls with the refinement, `1.2^(1/l)` for the counts of F-1300 times `l`,
so that the wall stack keeps its height. With a constant growth it becomes higher on finer meshes, and above about twice those
counts it folds at the trailing edge of the default fan's hub and is refused.

**The same mesh on every system (F-1375, [ADR 1466](adr/1466-f1375-registration-an-offset-seam-mesh-and-the-last-digit.md), `mesh.fan.c_grid_construction = "offset_seam_settled"`).**
The nodes of `offset_seam` and `offset_seam_refinable` hang on the last digit of the inputs, and so on the operating system. The
iteration that places them turns a rounding error into a visible distance and stops before it has forgotten it. Between Windows and
Linux a node moves by 6e-5 to 3e-2 of the size of the mesh. `offset_seam_settled` is `offset_seam_refinable` with another last step,
Newton's method, which ends at the same minimum whichever way it came. On five fans with 26645 to 121572 cells the two systems then
agree to 2e-15 of the size, the largest angle is that of `offset_seam_refinable` to 0.02 degrees, and making the
mesh takes about 60 percent of the time. Counts and quality are those of the table above.

**Many cells across the passage (F-1430, [ADR 1549](adr/1549-f1430-registration-opening-a-folded-layer-of-the-settled-offset-seam.md)).**
`offset_seam_settled` builds fine meshes with a large `n_side`, which the default 120 mm fan needs across its passage
([fan-flow.md](fan-flow.md)). The iteration that unfolds a layer gets stuck on them; the layer then starts again from one with fewer
rows, whose rows are cut. With `n_up` 20, `n_chord` 42, `n_down` 28, `n_nose` 6, `n_core` 3, `n_span` 42, `n_gap` 17, `n_bl` 6, a first cell of
3.54e-5 m and a growth of 1.1376, the default fan has 57.2 degrees and a skewness of 2.1 at `n_side` 56 (514936 cells) and 59.2 degrees and 2.8 at
`n_side` 79 (704916 cells). Building takes two to four minutes on a hosted runner. `offset_seam` and
`offset_seam_refinable` still refuse such counts. No flow was run on these meshes for this.

**Take `offset_seam_settled` for every new fan study with offset seams.** Keep `offset_seam` and `offset_seam_refinable` to repeat a
result that was recorded with them. The flow on it was tested once ([ADR 1470](adr/1470-f1379-registration-the-settled-offset-seam-mesh-in-a-flow.md)):
the small 120 mm fan at its design point on 41108 cells, with `upwind` and with `tvd_minmod`. Against `offset_seam_refinable` the
torque differs by less than 0.01 percent, the total rise by 0.02 percent and the static rise by 0.008 Pa, far below the error of
the mesh itself, and the runs settle after the same number of iterations. Between Windows and Linux torque and pressure rise
differ by at most 6e-6, against 1e-4 on `offset_seam_refinable`. Other fans and finer meshes were not run.

**Camber-seam construction (ADR 0079, `mesh.fan.c_grid_construction = "camber_seam"`, `CGridOptions::camber_seam_construction()`).**
This construction is for blades that straight seams cannot hold. At the FAN-01 hub (chord 99 mm, stagger 44 deg, pitch 87 mm) the
blade spans 68 mm of the pitch and its wake drifts another 18 mm, so `pursuit` and `smoothed` refuse it (`mesh.fan.n_down`). The
construction has four parts:

* The seams follow the passage centre line (camber line inside the chord, the wake curve downstream, the leading-edge camber
  slope turning axial over a third of the front gap upstream) at half a pitch on either side.
* The tip-gap first height is `min(h1, L_gap / (2 S + (n_gap - 2 n_bl) g^n_bl))` (the y+ = 30 height left 4-micrometre middle
  cells in the 2.5 mm FAN-01 gap).
* A radial filter (two Jacobi passes towards the linear interpolation in r, far nodes only) removes the layer-to-layer jumps of
  the independently smoothed far grids.
* Two last fallback steps start the smoothing from a Laplace-smoothed grid.

FAN-01 on the ADR 0075 counts (11 536 cells) builds, closes (7.9e-16), is periodic to 1.8e-13, has exact stacks and wall nodes,
and is accepted by `FvGeometry::new`, `check_mesh` and the rules (one warning). It still gives 83.3 deg / skewness 3.98 /
aspect 227 against the 70 / 2.0 / 300 target, and a laminar smoke solve at the design point grows its continuity residual (finite,
no failure).

The construction is not robust at the FAN-01 tip (stagger 70 deg): of the registered scan, 20 of 39 in-range FAN-01 combinations
build (none meets the target), against 35 of 38 for test blade B (28 meet it). The C lines meet a blade-parallel seam at about
`90 - stagger` deg whatever the target rule (the periodic pair is an index-matched s-translation). Blade B with this
construction: A' 66.2 deg / 0.89 / 394, B' 80.9 / 8.9 / 8805 (smoothed: 61.4 / 0.86 / 395 and 78.2 / 7.1 / 8532).

ADR 0079 also isolated the B' mechanisms of `smoothed` (the trailing-edge lean against an in-plane stack, the smoother compressing
the first outer row at the nose, the wake first-height wedge, the corner stretch); four single-factor fixes each removed their
own defect but moved another maximum, and were rejected by the registered rule.

**Construction H (ADR 0083, `mesh.fan.c_grid_construction = "camber_seam_h"`, `CGridOptions::camber_seam_h_construction()`).**
This is `camber_seam` plus two changes accepted by a registered one-at-a-time rule:

* A second local untangling after the smoothing of each layer (moves nodes only around folded quads, so FAN-01-C, S, A' and B'
  are unchanged; two more FAN-01 control combinations build).
* Wall stacks built along the lean (`lean_stack`: in-plane offsets divided by the cosine of the angle between the in-plane and
  the 3-D wall normal, faded to 1 along the first quarter of the wake; B' blade-stack skewness 2.06 -> 1.10, no other maximum
  moved by more than 1 %).

A post-smoothing blend of the nose rows back to the algebraic grid was rejected (set-up S tangled), and so was a narrower checked
range (its registered scan still failed one FAN-01 combination); H checks the range of `camber_seam`.

Measured once: FAN-01-C 83.26 deg / 3.98 / 227 (target 70 / 2.0 / 300 MISSED: the corner line reaches the lower seam corner
7.6 deg from the front edge at the tip, and no corner rule tried kept the tip layers unfolded). `FvGeometry::new`, `check_mesh`
and the rules accept it. The laminar smoke solve oscillates without converging (continuity 7.96e-4 at iteration 10, up to 7.46e-3
over 200-300). ADR 0083 located that oscillation: it sits away from the poor faces (an F-block cell above the hub stack and a
mid-span wake cell), persists at a tenth of the Reynolds number, and does not occur on the x0.75, x1.25 and x1.5 count sets. Of
the ADR 0079 scan, 22 of 39 in-range FAN-01 combinations build (G: 20; one of the two gained meshes is above the 85 deg error
threshold of `check_mesh`). A' 66.2 / 0.89 / 394 and B' 80.9 / 8.9 / 8805 with the H mesh options (gates still MISSED).

**The last digit and the fallback chain (F-1348, [ADR 1424](adr/1424-f1348-registration-the-fallback-chain-and-the-last-digit.md)).**
`pursuit`, `smoothed`, `camber_seam` and `camber_seam_h` give the same largest angle when the last digit of the staggers changes, as
another operating system may change it: on 40 set-ups with six blades and up to 40 000 cells no mesh took another link of the
chain, and the angle moved by less than 1e-7 degrees. The exception is a stagger at which the chain switches from one link to the
next, or from a mesh to a refusal. There the last digit decides, in a band that reached 1e-10 of the stagger, and the angle jumps by
up to 13 degrees in the switches found. All of them were on meshes with more than 72 degrees, which `rcfd check-mesh` warns
about anyway. `offset_seam` is different: see its list above.

**Construction S (ADR 0692, library only: `CGridOptions::camber_seam_s_construction()`, no case value yet).** For strongly
staggered blades, where H folds (the reduced-order reference `ComputerFan::rom_reference()`, stagger 69.8 to 77.6 deg). H plus:

* `camber_front`: the front edge lies `front_gap` chords from the leading edge along the extended leading-edge camber line, the
  passage centre line runs straight along that line to the front edge and turns axial upstream of it. With H's axial front edge
  every target of a suction-side nose line lies on the pressure side of the extended camber line once
  `front_gap tan(stagger)` exceeds the corner offset, so those lines wrap around the leading edge at any `front_gap` or `n_nose`.
* `straight_lines`: beyond its stack each C line runs straight to its seam or front-edge target (no pursuit turn of up to
  `stagger` degrees), its first cell stretched so that the wall-normal height continues the stack growth.
* no radial filter: at a kink of the station distribution it moves the first free rows by more than their height.

On the reference at the ADR 0118 s4 specs S builds without a folded cell (12 841 cells, the algebraic step of the chain), periodic
to round-off, aspect 525.6, but 86.97 deg and skewness 7.43 against the registered 85 / 4.0 (MISSED): 36 faces above 85 deg, all
at the stack edge of the wake lines next to the trailing edge, where the coarse wake turns from the stagger to axial and the
first-cell stretch of `straight_lines` puts the first free rows of neighbouring wake lines at very different distances (a mutation
without the stretch gave 84.69 deg / 3.24; a follow-up registers it). h_slit on
the same blade gives 85.37 deg / 16.7 / 827. Inherent to the seam topology (a seam station and its image are reached from the
same chord station on both sides): a non-orthogonality floor of about the stagger, 77.6 deg at the reference tip. S also builds
the default `ComputerFan` (82.9 deg / 2.54 / 193, where H gives 87.9 deg), blade B (S counts) and FAN-01-C; H is unchanged.

**Construction S' (ADR 0696, library only: `CGridOptions::camber_seam_s_unstretched_construction()`).** S with
`unstretched_first_cell`: the first free cell of every straight line is the next stack height `h1 g^nb` along the segment, so the
first free row continues the stack's geometric series on every line (a check on the algebraic grid finds the ratio to the last
stack cell equal to the growth to 1e-9; under S it is off by up to 8 times). Cost: on the blade sides, where the segments run at
about `90 - stagger` from the wall, the wall-normal height of the first free cell drops to about `cos(stagger)` of the continued
stack. At the s4 specs: the reference 84.69 deg / 3.24 / 525.6 (within 85 / 4.0 / 1000); a second blade (the reference with
-1 deg stagger and +20 % chord per blade, outer stagger 76.6 deg) 84.22 deg / aspect 551.7 but skewness 4.011 against 4.0 (MISSED,
at a spanwise face of the lower wake stack between the two layers below the tip, the same face as the reference's 3.24 maximum).
A scan of `front_gap` 0.15 to 1.0 and `n_nose` 4 to 9 builds all 24 combinations of both blades fold-free and periodic; the quality
limits hold on 3 of 12 (reference) and 0 of 12 (second blade): non-orthogonality grows with `front_gap` (to 88.3 deg at 1.0).

**Construction S'' (ADR 0699, library only: `CGridOptions::camber_seam_s_wake_remap_construction()`).** S' with
`wake_stack_remap`: in the span layers that have a remapped grid (ADR 0072 W1), the nodes of every wake line, stack rows included,
move from the true section to the remapped grid with a weight that is 0 on the trailing-edge line and reaches 1 a quarter of the
way along the wake. Why: the wake cells near the outlet span about 19 deg of the cylinder, so their spanwise faces are curved strips.
Under S' the wake stacks of the thin end-wall layers followed each layer's own section and drifted pitchwise by about 0.4 times the
layer thickness. With four-node faces, those sheared strips got cell centres a fraction of a millimetre off, which against
centre distances of 5e-5 m gave the S' skewness of 3.24 / 4.01. With the remapped grid, the thin layers move by about 1e-6 m
per layer and the wake stack is almost a radial extrusion there. At the s4 specs: the reference 84.95 deg / 2.76 / 525.6, the
second blade 84.47 deg / 2.83 / 551.7, and the largest wake-stack spanwise skewness is 0.24 / 0.26. The non-orthogonality maximum
moved to the cell next to the trailing-edge line at the start of the weight ramp (layer 3), 0.05 deg below 85 on the reference.

**Construction S''' (ADR 0702, library only: `CGridOptions::camber_seam_s_wake_ramp_construction()`).** S'' with
`wake_ramp_from_spacing`: the weight of the wake-stack remap rises with a smooth step over a length `L` along the wake instead of
over a fixed count of wake lines. `L = 1.5 D / tan(1 deg)`, where `D` is the largest shift the remap makes to a wake-stack node in
the span layers. The smooth step's slope is at most 1.5, so the ramp turns an in-plane edge of a wake cell by at most 1 deg,
however short the cell. The ramp starts flat, so the shortest cell at the trailing edge gets a weight of about 0.003. S''
jumped by 0.5 across that cell. At the s4 specs `L` is 7.0e-3 m (reference) and 7.7e-3 m (second blade). The first wake cell's
face is back within 0.01 deg of S' (84.40 / 83.56 deg), the wake-stack spanwise skewness is 0.42 / 0.38, and the second blade's
maximum is 84.22 deg. The reference's maximum stays at 84.69 deg on a blade line the ramp does not touch (layer 3, line 45).

**Construction S'''' (ADR 0713, library only: `CGridOptions::camber_seam_s_free_rows_construction()`).** S''' with
`free_row_hub_ratio`: the free cells of every C line grow by one ratio in every layer, the ratio the line has in the hub layer,
and only the cap where the growth stops is solved per layer to fill the line. Why: the lines get longer from hub to tip (the
pitch grows with the radius), and with the per-layer distribution every free cell except the first changed size from one node
layer to the next. A thick span cell (9 mm at s4) whose cross-section grows by a different factor than its neighbour's has its
centroid displaced radially by up to `H (A1 - A0) / (6 (A0 + A1))`. Next to the stack that displacement (1.6e-4 m) matched the
in-plane distance of the two thin first cells, which put the S''' maximum of 84.69 deg on the face between the first and second
free cells at the thin-to-thick transition. With one ratio the near-wall rows are the same in every layer, and the length change
goes into the capped cells, the largest of the line. At the s4 specs: the reference 84.12 deg / 2.54 / 525.6, the second blade
83.89 deg / 2.72 / 551.7 (both within 84.5 / 4.0 / 1000). The face that was worst is 82.80 deg. The new maximum is on the faces
between the sixth and seventh free cells of two pressure-side lines in the tip-gap layers. The wake-stack spanwise skewness is unchanged (0.42 / 0.38). The scan builds 24 of 24.

## A bladed rotor head as a mesh file (`rcfd_mesh::rotor_head`, F-1082, ADR 1489)

`build_mesh` with the family `bladed_rotor_head` writes a mesh file of a rotor with flat plate blades and a hub inside a stationary ring, for a
case with `mesh.source = "file"`. No case key names the family. The passage mesher is the one of
[the axial fan](#axial-fan-blade-geometry-and-periodic-sector-hex-mesh-f-133-partial-adr-0065) up to the blade tip. Lengths are in m, angles in degrees.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `n_blades` | 3 | number of blades, 1 or more |
| `r_hub`, `r_tip` | 0.2, 1.0 | the hub, a cylinder over the whole length, and the blade tip |
| `r_interface`, `r_outer` | 1.3, 2.6 | the interface between the blocks, outside the tip, and the edge of the domain |
| `axial_extent`, `z_blade` | 3.0, 1.2 | the length of the domain from `z = 0`, and the plane of the mid-chord lines |
| `station_radius` | `[]` | radii of the tables from `r_hub` to `r_tip`; empty means these two |
| `chord`, `twist`, `thickness` | 0.3, 0, 0.03 | a number, or one value per station; the thickness from 0.0084 to 0.66 of the chord. Twist is measured from the axis, between -80 and 80; positive drives the rotor about `+z` in a stream along `+z` |
| `passage` | false | one blade passage (3 blades or more) in place of the full annulus |
| `n_up`, `n_chord`, `n_down` | 9, 8, 10 | axial cells before, along and behind the blade |
| `n_side`, `n_mid` | 8, 2 | cells around on each side of a blade, and across its thickness |
| `n_span`, `n_gap`, `n_outer` | 12, 5, 6 | radial cells to the tip, to the interface and to the edge |
| `n_theta_outer` | 0 | cells of the stationary block around one pitch; 0 means as many as the rotor block |
| `n_bl`, `growth`, `first_cell_height` | 2, 1.2, 0.02 | the wall layers at blade and hub |

The file has the cell zones `rotor` and `stator` and the patches `inflow`, `outflow`, `hub`, `blade`, `rotor_side`, `stator_side` and `outer`, for a passage also
`theta_min` and `theta_max`. `inflow`, `outflow` and the two seams hold the faces of both blocks. Nothing is joined in the file: the reply's `case_entries` are the
`mesh.interfaces` and `mesh.periodic_pairs` entries to give to `edit_case`. The rotor then turns by `[mesh.sliding]` with `interface = "rotor"`.

Refused at the parameter, with nothing written: a blade that is not closed (`MG005`, a thickness of 0), a tip at or beyond the interface, no blade, a passage of fewer than 3
blades, a mesh more than 85 degrees non-orthogonal. The angle grows with the twist: about 26 degrees without twist, 52 at a twist of 40 at the hub and 20 at the
tip, 66 at 60 and 20. Above the 70 of the warning `SV101` at the interface the join of the blocks refuses the mesh. Many blades need fewer or thinner wall layers at the hub, where the passage is narrow; read `quality` in the reply. The plates have no rounded edges and end in planes `z = const`; there is no nose and no hub end.

## The blades of a rotor head as a solid mesh (F-1083, ADR 1564)

`build_mesh` with the family `bladed_rotor_blade` takes the parameters of `bladed_rotor_head` above and writes the blades as a solid mesh: one `Hex8` element for
each cell the flow mesh leaves out, on the same nodes. Build both files from the same parameters and the set `wetted` lies on the patch `blade` node for node.

| Set | Kind | Holds |
| --- | --- | --- |
| `all` | element, node | everything |
| `blade_1`, `blade_2`, … | element | one blade each; a passage has `blade_1` alone |
| `root` | node, surface | the faces on the hub radius, for the constraint |
| `wetted` | node, surface | every other outer face: two sides, two ends and the tip |
| `tip` | node | the nodes at the tip radius |

A solid case takes the file with `mesh.source = "file"`. With two elements over the thickness, set `formulation = "incompatible"` in `[properties.<name>]`; the plain
`Hex8` is too stiff in bending. In a modal case of so thin a blade `residual_test = "backward"` converges where the default may not. More cells in the solid mean more
in the flow mesh too, or two meshes that no longer share their nodes. The refusals are those of the head, except the limit on the flow mesh's angles.

## A volume mesh from any closed surface (F-1497, ADR 1623)

`build_mesh` with the family `surface` fills a closed surface of the project with tetrahedra. The surface is an STL, OBJ or glTF file (`.stl`, `.obj`, `.gltf`,
`.glb`); each named region, an STL `solid` or an OBJ or glTF object, becomes the patch of its name. No shape is built in. The same call from the command line:

```
rcfd project build-mesh <dir> duct --family surface --param file=duct.stl --param unit=mm --param size=0.01
```

| Parameter | Meaning | Default |
| --- | --- | --- |
| `file` | the surface, a path in the project | required |
| `unit` | the length unit of the file (`m`, `mm`, `cm`, `in`, `ft`); surface files do not state it safely | required |
| `size` | the longest edge wanted, in metres | required |
| `size_min` | the shortest edge a curved part may ask for, in metres | `size / 10` |
| `curvature_angle` | the angle one edge may span on a curved part, in rad | 0.5 |
| `feature_angle` | edges sharper than this are kept, in degrees | 40 |
| `layers` | prism layers on named groups, see [below](#prism-layers-on-named-walls-f-1749-adr-1805) | none |

The surface must bound the fluid: for the flow around a body it holds the outer box and the body. Shells are turned by their place, outward or inward, and the
reply's `surface.turned` names those that were. A surface that is open, or not one sheet everywhere, is refused with the place, the extent and the region of each
fault; nothing is repaired without a word. Vertices are joined only where their coordinates are equal. Check `surface.bounds` in the reply: it shows a wrong unit.

The reply's `quality` has the largest angle between face normal and line of centres (a mesh above 85 degrees is refused), the share of the inner faces above 70 degrees,
the largest skewness and the smallest cell. Every patch is of kind wall in the file; the case gives the condition, such as `inlet` or `symmetry`. A region of
several faces can be split afterwards with `define_region`. With `verify` the mesh is built again from the surface, which must be the same file.

Edges that are long against a curve or a wall can make a surface that crosses itself, which has no inside. Such a surface is made again with smaller edges at those
places, up to 8 times (F-1676, ADR 1760). The reply then has `surface.refined` with the number of tries and the smallest edge asked for, which may be below
`size_min`. If there is still no mesh, the message names the place. A coarse mesh can still fit a curved part badly: compare its volume with `surface.volume`.

A ledge or a strip that is far narrower than `size` is named in `surface.narrow` with its place and region
([narrow places](shape-report.md#narrow-places-before-you-mesh)); `rcfd shape --size` finds it before any mesh is made.

Without `layers` there are no wall layers, and a turbulent wall flow on such a mesh is not to be trusted. There are no sizes inside the volume. The time grows with the square of
the number of triangles; the checked meshes have a few thousand cells.

### Prism layers on named walls (F-1749, ADR 1805)

**A run on a mesh with layers needs two settings,** since most of its cells are tetrahedra:

```toml
[solver]
linear_upwind_gradient = "point_neighbours"
velocity_correction = "face_flux"
```

Without the first, `convection = "linear_upwind"` may stop above the tolerance or run away
([what it does](case-schema.md#neighbours-of-the-linear-upwind-gradient-solverlinear_upwind_gradient-f-1570-adr-1670)). Without the second, the pressure
can swing from one iteration to the next at steep faces, as in a narrow groove, until the run fails. The program warns of that, and the converged solution is
the same with both. `surface.layers.narrowed` tells that layers are lower in a narrow place, where this is likely.

`layers` gives each group that you name a stack of its own; the other groups get none:

```json
{"name": "duct", "family": "surface", "params": {"file": "imports/duct.msh",
  "layers": {"wall": {"first": 1e-4, "growth": 1.2, "count": 8}, "floor": {"first": 5e-5, "growth": 1.3, "count": 10}}}}
```

`file` is a surface as above, or **a finished mesh of the project** as one file that a case can read (`.msh`, `.cas`, `.cgns`, `.exo`, `.e`, `.inp`,
`.rcfdmesh`). With a mesh leave `unit` and the sizes out: its surface and its groups stay as they are, and the heights are in the unit of its coordinates.

- **The inside of a finished mesh is made anew,** with tetrahedra about as large as those that the mesh had at each place. A refinement inside
  survives roughly; the cells themselves do not. `surface.cells_brought` is the number of cells before.
- A mirror plane, an inlet or an outlet beside a wall stays in its plane; the points on the common edge move within it. `surface.layers.planes` gives the
  largest distance from each plane. **Where such a group is not plane, the layers stop at its edge,** and the build is refused with its name unless the group with the layers has `"incomplete": "allow"`. Several plane
  faces in one group, such as the roof and both sides of a duct, are not plane together: give each face a group of its own. `surface.layers.notes` says so. `import_mesh` and
  `check_case_mesh` warn of a group that is nearly plane, with the point that is off.
- For each wall `surface.layers.walls` has its area, the area with the full stack, the smallest and largest first and total height, and under `limits` every
  reason for less, with the number of points and the place. Reasons are a sharp edge, a narrow place, a group beside it that is not plane, too little room in
  the plane, and an edge shared with a wall of another stack. Read `area_full` against `area` before a run.
- **Heights as made:** `first_cell` of each wall has the least and the largest height of a cell at the wall, measured in the mesh, with the place of the
  largest. At a few sharp edges it was up to 8 percent above the one asked. `step_to_free` has the median and the largest ratio of the free cell above a
  stack to the last layer: with a growth of 1.2 a ratio far above 1.2 is a jump, which more layers or shorter edges make smaller.
- **What was reached, by area** (F-1846, [ADR 1902](adr/1902-f1846-registration-the-height-of-the-wall-layers-by-place.md)): `reached` of each wall has the
  height of all layers and their number, each as the smallest, the tenth, the middle and the largest value by area (`tenth`: a tenth of the area has this
  or less), the height asked, the area `without` layers, and `free_over_last`, the free cell over the last layer: middle, largest and place. Its `over_5` and
  `over_10` say how much of the wall has a free cell of more than 5 and of more than 10 times the last layer: `area`, `share` of the wall, and `box`, the
  smallest and largest coordinates of those wall faces. Look at these two first, since a wall that is coarse everywhere gets no warning: no place stands out
  there. The box tells where to look and may also hold faces that are fine; the middle value has no place of its own. Usual advice
  for that ratio is 2 to 3, which has no source that we could find. Shorter wall edges or more layers bring it down.
  `inspect_mesh` and `check_case_mesh` have the same under `layers`, and `rcfd check-mesh` prints it, for every mesh whose walls have prisms or hexahedra
  under tetrahedra or pyramids, also from another mesher. The height asked is known only for a file that `build_mesh` wrote.
- **Two warnings** name the worst place. One comes where over more than 1 percent of a wall less than half of the height asked is reached, as in a groove or a
  narrow bore: a stack that fits the open wall does not fit there. The other marks a place that stands out on its wall: over more than 1 percent the ratio of
  the free cell to the last layer is more than 3 times that in the middle of that wall. It says nothing about the wall as a whole.
- **Where there is less room** the whole stack is lower: at most a third of the way to the opposite wall, and changing along the wall by at most half of the
  length of an edge. `"narrow"` of a group says what gives way. With `"growth"`, as without the key, the count stays and the growth falls to 1; lower still,
  all layers become thinner, the first one too. With `"count"` the first height and about the growth stay and there are fewer layers, so y+ stays as
  planned. Only a stack below 1.6 times the first height has a thinner first layer. A triangle of the wall has as many layers as its corner with the fewest.
  With `"count"` the middle ratio of the free cell falls, so a place can begin to stand out and get a warning although it is unchanged: compare
  `free_over_last.largest`, not the number of warnings.
  **Fewer layers resolve a narrow passage less.** In laminar flow through walls that close to a tenth, ten layers gave 4 percent less pressure loss with
  `"count"` than with `"growth"`, and both were below the value of a finer mesh. Use `"growth"` or more layers where the loss of a narrow passage matters.
- **Between two groups of different first heights** the first height jumps at the common edge. In a group with `"count"` it grows from there by at most a factor
  of 1.5 from one point of the wall to the next.
- **Sharp edges and corners** (F-1788, ADR 1844) have the full count where one direction is within 80 degrees of every face: an edge with 20 to 340
  degrees on the side of the flow, and most corners. The heights go down step by step towards an inner edge, and the count stays; `area_count` is the area
  with the full count. At a corner whose faces turn far no first cell is higher than asked, and some are lower ("one direction for faces that turn far").
- **A place without layers stops the build.** The refusal names each one: group, number of points, place, size and reason. Round or split the edge there, or give
  the group `"incomplete": "allow"`: then the mesh is made, `surface.layers.without` lists the places, and a note warns. The wall cells round such a place are
  as high as the whole stack, so y+, friction and heat flux are not to be trusted there. `"incomplete": "stop"` is what holds without the key.
- **At a kink of a wall** the line between two columns meets the face between them at another distance from the wall. `surface.layers.kink.most` says how
  many half layers away at the worst place, `place` where, and `faces_above_1` at how many faces. By hand it is `l sin(t) / h` for wall edges of length
  `l` on both sides of a kink that turns by `t`, with cells of height `h`: 200 and more with thin layers. Layers of like height on both sides do not
  change it. Shorter wall edges at the kink, a rounded kink or a larger first height do. Settings that carry a value along the gradient to the centre of a
  face need care there.
- **A slow filling** often had two tries: the first ran out of points and the second, with spaced points, gave the mesh. The log of the program (its error
  output) then has one line, `the filling began again with spaced points`, with the seconds of the first try and why it ended. The mesh is not worse for it.
- **A steep face beside the layers** makes the program halve the edges of the surface there and begin again, with at most three surfaces in all. Each further
  try has a line in the log. If a face is still too steep, the build is refused with the place and with what helps there.
- **Needle triangles** on a brought wall are filled (F-1795, ADR 1851). Where they are thinner than about a twentieth of their length, flat cells can stay
  beside them; the build is then refused with the place. Mesh that wall again with triangles of more even sides.
- Refused with the cause: a mesh with quadrilaterals on its surface, with several cell zones or with periodic pairs, and a group that does not exist.

### STEP and IGES files (F-1534, ADR 1639)

`file` may also be a CAD file: `.step`, `.stp`, `.igs`, `.iges`. It is turned into triangles by **Gmsh**, a program of its own under the GPL that you install from
<https://gmsh.info>; rcfd does not contain or download it. rcfd starts the program that `RCFD_GMSH` names by its absolute path or, if that is not set, the first `gmsh` in `PATH`. A program in
the project folder is never started, and on Windows it must be an `.exe`. No argument of a call chooses it. Without Gmsh, export the shape as STL from the CAD program.

```
rcfd project build-mesh <dir> duct --family surface --param file=duct.step --param size=0.01
```

- Leave `unit` out: the file states it, and the reply names it in `surface.unit`. Check `surface.bounds` all the same.
- The triangles have edges of at most `size`, and on a curve half the angle of `curvature_angle`. Each CAD face becomes a patch `face_1`, `face_2`, ...
- The recipe holds the hash of the CAD file and Gmsh's version. `verify` converts again and says in `converter` whether the version is the same.
- On Windows, Gmsh from the zip file of gmsh.info has a `gmsh.exe`; the one from `pip` has none and is refused.
- Prefer STEP. The faces of an IGES file often do not join, above all curved ones, and such a file is refused as open.
- A conversion ends after 600 s; `RCFD_GMSH_TIMEOUT_S` sets another limit. The memory that Gmsh takes is not limited.
- A file that is no STEP or IGES file by its content, or that refers to other files, is refused before Gmsh starts. That is no protection from a file made to break Gmsh's reader: use files whose origin you trust.

### A Gmsh script with numbers (F-1572, ADR 1758)

`file` may also be a Gmsh script, `.geo`. Then the mesh is the one that Gmsh makes, with the layers and sizes of the script. Physical surfaces become patches, physical volumes zones.

**A Gmsh script can start any program on your computer** (`SystemCall`). So no script runs until you allow its folder: set `RCFD_GMSH_SCRIPTS` in the environment, before rcfd starts, to the absolute path of the folder, or to several as in `PATH`. To put a folder in this list is as much trust as to run a program from it. Keep only scripts there that you have read or wrote yourself, and remember that a project from somebody else brings its own scripts.

- Without the setting no script ever starts. No argument, file of a project or MCP tool can set or widen it.
- The folder is resolved to its real place; a link or `..` does not lead out of it. Folders below it are allowed too.
- What the script itself brings in with `Include`, `Merge` or in another way is **not checked** against the list. rcfd refuses these words where it sees them, since the recipe's hash would not cover the other file. That is no protection.

```
export RCFD_GMSH_SCRIPTS=/home/me/duct/scripts
rcfd project build-mesh <dir> duct --family surface --param file=scripts/duct.geo --param unit=mm --param s=1.2
```

- `unit` is required. Every other parameter is a number of the script and must stand in a `DefineConstant[ s = 1 ];` there. The recipe records the numbers that you give.
- Each outer surface needs a `Physical Surface("name")`, and the volume cells a `Physical Volume`.
- Gmsh itself, its time limit and its version in the recipe are as for STEP files above. `verify` runs the script again.
- [design-loop.md](design-loop.md) says how a study varies the numbers.

## Where to go next

* [mesh-quality.md](mesh-quality.md): the quality report, its measures and the library mesh editing operations.
* [mesh-import.md](mesh-import.md): meshes read from files instead of generated.
* [fan-flow.md](fan-flow.md): the outlet and the monitors of a flow through a fan passage.
* [milestone-fan.md](milestone-fan.md): how the fan passage meshes fit the fan milestone.
