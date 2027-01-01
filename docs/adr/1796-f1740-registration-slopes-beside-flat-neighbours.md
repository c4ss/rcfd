# ADR 1796: F-1740 registration: slopes of a cell field beside tetrahedra whose neighbours lie in one plane

Status: **REGISTERED 2026-12-31, written before the repair and before any run of its checks.** The section "What the code does today" was measured before, on main at a9b177762. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1740-slopes-beside-flat-neighbours.md` ([the brief](briefs/f1740-slopes-beside-flat-neighbours.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: a9b177762 of the main branch.

Size (agent): done; 0; 0; 0; 150000

## The fault

`cell_gradients` fits a slope to the cells across a cell's faces by least squares. At an edge of a body a tetrahedron has only two or three such cells, and they can lie in one plane with it. The matrix of the fit is then singular. The code looks for that on the axes only, so it finds a plane that is square to an axis and no other. For any other plane it divides by a determinant that is rounding.

## Who is affected

The code was searched for every caller, tests, scripts and the Python side included.

| Where the slope is worked out | What reads it | Reached by a user |
|---|---|---|
| `surfaces.rs`, `cell_gradients` | `Surface::facet_scalar`, `facet_vector`, `vertex_scalar`, `PointCloud::sample` | **no**: only the tests `w26c_catalogue.rs` and `turbo.rs` call these. They are for users of the Rust library |
| `interpolate.rs`, the same formula in a copy | a restart on another mesh (`gradient`, the default, and `conservative`), the coarse start (`initial.method`), `--interpolate-case` | yes; clipped to the values around the source cell |
| `remap.rs`, the same copy, for `conservative_overlap` | a restart on another mesh | yes, but on meshes of boxes only |
| `structural.rs`, `node_values` | `temperature_at_nodes` | no: tests only |
| `rcfd_fv::gradient::least_squares` | the solvers, probes and point reports, `p_total` and other derived fields | not affected: it takes the boundary faces too, so the four faces of a tetrahedron always span space |
| pictures, slices, iso-surfaces, streamlines, `sample_field` and window probes | cell values or means at the points | not affected |

So no command, tool, picture or report shows the values without bound. What a user can meet is a poorer start of a run on another mesh, and that is not seen: the values stay within those around the cell, and a steady run forgets its start.

## What the code does today

A box of 1 m with the field `sin 3x cos 2y + z^2`, whose slopes are below 4. "Spread" is the least over the largest of the three main values of `sum d d^T / |d|^2` over the cells across the faces, `d` the way to a neighbour. "Tetrahedra of a grid" are cubes cut in six.

| Mesh | Cells with spread below 1e-9 / 1e-2 | Largest error of a slope | Slice at z = 0.03, exact -0.41 to 1.00 |
|---|---|---|---|
| tetrahedra of a grid, 3072 | 48 / 48 | 1e16 | -2.0e14 to 2.0e14 |
| rcfd's own tetrahedra, 9187 | 0 / 335 | 170 | -0.77 to 1.65 |
| rcfd's own tetrahedra, 1159 | 0 / 10 | 8.0 | -0.56 to 1.38 |
| polyhedra 729, hexahedra 1728 | 0 / 0 | 0.51, 0.19 | as exact, to 0.03 |

A field put on another mesh by `interpolate.rs`: with the 9187 tetrahedra the largest error is 0.41 at the 133 of 4913 targets whose source cell has a spread below 1e-2, and 0.10 at the others. `node_values` misses a linear field by 0.23 on tetrahedra of a grid.

## Decisions

**D1, which cells.** A cell is poorly surrounded when the spread over the cells across its faces is below 0.01. An axis in which all cell centres of the mesh are at one place, the thin direction of a mesh of one layer, is left out of this. All other cells keep today's arithmetic.

**D2, the repair.** A poorly surrounded cell is fitted to all cells that share a point with it, each weighted with `1/|d|^2`. The fit is done along its three main directions. A direction whose value is below 0.01 of the largest there too gets no slope. So more neighbours come first, and a slope in fewer directions only where they do not help. The plain cell value would not give a linear field exactly.

**D3, the bound.** With `G` the steepest slope from the cell to a cell of the fit, a main direction of value `s` has at most `G sqrt(n / s)` for `n` cells. The largest value is at least `n / 3`, so with `s` at least 0.01 of it a direction has at most `17.4 G`, and the slope at most `30 G`.

**D4, one place.** A new module gives the poorly surrounded cells of a mesh with the weights of their fit. `cell_gradients` uses it. So do `interpolate.rs` and `node_values`, in a commit of its own that can be left out. `remap.rs` is not changed: its cells are boxes.

**D5, what changes.** The numbers of poorly surrounded cells only. A cell of a part of a mesh that is one layer thick, where the rest is not, counts as poorly surrounded.

## Checks

New file `slopes_f1740.rs` in `rcfd-post`. Meshes: tetrahedra of a grid, the same with inner points moved, rcfd's own tetrahedra of 0.15 and 0.08 m, polyhedra, hexahedra.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A a linear field: the slope in every cell of the six meshes | 1e-9 relative | tolerance table, closed form exact for the discrete problem | 1e-12 | 1e3 | code verification |
| B the same field on a slice (facets, corners) and at points of the tetrahedra | 1e-9 relative | the same row | 1e-12 | 1e3 | code verification |
| C values without order at the cells: the slope of each poorly surrounded cell | `30 G` | D3 | 5 G | 6 | code verification |
| D all other cells of the six meshes, a mesh of one layer, and a stretched one, against a copy of today's arithmetic | equal bits | the brief, point 3 | equal | exact | unchanged default output |
| E one layer of cells that lies oblique to the axes, linear field: the slope in the layer, and none across | 1e-9 relative | tolerance table, as A | 1e-12 | 1e3 | code verification |
| F `interpolate.rs`, wave on the 0.08 m tetrahedra: largest error at targets from poorly surrounded cells; the other targets | below today's 0.41; equal bits | the table above | 0.15 | 2.7 | code verification |
| G `node_values`, linear field on the six meshes | 1e-9 relative | tolerance table, as A | 1e-12 | 1e3 | code verification |
| H existing tests of the functions, unedited | 0 failed | the brief, point 3 | 0 | exact | unchanged default output |

Planted fault, committed as a patch: no cell counts as poorly surrounded. A must fail.

## Decision rule

**done** when A to H hold in a hosted run and the planted fault is caught; **partial** otherwise.

## Not covered

- The clipping in `interpolate.rs`. It limits a linear field too, on every mesh.
- The fit of F-1733 (ADR 1789) along a line through a duct, which has its own rules. It can take this module when both are on main.

## Addendum 1: results (2026-12-31)

A to G hold, run as a program on a Windows desktop:

| Check | Limit | Measured | Met |
|---|---|---|---|
| A linear field, the six meshes | 1e-9 | 7e-14 at most (absolute, slope 3.7) | yes |
| B slice and points | 1e-9 | within it | yes |
| C slope over the steepest to a cell of the fit | 30 | 1.09 at most | yes |
| D all other cells | equal bits | equal | yes |
| E oblique layer | 1e-9 | within it | yes |
| F other mesh, own tetrahedra of 0.08 m | below 0.41; equal bits | 0.060, before 0.409; equal | yes |
| G `node_values` | 1e-9 | within it | yes |

Poorly surrounded are 48 of 3072 and 335 of 9187 tetrahedra, and none of the polyhedra, hexahedra, one-layer and stretched meshes. The largest error of F at targets from such cells is now 0.077 on tetrahedra of a grid (0.205 before) and 0.064 on own tetrahedra of 0.15 m (0.217 before).

Existing tests that go through the changed code: in `rcfd-post` `w26c_catalogue`, `turbo`, `interpolate`, `remap_w19c`, `w27c_structural`; in `rcfd-api` `interpolate`, `restart_w19c`, `chain_w19c`, `init_methods`, `w39c_coarse_step`; in `rcfd-cli` `interpolate`, `w19c_run_control`; in `rcfd-mcp` `coarse_pipe_sweep_f1285`, `refine_built_mesh_f1099`; and the restarts on another mesh of the fan and turbulence tests, whose numbers can move only if their first mesh has poorly surrounded cells.

## For the lead: roadmap entries

> F-1740 is not in the roadmap yet. Title: "Slopes of a cell field beside tetrahedra whose neighbours lie in one plane". Status: done, once the hosted run of H is clean.

> Note: ADR 1796, 2026-12-31, done: cells whose face neighbours are spread less than 0.01 in some main direction are fitted to all cells that share a point with them, without a slope in a direction that those do not carry either. A linear field comes out exactly in every cell of tetrahedra, polyhedra and hexahedra, and all other cells keep every bit. Used by cell_gradients, by the transfer of a field to another mesh and by node_values. No command or picture showed the values without bound; a restart on another mesh was clipped there.

## Addendum 2: the hosted run (2026-12-31)

H holds as far as run: hosted run 53039082920 (Linux, at 03e20583e), 19 test files by name, 122 tests passed, 0 failed, 14 ignored; no existing test is edited. A to G passed there too. The planted fault was run as a program on a desktop: A fails, and so do B to G. The rest of the suite, the ignored tests and Windows have not run, among them most of the fan tests that restart on another mesh. F-1740 is **done** by the decision rule.

Size, actual: done; 0; 0; 0; about 200000.

### Addendum, 2027-01-01: the maintainer's answer

The maintainer approved on 2027-01-01 that the slopes of this record stay the default everywhere, also where a run starts from a field on another mesh.
