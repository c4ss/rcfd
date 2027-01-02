# ADR 1843: F-1787 registration: solids of revolution in a half section

Status: **REGISTERED 2027-01-01, written before any code of F-1787 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run. The trial under "The choice" used the released `rcfd solid` and no new code.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 9824f0361 of main.

Size (agent): done; 0; 0; 0; 500000

Read: `contact.rs`, `contact/`, `tie.rs`, `mpc.rs`, `recover.rs`, `wedge.rs`, `mesh.rs` of `rcfd-fem`; `gmsh_solid.rs` of `rcfd-io`; `solid_case.rs`, `solid_case/bodies.rs`, `temperature.rs`, `by_material.rs` of `rcfd-api`.

## The problem

A tube, a press fit or a conical seat under round loads is the same in every plane through its axis. Today it has to be meshed as a quarter in 3D: tens of thousands of cells for an outline of a few dozen mm, and minutes for each shape. A flat mesh of the section says the same with a few hundred cells.

## The choice

**(a) Elements of their own.** Four flat elements with the strain `u_r / r` round the axis, and a contact between lines. Each place that takes a solid would need them: stiffness, load vectors, heat flow, thermal strain, recovery, the contact search with its second derivatives, the mortar weights, friction and the ties. Exact in the angle. Effort: large, about 3000 lines. Risk: high, because contact and friction (4000 lines) would exist twice.

**(b) One thin layer.** The program turns the flat mesh by a small angle `a` about the axis into one layer of bricks and prisms. Linear constraints tie the far side to the near one, `u_far = R(a) u_near`, and the near side stays in its plane. Contact, mortar weights, friction, stages, heat and temperature tables are used as they are: the contact solve already takes linear constraints (ADR 1677), only the case file refuses them. Effort: about 1000 lines. Risk: an error from the angle, rounding in a very thin layer, and the axis, where the layer has no thickness.

The error of (b), measured. A tube (bore 10 mm, outside 20 mm, 10 MPa inside, steel, free ends) as one layer of bricks, `n` cells through the wall. Given is the radial displacement of the bore over the exact one, minus 1, at the node where it is largest.

| Angle | n = 10 | n = 40 | Share of the angle (n = 40) |
| --- | --- | --- | --- |
| 10 degrees | -5.0e-3 | -2.42e-3 | 2.2e-3 |
| 2 degrees | -2.88e-3 | -2.71e-4 | 9.0e-5 |
| 1 degree | -2.81e-3 | -2.04e-4 | 2.2e-5 |
| 0.1 degree | -2.79e-3 | -1.82e-4 | 2e-7 |
| 0.01 and 0.001 degrees | -2.79e-3 | -1.82e-4 | below 1e-7 |

It falls with the square of the angle, and the cells matter far more. No loss by rounding shows down to 0.001 degrees.

The axis: a solid bar of 20 mm radius under side pressure, its innermost nodes at radius `e` and held there. The exact field is linear, so only rounding and `e` are left.

| `e` | 10 degrees | 1 degree | 0.1 degree | 0.01 degree |
| --- | --- | --- | --- | --- |
| 1e-6 m | 4.2e-9 | 4.2e-9 | 4.2e-9 | 4.2e-9 |
| 1e-9 m | 4e-14 | 2e-14 | 2e-12 | 5e-11 |
| 1e-12 m | 1e-15 | 2e-14 | 1e-12 | 2e-10 |

**Chosen: (b), with 0.1 degree.** The angle costs 2e-7, a thousandth of what a fine mesh costs, and rounding 1e-11. There is no key for the angle. These values are not a proof of contact in so thin a layer; the checks are.

## Design

