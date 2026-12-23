# ADR 1353: F-1268 registration: symmetry planes and swept volumes that do not depend on the mesh numbering, on every path

Status: **REGISTERED 2026-12-22, written before any code of F-1268 and before any run of its checks.** Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1268-numbering-independence.md)
(`docs/adr/briefs/f1268-numbering-independence.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1268-numbering-independence` at be2bcb4f1, which is the fixed commit of every comparison. Scratch folder `E:/projects/cfd/w49i-work/f1268-scratch`.

Size (agent): done; 0; 1; 1; 400000

## Why

[ADR 1297](1297-f1044-registration-a-run-that-does-not-depend-on-the-mesh-numbering.md) found two places where a result depends on how the mesh is numbered, and
switches both off for deforming rotor walls alone:

- **C1, the plane.** `laplacian` adds the explicit non-orthogonal flux of a boundary face only where the coefficient `a` is exactly 0. On a symmetry plane normal to an axis `a = 1 - n_k^2` is 0 or `1e-16`, by the last bit of the face area.
- **C2, the cut.** The quad swept by an edge is cut along the diagonal that the numbers of its two points give.

## What was read

ADR 1297 whole; the entry of F-1268 in `docs/roadmap.json`; the tolerance table. Code: `motion.rs`, `mesh.rs` (`polygon_geometry`), `sliding.rs`, `sliding_periodic.rs`, `layering.rs` of rcfd-mesh; `bc.rs`, `diffusion.rs`, `convection.rs`, `simple.rs`, `coupled.rs`,
`pimple.rs`, `pimple/fractional.rs`, `ale.rs`, `smoothing.rs`, `motion_mesh.rs` and `motion_mesh/deforming.rs`, `sliding.rs`, `sliding_periodic.rs`, `fsi.rs`, `cosim.rs`, `overset.rs`, `compressible.rs` of rcfd-fv; `dynmesh.rs` and `sim.rs` of rcfd-api; `sliding_point_numbering_f1044.rs`; `baseline_hashes.rs`.
Nothing was built or run, and no number below comes from a probe.

## The paths

| Path | What F-1044 gives | What is missing |
| --- | --- | --- |
| Steady solver (`SimpleSolver`) | nothing | C1 in the momentum equation. No mesh motion, so no C2 |
| Transient solver (`PimpleSolver`: PISO, PIMPLE) | `PimpleSettings::rounded_symmetry` in the momentum predictor | a check without mesh motion; no case can ask for it |
| Transient solver, fractional step | nothing: the field is not read there | C1 in its predictor |
| Plain sliding (`SlidingJoin`, annulus) | `SlidingMesh::set_edge_cut` in the mesh | nothing calls it for this join; no check |
| Periodic sliding (`SlidingJoin`, sector; planar slider) | C1 by the solver | C2: `PeriodicSlidingMesh` has no cut |
| Layering (`step_layered` of the case; the loop of ADR 0213) | C1 by the solver; `move_mesh_cut` | a case cannot ask for it; no check |
| Smoothing (`MovingMesh`, `fsi::strong_step`) | C1 by the solver; `move_mesh_cut` | C2 in both; and **C1 again in the smoothing equation itself** |
| Layering and smoothing of a compressible run | nothing | C2 in `CompressibleSolver::step_ale` |

Three things follow from the code and were not in ADR 1297:

- **The smoothing depends on the numbering by C1 as well.** `smooth_displacement` gives a sliding patch the `Symmetry` condition and calls the same `laplacian` with gradients. Where the cells of the initial mesh are tilted against that patch, the points move elsewhere by the last bit of a face area. ADR 1297 did not see it because the
  rotor of P3 is not tilted in its reference position. So the switch is needed there too, and without it the acceptance is not met on a smoothing mesh.
- **C2 cannot act on a layering mesh or on the planar slider.** In a layering step the points of one plane move by one vector along x. An edge in that plane sweeps a parallelogram, an edge along x a segment of its own line, and every other point rests. In the planar slider all points of the rotor move by one vector. A parallelogram has the same volume
  under it whichever diagonal cuts it, so both cuts agree to rounding. The opt-in is passed there for uniformity; the row L0 checks the claim, and what separates numberings on a layering mesh is C1 alone.
- **On a plain or periodic sliding mesh C2 needs edges that are neither parallel nor normal to the axis**, for the same reason: the acceptance says "inclined edges".

Why the bit flips on a mesh whose plane is exactly normal to an axis: the unit normal is `S (1/|S|)`, and `x (1/x)` is not 1 for every `x`. The last bit of `S` depends on the order in which the triangles of a face are summed, so on its first corner.

## Design

- **D1, one setting for the transient paths.** New field `PimpleSettings::edge_cut: EdgeCut`, default `ByNumber`. It is read by whatever moves the mesh of that solver: `MovingMesh`, `SlidingJoin` (annulus and sector), `fsi::strong_step` and the layered step of a case. `PimpleSettings::independent_of_numbering(on)` sets it and `rounded_symmetry` together.
- **D2, the steady solver.** New field `SimpleSettings::rounded_symmetry`, default off, with the bound `1e-12` of `pressure_bc` in the momentum equation. One helper, `bc::round_fixed_values`, holds the rule.
- **D3, the fractional step** reads `PimpleSettings::rounded_symmetry` in its predictor.
- **D4, the sector mesh.** `PeriodicSlidingMesh::set_edge_cut`, as `SlidingMesh` has.
- **D5, the smoothing.** `smooth_displacement_rounded`, `smooth_displacement` with C1 by tolerance; `MovingMesh::set_independent_of_numbering(on)` asks for it. The technique computes its points without the solver, so it needs a switch of its own.
- **D6, the compressible step.** New field `CompressibleSolver::edge_cut`, default `ByNumber`, in both forms of `step_ale`. Its walls and planes have no coefficient `a`, so C1 does not exist there.
- **D7, a case.** `Simulation::set_independent_of_numbering(on)` sets all of these for a steady, transient or compressible run, sliding and dynamic meshes included. Refused by name, with the run unchanged: the coupled, variable-density and VOF solvers and an overset run, whose momentum equations are not covered. No case key: it would change the schema golden; proposed as a follow-up.
- **D8, the deforming rotor.** `DeformingRotorJoin::independent_of_numbering` sets `rounded_symmetry` off in steps without displacement. With `PimpleSettings::edge_cut = Mean` it leaves it on, so D7 also holds for such a case. Without D7 it is as before, bit for bit.
- **D9, defaults.** Every new switch is off and the code behind it is not reached, so no default bit changes.

## Set-ups

*Renumbered* is that of ADR 1297: the same cells and faces in the same order, the points in a random order and every face loop started at a random corner, by its generator with the seeds 1 and 2. Differences are the largest of a field over the largest value of the reference. Unless said: central convection, two non-orthogonal
correctors, momentum to `1e-14` or `1e-13` relative, pressure to `1e-16` or `1e-13` (the controls of ADR 1297), `nu = 0.1`.

- **B, a tilted box.** `box_mesh([8, 6, 5], [2, 1, 0.8])` with `x += 0.3 sin(pi x / 2) z / 0.8` and `y += 0.1 sin(pi y) z / 0.8`: every line across the box is tilted and the six sides stay planes. The smallest `dx'/dx` is `1 - 0.15 pi = 0.53`, the smallest `dy'/dy` is `0.69`. Inflow `(1 + 0.5 y cos(pi z / 0.8), 0, 0)` at `xmin`, zero gradient and `p = 0` at `xmax`, a wall at `ymin`, symmetry at `ymax`, `zmin` and `zmax`.
- **S**: B, SIMPLE (0.7, 0.3), 60 iterations, linear-upwind convection. The number is fixed, not converged, so the linear solves stay above rounding.
- **T**: B, PISO, 20 steps of 0.02 from `(1, 0, 0)`. **TF**: the same with the fractional step.
- **P, a rotor with inclined edges.** The blocks of P3 (ADR 1294), 48 x 4 x 2 and 40 x 4 x 3 cells, the rotor block twisted: each point turned about the axis by `0.8 (z/0.4)(1.5 - r)/0.5` rad. The twist is zero at the interface and keeps the end planes. `q = 2 pi/240`; the rotor starts at `0.25 q` and turns by `2.5 q` in each of 25 steps of 0.02, so the nodes stay `0.25 q` apart or more. Inner wall turning, `p = 0` and zero gradient outside, symmetry at the ends, start `(x/2, -y/2, 0)`.
- **Q, its sector.** `annulus_3d_sector`, 60 degrees, 8 x 4 x 2 and 7 x 4 x 3 cells, the same twist and conditions, `q = pi/168`, from `42.25 q` by `2.5 q` in each of 25 steps, so the rotor passes the pitch (`56 q`) once and re-images. Start at rest.
- **L, layering.** An `ExtrudedStack` of 8 layers, length 1, thresholds 0.4 and 1.6, over `Section::rect_triangles([4, 3], [1, 0.8])` with its points moved by `y += 0.1 sin(pi y) z / 0.8`, `z += 0.05 sin(pi z / 0.8) y`. The piston moves by `-t` for 20 steps of 0.01 (two layers are removed), the loop of ADR 0213, symmetry on the four sides, `p = 0` at `xmin`, start `(0, 0.5 sin(pi y) cos(pi z/0.8), -0.4 cos(pi y) sin(pi z/0.8))`.
- **M, smoothing.** B, `MovingMesh` with the wall `ymin` turning about `(1, 0, z)` by `0.1 sin(4 t)` rad, all other patches sliding, 20 steps of 0.02.
- **C, compressible.** `box_mesh([5, 4, 3], [1, 0.8, 0.6])`, 20 steps of 0.002 in which every point moves at random by up to 0.03 (ADR 1297 N1), slip walls, start `rho = p = 1`, `u = (0.1 y, 0.1 x, 0)`.
- **K, from the case file.** B written as a Gmsh file, as it is and with its nodes in a random order (seed 1), and run through `Simulation`, 10 steps or iterations: `simple`; `piso`; `piso` with M's motion as expressions; `piso` with `ymin` on a hinge body (initial speed 0.4 rad/s, inertia 1000, strong coupling). And the layering case of the generator, `section = "triangles"`, 7 x 4 x 3 cells of 1 x 0.7 x 0.9, L's motion and swirl.

## Checks

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| S1 S with the opt-in, two renumberings: velocity, pressure | `<= 1e-12` each | the acceptance | 1e-13 | 10 | code verification |
| T1 T; TF1 TF, likewise | `<= 1e-12` each | the acceptance | 1e-13 | 10 | code verification |
| P1 P, likewise | `<= 1e-12` each | the acceptance | 1e-13 (ADR 1297 N3: `6.3e-14`) | 10 | code verification |
| Q1 Q, likewise; one re-imaging | `<= 1e-12` each | the acceptance | 1e-13 | 10 | code verification |
| L1 L, likewise; two layers removed | `<= 1e-12` each | the acceptance | 1e-13 | 10 | code verification |
| M1 M, likewise, and the points of the last mesh | `<= 1e-12` each | the acceptance | 1e-13 | 10 | code verification |
| C1 C: the five conserved variables | `<= 1e-12` each | the acceptance | 1e-14 | 100 | code verification |
| X1 control of each row above: velocity (C: conserved variables) of the renumbered run without the opt-in against the first run without it, each renumbering | `>= 1e-9` | the acceptance, "differ without it": a thousand times its limit | 1e-6 (ADR 1297: `1.2e-5`) | 1000 | code verification (negative control of S1, T1, TF1, P1, Q1, L1, M1 and C1) |
| X2 control: P, Q and C with C1 alone cured, `ByNumber`; velocity, the larger of two renumberings | `>= 1e-9` | as X1 | 1e-7 (ADR 1297: `9.5e-7`) | 100 | code verification (negative control of P1, Q1 and C1: the edges do warp) |
| X3 control: M1 without D5 alone: the points | `>= 1e-9` | as X1 | 1e-6 | 1000 | code verification (negative control of M1) |
| L0 every step of L: the two cuts' swept volumes over the mean cell volume | `<= 1e-12` | tolerance table row 2 | 1e-16 | 1e4 | code verification |
| G balance of every cell in P, Q (`gcl_residual` of the join's record) with the opt-in | `<= 1e-12` | ADR 1297 M1 | 1e-14 | 100 | code verification |
| K1 K from the files, four runs with `set_independent_of_numbering(true)`: velocity, pressure | `<= 1e-12` each | the acceptance | 1e-13 | 10 | code verification |
| K2 control: K1 without the call, velocity | `>= 1e-9` | as X1 | 1e-6 | 1000 | code verification (negative control of K1) |
| K3 the layering case with the call against without it, velocity | `>= 1e-9` | as X1: the call reaches the layered step | 1e-6 | 1000 | code verification |
| K4 the coupled solver refuses the call by name; its next iterations have the bits of a run without the call | refused; equal bits | D7 | as stated | exact | code verification |
| D1 `baseline_hashes`; `sliding_point_numbering_f1044` with its ignored N4; `motion_mesh_bits_f1065`; `sliding_deforming_case_f1044`: all unedited | pass | rule 3; ADR 1297 N4 | pass | exact | unchanged default output |
| D2 `--lib` of rcfd-mesh, rcfd-fv, rcfd-api; `ale_gcl`, `ale_flows`, `layering_f257`, `mesh_smoothing`, `strong_fsi_f251`, `w34c_symmetry`, every `sliding_*` file of rcfd-fv; `tree_wiring_f259`; `docs_site` | pass | rules 3 and 7 | pass | exact | unchanged default output |
| H the list for the maintainer (below) | made; no limit | the acceptance | - | - | unchanged default output |
| F rustfmt, clippy (`-D warnings`, all targets) of the three crates; `process_report.py --check` | clean; the last may name `docs/adr/index.md` and `docs/reference-data.md`, as at the base | rules 7, 9 | clean | exact | code verification |

These rows show that the numbering does not matter, not that a step is right: ADR 1297 N1 and N2 show that for the cut. The bits of a default run are held by D1 and D2.

The least certain estimates are X1 for S and T, where the size of the term dropped by one bit is not known on this mesh, and X2.

**H, the list of baseline hashes.** In a copy with a build folder of its own the defaults are changed in three builds: C1 (`rounded_symmetry` true in `SimpleSettings` and `PimpleSettings`, the smoothing by tolerance), C2 (`EdgeCut::Mean` the default), and both. In each run `baseline_hashes` and every test file that records hashes or digests of a flow with a symmetry plane, a slip wall or a moving
mesh. The files are found by a search for recorded 64-bit values and named in the addendum with the hashes that moved. By reading I expect **none of the ten baselines of `baseline_hashes.rs` that run**: the cavities, the heated cavities and `kepsilon_channel` have no symmetry plane; `packed_bed` has one, but upwind convection and no non-orthogonal corrector,
so no gradient reaches the term; `sod` and `wedge` are compressible and do not move. The list may therefore consist of hashes in other test files.

### Mutations

In a copy with a build folder of its own; the unmutated copy must pass.

- MU1 the steady solver ignores its switch: S1. Committed as `numbering_paths_f1268.mutation.patch`.
- MU2 the fractional step ignores the switch: TF1.
- MU3 `SlidingJoin` does not pass the cut to the annulus: P1. MU4 not to the sector: Q1.
- MU5 `MovingMesh` moves by the numbers: M1. MU6 `MovingMesh` smooths without D5: M1.
- MU7 `step_ale` of the compressible solver by the numbers: C1.
- MU8 `Simulation::set_independent_of_numbering` does not reach the smoothing: K1. Committed as `numbering_case_f1268.mutation.patch`.
- MU9 `strong_step` by the numbers: K1, the hinge.
- MU10 `edge_cut` defaults to `Mean`: D1 or D2.

## Decision rule

**done** when every row is met in its one registered run, H is made and each mutation is caught. A missed row is diagnosed and becomes an ignored `*_known_miss` test with its limit; a missed row S1 to M1, C1 or K1 leaves the item **partial**. A miss of X2 alone, on one of its three set-ups, says that the set-up does not separate the two causes; it is recorded and
the matching mutation row decides. A fault of the library found by a row is recorded by an amendment with its cause before any fix.

## Not covered

Another order of the cells or faces. The coupled steady solver: read, not run; its own form assembles the diffusion without gradients, so C1 cannot act, and its form for a segregated fixed point is derived for conditions that are the same for every component, which a symmetry plane is not. The variable-density, VOF and viscoelastic solvers, overset meshes and
co-simulated flows. The smoothing inside `RotorDeformation`: a rotor tilted in its reference position and deformed still depends on the numbering by C1 of the smoothing, also in a case, since a case with wall displacement takes the switches of ADR 1297 by default and a change there would change its bits (a follow-up). Turbulence models with the opt-in: their scalars have a zero gradient on a plane, so C1 does not reach them, but no row runs one. BDF2.

## Open questions for the maintainer

1. Which defaults change, if any, once the list H exists. Options: (a) none, the opt-in stays; (b) C1 alone; (c) both. My recommendation waits for the list. No default changes in this item.

## Amendment 1 (2026-12-22, before any build or run)

Found by arithmetic while writing the tests. No limit changes.

- **P and Q, the twist** is `0.2 (z/0.4)(1.5 - r)/0.5` rad, not `0.8`. With `0.8` the edges of the inner wall lean by 63 degrees, and at the interface the line between two cell centres can pass the limit of 70 degrees at which the join refuses its step. With `0.2` they lean by up to 27 degrees, and the interface stays near 64 degrees at worst.
- **C, the motion** is up to 0.003 in steps of 0.02. With 0.03 in 0.002 the walls would move at up to 30 m/s, 25 times the speed of sound of the start state. Now it is at most 0.3 m/s. The two cuts still differ by about `1e-5` of a cell.
- **K, the renumbered file** has its nodes in a random order and each hexahedron written from a random corner of its lower face. The order of the nodes alone leaves the first corners of the faces as they are, so C1 could not act and K2 would control nothing.
- **Names.** In the tables `C1` is also a row, that of the compressible step. Where a text speaks of a cause, C1 is the plane and C2 the cut; the mutation MU7 and the rows X1 and X2 mean the row.

## Amendment 2 (2026-12-22, before any build or run)

**L runs 22 steps, not 20.** The first layer goes in step 8 (height 0.045 against the threshold 0.05), the merged layer of 0.17 falls to 0.05, the threshold itself, in step 20 and to 0.04 in step 21. With 20 steps the second removal would hang on the last bit of the threshold; with 22 there are two. No limit changes.

## Amendment 3 (2026-12-22, after the registered run of K, before the corrected run): K2 of the hinged body has no value

In the registered run on 861a33550 every row of `numbering_paths_f1268.rs` was met, and K1 (four runs), K3, K4 and K2 of the steady, transient and smoothed runs. **K2 of the hinged body missed**: the run without the call stopped in step 2, because its strong coupling did not converge in 20 iterations (1.97e-6 against the tolerance 1e-8), so there was
no difference to measure. Its limit stays; the row stays as the ignored `k2_the_hinged_body_known_miss`.

**Cause**, from a diagnostic run outside the registered one, on a temporary test file that is not committed: without the call neither file converges in step 2 (7.8e-7 and 1.97e-6 after 20 iterations), with it both converge in all ten steps. The two runs differ in the call alone. My reading, not separated in a run of its own: the sub-iterations move the mesh a little each time, the last bit of the
area of a symmetry face changes with it, and without the call its coefficient is then zero in one iterate and 1e-16 in the next. The force the coupling iterates on so jumps by a small amount that does not shrink. That is the fault this item is about, in a stronger form than the numbering: the default run depends on it from iterate to iterate. The default does not change here.

**Corrected row**, one run. Its outcome is known from the diagnostic run (1.4e-4), so it documents the cause and is no blind test:

| Id | Check | Limit |
| --- | --- | --- |
| K2b | K2 of the hinged body with `at_cap = "continue"` in both runs without the call: velocity | `>= 1e-9` |

No library line and no limit changes. K1, K2 of the other three runs, K3 and K4 run again with it, since their test file changes.

## Amendment 4 (2026-12-22, after MU8, before the run of K5): K1 is blind to the smoothing

The corrected run of amendment 3 met K1, K2 of three runs, K2b, K3, K4, D1 and D2, and MU1 was caught. **MU8 was not caught by K1**, the row named for it: with the switch of the smoothing taken out of the case's run, K1 of the smoothed run is met all the same.

**Cause**, from a diagnostic on a temporary test file that is not committed: starting a hexahedron from another corner of its lower face changes the first corner of the loops on `zmin` and `zmax` only. Of all the plane patches the coefficient of zero changes on `zmax` alone, on 0 to 2 of 48 faces for the seeds 1 to 5, and there it belongs to the z
part of the displacement, which is zero for a rotation about z. The planes that the smoothing reads (`xmin`, `xmax`, `ymax`) have the same coefficients in both files. So the renumbered file does not test the smoothing; the library row M1 with its control X3 does, by loops that start at any corner. The library is not at fault.

What remains open is only whether the call reaches the smoothing of a case. **New row**, one run, then MU8 against it:

| Id | Check | Limit | Source | Estimate |
| --- | --- | --- | --- | --- |
| K5 | the smoothed run of K on the first file with the call against without it: the points of the last mesh, over the largest coordinate | `>= 1e-9` | as K3 for the layered step; the points follow from the prescribed motion and the smoothing alone, so without the reach they are equal bits | 1e-7, from X3 |

No library line and no limit changes. The first line of the committed patch of MU8 names K5 from now on.

## Amendment 5 (2026-12-22, after MU9, before the run of K6): the hinged body of K hardly moves

MU2 to MU8 were caught. **MU9 was not caught by K1**, the row named for it: with the strong step cutting by the point numbers, K1 of the hinged body is met all the same.

**Cause**, from a diagnostic on a temporary test file that is not committed, with and without MU9: in the ten steps the hinged body moves its wall by `1.1e-5` of the box, against `3.0e-2` for the prescribed rotation of the smoothed run. The initial speed of 0.4 rad/s that the set-up gives does not act. By reading: `Body::new` recomputes the angular velocity of a hinge
or of a rotation about an axis from the rate of its angle, which starts at zero, so the key `dynamic_mesh.six_dof.angular_velocity` is dropped without a word. The volume between the two cuts is of second order in the motion, so here it is below rounding. The two files do number their points differently (72 of 378), though less than intended: the reader numbers
the points by their first use in the elements, so the random order of the nodes in the file is undone and only the first corners of the hexahedra count.

So K1 of the hinged body, though met, says little about the cut of the strong step, and its set-up is not the one registered. The dropped key is a fault of the library outside this item: it is not mended here, and the addendum names it as a follow-up.

**New row**, one run, not run before, then MU9 against it. The body is that of K with a torsion spring (`torsion_stiffness = 40000`, `torsion_rest_angle = 0.1`, inertia 1000) in place of the initial speed, so it turns by about `0.1 (1 - cos(6.32 * 0.2)) = 0.07` rad:

| Id | Check | Limit | Source | Estimate |
| --- | --- | --- | --- | --- |
| K6 | the turning hinged body from the two files with the call: velocity, pressure | `<= 1e-12` each | the acceptance, as K1 | 1e-14 |
| K6 | its points have moved, over the largest coordinate | `>= 1e-2` | the smoothed run moves by 3.0e-2 | 2e-2 |

If MU9 is not caught by K6 either, that is recorded as a mutation that no row catches. No library line and no limit changes.

## Amendment 6 (2026-12-22, after K6 and MU9, before the run of V1): the files of K cannot show the cut

K6 was met (velocity 6.3e-16, pressure 3.6e-15, motion 2.9e-2), and **MU9 was not caught by K6 either**. By the rule of amendment 5 that stands as a mutation that no row of K catches. The cause that amendment 5 names is true of K1 but was not the whole cause.

**The rest of the cause**, counted by a diagnostic on a temporary test file that is not committed: of the 660 edges of the mesh within a level of z, 36 have their two points in the other order in the renumbered file; of the 315 edges between two levels, none. The reader numbers the points by their first use, and the cells are written level by level, so the lower end of an edge between
levels always comes first. A rotation about z moves the edges within a level in their own plane, where both cuts sweep the same volume. So for every run of K the two files are cut alike with or without the call, and K1 and K6 test the planes only. The cut of the smoothed and the sliding paths is tested by M1, P1 and Q1 of the library, whose points are in a random order. **The strong step had no such row.**

**New row** in `numbering_paths_f1268.rs`, one run, not run before, then MU9 against it:

- **V, the strong step.** M with the wall `ymin` on the hinged body of K6 (mass 1000, inertia 1000, hinge along z through `(1, 0, 0)`, torsion spring 40000 with the rest angle 0.1), `strong_step`, tolerance 1e-8 with force and moment scales 1, at most 20 iterations, 10 steps of 0.02.

| Id | Check | Limit | Source | Estimate |
| --- | --- | --- | --- | --- |
| V1 | V with the opt-in, two renumberings: velocity, pressure, points of the last mesh | `<= 1e-12` each | the acceptance, as M1 | 1e-14 |
| V1 X1 | control: without the opt-in, velocity | `>= 1e-9` | as X1 | 1e-4, from K2b |

It is written after the misses and says so; it is not one of the rows registered before the first run. No library line and no limit changes. The files of K stay as they are.

## Addendum 1: results (2026-12-23)

"Registered" is the run on 861a33550. The library source has not changed since. The case file ran again after amendments 3, 4 (K5 alone) and 5, the library file after amendment 6; the rows of the registered run gave the same digits. Each range is over both renumberings.

| Check | Limit | Result | Met |
| --- | --- | --- | --- |
| S1 velocity; pressure | `1e-12` | `<= 1.2e-15`; `<= 9.5e-16` | yes |
| T1 | `1e-12` | `<= 1.1e-15`; `<= 6.3e-15` | yes |
| TF1 | `1e-12` | `<= 8.0e-16`; `<= 2.9e-15` | yes |
| P1 | `1e-12` | `<= 2.7e-15`; `<= 1.5e-13` | yes |
| Q1 | `1e-12` | `<= 3.1e-15`; `<= 4.7e-13` | yes |
| L1 | `1e-12` | `<= 1.2e-15`; `<= 5.7e-15` | yes |
| M1, with the points | `1e-12` | `<= 1.8e-15`; `<= 7.4e-15`; `<= 1.4e-16` | yes |
| C1 conserved variables | `1e-12` | `<= 1.1e-15` | yes |
| X1 controls: S; T; TF; P; Q; L; M; C | at least `1e-9` | 8.5e-5, 3.6e-5; 5.8e-5, 8.3e-5; 3.7e-5, 8.1e-5; 9.5e-3, 8.6e-3; 3.6e-3, 3.6e-3; 1.8e-5, 1.1e-4; 2.8e-4, 1.3e-4; 2.8e-4, 2.3e-4 | yes |
| X2 the planes alone: P; Q; C | at least `1e-9` | 9.526e-3; 3.619e-3; 2.817e-4 | yes |
| X3 the points of M without D5 | at least `1e-9` | 1.43e-7, 1.07e-7 | yes |
| L0 the two cuts in L | `1e-12` | 0 | yes |
| G balance: P; Q | `1e-12` | 4.6e-15; 5.5e-15 | yes |
| K1 steady; transient; smoothed; hinged body (velocity, pressure) | `1e-12` | 1.1e-15, 6.8e-16; 8.4e-16, 3.1e-15; 1.0e-15, 1.3e-15; 8.3e-16, 4.5e-15 | yes, but see MU8 and MU9 |
| K2 control: steady; transient; smoothed | at least `1e-9` | 8.8e-5; 7.3e-5; 1.3e-4 | yes |
| **K2** hinged body | at least `1e-9` | **no value**: the run without the call stops in step 2 | **no** |
| K3 the layering case | at least `1e-9` | 4.3e-3 | yes |
| K4 the coupled solver | refused; equal bits | as stated | yes |
| D1, with N4 | 0 failed | 33 passed, 0 failed, 3 ignored; N4 passed | yes |
| D2 | 0 failed | 368, 142 and 13 passed, 0 failed | yes |
| F | clean | rustfmt and clippy clean; `process_report.py --check` names the two files of the base | yes |

Rows written after the first run, none of them blind to what had happened before:

| Check | Limit | Result | Met |
| --- | --- | --- | --- |
| K2b the hinged body, going on at the cap | at least `1e-9` | 1.442e-4 (known beforehand) | yes |
| K5 the call reaches the smoothing | at least `1e-9` | 1.313e-7 | yes |
| K6 a hinged body that turns: velocity; pressure; motion | `1e-12`; `1e-12`; at least `1e-2` | 6.3e-16; 3.6e-15; 2.9e-2 | yes |
| V1 the strong step: velocity; pressure; points | `1e-12` | `<= 1.9e-15`; `<= 5.3e-15`; `<= 7.0e-17` | yes |
| V1 X1 control | at least `1e-9` | 1.8e-4, 2.5e-4 | yes |

**Mutations.** Caught by the row named for them: MU1 to MU7 and MU10 (five tests of `motion_mesh_bits_f1065`). **MU8 and MU9 were not caught by K1**, and MU9 not by K6 either. K5 catches MU8, V1 catches MU9 (1.9e-7 and 1.6e-7 in the velocity). In every case the test without the mutation passed first in the same copy.

**What the rows from a case file show.** The renumbered files change the planes only; by the way the reader numbers the points they cannot show the cut (amendment 6). That the call hands the cut on is seen in the code and by the library rows, not by a case run. The call for a compressible case is in no row either: C1 sets the field of the solver.

### H: what a changed default would move

A list for the maintainer; nothing was changed for it. 59 test files hold a recorded hash or digest and name a symmetry plane, a slip wall or a moving mesh, or are `baseline_hashes`. In the unchanged copy 437 of their tests pass, none fails and 98 are ignored, so **a record inside an ignored test is not on the list**. The search is by words: a file it does not find is not on it either.

**No test of `baseline_hashes.rs` that runs moves, in any of the three builds.** The tests that record a result and fail:

| File | Test | Planes | Cut | Both |
| --- | --- | --- | --- | --- |
| rcfd-fv `compressible_ale_f258_records` | `r2_smoothing_with_a_static_outlet_record` | - | moves | moves |
| | `r3_rigid_motion_with_a_pulse_record` | - | moves | moves |
| rcfd-api `cylindrical_interface_w44b` | `t4_annulus_interface_case_without_the_keys_is_bit_identical` | moves | - | moves |
| `inertia_inside_project_f1261` | `e1_cases_inside_the_project_keep_their_bytes` | moves | moves | moves |
| | `e2_without_a_sandbox_nothing_changes` | moves | moves | moves |
| `motion_files_default_f1072` | `w0_a_sliding_run_without_motions_writes_the_files_of_the_base` | moves | moves | moves |
| `motion_mesh_bits_f1065` | `b1_annulus_constant_speed_keeps_its_bits` | moves | moves | moves |
| | `b2_sector_constant_speed_keeps_its_bits` | moves | moves | moves |
| | `d2_prescribed_rigid_rotation_and_translation_keep_their_bits` | - | moves | moves |
| | `d3_six_dof_loose_smoothed_keeps_its_bits` | - | moves | moves |
| | `d5_six_dof_strong_keeps_its_bits` | - | moves | moves |
| `sliding_named_interface_f1031` | `b1_generator_sliding_runs_keep_their_bits` | moves | moves | moves |
| `sliding_sector_named_interface_f1092` | `b1_cases_without_the_named_sector_keep_their_bits` | moves | moves | moves |
| `turning_wall_shaft_f1224` | `b_bits_of_the_cases_the_item_leaves_alone` (three hashes) | moves | moves | moves |
| `wall_pressure_defaults_flip` | `x1_explicit_old_value_equals_the_old_default` | - | moves | moves |
| Tests | | 9 | 14 | 15 |

Two more tests fail without a recorded hash. `sliding_point_numbering_f1044` N3 (planes, both): its control asks that the default run depends on the numbering, and with the planes cured one of its two orders no longer does (6.4e-15). `sliding_deforming_case_f1044` Z1 (planes alone, cut alone, not both): it compares a run with a zero wall displacement, which takes both switches already, with the plain run.

**Recommendation for open question 1**, now that the list exists: (c), both, as an item of its own, since the planes alone leave P, Q and C as dependent as before (X2), no baseline of `baseline_hashes` moves, and the default can keep a strong coupling beside tilted planes from converging (amendment 3). It needs the approval of 15 recorded results and of the two tests above. Until then (a), the default stays.

**Deviations.** The diagnostic runs of amendments 3 to 6 were outside the registered run, on temporary files that are not committed. The script stopped four times (K2, MU8, MU9 twice); after each the later steps ran, the passed steps not again. The user page says that a strong coupling may need the call.

**Found beside the item.** `dynamic_mesh.six_dof.angular_velocity` is dropped without a word for `hinge` and `about_axis` (amendment 5): seen in a run and read in the code, not mended here.

Size (actual): partial; 4; 1; 1; about 700000

Decision: **partial** by the registered rule: K2 of the hinged body missed, and MU8 and MU9 were not caught by the row named for them. The clauses of the acceptance hold: the opt-ins exist on every path it names, the tilted box and the rotors give the same result within 1e-12 with them and differ without, the list is made, no default changed. The misses are in a control and in two rows from a case file, not in S1 to C1.

### For the lead: roadmap entries

> status: partial

> ADR 1353, 2026-12-23, partial by its own rule, with the acceptance met: opt-ins in the library, no case key, default runs bit for bit as before. SimpleSettings::rounded_symmetry (new) takes the symmetry-plane coefficient below 1e-12 as zero in the steady solver, PimpleSettings::set_independent_of_numbering does it with the mean cut EdgeCut::Mean in the transient solver with a sliding, periodic sliding, layered or smoothed mesh and in the strong coupling, MovingMesh::set_independent_of_numbering in the smoothing, CompressibleSolver::edge_cut in the compressible step; Simulation::set_independent_of_numbering asks for all of it. A tilted box and rotors with inclined edges give the same result for two random renumberings with random first corners within 4.8e-13 (limit 1e-12) and differ by 1.8e-5 to 9.5e-3 without the opt-in. The list of recorded results a changed default would move: none of baseline_hashes; 9 tests for the planes, 14 for the cut, 15 for both.

> gap: Missed: control K2 of the hinged body has no value, since without the opt-in its strong coupling does not converge (it does with it); MU8 and MU9 were not caught by the row named for them, K5 and V1, written after, catch them. The renumbered case files show the planes only, not the cut. No case row for the compressible run. Not covered: smoothing inside RotorDeformation, another order of cells or faces, variable-density, VOF, coupled, overset. No case key.

> Follow-up `six-dof-initial-angular-velocity` (The initial angular velocity of a hinged body or a body about an axis is used or refused; after F-1268): Every limit not stated here is registered in the ADR before the run. Today dynamic_mesh.six_dof.angular_velocity is dropped without a word when rotation is hinge or about_axis (Body::new recomputes it from the rate of the angle, which starts at zero; ADR 1353 amendment 5). The component along the axis becomes the initial rate of the angle, and a component across the axis is a located error. A hinged body without load turns by the rate times the time to rounding, for both integrators and both couplings; the same for about_axis. Cases without the key or with zeros keep their bits. Existing tests and cases that set the key on such a body are listed with what changes for them before the change is made.

> Follow-up `numbering-independence-default` (Numbering independence by default: the decision and the recorded results it moves; after F-1268): Every limit not stated here is registered in the ADR before the run. The maintainer decides on the list of ADR 1353, addendum 1: no default changes, the planes alone, or the planes and the cut. For the chosen default the named recorded results are recorded again with the approval of each, no other test changes, baseline_hashes stays as it is, the old behaviour stays available, and the user page and the changelog say what moves and by how much.

> Follow-up `numbering-independence-case-key` (A case key for a run that does not depend on the mesh numbering, and the smoothing inside the deforming rotor; after F-1268): Every limit not stated here is registered in the ADR before the run. An optional key, absent by default, calls Simulation::set_independent_of_numbering; a case with it gives the bits of the library run, the solvers that ADR 1353 refuses give located errors, a case without it keeps its bits. The smoothing inside RotorDeformation takes the planes by the same switch: a rotor tilted in its reference position and deformed gives the same result within 1e-12 for two renumberings. The renumbered case files number the ends of the edges between levels in both orders, so a mutation of the cut is caught from a case file; one row runs a compressible case.

## Addendum 2 (2026-12-23): one follow-up is an item already

The dropped `dynamic_mesh.six_dof.angular_velocity` of a hinged body or a body about an axis (amendment 5) is F-1278, registered in ADR 1330, which waits for the maintainer. The follow-up `six-dof-initial-angular-velocity` of addendum 1 is withdrawn, also from the proposal file. The other two stay.

## Amendment 7 (2026-12-23, before the code and the run of K7 and K8): two rows asked for by the lead

The lead accepted F-1268 as partial and asked for two more rows, each registered here and run once: a control on a hinged body whose strong coupling converges without the call, on a case not run before, and a compressible case through `Simulation::set_independent_of_numbering`. If both are met the item becomes done; the misses of K2, MU8 and MU9 stay on record as they are.

**The files.** Those of K cannot show the cut (amendment 6). The second file of these rows also has each hexahedron, by a further random number, written upside down: its upper face first, seen from the other side. The cells, their order and the seed stay. Its first use then numbers the upper end of some edges between the lowest two levels first.

- **K7**: the body of K6 (torsion spring) with the coupling tolerance `1e-4` instead of `1e-8`. The jump of the force by which the default run failed to converge on K was `8e-7` and `2e-6`, so the coupling should converge in every step without the call; `at_cap` stays at its default, which stops a run that does not. The body without the call has not run from a file.
- **K8**: B from the files with `algorithm = "compressible"` (`hllc`, `tvd_van_leer`, `rk_order` 3, `cfl` 0.4), start `rho = p = 1`, `u = (0.3, 0, 0)`, slip walls all round, and the motion and smoothing of M; 10 steps.

| Id | Check | Limit | Source | Estimate |
| --- | --- | --- | --- | --- |
| K7a | without the call both files run all 10 steps, each coupling converged | converged | the lead's word: a control that has a value | converged |
| K7b | control: without the call, velocity of the two files | `>= 1e-9` | as K2 | 1e-4, from V1 X1 |
| K7c | with the call: velocity; pressure | `<= 1e-12` each | the acceptance, as K1 | 1e-14 |
| K8a | with the call: velocity; pressure; density | `<= 1e-12` each | the acceptance, as C1 | 1e-14 |
| K8b | control: without the call, velocity | `>= 1e-9` | as K2 | 1e-6 |

**Mutations.** MU9 against K7c. MU11, new: `Simulation::set_independent_of_numbering` leaves the cut of the compressible solver as it is, against K8a.

Before the run only these are looked at, on a temporary test file: that the two cases are accepted, and how many edges between levels change their order. No step is taken. If a row misses, its limit stays, it becomes a known miss and the item stays partial.

## Addendum 3 (2026-12-23): K7 and K8 are met, F-1268 is done

One run on 311d5a2ae of the whole case file: 8 passed, 0 failed, 1 ignored (the known miss of K2). The rows K1 to K6 are met as before.

| Check | Limit | Result | Met |
| --- | --- | --- | --- |
| K7a without the call every coupling converges | converged | 10 steps on both files, none stopped at the cap | yes |
| K7b without the call: velocity | at least `1e-9` | 1.726e-4 | yes |
| K7c with the call: velocity; pressure | `1e-12` | 1.1e-15; 2.7e-15 | yes |
| K8a with the call: velocity; pressure; density | `1e-12` | 9.5e-15; 2.8e-15; 2.0e-15 | yes |
| K8b without the call: velocity | at least `1e-9` | 5.5e-8 | yes |

Before the run, as amendment 7 allows: both cases are accepted, and 31 of the 315 edges between levels have the other order in the second file (none in the files of K). **MU9 is caught by K7c** (2.0e-8 in the velocity), so now from a case file too, **MU11 by K8a** (2.3e-8). Clippy is clean. No library line changed.

This closes two gaps that addendum 1 names: a case file now shows the cut, and a compressible case runs through the call. The two sentences on them in the follow-up `numbering-independence-case-key` are fulfilled and withdrawn.

Size (actual): done; 5; 1; 0; about 750000

Decision: **done**, by the lead's word that both rows met make it so. This is a decision after the registered run, not its rule: by the rule of the registration the item was partial. The misses of K2 (hinged body), MU8 and MU9 stay on record as they are.

### For the lead: roadmap entries (these replace those of addendum 1)

> status: done

> ADR 1353, 2026-12-23, done by the lead's decision after two more rows (amendment 7): opt-ins in the library, no case key, default runs bit for bit as before. SimpleSettings::rounded_symmetry (new) takes the symmetry-plane coefficient below 1e-12 as zero in the steady solver, PimpleSettings::set_independent_of_numbering does it with the mean cut EdgeCut::Mean in the transient solver with a sliding, periodic sliding, layered or smoothed mesh and in the strong coupling, MovingMesh::set_independent_of_numbering in the smoothing, CompressibleSolver::edge_cut in the compressible step; Simulation::set_independent_of_numbering asks for all of it. A tilted box and rotors with inclined edges give the same result for two random renumberings with random first corners within 4.8e-13 (limit 1e-12) and differ by 1.8e-5 to 9.5e-3 without the opt-in. The list of recorded results a changed default would move: none of baseline_hashes; 9 tests for the planes, 14 for the cut, 15 for both. On record: control K2 has no value for one hinged body, whose coupling does not converge without the opt-in (K7, a body that converges, differs by 1.7e-4 without it and by 1.1e-15 with it); mutations MU8 and MU9 were not caught by the row first named for them, later rows catch them. A compressible case through Simulation::set_independent_of_numbering agrees within 9.5e-15 and differs by 5.5e-8 without. Not covered: smoothing inside RotorDeformation, another order of cells or faces, variable-density, VOF, coupled, overset.

> Follow-up `numbering-independence-case-key` (A case key for a run that does not depend on the mesh numbering, and the smoothing inside the deforming rotor; after F-1268): Every limit not stated here is registered in the ADR before the run. An optional key, absent by default, calls Simulation::set_independent_of_numbering; a case with it gives the bits of the library run, the solvers that ADR 1353 refuses give located errors, a case without it keeps its bits. The smoothing inside RotorDeformation takes the planes by the same switch: a rotor tilted in its reference position and deformed gives the same result within 1e-12 for two renumberings.

> Follow-up `numbering-independence-default`: as in addendum 1.
