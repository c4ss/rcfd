# ADR 1826: F-1770 registration: split a body of a mesh along surfaces into two with the same nodes on both sides

Status: **REGISTERED 2027-01-01, written before any code of F-1770 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 9900b228d of main.

Size (agent): done; 0; 0; 0; 150000

Read: ADR 0413, 0991, 1675, 1677, 1697; `gmsh.rs`, `gmsh_solid.rs`, `named_surface.rs` of `rcfd-io`; `mesh.rs`, `convert.rs`, `preload.rs` of `rcfd-fem`; `remesh.rs`, `box_tree.rs`, `surface_remesh.rs` of `rcfd-mesh`; `import_mesh` in `rcfd-workspace`; `solid_case.rs` of `rcfd-api`; `cmd_shape.rs` of `rcfd-cli`.

## The problem

A press fit needs two bodies whose surfaces have the same nodes. A user's part was meshed in one piece, without CAD. rcfd reads several bodies and can put a tie or a contact between them, but it cannot make two bodies out of one. The user wrote a script that moved the nodes near a cylinder onto it. That left slivers, and where the cylinder met its floor some faces lay on neither.

## The choice

Three ways, for a mesh that does not know the surface:

1. **Whole cells to one side or the other.** The face is stepped. A fit on it has no meaning.
2. **Move nodes onto the surface, and nothing else.** An edge that goes through the surface needs one of its ends on it.
3. **Move the near nodes, cut the edges that are left, then repair the worst cells.**

A trial outside rcfd, in a script of 200 lines, decided it. The case: a unit cube of 8 x 8 x 8 and 12 x 12 x 12 boxes of six tetrahedra, inner nodes shifted at random by up to 0.2 of a box, two seeds each, a pocket of radius 0.31 and depth 0.57 cut out. Quality is the mean ratio: 1 for the regular tetrahedron, 0 for a flat one.

| | edges still through the surface | worst cell |
| --- | --- | --- |
| before the split | | 0.30 to 0.39 |
| way 2, moves refused that leave a cell under 0.05 | 16 to 37 | |
| way 3 without the repair | 0 | 0.11 to 0.20 |
| way 3 with the repair | 0 | 0.25 to 0.26 |

Way 2 found no split in any of the four, so the third is taken. If the nodes lie on the surface already, nothing is moved or cut.

## Design

