# ADR 0991: F-1039 registration: a Gmsh file of volumes and surfaces read into a SolidMesh, shells by named group, mid-edge nodes kept

Status: **REGISTERED 2026-12-04, written before any code of F-1039 and before any run of its checks.** Before this text
nothing of F-1039 was written, compiled or run: the files under "What was read" were read, and `python -c "import gmsh"`
was run once to see that Gmsh 4.15.2 (its Python wheel) is installed. Results go in the addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1039-gmsh-shell-solid-import.md` ([the brief](briefs/f1039-gmsh-shell-solid-import.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1039-gmsh-shell-solid-import`,
at the brief's commit d2bcbae8. Scratch folder `E:/projects/cfd/w49i-work/f1039-gmsh-shell-solid-import-scratch`, cargo
target folder `target` in it, used by this work alone. Parent: [ADR 0931](0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md)
(the scoping record; key `gmsh-shell-and-solid-import`; its D3, D4 and the answer Q2 (a)).

Size (agent): done; 0; 0; 1; 260000

## The item

The acceptance of F-1039, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. A Gmsh 2.x or 4.1 file whose physical groups mix volumes and surfaces is read into a SolidMesh: the volume elements become solid blocks (Tet4, Tet10, Hex8, Hex20; for Tet10 and Hex20 the file's mid-edge nodes kept, each matched to its edge by geometry), and the linear triangles and quadrilaterals of the surface groups the caller names become Shell3 and Shell4 blocks with an element set of the group's name; every other surface group gives surface and node sets as today. Checks: a Tet10 mesh and a Hex20 mesh written by a registered script with displaced (curved) mid-edge nodes read back with every node at the file's coordinates bit for bit; a straight-sided Tet10 file gives the bits of the Tet4 file read with quadratic = true; a plate of Shell4 and of Shell3 read from a file gives the displacement of the same plate built in the library within 1e-12; shells and solids that share a point share one node; a quadratic surface element on a shell group, an element outside every physical group of a named set and a name used in two dimensions are refused naming the group and the count; every file read today gives the same SolidMesh bit for bit, and the flow reader's Mesh is unchanged (baseline hashes unchanged).

Clauses: **a1** the read (volumes to Tet4, Tet10, Hex8, Hex20 blocks, mid-edge nodes kept and matched by geometry; the
named surface groups to Shell3 and Shell4 blocks with an element set of the group's name; other surface groups as today);
**a2** curved Tet10 and Hex20 files read back with every node at the file's coordinates bit for bit; **a3** a straight-sided
Tet10 file gives the bits of the Tet4 file read with `quadratic = true`; **a4** Shell4 and Shell3 plates from a file give
the library plate's displacement within 1e-12; **a5** shells and solids that share a point share one node; **a6** the three
refusals, naming the group and the count; **a7** every file read today gives the same SolidMesh bit for bit, the flow
reader's Mesh unchanged, `baseline_hashes` unchanged.

How this registration reads two phrases of the acceptance:

- "the surface groups the caller names": the caller of the new library entry (D1). The solid case file gets no key in this
  item (open question 1); F-1040 (`[shell_sections]`) is the item that names shell groups from a case.
- "an element outside every physical group of a named set": when the caller names at least one shell group, every
  surface or volume element of the file must belong to a physical group; one that belongs to none is refused, naming the
  geometric entity it lies on (the name the reader gives it today, `entity_<dim>_<tag>`) and the count of such elements.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0931 in full (the reading list);
ADR 0961 in full (the newest registration of a mesh reader, for the form). The acceptance of F-1039 to F-1042 with a script.
Code, at d2bcbae8:

- `crates/rcfd-io/src/gmsh.rs` lines 1 to 700: the reader's token reader, `nodes_per_type` (lines 128 to 152: types 2 and
  3 the linear triangle and quadrilateral, 4 and 5 the linear tetrahedron and hexahedron, 9, 10 and 16 the quadratic
  triangle and quadrilaterals, 11 the 10-node tetrahedron, 12 the 27-node and 17 the 20-node hexahedron, 13, 14, 18, 19
  the quadratic prisms and pyramids), `classify` (lines 154 to 171: only the corner nodes of a volume element are used),
  `Elem` and `Raw` (lines 173 to 196), `read_bytes_with_report` (lines 245 to 329), the entity, node and element readers
  of formats 2.x and 4.1 (lines 331 to 560; in 2.x an element's physical tag is its first tag, 0 when it has none; in 4.1
  the physical tags of an element are those of its entity in `$Entities`), `group_names` (lines 562 to 579: an element
  without a physical group is named `entity_<dim>_<tag>`) and `assemble` (lines 581 to 654: points numbered in order of
  first use, first by the volume elements' corner nodes and then by the surface elements' nodes; cells in file order;
  surface groups in order of first appearance; the single default-entity cell group dropped; `build_mesh`; the periodic
  pairs).
- `crates/rcfd-io/src/common.rs` lines 140 to 265 (`cell_face_template`, `Shape`, `SurfaceGroup`, `build_mesh`: a surface
  face that belongs to no cell is refused, `surface group '<name>' has a face that belongs to no cell`).
- `crates/rcfd-mesh/src/mesh.rs` lines 100 to 200 (`Zone`, `MeshTopology`, `Mesh`, all of `Vec`s, `Debug`) and 298 to 343
  (`from_cell_faces` keeps the points and the cell order it is given).
- `crates/rcfd-fem/src/convert.rs` in full (422 lines): `from_mesh` (node `i` is point `i`, element `i` is cell `i`, one
  Tet4 or Hex8 block, patches to surface and node sets, cell zones to element sets, the sets `all`), and
  `project_mid_edge_nodes` (lines 345 to 380: moves listed nodes and rebuilds the mesh through `SolidMesh::new` and
  `add_block`, so `det J` is checked again).
- `crates/rcfd-fem/src/mesh.rs` lines 1 to 240 and 470 to 1059 (`ElementKind` with the Tet10 and Hex20 node orders and
  `edges()`; `SolidMesh::new`, `add_block`, which checks `det J > 0` at every node of a solid and nothing for a shell, the
  set methods, `face_incidence`).
- `crates/rcfd-fem/src/builders.rs` lines 195 to 269 (`MidEdgeNode`, `upgrade_to_tet10`: one node per edge at `0.5 (p_a +
  p_c)` component by component, numbered after the existing nodes in element order and local edge order; a node set gains
  the mid-edge nodes of its edges) and `crates/rcfd-fem/src/hex20.rs` lines 384 to 447 (`upgrade_to_hex20`, the same for
  Hex8).
- `crates/rcfd-api/src/solid_case.rs` lines 1240 to 1296: a `.msh` file of a solid case is read by
  `rcfd_io::gmsh::read_file`, converted by `rcfd_fem::convert::from_mesh`, and with `mesh.quadratic = true` passed through
  `upgrade_to_tet10`.
- `crates/rcfd-fem/tests/si_shell.rs` lines 1 to 140 and 670 to 800 (a Shell4 grid built in the library, its constraints,
  nodal loads and `solve_static`; a shell that shares a node with a solid is refused by the solver, which is F-426's and
  F-1040's matter, not this item's).
- `crates/rcfd-io/tests/gmsh_samples.rs` lines 1 to 60; the list of the 32 `.msh` files of the repository (`git ls-files
  '*.msh'`: all in `crates/rcfd-io/tests/data`); `docs/mesh-import.md` in full; the [tolerance table](../process/tolerances.md);
  `scripts/process_report.py` sections c, r and s.

## Sources

No published source is used. The file layout is the one the repository's reader parses (read above); the method is
derived below from first principles; the Gmsh-written files come from Gmsh 4.15.2 run on this machine by the registered
script, not from a document. No commercial solver documentation was read.

## Design

**D1, the entry.** A new module `crates/rcfd-io/src/gmsh_solid.rs` (`rcfd_io::gmsh_solid`), declared in `lib.rs`:

    pub struct SolidImportOptions { pub shell_groups: Vec<String> }       // Default: no shell group
    pub struct SolidImportReport { pub notes: Vec<String>, pub mid_edge_nodes: usize, pub shell_elements: usize,
                                   pub shared_by_position: usize }
    pub fn read_file(path, &SolidImportOptions) -> Result<(SolidMesh, SolidImportReport)>
    pub fn read_bytes(data, &SolidImportOptions) -> Result<(SolidMesh, SolidImportReport)>

Errors are `rcfd_core::Error::Io` with the prefix `gmsh: `, as the reader's. Nothing that exists calls it: the solid case,
the flow case, the CLI and the project tools keep calling `gmsh::read_file` and `convert::from_mesh` as now (a7).

**D2, the change to `gmsh.rs`.** `read_bytes_with_report` is split into `pub(crate) fn parse(data) -> Result<Raw>` (its
loop, unchanged) and the call of `assemble`; `assemble` becomes a call of `pub(crate) fn assemble_tagged(raw) ->
Result<(Mesh, GmshReport, Vec<usize>)>`, the same body that also returns `point_tag` (the node tag of each point, which it
already builds). `Raw`, `Elem`, `Link`, `Class`, `classify` and `group_names` become `pub(crate)`, and `Raw`, `Elem` and
`Link` derive `Clone`. No statement of the parse or of the assembly changes, so every file gives the bytes it gave (a7).

**D3, the steps of `read_bytes`.**

1. `parse` the file. With at least one shell group named, the checks of D6 run first.
2. The volume part. A copy of the parsed file in which each surface element loses the physical tags of the named shell
   groups, and a surface element left with none that had one is dropped, is passed to `assemble_tagged`, and its `Mesh` to
   `convert::from_mesh`. A shell group's elements therefore give no patch and no face of `build_mesh` (a fin outside the
   solid would be refused there); a surface element also in another group still gives that group's patch. With no shell
   group named the copy is the parsed file itself, so the SolidMesh is that of `from_mesh(gmsh::read_bytes(..))` (a7,
   check C6). A file with shell groups and no volume element skips this step: its mesh starts with no node.
