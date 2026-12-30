# ADR 1677: F-1576 registration: several bodies, ties and contact in the solid case file

Status: **REGISTERED 2026-12-27, written before any code of F-1576 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief [f1576-solid-bodies](briefs/f1576-solid-bodies.md) and under [the rules](../process/agent-rules.md), version 10. Branch `solid-bodies`. Base: 274b9df7b (F-1575 on `solid-temperature`).

Size (agent): done; 0; 0; 0; 400000

Acceptance (F-1576 of the item list of ADR 1665): "Bodies of one or several Gmsh files that share no node are joined by a tie or meet in contact, by named surfaces, each body with its own material. Two blocks tied on meshes that do not match carry a uniform stress within 3 percent at the joint and stretch within 0.1 percent (the limits of F-426). A ring pressed on a shaft, both in Tet10, gives the contact pressure within 2 percent of the closed form, and the same fit made by a temperature difference in place of an interference gives the same pressure within 2 percent. A bar against a stop across a gap follows the piecewise linear closed form within 1e-8. The result shows contact pressure and open gap on the surfaces, and the force of each contact in the report. A body that nothing holds is refused by name. The file gives the bits of the library. Friction is refused with a message that says it does not exist."

## What the library has, and what it lacks

It has: ties by node or by mortar rows between surface sets (`tie.rs`); frictionless contact with an augmented Lagrangian, load steps and faces of Hex8, Hex20, Tet4 and Tet10 (`contact.rs`); `assemble_parts`, which puts meshes side by side; temperature as a load of the linear contact driver, through the load vector.

It lacks, found by reading:

1. **Ties are ignored by the linear contact driver.** `prescribed_equations` skips `Constraint::Linear`, and nothing else reads it, so a model with a tie and a contact is solved without the tie and without a word. The same holds for rigid sets, cyclic constraints and elastic supports.
2. **No interference on quadratic faces.** `initial_gap` names nodes, and is refused for the contactor points of Hex20 and Tet10.
3. **The linear contact driver refuses tables of stiffness over temperature.** The static solve takes them.
4. **The multipliers of a mortar pair are not nodal pressures.** They are coefficients in a basis that is not dual and jump between corner and mid-edge nodes (ADR 0551, diagnosis 1). ADR 0571 recovers the pressure at the points of the faces, not at nodes.
5. No check names a body that is free to move; the driver ends with a pivot error, or with none.

## The keys

Four tables with a schema of their own (`bodies_schema`), as `[temperature]`. `schema()` and its digests stay. Without them a case takes every path it took.

```text
[bodies.shaft]                 # in the place of [mesh]; its sets are named shaft.<set>
file = "shaft.msh"             # with quadratic; or a box: element, origin, lengths, divisions, as in [mesh]

[ties.weld]
surfaces = ["a.top", "b.end"]  # the finer one first
method = "mortar"              # or "node_to_surface"
tolerance = 1.0e-5             # m; default 0.05 of the mean face size of the second

[contacts.fit]
surfaces = ["ring.bore", "shaft.outside"]
interference = 2.0e-5          # m, or gap = ...: added to the gap of the meshes
penalty = 1.0e15               # N/m^3; default 100 E/h

[contact_solver]               # steps (1), tolerance (m), search_distance (m), max_iterations (30)
```

`[ties]` and `[contacts]` also work with one `[mesh]` whose file holds several bodies. The element set `all` holds every body. All four go with `[analysis] type = "static"` alone; every other analysis and the tables that `[temperature]` refuses are refused at the key. With `[contacts]` so are `[solver]`, `[rigid_sets]`, `[supports]`, `[linear_constraints]`, `[cyclic]`, `[mesh_map]` and `[properties]`. `[contacts.<name>] friction` is a key only to be refused: "friction does not exist".

Defaults: penalty 100 E/h with the smaller Young's modulus of the two sides and h the root of the mean face area of the first surface; tolerance 1e-6 of the smallest h. The multipliers remove what the penalty leaves, so it moves the count of solves and not the answer. A side without an isotropic material needs `penalty`.

**The contactor of quadratic faces is the mortar one** (the question F-623 left to this item), and the file has no key for the other. With one gap per point of a face the points hold more conditions than the face has unknowns (ADR 0540), and nodal results need one gap per node. The library's own default stays.

## Library changes

- `ContactPair::offset`, added to every gap of the pair, on every kind of face; 0 by default.
- The linear contact driver takes linear constraints by the transformation `u = T q + g` of `mpc.rs`: `T^T K T dq = T^T r`, `u += T dq`, from `u = T q + lambda g`. Rigid sets, cyclic constraints and supports are now refused by it. Without linear constraints the operations stay the same, one for one.
- It assembles by the points' stiffness when a material needs that, and as before otherwise.
- `contact::fields`: nodal pressures (`p_a = int Phi_a t dA / int Phi_a dA` of the recovered traction `t` for a mortar pair, force over area else), the force of each pair on its first surface, and `loose_bodies`.