- **D1, the command.** `rcfd split <mesh> --name <new body> --out <file.msh>` with one or more of `--cylinder [<face>=]x,y,z:dx,dy,dz:radius`, `--plane [<face>=]x,y,z:nx,ny,nz` and `--surface [<face>=]<closed surface file>`, and optionally `--body <name>` and `--json`. The new body is what lies inside **all** surfaces at once: inside a cylinder, on the side the normal of a plane points to, inside a closed surface. So a bore with a floor is a cylinder and a plane in one call. All lengths are in the length of the mesh file, as in `rcfd shape`; no unit is guessed.
- **D2, what is read.** Every mesh that `check-mesh` reads and that `from_mesh` turns into solid elements; a `.msh` file with ten-node tetrahedra keeps its middle nodes. Written is a `.msh` file of format 4.1, which the solid case file reads as `[mesh]`.
- **D3, a mesh that follows the surface.** A node counts as on a surface within 1e-4 of the shortest edge at it. If no edge of the body goes through a surface, the mesh is split between its cells and no corner node moves. This works for tetrahedra, hexahedra and prisms.
- **D4, a mesh that does not.** For tetrahedra only, one surface after the other, each only within what the earlier ones left inside. (a) Nodes whose edge is cut within 0.35 of its length from them are moved onto the surface, the nearest first, unless a cell falls below 0.15 (or below what it had). (b) Every edge still cut gets a node at the place, and all cells around it are halved, so the mesh stays closed. Each such step takes away one cut edge and makes none. A node on two surfaces is put on both, so their common edge is a line of edges in the mesh.
- **D5, the shape of the body stays.** A node on the outside, on a named face, or next to another body moves only within its plane or along its straight edge. On a curved outside it does not move; it may still be cut there.
- **D6, the repair.** Cells below 0.25 that touch a changed node are improved by moving a node or by joining it with a neighbour, if the worst cell around gets better. A node on a surface stays on it. At most eight rounds.
- **D7, two bodies.** Every node that cells of both sides use becomes two at the same place, to the last bit. The bodies then share no node.
- **D8, names.** The cells inside leave the group of the old body and form `<new body>`. The new faces are `<new body>.<face>` and `<old body>.<face>`; without `<face>=` the face is `cylinder`, `plane` or `surface`, with a number from the second on. A new face is given the surface on which all its nodes lie and whose normal is within 30 degrees of its own; if several fit, the nearest normal. A face that fits none goes to `<new body>.edge` and `<old body>.edge`, so that it can be left without a contact. Every other group stays, and a face cut in two stays in its groups on both bodies.
- **D9, middle nodes.** For ten-node tetrahedra a halved edge keeps the curve it had, the middle nodes of the new faces are put on the surface, and the element check of ADR 0271 refuses what that would invert.
- **D10, slivers.** The answer has the worst cell before and after. A cell that the split changed and that ends below 0.1 is a warning with its number, its quality, volume, shortest and longest edge, its place and its body; the ten worst are listed, all are counted. Below 0.01 the split is refused with the same words and nothing is written. Cells that were like that before are counted apart and do not refuse.
- **D11, refused, nothing written:** no cell on one side; a body, name or option that does not exist or is used twice; a surface file that is not closed; hexahedra or prisms that a surface goes through, with the worst place and how far the nearest node is; a cell of another body that shares nodes with the new body (it would lose its hold without a word); an output file that exists.
- **D12, told:** cells, volume and number of pieces of each body, and for each new face its faces, nodes, area and the largest distance of a node from the surface.
- **D13, no tool yet.** A property `split` of `import_mesh` with a schema of its parts costs 494 bytes of the tool list, one that only points to the command 97. The list is at its limit of 99,200 but for hardly any bytes, so the command comes alone. What it writes can be imported with `import_mesh`.

Nothing that exists changes: a new command, two new modules, a writer for `.msh`.

## Checks

New test files `split_f1770.rs` in `rcfd-mesh`, `rcfd-io` and `rcfd-cli`. "Free mesh" is a box of cubes of six tetrahedra with inner nodes shifted at random by up to 0.2 of a cube, as in the trial; seeds 1 to 4.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A volume, free mesh, pocket of cylinder and plane: the sum of both parts against the box; the small part against the closed form at 8 and 16 cubes a side | 1e-12; 3 % and 1 %, always below it, and the error falls by 2.5 or more | flat faces in a round hole: order 2 | 1e-15; 2 %, 0.5 %, 4 | 1.5 and more | code verification |
| B new faces: area of side and floor against the closed form at 16; each normal against the surface's; nodes off the surface | 1 %; 30 degrees; 1e-10 of the box | D8 | 0.5 %; 12; 1e-13 | 2 | code verification |
| C the two sides: same places to the last bit, one to one, each face with its opposite one, no node in both bodies | exact | D7 | exact | exact | code verification |
| D two surfaces: every face on side or floor, none in `edge`; the rim is a closed line of edges | exact | D4 | exact | exact | code verification |
| E worst cell of the free meshes, 8 and 12 cubes, 4 seeds; cells below 0.1 | 0.15; 0 | the trial | 0.25; 0 | 1.6 | code verification |
| F a mesh that follows the cylinder (four-node, ten-node, hexahedra): cells and corner places as before | exact | D3 | exact | exact | unchanged result |
| G ten-node cells, free mesh at 8: middle nodes of the new faces off the surface; volume of the small part; a middle node on a curved outside where nothing was cut | 1e-10; 0.1 %; as before to the last bit | D9 | 1e-13; 0.03 %; exact | 3 | code verification |
| H names: groups of cells and faces with nodes, sums of the areas of old faces over both bodies, a second body that is not split | as before; 1e-12 | D8 | exact; 1e-15 | 1000 | code verification |
| I the mesh and the numbers times 1000 | the same cells; places within 1e-12 | D3 to D6 have no length of their own | 1e-15 | 1000 | code verification |
| J slivers: a mesh with one cell pressed nearly flat away from the cut, and one whose cut must leave a bad cell (fixed outside, a corner just off the plane) | the first is counted as there before; the second a warning with number, quality, volume, edges and place of the cell, found again in the file | D10 | met | exact | code verification |
| K each refusal of D11 | exit 3 or 2, the words, no file | D11 | met | exact | input refusal |
| L a closed surface from a file: a sphere of 1280 triangles in a free mesh at 16; its volume against that of the file | 2 %; C holds | order 2 | 1 % | 2 | code verification |
| M thick-walled cylinder under inner pressure, a quarter, mesh that follows the radius: whole against split and tied | displacement within 1e-6 of the largest | a tie of equal nodes is exact | 1e-9 | 1000 | code verification |
| N the same with a mesh that does not follow the radius, `quadratic`, split and tied: displacement of the bore against the closed form of Lamé; hoop stress at the bore | 1 %; 5 % | closed form | 0.3 %; 2 % | 2.5 | code verification |
| O shrink fit of ring on ring, split from one free mesh, contact with an interference: mean pressure (`normal_force` over area) and outer displacement | 2 %; 2 % | closed form, plane stress; ADR 1677 had 0.03 % | 0.5 % | 4 | code verification |
| P time for a box of 200,000 tetrahedra on a hosted machine | 60 s | use | 5 s | 12 | performance |
| Q every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted faults: nodes of the rim stay common to both bodies (C must fail); the repair may take a node off its surface (B must fail); the warning takes the cell beside the worst one (J must fail).