- **D1, the key.** `[half_section]` with `axis = "y"` or `"z"`. The section lies in the plane of x and the axis, x is the radius, and the axis is at x = 0. Without the table every case takes the path it took.
- **D2, the mesh.** A Gmsh `.msh` file in `[mesh]` or `[bodies.<name>]`: triangles and quadrilaterals, linear (3 and 4 nodes) or quadratic (6 and 8), also mixed in one file. A physical surface is an element set, a physical curve a surface set and a node set, a physical point a node set. A node with x below zero or off the plane is refused, and so is a cell of any other kind.
- **D3, the layer.** Nodes of the section first, in the order of the file, then their copies; so node and element numbers in the report are those of the file. Triangles give Wedge6 and Wedge15, quadrilaterals Hex8 and Hex20. A node on the axis is set at 1e-9 of the largest radius and held at `u_r = 0`. The factor to the full turn is `360 degrees / a`, corrected so that the volume of straight-sided cells is exact.
- **D4, the sets.** A surface set is the outer faces over the curve. A node set holds nodes of the section alone, since the others follow.
- **D5, ties.** The rows of a tie are made for the layer and then written for the section: rows for copies are dropped and copies in the others replaced by what they follow.
- **D6, contact.** Faces of prisms are taken as the quadrilaterals they are. The penalty and the tolerance take the length of the edge in the section for the face size, not the thin face. A contactor node may lie beside its target face by the turn of the normal, because both end at the same plane; in the direction round the axis this is no end of the surface.
- **D7, stresses.** Taken at the points of the layer, turned into the section and fitted over the section, for all four kinds. In the file's axes: x is radial, the axis is y or z, and the third normal stress is the one round the axis.
- **D8, what the report says.** `half_section`: the axis and that forces, reactions and heat are those of the full 360 degrees. A radial force over the full turn has no resultant, so a vector has its axial part alone, and the normal force of a contact is the sum over the surface. `surface_force` takes the total of the full turn.
- **D9, the result file.** The flat mesh with its own triangles and quadrilaterals, and the same arrays as today. `reaction` at a node is that of its whole ring.

Covered: static, linear elastic, isotropic; tables over temperature; `pressure`, axial `traction` and `surface_force`, `gravity` along the axis, `centrifugal` about it; constraints on x and the axis; `[temperature]` with its own heat flow; ties, contacts, friction, stages.

**Refused by name:** constraints on the third direction; a traction, force or gravity that is not round; `nodal_force`; a centrifugal load about another axis; any analysis but `static`; `[nonlinear]`, `[fatigue]`, `[preloads]`, boxes, node sets by a cylinder with another axis, and every other table that is not named above. The list is of what is allowed, so a table added later is refused until someone looks at it. Plasticity is not covered: it runs in `[nonlinear]`, which takes no linear constraints.

## Checks

New tests `half_section_f1787.rs` in `rcfd-fem`, `rcfd-io` and `rcfd-api`. Steel, 200 GPa, 0.3, unless said. A value that is no number fails every check. "Linear" means quadrilaterals of 4 nodes, "quadratic" both quadratic kinds. Errors are of the largest exact value of the quantity.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A patch: `u_r = c r`, `u_z = d z` on an irregular mesh with the axis in it, all four kinds and one mixed mesh: displacement and all stresses, also on the axis | 1e-6 | exact | 1e-9 | 1000 | code verification |
| B tube 10/20 mm, 10 MPa inside, 40 linear or 10 quadratic cells through the wall: `u_r`, radial, round and axial stress at the nodes | linear 1 %, triangles of 3 nodes 5 %, quadratic 0.2 % | Lamé, closed form | 0.3 %, 2 %, 0.02 % | 3 to 10 | code verification |
| C press fit of two tubes 10/20/40 mm, overlap 0.01 mm: pressure at every node of the joint away from the ends by one wall, and its mean | linear 1 %, quadratic 0.3 %; exact 30.00 MPa | closed form | 0.3 %, 0.05 % | 3 | code verification |
| D hot tube 10/20 mm, 100 K between the faces, heat flow of the program: temperature, and stress round the axis, ends free, in the middle of a long tube | 0.1 % and 1 % quadratic | closed form (logarithm) | 0.02 %, 0.3 % | 3 | code verification |
| E solid bar, pulled at its end and pressed at its side; reaction at the other end | fields 1e-6, reaction 1e-6 of the force | exact | 1e-9 | 1000 | code verification |
| F cone contact, seat at 45 degrees, axial force given: contact pressure, largest von Mises stress and axial travel against the same section as a quarter in 3D with 12 and 24 bricks round, and the limit of these two | 1 % of the limit | this program in 3D | 0.3 % | 3 | comparison |
| G push-out of a press fit, no lateral contraction, friction 0.15: axial force against friction times normal force of the report, and against the closed form with the exact pressure | 1e-3 and 2 % | Coulomb's law | 1e-4, 0.7 % | 3 | code verification |
| H turning disc, thin, solid, quadratic: stress at the centre and the rim | 1 % | closed form (plane stress) | 0.2 % | 5 | code verification |
| I two tubes tied with cells that do not match, against one tube | 1 % linear | Lamé | 0.3 % | 3 | code verification |
| J pressure on an end face: reaction against `p pi R^2`; weight along the axis against density times volume | 1e-6 | exact | 1e-9 | 1000 | code verification |
| K each refusal of the list, with its key | all | design | all | exact | code verification |
| L the numbers of the result file and the report: flat cells, node numbers of the file, same arrays | exact | D3, D9 | exact | exact | code verification |
| M every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |
| N cells, nodes and time of F in the half section and as a quarter | told in the docs | measured | 100 times fewer nodes | none | measurement |