3. Quadratic volumes (D4). If every volume element is of type 11 or every one of type 17, the mesh is passed through
   `upgrade_to_tet10` or `upgrade_to_hex20`, and each new mid-edge node is given the coordinates of the file's mid-edge node
   of its edge through `project_mid_edge_nodes` (which checks `det J` again). Types 4 and 5 only: nothing is done. Linear
   and quadratic volume elements mixed, and the types 12 (27-node hexahedron), 13, 14, 18 and 19, are refused naming the
   types and their counts (a file of prisms or pyramids is refused by `from_mesh` before that, as today).
4. Shells (D5).

**D4, mid-edge nodes matched by geometry (a1, a2, a3).** The corner nodes of element `e` of the SolidMesh are points of
the flow mesh, whose tags `assemble_tagged` gives; the file element of `e` is the `e`-th volume element of the file (cells
are kept in file order). For each edge `k` of the element's kind (`ElementKind::edges()`, ends `a` and `b`), the midpoint
`m_k = 0.5 (x_a + x_b)` is formed component by component, and the edge takes the mid-edge node `j` of the file element
(its nodes after the corners) with the least `|x_j - m_k|^2`. The file's order of mid-edge nodes is not used. Refused,
naming the element: an element whose corner tags are not those of its file element; two edges taking one node; an edge
that two elements give different nodes. The SolidMesh node of the edge (numbered by the upgrade) takes `x_j`.