**Decision rule.** Done when A to Q hold on every system the pull request runs on and the faults are caught; partial otherwise.

## Not covered

- Cutting hexahedra and prisms that do not follow the surface.
- Sharp edges of a surface from a file: nodes come onto the surface, not onto its edge, so faces there cut the corner and go to `edge`. Cylinder and plane together have an exact edge.
- Large cells on a small radius: the face is as round as the cells are small. The answer tells the area and volume, so it can be seen.
- Node sets that belong to no face: a `.msh` file has no place for them that rcfd reads. They are named as left out.
- Coatings and gaps, a cut that ends inside a body, and a property of a tool (D13).
- A solid case reads the middle nodes of a `.msh` file only with `prisms = true`; otherwise `quadratic = true` makes straight ones on both sides alike.

For the lead: roadmap entries

- F-1770: the proposal is `docs/roadmap/proposals/1826-F-1770.json`; it holds only after the checks have run in the pull request.

## Amendment 1, 2027-01-01: two more checks

Asked for by the lead, written before anything was compiled or run. Both use a block of 50 mm, a free mesh of ten cubes a side with seed 1, with the quarter of a pocket cut out of it at one edge: radius 31 mm, depth 28.5 mm, side and floor as two pairs of faces.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R contact: the gap of every node of both pairs before any load, `quadratic`; then the same pairs in a case with an interference of 0.1 micrometre and a pressure of 10 MPa on the top of both bodies and no other key for the contact | 1e-12 of the block, no node without a face opposite; the solve ends, and the floor bears the pressure times the area of the top of the small body within 0.1 % | D7; equilibrium | 1e-16, none; 1e-8 | 1e4 | code verification |
| S temperature: a gas of 1100 K with a film of 5000 W/(m^2 K) on the top, 350 K at the bottom, a resistance of 1e-5 m^2 K/W at both pairs | every node of the small body between 350 and 1100 K, and by no more than 1 % of the difference outside the range of its neighbours | heat flows from hot to cold | met; 0 | | code verification |

## Amendment 2, 2027-01-01: names for the parts of a divided face

Asked for by the lead, written before anything was run. By D8 an outside face that the cut divides kept one name on both bodies, so a load or a constraint on one of them could not be written.