Planted faults, each in one patch: the copies are not tied; the factor to the full turn is that of half a turn; the stress round the axis is taken without turning it into the section; the rows of a tie are not rewritten.

**Decision rule.** Done when A to M hold on every system the pull request runs on and the faults are caught; partial otherwise. A limit that is missed stays and is told.

## Side findings, not built here

- Prisms: a solid case reads them only with `mesh.prisms = true`, never beside bricks, and gives no stress at their nodes. Possible small item: nodal stress of prisms and mixed meshes.
- `[linear_constraints]` are refused beside `[contacts]` in the case file, though the contact solve takes them. Possible small item: allow them. With it a user can build a slice by hand.

For the lead: roadmap entries

- F-1787: proposal `docs/roadmap/proposals/1843-F-1787.json`, with the first code.

## Amendment 1, 2027-01-01: does contact depend on the angle, and stress on the axis

Written before any code and before any run, on the lead's reading of the registration. In a thin layer the contact area and the penalty stiffness both shrink with the angle, so their effect on the answer has to be measured.

- **D3.** The library function that turns the section takes the angle; the case file always uses 0.1 degree. So the checks can compare angles.
- **D8.** The report says "full 360 degrees" beside forces, reactions and heat. The docs say for each kind of load whether its number is the total of the full turn (`surface_force`) or a value per area or volume (`pressure`, `traction`, `gravity`).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| O contact at 0.1 against 1 degree: the press fit of C, the push-out of G, and the seat of F with a part of its surface open. Pressure at each node and its largest value, normal and friction force of the full turn, number of closed nodes, and the gap at the open nodes | values 1e-3 of the largest; the gap 1e-3 of the largest gap; the same nodes closed | the angle's square: 2e-5 at 1 degree | 1e-4 | 10 | independence of the angle |
| P stress on the axis: the turning disc of H and a bar under side pressure over a part of its length (so the field changes along the axis): radial against round stress at the nodes of the axis | 1 % of the largest stress, quadratic kinds | both are equal on the axis | 0.3 % | 3 | code verification |

Preloaded sections (bolts) are a second step with rows of their own, after the first request is open. Plasticity follows only if somebody asks.

## Amendment 2, 2027-01-01: one more value in B

Written before any run. In the patch A and the bar E the radial stress equals the one round the axis, so a stress that is not turned into the section looks right there, and in B the turn changes the normal stresses by 1e-6 only. B therefore also asks for the two shear stresses round the axis: at most 1e-6 of the largest stress (exact: 0; estimate 1e-9; without the turn 1e-3). The planted fault of the turn is caught by B.

## Amendment 3, 2027-01-01: a ring in a pocket with a fillet

Asked for by the lead, written before any run. It is a reported row without a limit, so that a user can see when the stress at the corner stops changing.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| Q a block of 40 mm radius with a pocket of 20 mm radius and 10 mm depth whose corner has a fillet of 2 mm; a ring with a bore of 12 mm and a chamfer of 3 mm, 0.02 mm too large, pressed down with 10 kN; quadrilaterals of 8 nodes of 1/2, 1/4 and 1/8 of the fillet's radius: largest von Mises and largest first principal stress on the fillet, normal force at the side and at the floor | none; each a number above 0 | measured | the last two within 2 % | none | measurement |

## Amendment 4, 2027-01-01: how D7 fits, and a tangent made symmetric

Written before the registered run. Trials of the built program on small tubes, a bar and the pocket of row Q led to it. No limit changes.