Why the nearest midpoint is right, from first principles: the node of edge `i` lies at `m_i + d_i`. It is nearer to `m_i`
than to any other `m_j` when `|d_i| < |m_i - m_j| / 2` for every `j`, by the triangle inequality, so a displacement below
half the least distance between two edge midpoints of the element is always matched. For the script's tetrahedra (D7, the
Kuhn split of a cube of side `h`, vertices `0`, `h e_p`, `h (e_p + e_q)`, `h (1, 1, 1)`), the six midpoints, doubled and
divided by `h`, are `(1,0,0)`, `(2,1,0)`, `(2,2,1)`, `(1,1,0)`, `(2,1,1)`, `(1,1,1)` for the permutation x, y, z (the others
are permutations of it), whose least distance is 1, so `|m_i - m_j| >= h/2` and the bound is `h/4`. For the hexahedra of
side `h` the least distance is that of two edges at one corner, `h / sqrt(2)`, and the bound `0.354 h`. The script's
displacement has length at most `sqrt(3) a`; with `a = 0.01` and `h = 0.5` that is 0.0173, below `h/4 = 0.125` (margin
7.2) and below `0.177` (hexahedra). A straight-sided file whose mid-edge nodes are written as `0.5 (a + b)` in binary64
gives `x_j` equal bit for bit to the upgrade's midpoint, so the mesh equals the upgrade's (a3).

**D5, shells (a1, a5).** For each named shell group, in the order the caller names them: its linear triangles (type 2), in
file order, form a Shell3 block and its linear quadrilaterals (type 3) a Shell4 block, a block only where the group has
such elements; the node order is the file's. The element set of the group's name holds the elements of both blocks, and a
node set of the group's name its nodes, sorted. A shell node is the node of its tag where a solid element or an earlier
shell element used that tag (corner or mid-edge); otherwise it is the node already in the mesh at the same position (the
three coordinates compared as numbers, `-0.0` equal to `0.0`), counted in `shared_by_position` and named in a note;
otherwise a new node, numbered after the existing ones in order of first use. So a shell and a solid that share a point
share one node, whether the file gives the point one tag or two (a5). With shells the mesh is rebuilt
(`SolidMesh::new` with the longer node list, the solid block, the shell blocks, every set of the solid part); the sets
`all` then hold every element and every node, as the sets `all` of every converted mesh do. Block properties are not set:
a thickness or a layup is a section of F-1040.

**D6, the refusals (a6).** With at least one shell group named, before anything is built, in this order, each naming the
group and a count:

- a name of `shell_groups` given twice: `shell group '<name>' is named twice`;
- a name that is no physical surface group of the file: `shell group '<name>' is no physical surface group of the file
  (physical surface groups: <list>)`;
- a physical name given to groups of dimensions 2 and 3: `physical name '<name>' is used in two dimensions: <n2> surface
  elements and <n3> volume elements`;
- surface or volume elements in no physical group: `<n> <surface or volume> elements of entity_<dim>_<tag> are in no
  physical group; with shell groups named every element must be in one`;
- quadratic surface elements (types 9, 10, 16) in a shell group: `shell group '<name>': <n> quadratic surface elements
  (Gmsh types 9, 10 or 16); shells are linear (Shell3, Shell4), ADR 0931 Q2 (a)`;
- a surface element in two shell groups: `<n> surface elements are in both shell groups '<a>' and '<b>'`.

A quadratic surface element in a group that is not a shell group is read as today (its corners), and with no shell group
named none of these checks runs.

