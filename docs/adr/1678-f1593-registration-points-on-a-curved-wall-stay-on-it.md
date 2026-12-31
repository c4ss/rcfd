# ADR 1678: F-1593 registration: points on a curved wall stay on it while the mesh is stretched

Status: **REGISTERED 2026-12-27, written before any code of F-1593 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1593-curved-wall-slide.md` ([the brief](briefs/f1593-curved-wall-slide.md)). Rules: `docs/process/agent-rules.md`, version 10. It builds on [ADR 1662](1662-f1554-registration-several-walls-each-with-its-own-motion.md).

Size (agent): done; 0; 0; 0; 165248

## The cause, by reading

`reconstruct_points` in `smoothing.rs` takes the displacement of a wall point and removes its part along the normal of **every** face around the point, one after the other. That is right for a plane, where all these normals are one. On a curved wall there are two faults:

1. A triangle whose corners lie on a cylinder at different angles and heights is tilted against the axis by about `e = R a^2 / (2 h)` for corners an angle `a` and a height `h` apart. Removing its normal from an axial displacement `d` moves the point off the wall by `e d`. With straight rows every normal is square to the axis, `e = 0`, and the points stay. That is why a mesh with straight rows hides the fault.
2. A displacement along the tangent leaves a circle by `d^2 / (2 R)`, whatever the triangles are.

So the guess was close: the tilt is the cause, but no normal is averaged. The averages would shrink fault 1 and not cure it, and fault 2 would stay.

## Design

**Shapes.** `rcfd_mesh::wall_shape` cuts every sliding patch along edges sharper than 40 degrees (the feature angle of the surface remesher) and finds the shape of each piece from its starting points: a plane, a cylinder, a cone, each to 1e-5 of the size of the piece, by a least-squares fit that starts from the direction in which the normals vary least; a cylinder or cone needs 12 points. Any other piece keeps its starting triangles as its shape.

**Holding.** The smoothing hands out the displacement of the sliding points without removing any normal. Each point then goes to the nearest place at which its distance from every shape it belongs to is what it was at the start (Newton steps of least length). An edge point thus stays on both walls, and a corner of three walls stays where it is. Points of moving and fixed patches are not touched.

It sits in `MovingMesh`, which every flow solver with a smoothed mesh uses, and it works from the first mesh of that object. So several wall motions need nothing more, nor should the variable-density step (F-1504) or a run that changes its mesh (F-1509), whose new mesh gets shapes of its own.

**Keys.**

```toml
[dynamic_mesh.slide]
on = "shape"                      # "faces" is the present way