- **D7.** The first form carried each element's stress to its nodes and averaged. In the tube of B with the cells of a quick trial that left 6 % in the radial stress at the nodes of linear quadrilaterals. D7 is now done as it says, over the section: at a node, the polynomial in r and z that fits the points of the elements around the node best, of degree 1 for linear elements (one value per element, the mean of its points) and degree 2 for quadratic ones. Where fewer than four linear or three quadratic elements meet, the next ring of elements is taken too. A material's own elements only, where the stress is told per material.
- **Symmetry.** Eliminating the copies cancels large stiffnesses across the thin layer and leaves their rounding, and the direct solver refused the bar of E and the pocket of Q as not symmetric. In a half section the reduced matrix is therefore replaced by the mean of itself and its transpose; not where friction is coupled to the normal force, whose tangent is not symmetric. A model without a half section takes the same path as before.
- **C.** In the same trials the pressure at single nodes of the joint was off by up to 6 % for linear and 1.3 % for quadratic elements, while the force was right to 1e-4. The cells of the two tubes do not match there. This is above the limits of C, which stay: if the run shows the same, C is missed at the nodes and the docs say so.

## Amendment 5, 2027-01-01: metal that yields, as the second step

Asked for by the lead. Written before any code of this step and before any run of its checks. It comes before the preloaded sections. The first step goes in without it and still refuses `[yielding]`.

`[yielding]` is the table of F-1738, which is not on main yet, so this step has a branch of its own on top of both and waits for that item. It takes that item's path as it is: contact and press fit, the overlap put on in load steps, stages in order (press in, pressure on, pressure off), plastic strain and verdict in the report.

**Locking was measured first,** with the program of the first step. A tube of 10/20 mm with held ends under inner pressure, elastic, with a Poisson ratio near 0.5 in place of plastic flow; largest error of the displacement over the largest displacement:

| Cells | Through the wall | 0.3 | 0.49 | 0.4999 | 0.499999 |
| --- | --- | --- | --- | --- | --- |
| quadrilaterals, 4 nodes | 32 | 1.6e-4 | 2.6e-3 | 0.20 | 0.96 |
| triangles, 3 nodes | 32 | 8.6e-4 | 8.3e-3 | 0.19 | 0.94 |
| quadrilaterals, 8 nodes | 4 | 6.3e-5 | 1.0e-3 | 9.0e-2 | 0.91 |
| quadrilaterals, 8 nodes | 16 | 2.6e-7 | 4.2e-6 | 4.1e-4 | 4.0e-2 |
| triangles, 6 nodes | 4 | 8.3e-4 | 3.5e-3 | 8.4e-2 | 0.66 |
| triangles, 6 nodes | 16 | 1.8e-5 | 9.2e-5 | 8.5e-4 | 4.0e-2 |

The usual round element of 3 nodes in r alone, without a layer and written apart from rcfd, gives the digits of the quadrilaterals of 8 nodes at 4, 8 and 16 cells: the thin layer adds no locking, the full integration does it. With its volume change fitted by a straight line over each cell that element has 2.6e-5 or less at 4 cells in every column. The other kinds have not been tried with a fit.