**D7, the script and the files.** `crates/rcfd-io/tests/data/gen_gmsh_shell_solid_samples.py` (Python 3.9; header
naming ADR 0991 and F-1039) writes, by hand, ASCII files with coordinates written by `repr` (the shortest string that
reads back to the same binary64), each with physical groups, and a node list beside the curved ones:

- `gmsh_f1039_tet10_curved_v2.2.msh`, `gmsh_f1039_tet10_curved_v4.1.msh`, `gmsh_f1039_tet10_curved.nodes`: the box
  `[0, 2] x [0, 1] x [0, 1]` in 4 x 2 x 2 cubes of side `h = 0.5`, each cube split into its six Kuhn tetrahedra about the
  diagonal from its lowest corner (a conforming split of a structured grid), one mid-edge node per edge at `m + d(m)`,
  `d(m) = a (sin(pi m_y), sin(pi m_z), sin(pi m_x / 2))`, `a = 0.01`; the six mid-edge nodes of each element written in an
  order shuffled by `random.Random(1039)` (D4 reads no order). Physical volume `solid`, physical surface `xmin` (the
  6-node triangles of `x = 0`, read as corners). The `.nodes` file lists every node (`n <tag> <x> <y> <z>`, the same
  strings as the files) and every edge (`e <tag a> <tag b> <mid tag>`).
- `gmsh_f1039_hex20_curved_v2.2.msh`, `gmsh_f1039_hex20_curved_v4.1.msh`, `gmsh_f1039_hex20_curved.nodes`: the same box in
  4 x 2 x 2 hexahedra, 12 mid-edge nodes each, the same `d` and shuffle; physical surface `xmin` of 8-node quadrilaterals.
- `gmsh_f1039_tet10_straight_v4.1.msh` and `gmsh_f1039_tet4_v4.1.msh`: the mesh of the first file with `d = 0` (mid-edge
  nodes written as `0.5 * (a + b)`, in the shuffled order) and the same mesh with the corner nodes and linear triangles
  only; `gmsh_f1039_hex20_straight_v4.1.msh` and `gmsh_f1039_hex8_v4.1.msh` likewise.
- `gmsh_f1039_plate_shell4_v4.1.msh` and `gmsh_f1039_plate_shell3_v2.2.msh`: the square `[0, 1]^2` at `z = 0` in 4 x 4
  quadrilaterals, nodes in rows of constant y, element nodes `(i, j), (i+1, j), (i+1, j+1), (i, j+1)`; the second with
  each quadrilateral split into `(i, j), (i+1, j), (i+1, j+1)` and `(i, j), (i+1, j+1), (i, j+1)`; physical surface
  `plate`, no volume.
- `gmsh_f1039_mixed_v2.2.msh` and `gmsh_f1039_mixed_v4.1.msh`: the box in 4 x 2 x 2 Hex8, physical volume `solid`;
  physical surface `skin`, the 8 quadrilaterals of `z = 1` on the solid's own node tags; physical surface `xmin`, the 4
  quadrilaterals of `x = 0`; physical surface `fin`, the strip `[2, 3] x [0, 1]` at `z = 0.5` in 2 x 2 squares split into
  8 triangles, whose 3 nodes at `x = 2` have tags of their own at the positions of solid nodes. The solid part (node
  tags, element order) is that of `gmsh_f1039_hex8_v4.1.msh`.

and, with Gmsh 4.15.2 through its Python module:

- `gmsh_f1039_gmsh_tet10_v2.2.msh`, `gmsh_f1039_gmsh_tet10_v4.1.msh`: the OpenCASCADE box `[0, 2] x [0, 1] x [0, 1]`,
  characteristic length 0.5, second order (`setOrder(2)`), physical volume `solid` and physical surface `xmin`;
  `gmsh_f1039_gmsh_hex20_v4.1.msh`: the same box transfinite (5, 3, 3 nodes on its edges) and recombined into hexahedra,
  with `Mesh.SecondOrderIncomplete = 1` (20-node hexahedra);
- `gmsh_f1039_gmsh_mixed_v4.1.msh`: the box and the rectangle `[2, 3] x [0, 1]` at `z = 0.5`, fragmented so the mesh
  conforms along their common line, characteristic length 0.25, linear; physical volume `solid`, physical surfaces `fin`
  (the rectangle) and `xmin`.

The Gmsh-written files are written with the line ends Gmsh gives and committed with LF (`.gitattributes`).

**D8, the topic page.** `docs/mesh-import.md` gains the section "Gmsh files of solids and shells (F-1039)".

No new crate, no new dependency, no file of another crate, no golden, schema text, hash table or `Cargo.toml`; no existing
test is changed.

## Checks