**Loose bodies.** For each separate part the six small rigid motions; for each prescribed value, tie row and contact that is closed at the start, the row of its values in those motions; `G` the sum of `r r^T`, each part scaled by its own trace. A part with a share in a vector of `G` whose value is below 1e-10 of the largest can move and is refused by its name: that of its table in `[bodies]`, else its element set. A contact that is open at the start holds nothing, as in the solver; the message says so.

## The result

The `.vtu` gains `contact_pressure` (Pa), `contact_gap` (m) and `contact_status` (0 not on the first surface of a contact, 1 open, 2 closed, 3 nothing opposite). The report gains `ties` (rows, largest distance) and `contacts`: per contact the `force` on the first surface (vector, N), `normal_force`, largest pressure with its node, smallest and largest gap, closed nodes, penalty; and the steps with solves, iterations and penetration.

## Closed forms, from first principles

- **Press fit.** Cylinders a to b and b to c, no axial force. Each has a constant `s_r + s_t`, so a uniform axial strain, and the plane field is exact in space. Radial displacement at b: `-p b/E1 ((b^2+a^2)/(b^2-a^2) - nu1)` and `p b/E2 ((c^2+b^2)/(c^2-b^2) + nu2)`; their difference is the interference d. a, b, c = 20, 40, 70 mm; E = 210 and 70 GPa; nu = 0.3 and 0.33; d = 20 um: p = 12.7 MPa.
- **Fit by heat.** The shaft warmer by D expands freely by `alpha D b`: d with D = d/(alpha b) = 41.7 K.
- **Bar and stop.** Bar of length L, stop of length M behind a gap g, force F on the bar's end, nu = 0: `u = F L/(E A)` up to g; beyond, `F = E A u/L + E A (u - g)/M`, and the contact force is `E A (u - g)/M`.
- **Tie.** Stress F/A in both, stretch `F/A (L1/E1 + L2/E2)`; nu/E equal on both sides, so the sides fit.

## Checks

New tests, run hosted on Windows and Linux.

| Check | Limit | Source | Estimate | Kind |
| --- | --- | --- | --- | --- |
| T1 two blocks from two Gmsh files, Tet10, 2 and 3 divisions of the side, mortar: axial stress at every node of both joint faces; stretch | 3 %; 0.1 % | acceptance | 1e-9 | closed form |
| P1 ring on shaft from one Gmsh file, Tet10, quarter, 32 divisions around, 1 and 2 along the axis: mean pressure | 2 % | acceptance | 0.2 % (chords for arcs) | closed form |
| P2 the same fit by a temperature file: mean pressure against the closed form and against P1 | 2 %; 2 % | acceptance | 0.2 % | closed form |
| P3 nodal `contact_pressure` of P1, every node | 5 % | this ADR | 1 % | closed form |
| B1 bar and stop, Hex8, five forces from 0.25 to 3 times that which closes the gap: end displacement over g; contact force over F | 1e-8; 1e-8 | acceptance | 1e-10 | closed form |
| B2 B1 with the bar made of two tied blocks, 2 and 3 divisions of the side | 1e-8; 1e-8 | that of B1 | 1e-10 | closed form |
| L1 the file against library calls: displacements of T1, P1 and one case of B2 | equal bits | acceptance | equal | code verification |
| V1 the `.vtu` arrays against the library's node states; report force against them | equal; 1e-12 | this ADR | equal | code verification |
| H1 a body without support, a body behind an open gap, and one tied to a loose one: each refused with its name | all | acceptance | all | input refusal |
| X1 every refusal above at its key with its line; friction with "does not exist" | all | acceptance | all | input refusal |
| X2 `solid_check` with `bodies.<name>.file` outside the sandbox | refused | brief, point 5 | | input refusal |
| D1 the existing tests of contact, ties and solid cases, unedited | 0 failed | rule 3 | 0 | unchanged default output |

Negative control N1, in P1: the closed form with a rigid shaft is more than 10 % away, so the check sees both materials. Planted faults: MU1, the offset of a pair halved, P1 must fail; MU2, the transformation in the contact driver without its ties, B2 must fail.

Decision: all met: done. A miss of P3 alone: partial, with the miss as an ignored `*_known_miss`. Any other miss: not merged as done, no limit changed.

## Not covered

Friction; contact with large rotations (the library has a total Lagrangian contact body, the file does not reach it); rigid planes, cylinders and spheres as targets; ties in modes and in time; heat that depends on the contact pressure; the Hertz misses of F-601 and F-623 on quadratic faces. A body held by a contact alone must touch or overlap at the start. The preload of bolts is F-1577.