- **D10, the volume change.** In a cell of yielding metal of a half section, the volume part of the strain is replaced by its fit over the cell (mean dilatation): a constant for quadrilaterals of 4 nodes and triangles of 6, a plane in r and z for quadrilaterals of 8 nodes. The same fit is used in the force, the tangent and the recovered stress. **Nothing else changes:** cells of a metal that does not yield, every half section without `[yielding]`, and every case without a half section, with `[yielding]` or not, keep their element and every byte.
- **D11, a kind that still locks is refused.** Triangles of 3 nodes are refused at the material's key in `[yielding]`: with a constant fit they keep one volume condition per triangle, as now. Any other kind that misses R1 or S3 is refused there too.
- **D12, the state.** The points of the layer keep their plastic strain in the axes of the body, and the law does not depend on direction. The plastic strain is taken off before the stress is turned into the section.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R1 locking: the tube of the table with D10 at 0.499999, quadrilaterals of 4 nodes (32 cells) and 8 nodes (4 cells), triangles of 6 nodes (16 cells): displacement | 1 %, 0.1 %, 1 % | closed form | 0.1 %, 0.003 %, 0.3 % | 3 to 30 | code verification |
| R2 the same without D10, 4 cells of 8 nodes | above 0.5 | the table | 0.91 | 1.8 | negative control |
| S1 thin ring, inner radius a, outer 2 a, free ends, no hardening, pressure 0.70224 of the yield strength, so that it is plastic up to 1.5 a: growth of the outer radius; hoop stress at the nodes more than a cell from that radius | 1 %; 1 % of the yield strength, quadratic | closed form of ADR 1794 | 0.3 %, 0.5 % | 2 to 3 | code verification |
| S2 S1 unloaded: hoop stress at the bore, -0.72769 of the yield strength | 2 % of the yield strength | the same | 0.6 % | 3 | code verification |
| S3 the limit load of a tube with held ends that yields throughout, outer radius twice the inner, no hardening, each kind of R1: 0.98 of the exact `(2 / sqrt 3) ln 2 = 0.80037` of the yield strength is borne, 1.02 is refused with its stage and load share | said | closed form | met | exact | code verification |
| T1 press fit of an elastic shaft in a yielding hub, partly plastic: mean pressure and growth of the outer radius on the curve of S1 | 1 % | the same | 0.4 % | 2.5 | code verification |
| T2 an overlap that makes the whole hub plastic: mean pressure 0.76976 of the yield strength; and the same case without `[yielding]` above 1.2 times that | 1 % | the same | 0.4 % | 2.5 | code verification, negative control |
| U a ring pressed into the pocket of row Q with yielding metal around it, then pressure on and off: force at the side and largest plastic strain after each stage, against the same section as a quarter in 3D with 12 and 24 bricks round and the limit of these two | force 1 %, plastic strain 5 % | this program in 3D | 0.3 %, 2 % | 3 | comparison |
| V contact at 0.1 against 1 degree for T1 | as O | as O | 1e-4 | 10 | independence of the angle |
| W every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted faults: the fit of D10 is left out (S3 must fail); the plastic strain stays in the recovered stress (S2 must fail).

**Decision rule.** This step is done when R1 to W hold on every system the pull request runs on and both faults are caught; a limit that is missed stays and is told.

## Amendment 6, 2027-01-01: stress of quadratic cells, and two told rows

Written before the run that it is for, and after trials of the program built from amendment 4, which led to it. No limit changes.

- **D7 for quadratic cells.** In the trials the tube of B had its displacement right to 2e-6, but the stress at the nodes was off by 5.9e-3 for quadrilaterals of 8 nodes and 1.7e-2 for triangles of 6, above the limit of 2e-3. The stress of such a cell is good as a plane, and its part of the next degree is an error that the fit took for real. So the plane that fits the points of the cell best, with their weights, is taken first, at the four places of the 2 x 2 rule in a quadrilateral and at three inner places of a triangle; the fit of amendment 4 then goes through these. A sum in one dimension, apart from the program, gives 1.6e-3, 1.4e-4 and 8.8e-4 for the three stresses of B with this, and 4.0e-3, 5.9e-3 and 6.2e-4 without.
- **D7 for triangles.** At a node on the edge of a body only two or three triangles meet, too few for a good fit: in the trials of B up to 8.1e-2 in the axial stress with triangles of 3 nodes and 1.8e-2 with triangles of 6. The next ring of cells is therefore taken already where fewer than six triangles of 3 nodes or five of 6 nodes meet; for quadrilaterals it stays at four and three. A recomputation outside the program, from its displacements, gives 2.5e-2 and 2.4e-3 as the largest errors with that. The second is a little above the limit of 2e-3, which stays. The program built from this gives 4.5e-2 and 2.4e-3.
- **B and C** print all their rows before the first one is judged, so that a miss of one kind of cell does not hide the others.
- **Q** gets cells of 1/16 of the fillet's radius too. The value is that at the nodes on the surface of the fillet, fitted as in D7.
- **C with matching cells**, a new row without a limit: the tubes of C with 18 rows of quadratic (54 of linear) cells on both sides. C itself keeps its cells and limits. In the trials its pressure at single nodes was off by up to 6.2e-2 for linear and 1.3e-2 for quadratic cells, so a miss is expected there.
- **Side finding:** the pressure of a contact at single nodes where the cells of both sides do not match, and at the last node of a contactor of linear cells that ends level with the target: the contact method, in 3D as here, puts the force of linear cells at their nodes and takes three points per edge of quadratic ones. In a trial with matching linear cells the last node was open and the next one 37 % too high. Possible item: a gap averaged over each node's share for linear cells too, with the points split where the cells of the target meet.