Every check runs in the release profile, once, as registered, on the commit that adds the code, the files and the test,
with `CARGO_TARGET_DIR` the scratch folder's `target`. `python scripts/fmt_check.py rcfd-io` and `cargo clippy -p rcfd-io
--release --all-targets -- -D warnings` run before them. The test file is `crates/rcfd-io/tests/gmsh_shell_solid_f1039.rs`
(header naming ADR 0991 and F-1039); each test prints its numbers and `met` or `MISSED` per row before one assertion.
"Equal" for meshes is `SolidMesh` equal by `==` and every node coordinate equal by `to_bits`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1, a2 | the four curved files read with no shell group (`c1_curved_mid_edge_nodes_read_back_bit_for_bit`): one Tet10 or one Hex20 block of 96 or 16 elements; as many nodes as the `.nodes` file lists; for every element and every edge `(a, b)` of its kind, the corner nodes at the coordinates of tags found by their bits in the `.nodes` list and the edge's node at the coordinates of the mid tag the `.nodes` file gives for the edge of those tags, bit for bit; `report.mid_edge_nodes` the count of mid tags | 4 of 4 files with 0 differing nodes | the acceptance (a2, bit for bit) | 4 of 4, 0 | 1 | code verification |
| C2 | a1, a3 | `gmsh_f1039_tet10_straight_v4.1.msh` read with no shell group against `gmsh_f1039_tet4_v4.1.msh` read as the solid case reads it with `quadratic = true` (`upgrade_to_tet10(from_mesh(gmsh::read_file(..)))`, `solid_case.rs` lines 1286 to 1294); `gmsh_f1039_hex20_straight_v4.1.msh` against `upgrade_to_hex20(from_mesh(gmsh::read_file(hex8 file)))` (`c2_straight_quadratic_files_give_the_upgrade_bits`) | 2 of 2 equal | the acceptance (a3, the bits); the tolerance table, row "Bit-identity of default output" | 2 of 2 | 1 | code verification |
| C3 | a1, a4 | each plate file read with `shell_groups = ["plate"]`: a Shell4 block of 16 or a Shell3 block of 32 elements, element set `plate`; and the same plate built in the library (`SolidMesh::new`, `add_block` with the grid's nodes numbered in the order of first use by the elements, as D5 numbers them); both with `BlockProperty::shell(0.01)`, E = 2e11, nu = 0.3, rho = 7850 on `plate`, all six components fixed at `x = 0` and the force (0, 0, 1) N at each node of `x = 1`, `solve_static` with the default options: `max abs(u_file - u_lib) / max abs(u_lib)` over all unknowns (`c3_plates_from_a_file_give_the_library_displacement`) | `<= 1e-12` for 2 of 2 | the acceptance (a4) | 0 (the same equations in the same order) | unbounded (estimate 0) | code verification |
| C4 | a1, a5 | `gmsh_f1039_mixed_v2.2.msh`, `gmsh_f1039_mixed_v4.1.msh` with `["skin", "fin"]` and `gmsh_f1039_gmsh_mixed_v4.1.msh` with `["fin"]` (`c4_shells_and_solids_share_one_node_per_point`): no two nodes at one position (positions compared as in D5); every node of a shell element at a position of a solid node is that node; blocks Hex8 32, Shell4 8, Shell3 8 for the hand-written files, Tet4 and Shell3 for the Gmsh-written one; element sets `skin` and `fin` of the groups' element counts in the file; `report.shared_by_position` 3 (hand-written) and 0 (Gmsh-written, shared by tag); no surface set `skin` or `fin`; `xmin` (other surface groups as today): for the hand-written files its surface set and node set equal those of `gmsh_f1039_hex8_v4.1.msh` read by `from_mesh(gmsh::read_file(..))` (the same solid part, same tags and element order), for the Gmsh-written file as many faces as the file's `xmin` elements and their nodes | 3 of 3 files, 0 positions with two nodes, 0 shell nodes apart from the solid node at their position | the acceptance (a5) | 3 of 3, 0, 0 | 1 | code verification |
| C5 | a6 | texts given to `read_bytes`, each refused with a message containing the words stated (`c5_refusals_name_the_group_and_the_count`): a 6-node triangle in shell group `skin` beside 3 linear ones (`skin`, `1 quadratic`); two 6-node triangles and an 8-node quadrilateral in `skin` (`3 quadratic`); 2 surface elements in no physical group, format 2.2 with tag 0 (`entity_2_`, `2 surface elements`); 1 volume element in no physical group, format 4.1 (`entity_3_`, `1 volume elements`); the name `part` for a volume group of 1 element and a surface group of 2 (`part`, `2 surface elements`, `1 volume elements`); negative controls, each refused with its words: a shell group named twice (`named twice`), a shell group that is no surface group (`is no physical surface group`), a surface element in two shell groups, format 4.1 (`both shell groups`), a mid-edge node moved onto another edge's midpoint (`element 0`, `matched`), Tet4 and Tet10 mixed (`Tet10`, `counts`), a 27-node hexahedron (`type 12`); and controls that read: the same quadratic triangles in a group that is not a shell group, and the no-group file read without shell groups | 11 of 11 refused with their words; 2 of 2 controls read | the acceptance (a6, "naming the group and the count") | 11 of 11; 2 of 2 | 1 | code verification |
| C6 | a7 | the new reader with no shell group against `from_mesh(gmsh::read_bytes(..))` on each of the 32 `.msh` files of the repository whose volume elements are of types 4 and 5 only (`c6_new_reader_without_shell_groups_gives_the_old_path`): equal, or both refused with the same message | every such file equal or refused alike (the count printed) | the acceptance (a7); rule 3 | all | 1 | unchanged default output |
| D1 | a7 | `d1_old_path_digests`: for each of the 32 `.msh` files, the FNV-1a 64-bit digest of the `Debug` text of `gmsh::read_bytes_with_report` (mesh and report, or the error) and of `from_mesh` of that mesh (the SolidMesh or the error), against `crates/rcfd-io/tests/data/gmsh_f1039_old_path_digests.tsv`, which the same function body writes when run once on a `git archive` copy of d2bcbae8 in the scratch folder right after this registration and before any code | 32 of 32 equal, both digests | the tolerance table, row "Bit-identity of default output"; rule 3 | 32 of 32 | 1 | unchanged default output |
| R1 | a1 | the three Gmsh-written quadratic files read with no shell group (`r1_gmsh_written_quadratic_files_put_mid_nodes_on_their_edges`): one Tet10 or Hex20 block; as many nodes as the file; for every element and edge, `max abs(x_mid - 0.5 (x_a + x_b)) / d`, `d` the bounding-box diagonal | 3 of 3; `<= 1e-12` | the tolerance table, row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates the two) | 3 of 3; 1e-16 (Gmsh computes the midpoint of a straight edge and writes 16 or 17 digits) | 1e4 | code verification |
| A1 | a7 | `rcfd-io` `--lib`; the existing tests that read Gmsh files through `gmsh::read_file`: `gmsh_samples`, `gmsh_periodic_f1025`, `calculix_surface_elements_f1136`, `exodus_f1036`; the committed patch `gmsh_periodic_f1025.mutation.patch` applies (`git apply --check`) | 0 failed; applies | the acceptance (a7); rule 3 | 0 failed | 1 | unchanged default output |
| B1 | a7 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | the acceptance (a7, baseline hashes unchanged); rule 3 | pass | 1 | unchanged default output |
| G1 | a7 | `git diff --name-status d2bcbae8` names only: `gmsh.rs`, `gmsh_solid.rs`, `lib.rs` of `rcfd-io`, the script and the files of D7, the digest table of D1, the test file and its mutation patch, `docs/mesh-import.md`, this ADR and `docs/roadmap/proposals/0991-F-1039.json` | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |
| G2 | a2 | the script run again with an output folder in the scratch folder: the hand-written files equal the committed ones byte for byte; the Gmsh-written ones equal them with CR removed | all equal | the tolerance table, row "Bit-identity of default output" | all equal | 1 | unchanged default output |

The old path refuses the mixed files themselves (`fin` is a surface group outside the solid, a face of no cell for
`build_mesh`), which is why C4 compares `xmin` with the Hex8 file of the same solid part.

Then, as the goal of the brief asks: `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check --start 1143` on the proposal and `python scripts/process_report.py --check`.

## Negative controls and mutations (rule 16)

Negative controls are C5's controls. Mutations, each run once on a `git archive` copy of the code commit in the scratch
folder with `--target-dir target/mutation`, the diff checked with `git diff --stat`, the test file
`gmsh_shell_solid_f1039` run once. For each, the data of a registered check that reaches the mutated line:

| Id | Mutation | Data that reaches the line | Expected to be caught by |
|---|---|---|---|
| M1 | D4's match by geometry replaced by the file's order (edge `k` takes the `k`-th mid-edge node) | every quadratic file: the shuffled order of D7 and Gmsh's own order | C1, C2, R1 |
| M2 | the file's mid-edge coordinates not applied (the upgrade's midpoints kept) | the curved files | C1 |
| M3 | D5's sharing by position removed (tags only) | the hand-written mixed files: the 3 fin nodes at `x = 2` | C4 |
| M4 | D6's quadratic-surface refusal removed (a quadratic surface element's corners taken as a shell) | C5's first two texts | C5 |
| M5 | D6's two-dimension refusal removed | C5's `part` text | C5 |
| M6 | D6's no-physical-group refusal removed | C5's two no-group texts | C5 |
| M7 | D3 step 2: the shell groups' physical tags kept on the copy passed to `assemble_tagged` | the mixed files: `fin` is refused by `build_mesh` as a face of no cell | C4 |
| M8 | the Shell3 block left out of the group's element set | the Shell3 plate and the mixed files | C3, C4 |

M1 is committed as `crates/rcfd-io/tests/gmsh_shell_solid_f1039.mutation.patch` (made with `git diff`), its first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test gmsh_shell_solid_f1039 --
c1_curved_mid_edge_nodes_read_back_bit_for_bit`.