- **D14.** The old name stays over both parts. Each part also gets a name, `<new body>.<face>` and `<old body>.<face>`, and the answer lists them. If one of these names is taken, the split is refused.
- **D15, the file.** Format 4.1 allows a face in several groups, but rcfd puts it in one patch, that of its first group, and drops its other names without a word. So the widest group is written first, and the readers of solid meshes now give every group all of whose faces are outside, and of which they have no set yet, a surface set and a node set. Sets that are read today stay as they are. Flow meshes are read as before and know the whole face only; the answer says so.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| T the top of the mesh of H: its parts against the cells of each body, and the sum of their areas; a second split of the small body; the case of R with the pressure on the part of the small body alone: the force at the bottom against pressure times area | exact; 1e-12; every name still there, areas within 1e-12; 0.1 % | D14, D15; equilibrium | exact; 1e-15; 1e-8 | 1e4 | code verification |

## Amendment 3, 2027-01-01: what the first run showed

The first run, of an incomplete state of the code on the machine of the lead, met E, I, K and P. It found two errors of the design, one wrong estimate and one wrong test.

- **H failed, D16.** The body that is not split got 57 cells more. The cylinder was cut through the whole height before the plane was looked at, so cells far behind the floor were cut too, and a mesh that follows a pocket but not the cylinder behind its floor would have been cut without need. Now a cell that lies wholly behind a plane is not looked at by the other surfaces, no node moves from behind a plane to its front, and planes come after the other surfaces.
- **G failed, D17.** With ten-node cells the split was refused: a curved new face turned a thin cell beside it inside out. Now, where `det J` at a node of such a cell falls below 0.2 of its value with straight edges, the middle nodes of its free edges are bent along with the face, if that raises the lowest value around. A middle node on a new face or on a curved outside does not move, one on a flat outside moves within it. What is still inside out is refused as before. The answer tells how many were moved.
- **L missed its limit: 2.16 % at 16 cubes against 2 %.** The estimate was wrong. Flat faces with edges of 1 to 1.7 cubes on a radius of 4.8 cubes give 2 to 3 %. The miss stands. The limit stays 2 % and is now asked at 24 cubes, and the error must fall by 1.8 or more from 16 to 24 (order 2 gives 2.25).
- **J** had a plane at 0.0002 for the refusal, which leaves 0.011, above the 0.01 of D10. It is at 0.0001 now. D10 is unchanged.

G also checks now that `det J` is above 0 at every node of every cell.

The second run added one. **T failed:** a second split was refused, because the first had given the name `<old body>.<face>`. D14 is changed: such a name keeps its meaning and its part gets none for the whole face, which the answer tells. The part still has the name `<old body>.<old body>.<face>`, as a part of the face that the first split named. Two tests were wrong: N asked for cut edges where moved nodes were enough, and A compared the volume told with that of the mesh read back to the last bit, whose cells have their corners in another order; it now has the 1e-12 of the other sums. **R failed** because its case held the large body in x at its far side and the small body not at all in x; the case now holds both at x = 0. R also asks the same of a mesh of ten-node cells, with the same limits. **S failed** for the same reason, and nothing pressed the small body onto the floor; its case now has the pressure of R too.

The third run met everything but the ten-node part of R: the floor bore 0.31 % more than the pressure times the area. The test had taken the area of the top from the mesh with straight edges; the top of the ten-node mesh has a curved rim and is larger by that much. The test now takes each mesh's own top.

Trials of the command by hand, with ten-node cells, were refused where the radius was about as large as a cell and where the cylinder ran within a fiftieth of a cell along the outside. The refusal named a cell by a number of a mesh that is not written. It now gives the place and says what to do. G also cuts pins of 26 radii out of a coarse ten-node mesh: each is made with `det J` above 0 everywhere, or refused with such words.

## Amendment 4, 2027-01-01: what the names of the parts change for other files

Asked for by the lead, written before its check was run. D14 and D15 are in a commit of their own, so that they can stay out alone; without them the command says which faces are on both bodies under one name.

**Results change**, for a solid case with a `.msh` file of format 4.1 that has a face in several groups. Example: `inlet` has the sides x = 0, x = 1 and y = 0 of a box, `outer` the sides y = 0 and y = 1, `inflow` the side x = 0, in this order. Today `inlet` has all its faces, `outer` lacks y = 0, and `inflow` does not exist. With D15 `inlet` and `outer` stay as they are, face for face, and `inflow` is there. So no load or constraint acts on more or less than before. Two things do change: a case that names `inflow` ran into an unknown name and now runs, and a case that defines a node set `inflow` of its own is refused, because the name is taken.