## Amendment 7, 2027-01-01: a seat that opens in one step, and what the first hosted run said

Written after hosted run 53147808662 (Windows, c5d50d90a) and trials by hand that followed it, and before the next run. No limit changes.

**Faults of the test cases, repaired.** A took the radius of a node on the axis from the turned mesh, where it is 1e-9 of the largest (D2), and prescribed 2e-15 against the exact 0; it takes the flat mesh now. G asked of every point of the joint that it slides, also of open ones, which bear nothing; it asks the points that press. O asked for a gap at every open node, also at one that has slid past the end of the target; it now compares which nodes have nothing opposite. D read the heat under a wrong name of the report. K expected other words for `formulation = "incompatible"`, which no material of a case file takes.

**Known misses.** Their limits stay, each in an ignored test, with a printed row in the test that runs.

| Row | Found | Limit |
| --- | --- | --- |
| B radial stress, triangles of 6 nodes | 2.446e-3 | 2e-3 |
| C each node: quadrilaterals of 4, triangles of 3 | 6.11e-2, 5.95e-2 | 1e-2 |
| C each node: quadrilaterals of 8, triangles of 6 | 1.11e-2, 1.31e-2 | 3e-3 |
| C from two files: largest pressure, quadrilaterals of 8 | 1.03e-2 | 3e-3 |

All other rows of B were met, and the mean pressure of C in all four kinds, the worst 1.2e-4. The misses of C are no matter of the end of the joint: by hand, linear cells read 5 to 7 % low at each node that lies opposite a node of the other side and 1 to 1.6 % high at the others, and quadratic cells go up and down from node to node.

**F.** The run failed with a negative pivot of 9e-7. Nothing but the seat holds the cone along the axis. In trials of the same case with linear cells, all 26 points of the seat opened at the first correction, and the matrix was singular. The displacements are some micrometres, the depth that bears the load only nanometres. My reading is that the slip along the turning faces, of second order, is larger than that depth; this was not measured on its own. A hundred times the depth at the start (1e-6 m) did not help. Load steps did:

| Cells | 1 step | 2 steps | 5 steps | 10 steps | 20 steps |
| --- | --- | --- | --- | --- | --- |
| quadrilaterals of 4: largest pressure, MPa | fails | fails | 318.15 | 318.15 | 318.11 |
| triangles of 3 | fails | fails | 354.95 | 354.96 | 354.86 |
| quadrilaterals of 8 | 398.38 | 398.33 | 398.25 | 398.26 | 398.26 |
| triangles of 6 | 409.42 | 409.40 | 409.26 | 409.25 | 409.24 |

- **F** takes 10 load steps, in the half section and in 3D. The registered case did not say how many.
- **D13, the message.** When a contact solve of a half section fails and a contact that presses along the axis had no closed point left, the error names it, says that nothing may hold the body along the axis, and advises more load steps or a hold along the axis, then to look for a load that is missing or sits on another surface.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| Z the cone of F in one load step fails, and the error names the seat and the load steps | said | D13 | met | exact | message |

## Amendment 8, 2027-01-01: a ring that seats, and one that nothing holds

Written before any hosted run of these rows. The second step stands on the solid stack, so `sliding` of F-1681 is there. Trials of the built program led to this.

**What led to it.** In a user's trial a ring pressed into a pocket did not converge in any kind of cell. The pressure stood on the bores by mistake, not on the tops. So nothing pressed the ring on the floor, there was no friction, the floor opened everywhere, and the ring was loose along the axis. With the pressure on the tops every run ended.

**Check by hand,** with a shape of this record: the block and ring of row Q, the block of a metal with 70 GPa, 0.03 mm too large, 12 MPa on the top of the ring and of the block, cells of half the fillet's radius in the block and 1.3 times that in the ring, no friction. The top of the ring carries 9650.97 N.