## Amendment 1, 2026-12-27: heat and interference together (before any run)

The lead asked in review which row covers a temperature and an interference in one contact, with a cold and a hot part of different expansion. None does: P2 has heat alone, and its ring has no expansion. The load itself is taken: `solve_with` in `contact.rs` calls `nodal_load_vector`, whose arm `Load::Temperature` in `loads.rs` adds the thermal strain load. No code of the library changes; one row is added.

**Closed form.** Two bars end to end between fixed walls, nu = 0, y and z held on their long sides; lengths L1, L2, moduli E1, E2, expansions a1, a2, warmer than the reference by T1, T2, interference d. The overlap to be taken up is `o = d + a1 T1 L1 + a2 T2 L2`. For `o > 0` the contact force is `F = A o / (L1/E1 + L2/E2)` and the first bar's end moves by `a1 T1 L1 - F L1/(E1 A)`. For `o <= 0` the force is 0 and the gap is `-o`. Hex8 holds this field exactly.

Values: L = 1 and 0.5 m, section 0.1 x 0.1 m, E = 210 and 70 GPa, a = 1.2e-5 and 2.3e-5 1/K, d = 1e-4 m; (T1, T2) = (50, -20), (40, 40) and (-20, -20) K, so o = 4.7e-4, 1.04e-3 and -3.7e-4 m.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| P4 the three cases, temperatures from a file: force of the contact over F and displacement of the bar's end over o; in the third case gap over -o at every node, and force | 1e-6; 1e-6; 1e-6; 0 | tolerance table, closed form that is exact for the discrete problem | 1e-9 | 1e3 | closed form |

Negative control N2, in P4: the force of the first case is more than 10 % away from the closed form without heat. A miss of P4: not merged as done, no limit changed.

## Amendment 2, 2026-12-27: the refusal of friction is not tested (before any run)

X1 loses its two rows on `contacts.<name>.friction` and the clause on the words "does not exist". The refusal is an interim one: F-1615 makes the key work and takes the refusal out. A test of it would be an existing test by then, and would have to be edited. The refusal and its message stay in the code, and no test covers them. The part "Friction is refused with a message that says it does not exist" of the acceptance is therefore met by reading alone. The lead decided this; X1 has not run yet, and nothing of F-1576 is in main.

## Amendment 3, 2026-12-27: after run 52172476580, the solve at rounding, and the miss of P3

The run (Linux, commit 1831b058f of F-1614, which holds this item) met every check of this item but P3.

**1. The contact solve at the rounding of its forces.** Two tests of F-1614 failed in the third solve of a load step: "not converged in 30 iterations (relative residual 1.72e-11, energy ratio 2.36e-6)". The residual is under its tolerance of 1e-10. The test that fails is the other one: the energy of the last correction over that of the *first correction of the same solve*, at most 1e-10. A solve after an augmentation starts next to its answer, so its first correction is itself small, and the two can never be 1e-10 apart.

By hand, for that joint (flange of 2e14 Pa in cells of 0.01 m that moves by about 1.9e-4 m):

| Quantity | Value |
| --- | --- |
| forces that cancel in the flange, norm of the `K` times `u` sums without sign | about 7e9 N |
| rounding of them, times 2.2e-16 | about 1.5e-6 N |
| the same over a reference of about 8e3 N | about 2e-10 |
| residual left, 1.72e-11 of the reference | about 1.4e-7 N |
| energy of that residual over the joint's stiffness, 4e8 N/m | about 5e-23 J |
| strain energy of the joint | about 2 J |

The residual is a tenth of the bound for rounding, 30 iterations do not lower it, and what it can still move is 1e-15 m. The solver refused an answer that it had. This is a defect of the solver. The case asks nothing impossible: its tolerance of 1e-13 m is far above what rounding does to the gap.

**Change.** At the last iterate, where the solve would fail, the linear body's solve is accepted if all of this holds: the last three residuals meet the residual tolerance; they are within the bound of ADR 0604 D1, `eps |(|K| |u|)|`, `K` with the contact's entries and with ties seen through `|T|`; the energy of the last correction is at most the energy tolerance times the strain energy. `NewtonSolve::rounding` says so with the bound. No solve that ended before is touched, so every existing result keeps its bits. A solve whose residual is above its tolerance fails as before, with the same message. The price is that such a solve takes all its iterations.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R1 a bar under a block of 1, 1e2 and 1e3 times its modulus that only the contact holds, gap tolerance 1e-13 m: displacement of the bar's end, contact force | 1e-6; 1e-6 | tolerance table, closed form that is exact for the discrete problem | 1e-9 | 1e3 | closed form |
| R2 the same at 1e7, where rounding alone is about 1e-7 of the forces: refused with "not converged" | refused | the residual tolerance of 1e-10 | 1e-7 | 1e3 | negative control |

