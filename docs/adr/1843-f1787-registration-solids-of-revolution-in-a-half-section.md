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