## Decision rule

Done for F-1039 if every clause holds in its registered run with no amendment, the defaults are bit-identical (C6, D1, A1,
B1, G1) and each mutation is caught by a registered check; partial otherwise.

## Not covered

- A key of the solid case that names shell groups or keeps the file's mid-edge nodes (open question 1); sections,
  thicknesses and layups (F-1040); the solver's refusal of a shell that shares a node with a solid (F-426, F-1040).
- Prisms, pyramids (F-1042), 27-node hexahedra, quadratic prisms and pyramids, and mixed tetrahedra and hexahedra: refused
  as D3 says. Quadratic shells (ADR 0931 Q2 (a)).
- Binary files are read by the same parse as ASCII ones; the new files are ASCII.
- Beams from line elements; physical groups of points and curves (ignored, as today).

## Open questions for the maintainer

1. **A solid-case key for this reader.** (a) F-1040 adds it with `[shell_sections]`, which names the shell groups and
   switches a `.msh` file to this reader, and a key for keeping the file's mid-edge nodes of a solid-only file is added
   there or in a small item of its own; (b) this item adds `mesh.shell_groups` now, with shells that have no section and
   cannot be solved until F-1040, as an additive schema-golden edit. Recommended (a): a shell group without a section has
   no thickness, F-1040's acceptance already owns the refusal of such a set, and (a) changes no golden. Not taken: it is a
   question of scope (rule 6).