| Cells | Floor, small sliding | Floor, finite | Side, small | Side, finite | Fillet, small | Points of the floor closed |
| --- | --- | --- | --- | --- | --- | --- |
| quadrilaterals, 8 nodes | 9651.0 N | 9520.3 N | 69 542 N | 69 552 N | 71.9 MPa | 0.755 of the area |
| triangles, 6 nodes | 9651.0 N | 9522.5 N | 69 588 N | 69 600 N | 85.4 MPa | 0.695 |
| quadrilaterals, 4 nodes | 9651.0 N | 9510.4 N | 71 153 N | 72 987 N | 76.2 MPa | 1 |
| triangles, 3 nodes | 9651.0 N | 9510.7 N | 73 238 N | 75 011 N | 97.1 MPa | 1 |

The reaction of the whole was 54 889.91 N in each, the exact load. Ten load steps in place of one changed the side by 0.2 N. With finite sliding the fit, whose surface leans a little in the deformed state, takes 1.4 % of the load along the axis. The fillet is not resolved with such cells (row Q).

- **D13 of amendment 7, the message,** also names `sliding = "small"` and friction here.
- **D15, the warning.** When a run of a half section ends and a contact bears no more than 1e-9 of the force of the one that bears most, the report warns with the same advice. With small sliding such a run ends without a word otherwise.
- **`sliding`** is taken with a half section.
- **D16, with D14 of amendment 9.** With small sliding a contact of cells with corners only takes the parts of its faces that lie opposite (ADR 1784). In a half section the parts of a node and of its copy count for their ring, and the outline of the surface is the ring at its end: the two planes of the layer are no outline. Found by reading when the two steps were joined; Y1 covers it. The trials by hand in this amendment are from before D14 and D16.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| Y1 the ring of the check by hand with uneven cells, each kind, small and finite sliding, at most 30 iterations a solve: it ends; the floor bears the load on the ring; with quadratic cells a part of the floor is open | 0.1 % small, 3 % finite | balance of forces | 1e-5, 1.4 % | 2 to 100 | code verification |
| Y2 ten load steps against one, small sliding: side; fillet | 1e-4; 1e-3 | the linear gaps of F-1681 | 3e-6 | 30 | consistency |
| Y3 the same section as a quarter of 12 bricks round, 6 told beside it: side, floor, largest von Mises stress of the fillet | 1 %, 1 %, 3 % | this program in 3D | 0.3 %, 0.1 %, 1 % | 3 | comparison |
| Y4 no pressure, finite sliding: the run fails and names the floor, not the side | said | D13 | met | exact | message |
| Y5 from a case file, a ring in a tube on a foot without a load, small sliding: the run ends and warns of the seat; with 1 MPa on the ring it does not warn and the seat bears the load | said; 0.1 % | D15, balance of forces | met; 1e-5 | 100 | message, code verification |
| X `[yielding]` from a case file: the tube of S3, quadrilaterals of 8 nodes: 0.98 of the limit load is borne, 1.02 refused | said | closed form | met | exact | code verification |

**Trials of the second step** by hand, with smaller meshes than the registered ones: the limit load was borne at 0.98 and refused at 1.02 with quadrilaterals of 4 and 8 nodes and triangles of 6. The thin ring of S2 had -0.718 to -0.728 of the yield strength at the bore, exact -0.7277, and 0.41667 of its volume had yielded with quadrilaterals, as it should. The ring above with 0.05 mm, in a block that yields at 150 MPa, ended through pressing in, pressure on and pressure off with these three kinds.

**The cone of F with small sliding,** by hand: it ended with every kind of cell in one step as in twenty, and bore 20 000 N. The largest pressure was the same to 0.2 % for any number of steps: 290.6 to 291.1 MPa with quadrilaterals of 4 nodes, 323.5 to 324.0 with triangles of 3, 406.4 to 406.5 with quadrilaterals of 8, 416.0 to 416.2 with triangles of 6. With finite sliding and many steps it was 318.1, 354.9, 398.3 and 409.2 MPa. The largest pressure is at an edge of the seat, where it grows with every finer mesh.

## Amendment 9, 2027-01-01: one entry for each ring in a contact

Written after hosted run 53192784596 (Windows, 618e524da) and trials by hand that followed it, before the next run. Amendment 8 belongs to the second step and is on its branch. No limit changes. Of 22 tests, 19 passed; F, G and O failed.