D15 does not repair `outer`: it still lacks y = 0 without a word. Giving it those faces would change the area that a load on it acts on.

None of the 56 `.msh` files of the repository has a face in several groups (28 are of format 4.1; counted from their entities).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| U the file of the example, with and without `prisms`: every set of before, its faces and nodes; the new sets; a case with a node set `inflow` of its own | equal; `inflow` alone, 32 faces; refused with the name | D15 | exact | exact | unchanged result |

## Amendment 5, 2027-01-01: the sets of the case win

Asked for by the lead, written before check U was run. Amendment 4 would have refused a case that runs today.

- **D18.** If the case makes a set of its own (`[node_sets.<name>]`) with the name of a group that only D15 would add, the group is left out and the report has one line in `warnings`. A name that the mesh has without D15 is refused as before.

So no case that runs today changes its numbers; only the warning is new. The last part of row U, the refusal, is replaced:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| U a case with a node set `inflow` of its own, with and without `prisms`, against the same case on a file without the group: displacements, names of sets, report; the same with the name of a set that the mesh has without D15 | equal to the last bit but for one warning; refused | D18 | exact | exact | unchanged result |

## Amendment 6, 2027-01-01: a cut through a curved outside

Asked for by the lead after a trial on a user's mesh, which the command refused at every radius; written before checks V and W were run. In all cases above the surface crosses only flat outsides, whose nodes slide (D5). A node on a curved outside, such as the wall of a channel, cannot move at all. Where the surface passes close by it, the edge is cut close to the node, and the cell there is flat.

- **D19.** A split that leaves a changed cell below 0.1 is done again from the start. The cut then goes through those nodes of such cells that it left beside the surface and that are at most 0.25 of their shortest edge in the given mesh away from it: if such a node cannot move onto the surface it counts as on it. In such a try an edge may also collapse into a node within 0.05 of its length of the surface. There are up to eight more tries, and the one with the best worst cell counts. A split without a cell below 0.1 is as before, to the last bit.
- The new face is then off its surface at such a node, the same on both bodies. It keeps its name there, also where it is steeper than D8 allows, since a face without the name would be a hole in a contact. A face beside such nodes that lies on no surface in whole goes to the nearest one of which no node is farther than 0.25 of the shortest edge of the face. The outside and the sum of the volumes do not change. The answer tells the largest distance and the root of the mean square for each new face.
- Ten-node cells: a new edge that ends at such a node stays straight.
- **The name `edge`.** If the mesh has a face `edge`, the faces on no surface are called `edge_2`.

Not taken: nodes that slide along a curved outside. That would change the outside, and was not needed.

The two parts 0.1 and 0.25 were chosen by trials of the command on that mesh: 0.15 in place of 0.1 gives better cells and larger distances.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| V a slab 4 x 4 x 2 with two cross holes of radius 0.5 whose nodes are irregular; a cylinder and a floor at 12 radii from 0.9 to 1.68 for each of 4 axes, two of them leaning; the holes are called `edge` | all 48 split; worst cell 0.05; slivers in 5 at most; nodes at most 0.06 off; sum of the volumes 1e-12; the ring against the integral within 4 %; C; every new face on `fit` or `floor` | D19 | met; 0.1; 2; 0.03; 1e-15; 2 % | 2 | code verification |
| W the shrink fit of O on a mesh that follows the cylinder, and the same with every eighth node of the joint moved in or out in turn by 0.25 of the shortest edge, on both bodies: normal force; largest pressure; largest stress of von Mises on the joint | 2 %; 30 %; 15 % | the faces tilt by up to 14 degrees, so the overlap along the radius changes by some per cent between neighbours | 0.5 %; 15 %; 8 % | 2 | what it does to a result |

A miss of V or W is told here and in the page for users; W is there so that the user knows the price.

Planted fault: without the further tries V must fail.

**Where the checks count.** Everything said above of a first, second and third run was run on the machine of the lead and is a preview. The proof is the hosted runs; their numbers come in the results.