[dynamic_mesh.slide.walls.liner]  # optional, where the shape is not to be recognised
shape = "cylinder"                # auto, plane, cylinder, cone, surface
point = [0.0, 0.0, 0.0]           # optional: the shape itself, else fitted to the points
axis = [0.0, 0.0, 1.0]
radius = 0.5                      # at `point`
half_angle = 0.0                  # cone [rad], opening along `axis`
```

A named shape holds for the whole patch, without a cut. It is refused at its key when a starting point is farther from it than 1e-3 of the size of the patch. So are a patch that moves or is fixed, an unknown one, and the table with another deformation or `[mesh.sliding]`.

**What is opt-in, and why.** `on = "shape"` moves points, so it changes every stored result of a mesh with a curved sliding wall; it is opt-in. The table without `on` means `"shape"`: writing it is asking. The distance is measured in every run with `deformation = "smoothing"`, and its warning reaches every case. It reads points and writes none. The monitor `wall_distance` would add a column to the output of present cases, so it comes with the table only.

**The warning.** Kind `wall_off_shape`: wall, shape, place, distance, limit, time and the key that cures it. It comes again each time the distance has doubled.

**Its limit.** The smaller of two lengths, for each piece of wall:

- `1e-3 V / A`, with the volume `V` of the mesh and the area `A` of the piece. A wall that is off by `d` everywhere changes the volume by `A d`, so below this the volume is right to 0.1 %, and the pressure of a closed gas to 0.14 %.
- what the triangles are off the true shape anyway: two faces with centres `l` apart and an angle `q` between them bridge a curve with a sagitta of `l q / 8`; the largest over the piece. Below it the points add no more error than the mesh has. At least 1e-3 of the mean `l`, for flat walls.

By hand for vessel C below: `V / A = R / 2 = 0.25 m`, so the limit is at most 2.5e-4 m; its points go about 5e-3 m off. It warns.

## Checks

**Vessel C**: a cylinder, radius 0.5 m, height 1 m, 32 points around and 6 rows, every point inside the wall shifted by a fixed irregular pattern of up to 0.3 of the spacing in angle and height, then put on the cylinder; tetrahedra by the mesher, in a file. Patches `liner`, `lid` (top), `floor`. **Vessel K**: the same with the radius falling evenly from 0.5 m at the floor to 0.3 m at the lid. Compressible gas at rest with sound speed 1 m/s, slip walls, first order.

By hand: `a = 0.2`, `h = 0.17 m` give a tilt of 0.06 at most and typically 0.02. A travel of 0.3 m then moves points off by about 5e-3 m. In K a turn of 0.4 rad moves a point by up to 0.12 m along its tangent, which is 0.024 m off the circle.

The volume of the polyhedron: a triangle with corners on a cylinder or a cone within an angle `t` stays outside `cos(t/2)` times the radius. So its volume lies between `cos^2(t/2)` times the volume of the true shape and that volume, with the largest `t` of the mesh.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | cylinder | C, `lid` moves 0.3 m down in 0.5 s, `floor` slides; `on = "shape"`: the radius of every point of `liner`, all steps | 1e-12 m | rounding | 1e-15 | 1000 | code verification |
| C2 | volume | C1 and K1, all steps: the sum of the cells against the polyhedron of the wall triangles, relative; and this between the two bounds above | 1e-12; as stated | rounding; closed form | 1e-14 | 100 | code verification |
| C3 | several motions | C, `lid` goes 0.2 m down and `floor` 0.1 m up, each by its own law: as C1 | 1e-12 m | rounding | 1e-15 | 1000 | code verification |
| C4 | constant density | C, `piso`, `lid` moves 0.02 m down in 4 steps, `floor` is the outlet: as C1 | 1e-12 m | rounding | 1e-15 | 1000 | code verification |
| K1 | cone, edges | K, `lid` turns by 0.4 rad about the axis in 0.5 s: distance of every point of `liner` from the cone; the edge to `floor` at radius 0.5 and height 0 | 1e-12 m | rounding | 1e-15 | 1000 | code verification |
| F1 | any other shape | C pressed to an ellipse with half axes 0.5 and 0.35, `lid` moves 0.3 m down: distance of every point of `liner` from the starting triangles | 1e-12 m | rounding | 1e-15 | 1000 | code verification |
| N1 | control | C1 and K1 without the table: the largest distance of a point from its shape | at least 1e-3 m | by hand | 5e-3; 2.4e-2 | 5; 24 | code verification |
| W1 | warning | N1 gives a warning of kind `wall_off_shape` that names `liner`, its shape, a distance above its limit and the key; C1 and K1 give none; a box whose plate moves gives none | as stated | the item | as stated | exact | code verification |
| M1 | monitor | with the table `wall_distance` has one value per step, equal in the last step to the distance the test finds, to 1e-12 m; without it there is no such monitor | as stated | the item | as stated | exact | code verification |
| B1 | the measure changes nothing | C1 without the table and with `on = "faces"`: state and points | equal | rule 3 | equal | exact | unchanged default output |
| S1 | recognition | the shapes of C, K, the ellipse and a box, each turned out of the axes: cylinder, cone, surface and planes for the sides; radius and half angle found | 1e-9 | tolerance table, closed form | 1e-14 | 1e5 | code verification |
| S2 | named shape | a wall of 6 flat sides named `cylinder`: held on it, where recognition gives planes | 1e-12 m | rounding | 1e-15 | 1000 | code verification |
| R1 | refusals | every refusal named above gives an error at its key | all | the item | all | exact | code verification |
| B2 | nothing else moves | `baseline_hashes`, `mesh_smoothing`, `dynamic_mesh`, `several_wall_motions_f1554`, unedited | pass | rules | pass | exact | unchanged default output |
| Q1 | rules | the hosted checks of the pull request | pass | rules | pass | exact | code verification |

**Mutation**, committed: the sliding points are not put back on their shapes. S2 must fail.

## Decision

- **done**: every row passes and the mutation is caught.
- **partial**: a row misses; it is named and becomes a `*_known_miss`.
- **todo**: B1 or B2 misses.

## Not covered

- The rim of a moving patch goes where its motion takes it, also off the wall beside it: a lid that moves along the axis of a cone leaves the cone. The measure leaves these points out.
- Two patches that meet without an edge, as a cylinder that runs into a plane: a point on their seam that slides across it can leave one of the two shapes by `d^2 / (2 R)`. It is measured.
- A shape from CAD. The starting triangles stand in for it.
- The rotor walls of `[mesh.sliding]` and the co-simulation mesh, which do not use `MovingMesh`.
- Whether the interior cells stay good; `[dynamic_mesh.wall_motions]` measures that.

## Open questions for the maintainer

Whether `on = "shape"` should become the default. It is right for every curved wall, but changes stored results. Recommendation: yes, as an item of its own, after users have worked with it.

## Amendment 1, 2026-12-27: the rim of a moving patch, before its code and before any run

The lead: a moving patch that takes its rim off the wall beside it gives a wrong result in silence. "Not covered" above left these points out of the measure. They are measured now. They still go where the motion takes them; no key changes that, since the motion is what the case asks for.

**Measure.** Every point that a moving patch shares with a sliding wall: how much its distance from the shape of that wall has changed since the start. Points of fixed patches do not move.

**Warning.** The same kind `wall_off_shape` and the same limit, in every case with `deformation = "smoothing"`, with the field `moved_by` that names the moving patch. It is counted apart from the warning of the sliding points, so neither hides the other. For the lid of vessel K, 0.1 m down the cone, it says:

> dynamic_mesh: t = ...: the motion of 'lid' takes its rim off the wall 'liner' (cone): a point at (...) is 1.961e-2 m off (the limit is ... m), so the wall no longer has its shape there; [dynamic_mesh.slide] does not change that. Give 'lid' a motion that keeps its rim on the wall, or leave a gap between them

**Monitor.** `wall_distance` is the larger of the two distances, so that it is not zero while a rim is off.

**By hand.** A rim that moves by `z` along the axis of a cone with half angle `b` is `z sin b` off. For K `tan b = 0.2`, so 0.1 m gives `0.1 x 0.2 / sqrt(1.04) = 0.019612 m`. The limit there is at most `1e-3 V / A = 1e-3 x 0.513 / 2.56 = 2.0e-4 m`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | lid on a cone | K, `lid` moves 0.1 m down in 0.5 s, `on = "shape"`: the first warning names `liner`, `cone` and `lid` and says that the table does not change it; the distance of every warning against `z sin b` at its time; the monitor at the end against 0.019612 m | 1e-9 m | tolerance table, closed form | 1e-15 | 1e6 | code verification |
| L2 | the others stay | in L1 every point of `liner` that is not on the rim is on the cone, at the end | 1e-12 m | as K1 | 1e-15 | 1000 | code verification |
| L3 | both are told | L1 without the table gives a warning with `moved_by` and one without | as stated | the lead | as stated | exact | code verification |
| L4 | no false alarm | C1 and K1 (a lid that stays on its wall) give no warning, as W1 | none | W1 | none | exact | code verification |

**Mutation**, committed: the rims are not measured. L1 must fail. L1 to L4 join the rows of the decision.

## Amendment 2, 2026-12-27: a run that changes its mesh, before the merge with F-1509 and before any run

F-1509, ADR 1673, puts another file in the place of the first mesh during the run (`MovingMesh::start_from`). The shapes above belong to the points of the mesh they were found in, so they are found again there, from the points of the new file and the shapes that the case names.

**What the distance and its limit are measured from after a change.** From the new file, by reading:

- *The distance* is the change since the points of the new file. The walls of that file stand on their true shape; the motion starts anew from it, and the points of the old mesh are gone. What they were off is not carried over. It was told by the warning of the steps before, and the comparison of the two meshes at the change, which ADR 1673 makes, judges what it did to the volume.
- *The limit* is found anew from the volume, the areas and the facets of the new file. After a compression the volume is smaller, so the limit can be tighter, which is right: the same distance is then a larger part of the gas.
- *The doubling* starts anew: the first distance above the limit on the new mesh is told, also when the old mesh was farther off.
- *A wall that is no plane, cylinder or cone* keeps the triangles of the new file from then on. Its shape is thus as good as each file, and errors of the files do not add up.
- *A named shape* must fit the new file too. If it does not, the case ends before the first step, at the key of that file, because every change is tried there.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G1 | own shapes | two files of a cylinder, radius 0.5 m, 64 points around: the first with 5 rows and height 0.5 m, the second with 6 rows, other irregular points turned by a third of a face, and the height the lid has at its time. `piso`, `floor` is the outlet, `lid` goes down 1 m/s and turns 1 rad/s, 4 steps of 0.02 s, change at 0.04 s, `wall_difference` 4e-3, `on = "shape"`: the radius of every point of `liner` after every step; the mesh has another number of points after the change | 1e-12 m | the lead; as C1 | 1e-15 | 1000 | code verification |
| G2 | measured anew | in G1 `wall_distance` has a value for every step, each at most the limit of G1, and no warning comes | 1e-12 m | as G1 | 1e-15 | 1000 | code verification |

**By hand, may the two files differ so little?** Chords of 64 even faces lack `(2 pi / 64)^2 / 6 = 1.6e-3` of the volume; the irregular pattern here is 0.1 of the spacing, which adds a tenth. Both are below 4e-3.

**Mutation**, committed: the shapes of the first file are kept. G1 must fail. G1 and G2 join the rows of the decision.

## Addendum 1: the first hosted runs (2026-12-31)

Runs 52917205757 (Windows) and 52917208443 (Ubuntu 24.04), the first in which these tests ran. C1, C3, C4, G1, L1, N1, S1 and S2 failed; R1 and the box of W1 passed; F1 and K1 did not end and the runs were stopped at their limit of 340 minutes. There are two causes.

**1. A fault of the code: a round wall was not recognised.** The volume mesher had split 62 edges of the wall of vessel C (286 points where the surface has 224). A new point is on the straight edge, up to 5.4e-3 m inside the cylinder. The fit wanted every point within 1e-5 of the size, so the wall was taken for `surface`, and a wall named `cylinder` was refused. Any mesh from the mesher of this project can have such points, so the table did not do on a real round wall what it promises.

**2. The set-up of K1 and F1.** The motion presses a cell of the coarse mesh flat: in K1 after 0.15 rad (an inner cell, without the table too), in F1 after 0.24 m. The step of the compressible solver goes to zero with it, so the run has no end and says nothing.

## Amendment 3 (2026-12-31), for cause 1, before its hosted run

**Code.** When no shape fits all points, the shape is fitted to the points that are not in the middle of a straight edge or of a flat face (`corners` in `wall_shape.rs`). A named shape is fitted to these points and judged by them. The points left out keep their first distance from the shape, as every sliding point does.

**What is measured.** "The radius of every point" in C1, C3, C4, K1, S2, G1, L2 becomes the change of its distance from the true shape since the first mesh, or since the new file. For a point on the wall this is the same. The limits stay.

**S1** also asks that its mesh has split edges. New planted fault: no point is left out. S1 must fail.

**Not covered.** A wall whose points are on the flat triangles of a coarser surface, and not in the middle of an edge, keeps its first triangles.

## Amendment 4 (2026-12-31), for cause 2, before its hosted run

K1 ends at 0.17 s (0.136 rad) and F1 at 0.25 s (0.15 m), before the cells are flat. These times were chosen with own runs of the two cases: at 0.167 s the least cell of K1 has 0.61 of its first volume, and without the table a point is about 1.1e-3 m off, close to the limit of N1, 1e-3 m, which stays. A run of more than 5000 steps fails. In the same runs the change of distance was 1.1e-16 m for C1 over its whole way, 1.1e-16 m for K1 and 2.8e-16 m for F1.

**Open.** That a run with a cell pressed flat goes on for ever without a word is a trap for every user of `deformation = "smoothing"`; only `[dynamic_mesh.wall_motions]` ends such a run. It is a matter of its own and is proposed as a follow-up.

## Addendum 2: the runs with amendments 3 and 4 (2026-12-31)

Runs 52973576151 (Windows) and 52973579928 (Ubuntu 24.04). On both: C1, C3, C4, K1, S2 and G1 with 1.1e-16 to 1.6e-16 m (limit 1e-12), C2 8.5e-15 at most, S1 2.2e-16 with 61 and 62 split edges, N1 1.5e-2 m for C and 1.1e-3 m for K, and B1, M1, R1, W1, G2. The planted fault of amendment 3 is caught (Linux). L1 to L4 are met on Linux.

Two rows missed, both by their set-up:

- **F1**, both systems, 2.25e-3 m. The row looks at every point of `liner`, the rim of the lid among them. The lid takes its rim straight down, from the true ellipse at the top past flat triangles that are up to that far inside it. No point that slides is meant. For the cylinder and the cone the rim stays on the true shape, so the other rows do not see this.
- **L1** on Windows: a cell is pressed flat after 0.097 m, as in amendment 4. The mesh there differs a little from the one on Linux.

## Amendment 5 (2026-12-31), before its hosted run

F1 looks at every point of `liner` that is not on `lid`, as L2 does; the rim is measured by `moved_by` (amendment 1). L1 ends at 0.3 s (0.06 m), where the rim is `0.06 x 0.2 / sqrt(1.04) = 0.011767 m` off. Limits stay.

## Addendum 3: the runs with amendment 5 (2026-12-31)

Runs 52978205421 (Windows) and 52978209338 (Ubuntu 24.04). F1, L1 to L4, G1 and G2 are met on both. The points of F1 that slide are at most 4.9e-16 m off their first triangles, the rim 2.25e-3 m. With addendum 2 every row has been met on both systems but B2, which the checks of the pull request decide. The planted faults of S2, G1 and L1 have not run yet.
