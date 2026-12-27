# ADR 1662: F-1554 registration: several walls, each with its own motion, on one stretched mesh

Status: **REGISTERED 2026-12-27, written before any code of F-1554 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1554-several-wall-motions.md` ([the brief](briefs/f1554-several-wall-motions.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 194000

## The acceptance

> Every limit not stated here is registered in the ADR before the run. A case on a mesh file moves two or more named walls, each by its own prescribed motion, while the mesh between them stretches, with the constant-density and the compressible solver. Two spheres that move apart and back in a uniform flow whose walls follow the mesh leave the flow uniform to 1e-12, and the volume of the mesh equals the exact one of the moved surface to 1e-12, on tetrahedra. The run reports the worst cell of the moving mesh, and it ends with a message that names cell, place and time before a cell turns over. A case with one motion keeps every bit. A planted fault is caught.

## What was read

`dynmesh.rs`, `motion_mesh.rs`, `smoothing.rs`, `ale.rs`, `motion.rs`, the moving step in `comp.rs` and `compressible.rs`, `docs/dynamic-mesh.md`, the tests of F-1070 and F-1084, and the checks G1, G2 of [ADR 0033](0033-wave20b-dynamic-mesh.md) and C1 of [ADR 0090](0090-wave38c-dynamic-mesh-layering.md). The smoothing already takes one displacement per point of the moving patches. Only the driver gives all of them the same rigid map. Nothing in the flow solvers knows the number of motions.

## The keys

```toml
[dynamic_mesh]
enabled = true
deformation = "smoothing"

[dynamic_mesh.wall_motions.left]
patches = ["sphere_a"]
displacement_expression_x = "0.1 [m/s] * t"

[dynamic_mesh.wall_motions.right]
patches = ["sphere_b"]
rotation_angle_expression = "2 [1/s] * t"
rotation_origin = [1.0, 0.0, 0.0]
rotation_axis = [0.0, 0.0, 1.0]
```

An optional table of named entries, like `[motions]` and `[boundaries]`. An entry has `patches` and the six keys of the single form with their meaning: `displacement_expression_x`, `_y`, `_z`, `rotation_angle_expression`, `rotation_origin`, `rotation_axis`. The table is absent from every case that does not write it, so hashes and texts of such cases do not change. The single form stays.

**A displacement, no velocity.** A velocity would have to be integrated in time, and the place of the wall would then depend on the steps. The single form has no velocity either. A person writes the integral.

`follow_patches`, `fixed_patches`, `smoothing`, `compressible` and `force_reports` keep their meaning. With no `follow_patches` every moving wall follows the mesh, each at its own speed.

### Refused, each at its key

| What | Why |
|---|---|
| a patch in two entries, or in an entry and in `fixed_patches` | a wall has one motion |
| two entries whose patches share a mesh point | the point would have two places |
| an entry without patches, or without any expression | it moves nothing |
| `moving_patches`, a displacement or a rotation at the top level beside the table | two ways to say one thing |
| `region_motion`, `motion = "six_dof"` | a solved motion beside prescribed ones is not covered |
| `deformation` other than `smoothing` | rigid has one motion for all points; layering and remeshing move one piston |
| `[mesh.sliding]` | its walls move by `[dynamic_mesh.wall_displacement]` |
| unknown patches, wrong units, a zero axis | as in the single form |

## The worst cell

Each face of a cell and the centre of the cell (the mean of its face centres) span a pyramid. A cell is sound while all its pyramids are positive. In a tetrahedron all four are a quarter of the volume. The measure of a cell is the smallest ratio of a pyramid to the same pyramid in the first mesh; the worst cell is the one with the smallest measure. A mesh pressed evenly between two plates has the measure gap / first gap in every cell.

- The run records two monitors per step, `worst_cell_ratio` and `worst_cell` (its number).
- Before each step the points at its end are measured. If the measure is 0.01 or less, the step is not made and the run ends. The message names step, time, cell, place and the nearest moving wall. The last mesh is the one of the step before, so no cell has turned over in it.

**Why 0.01.** It must be above 0. It must allow an even compression, which does not harm the shape: a gap may shrink to a hundredth. It is a constant, not a key.

Both belong to the new table only. The single form keeps its output byte for byte, and with it the message it has today.

## Code

`MovingMesh` gets the other motions as pairs of patches and map, and the first pyramids; `points` takes the map of the patch. `DynMesh::from_case` builds one `Prescribed` per entry with the code of the single form. The first entry takes the place of the single motion, so one entry runs the very path of the single form.

## Checks

**Mesh S**, written to a file by the test: tetrahedra between the box `[-3, 3] x [-3, 3] x [-2.5, 2.5]` (6 x 6 x 5 squares) and two spheres of radius 0.5 (80 triangles each) with centres at (-0.25, -1, 0) and (0.25, 1, 0), made with the mesher and the default options but three quality sweeps. Patches `box`, `a`, `b`. Smoothing `inverse_distance`, exponent 1; the box slides in its planes.

**Motion M**, period T: `a` moves by `(0.5, -0.2, 0) s`, `b` by `(-0.5, 0.2, 0) s`, `s = (1 - cos(2 pi t / T)) / 2`. The spheres go past each other and apart, and back.

**By hand, does the mesh hold?** For a sphere in the open the displacement falls as `u' ~ l / r^2` with the exponent 1. Over the 2.25 m to the box the largest strain is `0.5 / 0.887 x 0.5 = 0.28`. Between the spheres 1 m is sheared by 1 m, and shear keeps the volume. So the measure stays far above 0.01.