## Amendment 1 (2026-12-04), before any code is committed and before any run

Written before the commit of the code and before any run of a registered check; the only run made so far is D1's
recording of the old path's digests on a copy of d2bcbae8 (32 files), as registered.

C4's text says "blocks Hex8 32, Shell4 8, Shell3 8 for the hand-written files". D7 fixes the solid part of those files as
the box in 4 x 2 x 2 Hex8, the solid part of `gmsh_f1039_hex8_v4.1.msh`, which is 16 elements; 32 is an error of this
registration's text. The test checks a Hex8 block of 16 elements. Nothing else of C4 changes: its limit (3 of 3 files, 0
positions with two nodes, 0 shell nodes apart from the solid node at their position), its source and its kind stay as
registered. The registration's text above is not changed (rule 18). By the registered decision rule this amendment makes
the verdict partial whatever the runs give, unless the lead rules that a correction of a count that contradicts the
registration's own D7, made before any code, is not an amendment in the rule's sense; the report says so.

## Addendum 1: results (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above is changed. Commits: the registration e2b2e617; Amendment 1
18f47878 (C4's Hex8 count); the code, the files, the digest table, the test and the topic page 0b50f123; the committed
mutation patch, the proposal file and this addendum after it. D1's digests were written on a `git archive` copy of
d2bcbae8 with the function body registered, after the registration's commit and before the code's (32 files).

Before the runs, on 0b50f123: `python scripts/fmt_check.py rcfd-io` passed (26 target files) and `cargo clippy -p rcfd-io
--release --all-targets -- -D warnings` passed. Each check below ran once, in the release profile, on 0b50f123, with the
scratch folder's `target`; no limit was changed and no run was repeated.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| C1 | 4 of 4 files with 0 differing nodes | Tet10 2.2 and 4.1: 96 Tet10, 225 nodes (file 225), 180 mid-edge nodes (file 180), 0 differing; Hex20 2.2 and 4.1: 16 Hex20, 141 nodes (file 141), 96 mid-edge nodes (file 96), 0 differing | met | code verification |
| C2 | 2 of 2 equal | Tet10 straight against the Tet4 file with `quadratic = true`: equal (225 nodes, 96 elements); Hex20 straight against `upgrade_to_hex20` of the Hex8 file: equal (141 nodes, 16 elements) | met | code verification |
| C3 | `<= 1e-12` for 2 of 2 | Shell4: 16 elements, 150 unknowns, max abs u 1.443659e-4, difference 0.000e0; Shell3: 32 elements, 150 unknowns, max abs u 1.458102e-4, difference 0.000e0 | met | code verification |
| C4 | 3 of 3 files, 0 positions with two nodes, 0 shell nodes apart from the solid node at their position | hand-written 2.2 and 4.1: Hex8 16, Shell4 8, Shell3 8, 51 nodes, 0 and 0, `shared_by_position` 3, sets `skin` 8 and `fin` 8, `xmin` as the Hex8 file's; Gmsh-written: Tet4 755, Shell3 44, 275 nodes, 0 and 0, `shared_by_position` 0, `fin` 44, `xmin` 44 faces with its nodes | met | code verification |
| C5 | 11 of 11 refused with their words; 2 of 2 controls read | 11 of 11, for example `shell group 'skin': 3 quadratic surface elements (Gmsh types 9, 10 or 16)`, `2 surface elements of entity_2_5 are in no physical group`, `physical name 'part' is used in two dimensions: 2 surface elements and 1 volume elements`; 2 of 2 controls read | met | code verification |
| C6 | every such file equal or refused alike | 32 files, all with linear volume elements: 28 equal, 4 (the prism files) refused alike by `from_mesh` | met | unchanged default output |
| D1 | 32 of 32 equal, both digests | 32 of 32 | met | unchanged default output |
| R1 | 3 of 3; `<= 1e-12` | Gmsh tet10 2.2 and 4.1: 1139 Tet10, 2128 nodes (file 2128), 3.626e-16; Gmsh hex20 4.1: 16 Hex20, 141 nodes (file 141), 0.000e0 | met | code verification |
| A1 | 0 failed; applies | `rcfd-io --lib` 38 passed; `calculix_surface_elements_f1136` 3; `exodus_f1036` 5; `gmsh_periodic_f1025` 6 (2 ignored before this work); `gmsh_samples` 1; 0 failed; `gmsh_periodic_f1025.mutation.patch` applies | met | unchanged default output |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met | unchanged default output |
| G1 | as stated | see below | see below | unchanged default output |
| G2 | all equal | 18 of 18: 14 hand-written files byte for byte, 4 Gmsh-written ones with CR removed | met | unchanged default output |

Mutations M1 to M8, each once on a `git archive` copy of 0b50f123 with `--target-dir target/mutation`, each diff one file
(`git diff --no-index --stat`: one line changed, M8 three lines for one), the test file run once per mutation:

| Id | Caught by |
|---|---|
| M1 | C1 (refused: `volume element 1: the edge of nodes 1 and 22 has the mid-edge node 54 here and 49 in an earlier element`), C2, C5, R1 |
| M2 | C1 (180 and 96 differing nodes) |
| M3 | C4 (54 nodes, 3 positions with two nodes, 6 shell nodes apart) |
| M4 | C5 (9 of 11) |
| M5 | C5 (10 of 11) |
| M6 | C5 (9 of 11) |
| M7 | C4 (`surface group 'fin' has a face that belongs to no cell`), C5 (a control) |
| M8 | C3 (`element set 'plate' is empty`), C4, C5 |

8 of 8 caught. M1 is committed as `crates/rcfd-io/tests/gmsh_shell_solid_f1039.mutation.patch` (the same one-line change,
made with `git diff`; `git apply --check` passes); its `# expect-fail:` test, `c1_curved_mid_edge_nodes_read_back_bit_for_bit`,
failed in the M1 run above. The mutation copy stays in the scratch folder.

Deviations: M4 removes the refusal only; with it removed, the quadratic surface elements of a shell group are left out of
the shell blocks (no shell takes their corners), which C5 catches all the same. The first start of the mutation script
stopped on a Python 3.9 call before any mutation was applied or built; it was corrected and started once. Not run: nothing
registered was left out.

Size (actual): partial; 0; 0; 1; 230000.

Decision by the registered rule: **partial**. Every clause held in its registered run and the defaults are bit-identical
(C6, D1, A1, B1, G1), and each of the 8 mutations was caught by a registered check. The rule asks for no amendment, and
Amendment 1 corrected C4's text before any code (the Hex8 count 32 to the 16 elements of D7's own box); nothing else was
amended. If the lead rules that correction no amendment in the rule's sense, the item is done.