Planted fault MU3: the acceptance taken out; H1 of F-1614 must fail as it did in the run (the patch stands with F-1614). A miss of R1 or R2: not merged as done, no limit changed.

**2. P3 is missed:** 7.398e-2 against 5e-2. The limit stays. As the decision above says, F-1576 is then partial, and P3 stands as the ignored `p3_every_nodal_pressure_of_the_fit_known_miss`. The other checks of its test keep their limits; the test is now called `p1_n1_l1_v1_a_ring_pressed_on_a_shaft`.

What is known: the mean is 3.3e-4 off, and the total force along x and y agrees with `p b w` to 4e-4, so this is a scatter about the right value. The largest pressure is 5.5 % high at one node, so the worst node, 7.4 % off, is low. The estimate of 1 % was wrong. Three causes are possible:

- **Chords for arcs.** The side of a chord is turned from the arc by up to 1.4 degrees = 0.0245. There the hoop stress would leave a shear of up to 0.0245 times the difference of hoop and radial stress, 3.0 p in the ring; the surface is free of shear, so the pressure moves instead. For two half planes that gives about +0.8 % in the middle of a chord and a logarithmic dip at its edges. It explains one or two per cent, not 7.
- **Cells along the radius.** They are 5 and 6 mm at a radius of 40 mm. The part of the stress that goes with 1/r^2 bends by about 0.2 p over one cell, which leaves some per cent in the traction of a quadratic element.
- **Faces that do not match** along the axis, 2 cells against 1.

The new test `p3_study_of_the_nodal_pressures` changes one of them at a time and prints the pressures at the edges of the facets, in their middle, at the ends and at the planes of symmetry. It decides nothing. Its numbers come as a result here. A finer mesh in the check itself would be another case, not a better result, so the mesh of P3 stays.

The guide now says what a reader may take from nodal pressures.

## Amendment 4, 2026-12-28: after run 52183043404 and the study of P3

Run 52183043404 (Linux, commit b13fa17bc) met every check of this item, R1 and R2 included, P3 aside. The study `p3_study_of_the_nodal_pressures` stopped before its first solve: the meshes it builds had no node sets for the constraints. That is a mistake in the study alone and is corrected. It then ran on the lead's machine (Windows, 2 threads, 112 s), with these distances of the nodal pressures from the closed form:

| Fit | Lowest | Highest |
| --- | --- | --- |
| as registered (run 52172476580) | -7.4 % (worst) | +5.5 % |
| mid-edge nodes on the arcs, all else as registered | -1.3 % | +1.6 % |
| faces that match along the axis | -3.7 % | +4.6 % |
| faces that match, on the arcs | -0.8 % | +1.0 % |
| cells along the radius halved, on the arcs | -0.7 % | +1.1 % |
| the same with faces that match | -0.13 % | +0.15 % |

**The cause is the chords.** With flat facets the pressure is high at the edges between facets and low in their middle; faces that do not match add to it. With the nodes on the arcs the registered mesh would be inside the limit. The cells along the radius matter little. The estimate in amendment 3, one or two per cent for the chords, was wrong by more than a factor of two.

P3 stays a miss, since `quadratic = true` puts the mid-edge nodes in the middle of straight edges, and the check is on what the case file does. The repair would be a case file that keeps the curved edges of a second-order mesh. That is a feature of its own, not part of this item.

**A second finding.** Two variants of the study with flat facets that do not match, "as registered" and "cells along the radius halved", ended with "not converged in 30 iterations", residual 2e-4 of the forces. The first differs from the registered fit in the order of its nodes and by 1 % in the penalty, and the registered one converges. So the solve on such facets can fail on small differences. It says so and gives no numbers. The likely reason is a point on the edge between two facets that changes its facet from iteration to iteration; that is not shown yet.

## Amendment 5, 2026-12-28: `force` of the second contact and those after it was wrong

Seen with more than one contact in a case: `contacts.<name>.force` did not go with `normal_force`. The sum over the nodes of a contact took one entry too many from the list of all contacts, so in every contact but the first (in the order of the names) the forces met the directions of the next node. `normal_force`, the pressures, the gaps, the displacements and the forces of preloads do not come from that sum and were right. No check had more than one contact, which is why none saw it.

Repaired in `ContactSet::resultants`. New check F1, limits set before its first run: four blocks with unlike meshes in a stack, three contacts, one of them named the other way round, pressed by 10 kN: `force` along the axis with its sign and `normal_force` of each contact, 1e-6 of the load (table, closed form; estimate 1e-9). Planted fault MU4 (`solid_case_bodies_f1576.entries.mutation.patch`): the sum as it was; F1 must fail.