**By hand, is 1e-12 within reach?** Yes. A coordinate of 3 m is rounded by 4e-16 m, a cell is about 0.1 m high, so its volume is off by about 1e-14 of itself per step. Over 200 steps that adds up like a random walk to 1.4e-13. The sum of n volumes is off by at most n x 1.1e-16, which is below 1e-12 for up to 9000 cells; I expect 1000 to 5000.

"A uniform flow whose walls follow the mesh": the walls carry the state of the flow and move with the mesh, so that the flow passes through them, as in G2 and C1. A tight wall would push the flow, which could not stay uniform. The compressible case says this with `compressible_bc = "fixed"`. The case file of the constant-density solver has no such wall, because a moving wall there follows the mesh. So S2 runs the same `MovingMesh` and flow solver as the case, with no following walls, in the test.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | uniform, compressible | mesh S from its file, motion M, T = 2 s, sound speed 1 m/s, density 1.4, velocity (0.3, 0.1, -0.05), pressure 1; van Leer, third order in time: largest relative change of density and energy, and of momentum over density times sound speed, all steps | 1e-12 | acceptance | 1.4e-13 | 7 | code verification |
| S2 | uniform, constant density | mesh S, motion M, T = 0.5 s, 10 steps of 0.05 s, velocity (1, 0.5, -0.25): largest change of `u` over `abs(u)`, and of `p` over `u^2` | 1e-12 | acceptance; G2 | 1e-14 | 100 | code verification |
| S3 | volume | every step of S1 and S2: the sum of the cell volumes against the box less two spheres of flat triangles, relative | 1e-12 | acceptance | 1e-13 | 10 | code verification |
| S4 | swept volume | every step of S1, every cell: swept volume against the change of volume, over the mean volume | 1e-12 | G1 | 1e-14 | 100 | code verification |
| S5 | own motion | every step of S1: the points of `a` and `b` at first place plus own displacement; after T every point back at its first place | 1e-12 m | rounding, G1 | 1e-15 | 1000 | code verification |
| W1 | tight walls, compressible | mesh S, slip walls, gas at rest, T = 4 s to t = 2 s, first order: total mass, relative | 1e-12 | acceptance, as S3 | 1e-13 | 10 | code verification |
| W2 | tight walls, constant density | mesh S, `piso`, no-slip walls, motion M with T = 4 s, 5 steps of 0.02 s: the velocity on each sphere against its own displacement over the step | 1e-9 m/s | tolerance table, closed form | 1e-14 | 1e5 | code verification |
| P1 | closed form | box of 8 x 2 x 2 cells, `piso`, the plates `xmin` and `xmax` close in by laws of their own, outlet `ymax`, 10 steps: points against the even squeeze, and `worst_cell_ratio` against gap / first gap | 1e-9 | tolerance table, closed form | 1e-12 | 1000 | code verification |
| B1 | one motion, every bit | mesh S, compressible, 5 steps: a displacement and a rotation of `a` and `b` together, in the single form and as one entry; state and points | equal | acceptance | equal | exact | unchanged default output |
| B2 | one motion, every bit | box of P1, `piso`, 5 steps, plate `xmax`, both ways; `u`, `p`, face flux, points | equal | acceptance | equal | exact | unchanged default output |
| E1 | ends in time | box of 4 x 2 x 2 cells, compressible uniform flow, plates closing at 0.5 m/s each, end time 2 s: the run ends with a message; the gap at the time it names is at most 0.01, the gap of the last mesh above 0.01, every volume positive | as stated | acceptance | ends at 0.99 s | exact | code verification |
| E2 | names cell, place, time, wall | mesh S, compressible uniform flow, `a` driven at 1.5 m/s along -x against the box, `b` slowly along y: ends before 1.5 s, when `a` would touch; the message has step, time, `cell`, a place and `'a'`; the named place is nearer to `a` than to `b`; every volume of the last mesh positive | as stated | acceptance | ends near 1.3 s | exact | code verification |
| R1 | refusals | every row of the table above gives an error at its key | all | brief | all | exact | code verification |
| N1 | nothing else moves | `baseline_hashes`, `dynamic_mesh`, `region_motion_f1070`, `sprung_flap_f1084`, `motion_mesh_bits_f1065`, unedited | pass | rules | pass | exact | unchanged default output |
| Q1 | rules | the hosted checks of the pull request | pass | rules | pass | exact | code verification |

**Mutation**, committed: every wall takes the motion of the first entry. P1 must fail.

## Decision

- **done**: S1 to S5, W1, W2, P1, B1, B2, E1, E2, R1, N1 and Q1 pass and the mutation is caught.
- **partial**: a row misses; it is named and becomes a `*_known_miss`.
- **todo**: B1, B2 or N1 misses.

## Not covered

- A solved motion or a body beside prescribed walls. A gap that closes. Another mesh during the run.
- k-omega SST runs with the table as with the single form, by the same code; no check here.
- The worst cell in the single form. It would add monitors to existing outputs, which needs the maintainer's word.
- The feature registry and the catalogue of motions do not list the patches of the new table; existing tests count their entries.
- Whether a stretched mesh is good enough for an accurate result. The measure tells only whether its cells are sound.

## Open questions for the maintainer

None.