### For the lead: roadmap entries

> Status of F-1039: partial.

> ADR 0991, 2026-12-04, partial: rcfd_io::gmsh_solid reads a Gmsh 2.2 or 4.1 file into a SolidMesh (Tet4, Tet10, Hex8, Hex20 with the file's mid-edge nodes matched by geometry, named surface groups as Shell3 and Shell4 with element and node sets), every registered check met (curved Tet10 and Hex20 nodes bit for bit, the quadratic = true bits, shell plates within 0e0 of the library's, shared nodes, 11 of 11 refusals, 32 of 32 old-path digests, baseline hashes) and 8 of 8 mutations caught; partial only because Amendment 1 corrected a count of C4's text before any code.

> Gap of F-1039: Every clause of F-1039 held in its registered run (ADR 0991) and every mutation was caught, but Amendment 1, made before any code, corrected C4's Hex8 count (32 to the 16 of the registration's own D7), and the registered rule gives partial with any amendment. Nothing of the acceptance is missing; the lead may rule the correction no amendment in the rule's sense and close the item.

The same entries are in `docs/roadmap/proposals/0991-F-1039.json`; `python scripts/roadmap_proposals.py check --start 1143`
on it gave `F-1039: todo -> partial; gap set; note + 572 characters`.

### Runs after Addendum 1 (2026-12-04)

On 042ebaac: G1, `git diff --name-status d2bcbae8 HEAD`, named only the files G1 lists (`gmsh.rs`, `gmsh_solid.rs` and
`lib.rs` of `rcfd-io`, the script and its 18 files, the digest table, the test file and its mutation patch,
`docs/mesh-import.md`, this ADR and the proposal file): met. `cargo test -q -p rcfd-cli --release --test docs_site`: 2
passed. `python scripts/process_report.py --check`: one failure, `docs/adr/index.md` not current (a generated file, the
lead's, rule 9).

## Answers of the maintainer (2026-12-04), written by the lead

Question 1 (a solid-case key naming shell groups): option (a), it comes with F-1040 beside [shell_sections], on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Merged at d54b5bc98; F-1039 recorded partial; the unamended run of the corrected checks is ADR 0993 (rule 13).