**O: a fault of the program.** In the push-out with quadrilaterals of 4 nodes the pressure at a node differed by 0.643 of the largest between 0.1 and 1 degree. No area or angle is wrong. By hand, with a copy of the program in which only the angle is 1 degree, one node of the joint at y = 6.667 mm has 1.929 times 30 MPa in place of 0.969, which is the double, while the normal force and the friction force of the full turn agree to 8.8e-5. Triangles of 3 nodes do the same at y = 16.667 mm. Both nodes lie opposite a node of the other side at the start.

The cause: a node of the section and its copy on the other plane of the layer each had a contact entry of their own. The copy moves with its node, so both entries ask for the same gap, and only the sum of their two forces has an answer. How it is split is left to rounding, and here one of the two bore it all. Forces, displacements and stresses are right then; the pressure, the traction and the state told at such a node are not. In the trials at 0.1 degree, the angle of every case file, the split was even each time, but nothing ensured that.

- **D14.** In a half section a contact has one entry for each ring, at the node of the section. Its area is that of all nodes of the ring, and with quadratic cells its gap is the weighted mean over them, those halfway between the planes too. A contact without a half section keeps its entries and every byte.

**G: not solved for quadrilaterals of 8 nodes.** In the first stage, the press fit at rest, friction was not settled after 400 updates. The tolerance is not absolute: the force that bounds friction must agree with the normal force to 1e-10 of the largest at a node. Nor is it a fit beyond its largest friction force: nothing is pushed yet, and a rest exists. By hand the same case comes closer to it with every update, but the rest of the error shrinks by only 0.43 % each time, from update 25 to 400 by a factor of 5. The points that still miss lie on both planes and halfway between them. With quadratic cells a ring at a corner had three entries, so this may be the same cause as in O: entries that ask for almost the same. That is a reading and not measured. The next run shows whether D14 settles it. If not, G is a miss for these cells.

**F: a miss.** Its largest pressure is 318.15 MPa against the limit 327.30 MPa of the quarter in 3D, 2.80e-2. It does not follow from O: here the split was even. By hand the largest von Mises stress is off by 1.9e-2 and the travel by less than 1e-4. In 3D the pressure of one ring is uneven round the axis, and its largest value is compared with that of the half section; by hand, with 48 bricks, the mean round the axis is 318.04 MPa. The two rows move to an ignored test with their limits, and the travel is judged as before. The mean of the pressure round the axis is told beside them, and the von Mises stress two and three cells from the sharp lower end of the seat, where the largest value has no limit to go to.

| Row | Found | Limit |
| --- | --- | --- |
| F largest pressure | 2.80e-2 | 1e-2 |
| F largest von Mises stress (by hand) | 1.9e-2 | 1e-2 |

Planted fault: an entry for each copy again (O must fail).

## Results of hosted run 53218882108, 2027-01-01, and a repair of the third case of O

Windows, 5d4e66d49, the three test files of this item: 21 of 22 tests passed, 4 known misses stayed ignored. The log keeps the numbers of a failed test only.

- **G passes** in all four kinds of cells. D14 settled it: quadrilaterals of 8 nodes had not been solved in 400 updates before. Nothing else of the solver had changed in between.
- **F passes** in the travel. Its two other rows are told and stay known misses.
- **O, press fit and push-out, quadrilaterals of 4 nodes:** pressure at each node 5.0e-5 and 4.0e-5, normal force 9.2e-5 and 8.8e-5, friction force 8.8e-5, against 1e-3. Before D14 the second had 0.643.
- **O failed in its third case, the seat that is partly open, before any value was compared.** The test asks for at least two closed nodes and one open node, and only one node was closed. The test had pressed the cone by 0.004 mm into a seat that is 0.02 mm wider at the top; by hand that closes one node with quadrilaterals of 4 nodes. The registration gives no number for it. The case had never been reached before, since the push-out failed first.

**The repair:** the cone goes down by 0.02 mm. By hand, with the program from before D14 at both angles, 4 or 5 nodes are then closed and 7 or 8 are open in each kind, the same at both angles; the pressure at each node differs by at most 1.7e-5, the normal force by 3.5e-5 and the gaps by 2.8e-5. The limits stay at 1e-3.

Not known yet: whether D14 moves the known misses of C with quadratic cells. Their tests are ignored and did not run.
