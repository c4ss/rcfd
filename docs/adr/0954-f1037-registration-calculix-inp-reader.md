# ADR 0954: F-1037 registration: a CalculiX input deck (.inp) reader with nodes, C3D4 and C3D8 elements, node and element sets and element-face surfaces

Status: **REGISTERED 2026-11-30, written before any code of F-1037 and before any run of its checks.** Before this text
nothing of F-1037 was written in the repository and nothing was run: the files and sources under "What was read" were
read, and the Gmsh tool was run once in the scratch folder to see the form of its `.inp` export (D10). Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1037-calculix-inp-reader.md` ([the brief](briefs/f1037-calculix-inp-reader.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1037-calculix-inp-reader`,
at the brief's commit f3c4a578. Scratch folder `E:/projects/cfd/w49i-work/f1037-calculix-inp-reader-scratch`. Parents:
the scoping proposal [ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key
`calculix-inp-reader`, its question 5 answered (a): Exodus II and `.inp` before CGNS and HDF5) and
[ADR 0951](0951-f1036-registration-exodus-classic-reader.md) (F-1036: node sets on `rcfd_mesh::Mesh`, passed on by
`rcfd_fem::convert::from_mesh`, and the Exodus branches of the solid case, `import_mesh` and `inspect_mesh`, which this
item follows).

Size (agent): done; 0; 0; 1; 200000

## The item

The acceptance of F-1037, read from `docs/roadmap.json` with a script (the item's record only):

> rcfd-io reads a CalculiX .inp deck: \*NODE, \*ELEMENT of C3D4 and C3D8 (other types refused and named), \*NSET and \*ELSET with GENERATE, and \*SURFACE of element faces; every other keyword is listed in the reader's notes as not read, never dropped silently; sets become node sets, cell zones and patches; a solid case with mesh.file .inp runs and the cantilever sample reproduces the Gmsh result to 1e-12; import_mesh and inspect_mesh list its regions; the source is the CalculiX ccx user manual, read and located, and no commercial solver documentation is used (rule 4); no new crate. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Clauses: **c1** rcfd-io reads a CalculiX `.inp` deck: `*NODE` and `*ELEMENT` of C3D4 and C3D8; **c2** other element
types are refused and named; **c3** `*NSET` and `*ELSET`, with `GENERATE`; **c4** `*SURFACE` of element faces; **c5**
every other keyword is listed in the reader's notes as not read, never dropped silently; **c6** sets become node sets,
cell zones and patches; **c7** a solid case with `mesh.file` `.inp` runs; **c8** the cantilever sample reproduces the Gmsh
result to 1e-12; **c9** `import_mesh` and `inspect_mesh` list its regions; **c10** the source is the CalculiX ccx user
manual, read and located, and no commercial solver documentation is used; **c11** no new crate; **c12** every new key is
optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0932 in full (the reading list);
ADR 0951 in full (the form of this registration, its design D1 to D10, its checks and its results); the
[tolerance table](../process/tolerances.md), its rows. Code, at f3c4a578:

- `crates/rcfd-io/src/exodus.rs` lines 1 to 96 and 486 to 799 (`claims`, `read_bytes_with_report`: elements in file order,
  points renumbered in order of first use by the elements, side sets as `SurfaceGroup`s of kind `None`, blocks as cell
  groups in name order through a `BTreeMap`, `common::build_mesh`, then `Mesh::add_node_set`; notes for what is not read;
  the unit test of the side table), `crates/rcfd-io/src/lib.rs` (the module list), `crates/rcfd-io/src/common.rs` lines 1
  to 264 (`cell_face_template`: tetrahedron faces `{0,1,2}`, `{0,1,3}`, `{0,2,3}`, `{1,2,3}`; hexahedron `[0,1,2,3]`,
  `[4,5,6,7]`, `[0,1,5,4]`, `[1,2,6,5]`, `[2,3,7,6]`, `[3,0,4,7]`; `build_mesh`, whose surface faces that are interior
  become face zones).
- `crates/rcfd-mesh/src/mesh.rs` lines 768 to 790 (`add_node_set`: sorted, deduplicated, out-of-range refused);
  `crates/rcfd-fem/src/convert.rs`, the lines that add sets (121 to 122, 148 to 240: per patch a surface set and a node set
  of the patch's name, per cell zone an element set, then each node set of the mesh).
- `crates/rcfd-api/src/solid_case.rs` lines 1195 to 1245 (`mesh.file`: `.rcfdmesh`, then `.msh` or the Exodus extensions,
  any other extension refused with `'<file>': only Gmsh .msh files are read`).
- `crates/rcfd-workspace/src/meshes.rs` lines 360 to 545 (`import_mesh`: the OpenFOAM folder, then `read_exodus`, then the
  `.msh` families) and 632 to 675 (`check_mesh_name`); `crates/rcfd-workspace/src/inventory.rs` lines 60 to 135 (`Tags`,
  `exodus_tags`, `file_tags`), 167 to 184 (`tag_of`: no tag gives `null`), 480 to 506 (node sets as regions of entity
  `node_set`, the note) and 880 to 915 (`inspect_path`).
- The tests of F-1036 that this item's tests follow: `crates/rcfd-io/tests/exodus_f1036.rs`,
  `crates/rcfd-api/tests/exodus_solid_f1036.rs`, `crates/rcfd-workspace/tests/exodus_import_f1036.rs`, the committed
  mutation patch `crates/rcfd-io/tests/exodus_f1036.mutation.patch`, and the sample writer
  `crates/rcfd-io/tests/data/gen_exodus_samples.py` (its `cantilever()` and `tet_two_blocks()` and their Gmsh twins
  `exodus_cantilever_hex8.msh` and `exodus_tet_two_blocks.msh`, which this item reuses unchanged as twins). The test
  `crates/rcfd-io/tests/gmsh_periodic_f1025.rs` (`dh_existing_samples_keep_their_hashes`: a fixed list of files, so a new
  file in `tests/data` does not enter it).
- `scripts/process_report.py`, section r (what a registration must carry).

Tools on the machine: Python 3.9 with the Gmsh wheel (Gmsh 4.15.2); no CalculiX. A run of Gmsh in the scratch folder
(`explore/g.py`, `explore/g2.py`) showed its `.inp` export: `*Heading`, `*NODE` with 14 significant digits, a comment line
of asterisks, `*ELEMENT, type=C3D4, ELSET=Volume1`, then `*ELSET,ELSET=<physical name>` and, with `Mesh.SaveGroupsOfNodes`,
`*NSET,NSET=<physical name>`, data lines ending in a comma; a physical surface group is written as elements of type `CPS3`
(D10). The same model written as MSH 2.2 lists the same tetrahedra in the same order with the same node numbers (checked
on the files with a short script; nothing of rcfd was run).

## Sources read (2026-11-30)

- **S1, the CalculiX ccx user manual**: G. Dhondt, "CalculiX CrunchiX USER'S MANUAL version 2.22", August 5, 2024, the
  open-source project's own documentation (http://www.dhondt.de/ccx_2.22.pdf; a copy and its text are in the scratch
  folder `src/`; the PDF page numbers equal the printed ones). Places used:
  - section 7 "Input deck format", pages 403 to 404: keywords followed by data lines; parameters on the keyword line,
    separated by commas, a value joined by `=`; "Blanks in the input have no significance"; the deck is case insensitive,
    alphanumeric data changed into upper case internally; data separated by commas; names at most 80 characters; node and
    element sets may share a name.
  - section 5.1, page 24: "The card starting with two asterisks ... is a comment line. A comment line can be introduced at
    any place. It is completely ignored".
  - section 7.49 `*ELEMENT`, pages 486 to 489: required parameter `TYPE`, optional `ELSET` (the elements are added to the
    set, which is created when it does not exist); the type list (C3D4 "4-node linear tetrahedral element", C3D8 "3D
    8-node linear hexahedral element", and C3D6, C3D8I, C3D8R, C3D10, C3D10T, C3D15, C3D20, C3D20R, F3D4, F3D6, F3D8,
    DC3D4 to DC3D20, shells, membranes, plane, axisymmetric, beam, truss and special elements); data line: element number,
    then its node numbers; continuation lines for more than 15 nodes, at most 16 entries per line.
  - section 7.53 `*ELSET`, pages 497 to 498: required `ELSET`, optional `GENERATE`; a set of the same name is reopened and
    complemented; names case insensitive; without `GENERATE` a list of elements and of element sets previously defined;
    with `GENERATE` first element, last element and increment (default 1); the example `E1` = 20 to 25, `E2` = `E1, 50, 51`.
  - section 7.95 `*NODE`, page 556: optional `NSET` (the nodes are added to the set); data line: node number and three
    global rectangular coordinates; the example `1,0.,0.,0.`.
  - section 7.100 `*NSET`, pages 564 to 565: as `*ELSET` for nodes; "Nodes are internally stored in the order they are
    entered, no sorting is performed".
  - section 7.128 `*SURFACE`, pages 605 to 608: parameters `NAME` (required) and `TYPE` (`NODE` or `ELEMENT`, default
    `ELEMENT`); element-face lines "Element or element set" and the surface label `Sx`; the face numbering: hexahedra face
    1 `1-2-3-4`, 2 `5-8-7-6`, 3 `1-5-6-2`, 4 `2-6-7-3`, 5 `3-7-8-4`, 6 `4-8-5-1`; tetrahedra face 1 `1-2-3`, 2 `1-4-2`,
    3 `2-4-3`, 4 `3-4-1`.
  - section 6.2.1, Figure 57, page 95 (the 8-node brick: nodes 1, 2, 3, 4 counter-clockwise on the bottom face seen from
    above, 5 to 8 above them in the same order) and section 6.2.6, Figure 62, page 99 (the 4-node tetrahedron: 1, 2, 3 on
    the base, 4 the apex on the side to which `(x2 - x1) x (x3 - x1)` points). Both are the node order of
    `cell_face_template` (D5).
  - section 7.75 `*INCLUDE`, page 534: the parameter `INPUT` names a file whose contents replace the line.

No other source is used. No commercial solver documentation was read; no CalculiX code was read.

## Design

**D1, the module.** `crates/rcfd-io/src/calculix.rs` (one module line in `lib.rs`): `EXTENSIONS = ["inp"]`,
`claims(path)` (the extension, any letter case; an `.inp` file has no magic), `read_file`, `read_file_with_report`,
`read_str`, `read_str_with_report`. `CalculixReport` holds the counts of nodes and elements, the element sets, node sets
and surfaces as read (name and size, in file order) and the notes. Every error is `Error::Io("calculix: line <n>:
...")` naming the line where it applies.

**D2, lines (S1 sections 7 and 5.1).** The text is split into lines (`\r\n` or `\n`). A line whose first two characters
after leading blanks are `**` is a comment; an empty line is skipped. A line starting with `*` is a keyword line; every
other line is a data line of the last keyword. All blanks are removed from keyword and data lines ("Blanks in the input
have no significance"); entries are the comma-separated pieces, empty pieces (a trailing comma, as Gmsh writes) dropped.
On a keyword line the first entry without its `*` is the keyword and the others are parameters `NAME` or `NAME=value`;
keyword and parameter names are compared in upper case. A data line before the first keyword is refused. A keyword is
named in messages and notes as written, upper case, blanks collapsed (`*SOLID SECTION`).

**D3, the keywords read.** `*NODE` (parameter `NSET`), `*ELEMENT` (`TYPE` required, `ELSET`), `*NSET` (`NSET` required,
`GENERATE`), `*ELSET` (`ELSET` required, `GENERATE`) and `*SURFACE` (`NAME` required, `TYPE`). A keyword is one of these
only when its blank-free upper-case name is equal to it, so `*NODE FILE`, `*NODE PRINT`, `*ELEMENT OUTPUT` and
`*SURFACE INTERACTION` are other keywords.

- `*NODE` data: exactly four entries, an integer node number of at least 1 and three coordinates parsed as `f64`; a node
  number given twice is refused (this ADR's choice: S1 does not say what happens).
- `*ELEMENT`: `TYPE` compared in upper case; `C3D4` (4 nodes) and `C3D8` (8 nodes) are read; any other value, or no
  `TYPE`, is refused at its line: `calculix: line <n>: *ELEMENT TYPE=<type> is not read (C3D4 and C3D8 only)`. Data:
  the element number and its node numbers, continued over following data lines until the element has its 1 + n entries
  (S1 7.49); a line that would give an element more entries, a keyword before an element is complete, an element number
  given twice and a node number not defined in the deck are refused.
- `*NSET` and `*ELSET`: the set is created, or reopened and complemented when its name exists, the name compared in upper
  case (S1 7.53, 7.100); it keeps the spelling of its first definition. Without `GENERATE` an entry that parses as an
  integer is a node (element) number, any other entry the name of a node (element) set already defined, whose members at
  that point are added; an unknown set name is refused naming it. With `GENERATE` each line holds two or three integers,
  first, last and increment (default 1), and gives first, first + increment, ... up to last; an increment below 1 or a
  last below the first is refused. `*NODE, NSET=` and `*ELEMENT, ELSET=` add their nodes and elements to the set in the
  same way. Numbers are checked against the defined nodes and elements after the whole deck is read; one that is not
  defined is refused naming the set.
- `*SURFACE`: `TYPE=ELEMENT` or no `TYPE`: each data line holds two entries, an element number or element set name and a
  label `S<k>` (any letter case); `k` must be a face of the element's type (1 to 6 for C3D8, 1 to 4 for C3D4), else the
  line is refused naming the label. The face is the row `k` of S1's table (D5). A second `*SURFACE` of a name already
  defined is refused (this ADR's choice: S1 says nothing of reopening a surface). `TYPE=NODE` (a nodal surface) is not
  read: its keyword line and its data lines are listed as not read (D4).

**D4, what is not read (c5).** Every other keyword, with its data lines, is skipped and named in one note,
`keywords not read: *HEADING (line 1), *MATERIAL (lines 40, 52), ...` (each keyword once, in order of first appearance,
with the lines where it appears); `*INCLUDE` is among them (the included file is not read). A parameter of a read keyword
that D3 does not use (for example `SYSTEM=` on `*NODE`) is named in a note `parameters not read: SYSTEM of *NODE (line
3)`; a nodal surface in a note `surfaces of TYPE=NODE not read: <name> (line n)`. Nothing the deck holds is dropped
without a note.

**D5, building the mesh.** Elements are kept in file order. The cell faces are `common::cell_face_template` of the
element's nodes, the template of the Gmsh and Exodus readers. S1's Figures 57 and 62 give the same node order as that
template's shapes (bottom face `1-2-3-4` with `5-8` above it; tetrahedron base `1-2-3` and apex `4`), and S1's face table
names, as node sets, exactly the template's faces: hexahedron faces 1 to 6 are template faces `[0,1,2,3]`, `[4,5,6,7]`,
`[0,1,5,4]`, `[1,2,6,5]`, `[2,3,7,6]`, `[3,0,4,7]`; tetrahedron faces 1 to 4 are `{0,1,2}`, `{0,1,3}`, `{1,2,3}`,
`{0,2,3}`. A unit test checks this one to one (U1). Points are renumbered in order of first use by the elements, as the
Gmsh and Exodus readers do; nodes no element uses are dropped with a note, and node set members among them are dropped from
their sets with a note. The mesh is `common::build_mesh(points, cells, surfaces, cell_groups)` with the element-face
surfaces in file order as surface groups of kind `None` (so a surface of interior faces becomes a face zone, as for Gmsh
and Exodus) and the element sets as cell groups in name order (a `BTreeMap` of the names as kept), each set's cells sorted
and without repeats; then each node set is added by `Mesh::add_node_set` in file order. An element set or node set with no
member left is skipped with a note. The result of a deck and of its Gmsh twin (same nodes, elements and groups) is
therefore the same `MeshTopology` (I1, I2).

**D6, sets (c6).** Element sets become cell zones, node sets named node sets of the mesh (F-1036), element-face surfaces
patches (or face zones). The names stay as written in their first definition. `from_mesh` gives each patch a node set of
the patch's name, so a deck with a node set and a surface of one name is refused by the solid case with `from_mesh`'s
existing duplicate-set message (not covered; the mesh itself reads).

**D7, the solid case (c7).** In `solid_case.rs`, beside the Exodus branch: a `mesh.file` with the extension `inp` (any
case) is read by `calculix::read_file` and converted by `from_mesh`, with `mesh.quadratic` as for `.msh`; the error is
reported at `mesh.file` with the path, as for `.msh`. Every other extension keeps its path and its message.

**D8, `import_mesh` and `inspect_mesh` (c9).** `import_mesh` (`meshes.rs`): after the Exodus test, a file that
`calculix::claims` is read by the CalculiX reader, its format reported as `calculix` and its notes as the reader's; the
file is copied under `meshes/` as the others are. `inspect_mesh` (`inventory.rs`, `inspect_path`): the same test, format
`calculix`, no tags (`.inp` sets have names and no integer IDs, so `tag` is `null` as for an OpenFOAM folder). The
inventory already lists cell zones, patches, face zones and node sets of any mesh (F-1036). No schema key, no tool, no
tool description and no golden changes.

**D9, the hand-written samples.** `crates/rcfd-io/tests/data/gen_calculix_samples.py` (Python 3.9, standard library for
these) writes from S1, reusing the geometry of `gen_exodus_samples.py` (imported from it, unchanged):

- `calculix_cantilever_hex8.inp`: the cantilever of `cantilever_hex8.toml` at Hex8 20 x 2 x 2 (L = 2 m, h = 0.1 m; 189
  nodes, 80 elements), the nodes and elements of `exodus_cantilever_hex8.msh` in the same order with the same coordinate
  text: a comment line; `*HEADING`; `*NODE, NSET=Nall`; `*ELEMENT, TYPE=C3D8` (no set); `*ELSET, ELSET=solid, GENERATE`
  `1, 80, 1`; `*NSET, NSET=root_n0` (the node at (0, 0, h/2)); `*NSET, NSET=root_n1, GENERATE` (the node at (0, h, h/2),
  as `n, n`); `*SURFACE, NAME=xmin` (face S6 of the 4 elements at x = 0); `*SURFACE, NAME=xmax` (face S4 of the 4 at x =
  L); then `*MATERIAL, NAME=steel`, `*ELASTIC`, `*SOLID SECTION, ELSET=solid, MATERIAL=steel`, `*STEP`, `*STATIC`,
  `*BOUNDARY`, `*CLOAD`, `*END STEP` with data as S1's examples show. Twin: `exodus_cantilever_hex8.msh` (existing).
- `calculix_tet_two_blocks.inp`: the 12 tetrahedra and 12 nodes of `exodus_tet_two_blocks.msh` in the same order, node
  coordinates written as `0.`, `1.`, `2.` (S1's style); `*ELEMENT, TYPE=C3D4, ELSET=left` (6) and `*element, type=c3d4,
  elset=right` (6, lower-case keyword and parameters); `*SURFACE, NAME=xmin` (the 2 faces at x = 0) and `*SURFACE,
  NAME=mid` (the 2 faces at x = 1 of the left elements, interior); `*NSET, NSET=corner` (the node (0, 0, 0)) and `*NSET,
  NSET=x2, GENERATE` (the four nodes at x = 2 as `3, 12, 3`). Twin: `exodus_tet_two_blocks.msh` (existing).
- `calculix_sets.inp`: three C3D8 elements in a row (3 x 1 x 1 unit cubes, 16 nodes), written to exercise D2 to D4:
  comment lines and empty lines, blanks inside entries, mixed letter case, the first element continued over two lines;
  `*NODE, NSET=Nall, SYSTEM=R`; `*ELSET, ELSET=E1, GENERATE` `1, 3, 2`; `*ELSET, ELSET=e2` `e1, 2`; `*ELSET, ELSET=Left`
  `1` and later `*ELSET, ELSET=LEFT` `2`; `*NSET, NSET=n1, GENERATE` `1, 13, 4`; `*NSET, NSET=n2` `N1, 2`; `*SURFACE,
  NAME=ends` `1, S6` and `3, s4`; `*SURFACE, NAME=bottom` `E2, S1`; `*SURFACE, NAME=pts, TYPE=NODE` `n1`; `*HEADING`,
  `*INCLUDE, INPUT=other.inp`, `*MATERIAL`, `*ELASTIC`, `*SOLID SECTION`, `*STEP`, `*STATIC`, `*BOUNDARY`, `*NODE PRINT`,
  `*END STEP`.
- `calculix_c3d10.inp`: one C3D10 element (refused; used by S2 and W1).

**D10, the Gmsh-written samples.** The same script, with the Gmsh wheel, writes from one Gmsh model (the box [0, 2] x [0,
1] x [0, 1], tetrahedra of size at most 0.5, one physical volume `solid`, `Mesh.SaveGroupsOfNodes` on) the deck
`calculix_gmsh_box.inp` and the MSH 2.2 file `calculix_gmsh_box.msh`; and, with a physical surface `xmin` added,
`calculix_gmsh_surface_group.inp`. These are real third-party decks: Gmsh writes the element set `Volume1` beside
`solid`, data lines that end in a comma, and its coordinates to 14 significant digits (16 or 17 in MSH), so the two files'
coordinates differ by rounding of the 14th digit; the second deck holds `CPS3` elements and is refused by c2.

**D11, the topic page.** A section "CalculiX input decks (F-1037)" in `docs/mesh-import.md`: what is read, the names, the
refusals, what is not read.

No new crate (c11): the code is in `rcfd-io`, `rcfd-api` and `rcfd-workspace`, which already depend on each other as used;
no new dependency of any crate. `rcfd-mesh` and `rcfd-fem` are not changed.

## Checks

Every check runs in the release profile, once, as registered. Each test prints its numbers and `met` or `MISSED` before
its one assertion. "Topology equal" means `MeshTopology` equal by `==` and the coordinates equal bit for bit, as in ADR
0951.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| I1 | c1, c3, c4, c5, c6 | `calculix_cantilever_hex8.inp` read by `calculix::read_file_with_report`, the twin `exodus_cantilever_hex8.msh` by `gmsh::read_file`: topology equal; 80 cells; cell zone `solid` of 80; patches `xmin` and `xmax` of 4 faces each; node sets `Nall` (189 nodes), `root_n0` (the node (0, 0, 0.05)) and `root_n1` (the node (0, 0.1, 0.05)) bit for bit; the notes name each of `*HEADING`, `*MATERIAL`, `*ELASTIC`, `*SOLID SECTION`, `*STEP`, `*STATIC`, `*BOUNDARY`, `*CLOAD`, `*END STEP` (`crates/rcfd-io/tests/calculix_f1037.rs`, `i1_cantilever_deck_equals_its_gmsh_twin`) | 0 differences; 9 of 9 named | the tolerance table, row "Same discrete problem by two routes", tightened to exact as in ADR 0951 E1: the same numbers read by two readers; the acceptance (c5) | 0; 9 of 9 | 1 | code verification |
| I2 | c1, c3, c4, c6 | `calculix_tet_two_blocks.inp` against `exodus_tet_two_blocks.msh`: topology equal (12 cells); cell zones `left` and `right` of 6; patch `xmin` of 2 faces; face zone `mid` of 2 faces; node sets `corner` (the node (0, 0, 0)) and `x2` (the four nodes at x = 2, from `GENERATE` with increment 3) (`i2_tet_deck_equals_its_gmsh_twin`) | 0 differences | as I1 | 0 | 1 | code verification |
| I3 | c3, c4, c5, c6 | `calculix_sets.inp`: 3 cells; cell zones in name order `E1` (cells 0 and 2), `Left` (0 and 1), `e2` (0, 1, 2); node sets `Nall` (16), `n1` (the 4 nodes at x = 0) and `n2` (those and the node (1, 0, 0)), compared by coordinates; patches `ends` (2 faces: x = 0 and x = 3) and `bottom` (3 faces at z = 0); the notes name `*HEADING`, `*INCLUDE`, `*MATERIAL`, `*ELASTIC`, `*SOLID SECTION`, `*STEP`, `*STATIC`, `*BOUNDARY`, `*NODE PRINT`, `*END STEP`, the parameter `SYSTEM` of `*NODE` and the nodal surface `pts` (`i3_sets_generate_references_and_notes`) | each as stated; 12 of 12 named | S1 7.53, 7.100, 7.128 (the sets those lines define); the acceptance (c5) | as stated | 1 | code verification |
| I4 | c1, c6 | the Gmsh-written `calculix_gmsh_box.inp` against `calculix_gmsh_box.msh` from the same model: faces, owner and neighbour, patches and face zones equal; cell zone `solid` equal to the twin's; cell zone `Volume1` of every cell; node set `solid` of every point; `max abs(x_inp - x_msh) / d <= 1e-12` over all coordinates, `d` the bounding-box diagonal (`i4_gmsh_written_deck_equals_gmsh_msh`) | equal; `<= 1e-12` | the tolerance table, row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates the two: 14 against 17 significant digits) | 5e-14 | 20 | code verification |
| R1 | c2 | refusals, each naming the stated words: decks given as text to `read_str` with one element of type `C3D10`, `C3D8R`, `C3D6` and `S4` (each message names its type and its line), and the file `calculix_c3d10.inp`; the Gmsh-written `calculix_gmsh_surface_group.inp` (`CPS3`); negative controls: an element naming an undefined node (`node 99`), a set entry naming an undefined set (`'nope'`), the label `S7` on a C3D8 and `S5` on a C3D4, a node number given twice (`node 2`), `*ELEMENT` without `TYPE` (`TYPE`); every byte prefix of `calculix_sets.inp` returns a result or an error without a panic (`r1_other_types_and_bad_decks_are_refused`) | 12 of 12 named; n of n prefixes without a panic | the acceptance (c2 "refused and named") | as stated | 1 | code verification |
| U1 | D5 | unit test `calculix::tests::face_table_is_the_cell_faces`: each face of S1's table (C3D8 6, C3D4 4) is, as a node set, one face of `cell_face_template`, one to one | 10 of 10 | S1 7.128 | 10 of 10 | 1 | code verification |
| C1 | c6 | `from_mesh` of I1's mesh: the `SolidMesh` has the node sets `Nall`, `root_n0` and `root_n1` with the mesh's members and the element set `solid` of 80 elements (`c1_convert_passes_the_sets_on`) | equal | the acceptance (c6) | equal | 1 | code verification |
| S1 | c7, c8 | the solid case text of ADR 0951 S1 (`cantilever_hex8.toml` without `[output]`, `[mesh] source = "file"`): A `file = "exodus_cantilever_hex8.msh"` with `root_n0` and `root_n1` given by boxes; B `file = "calculix_cantilever_hex8.inp"` without `[node_sets]` (the deck's sets); each parsed by `SolidCase::parse_toml_in` in `crates/rcfd-io/tests/data`, built and run (static, direct): `max abs(u_B - u_A) / max abs(u_A)` (`crates/rcfd-api/tests/calculix_solid_f1037.rs`, `s1_inp_cantilever_reproduces_gmsh`) | `<= 1e-12` | the acceptance (c8) | 0 (same topology, same element order) | infinite | code verification |
| S2 | c2, c7, c12 | negative controls in the solid case: `file = "calculix_c3d10.inp"` refused at `mesh.file` naming `C3D10`; `file = "x.vtk"` keeps `'x.vtk': only Gmsh .msh files are read`; `file = "calculix_tet_two_blocks.inp"` and `exodus_tet_two_blocks.msh`, each with `[mesh] quadratic = true`, `xmin` clamped and `defaultFaces` loaded as in ADR 0951 S2: the same outcome (both run with displacements within `1e-12` as in S1, or both refused with the same message apart from the file name) (`s2_solid_case_refusals_keep_their_paths`) | as stated | the acceptance (c2); rule 3 | as stated | 1 | code verification |
| W1 | c9 | a fresh project; `import_mesh` of `incoming/calculix_cantilever_hex8.inp` copies it to `meshes/calculix_cantilever_hex8.inp` with format `calculix`, 80 cells, zones `[solid]`, patches `xmin`, `xmax`, `defaultFaces`, and notes naming `*MATERIAL`; `inspect_mesh` with that path gives format `calculix` and lists the cell zone `solid`, the patches `xmin` and `xmax` and the node sets `Nall` (189 nodes), `root_n0` and `root_n1` (1 node each) as entity `node_set`, with the note `node sets are listed as regions of entity node_set`; `import_mesh` of `incoming/calculix_c3d10.inp` is refused naming `C3D10` and writes nothing (`crates/rcfd-workspace/tests/calculix_import_f1037.rs`, `w1_import_and_inspect_list_inp_regions`) | as stated | the acceptance (c9) | as stated | 1 | code verification |
| DE | c12 | existing tests, unedited and passing: `--lib` of `rcfd-io`, `rcfd-api`, `rcfd-workspace`; `rcfd-io` `gmsh_samples`, `gmsh_periodic_f1025` (with `dh_existing_samples_keep_their_hashes`) and `exodus_f1036`; `rcfd-api` `native_mesh_f1087` (with `h1_files_without_the_magic_keep_their_content_hash`), `sb_solid_case`, `exodus_solid_f1036`, `case_hashes_w48u`, `w48v_case_hashes`; `rcfd-workspace` `mesh_f272` and `exodus_import_f1036`; `rcfd-mcp` `inspect_mesh_f1023` and `inspect_mesh_list_f1023` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c12 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | c10, c11, c12 | `git diff --name-status f3c4a578` names no golden, no hash table, no test file that existed before, no schema text, no `Cargo.toml` or `Cargo.lock`, no file of `rcfd-mesh` or `rcfd-fem`, and neither `docs/roadmap.json` nor `docs/adr/index.md`; the section "Sources read" above names S1 with its places and no other source | none; S1 located | rule 3; rule 9; the acceptance (c10, c11) | none | 1 | unchanged default output |

S2's last clause is a check of equal paths: `mesh.quadratic` treats an `.inp` mesh as it treats the same mesh from Gmsh.

## Negative controls and mutations (rule 16)

Negative controls are in R1 (six bad decks), S2 (the refused type, the unchanged message) and W1 (the refused import
writes nothing). Mutations, each run once on a `git archive` copy of the branch tip in the scratch folder with
`--target-dir target/mutation`, the diff checked with `git diff --stat` and the mutated line reached:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | S1's hexahedron face 6 replaced by the nodes `1-2-3-4` (face 1) | I1 (patch `xmin` differs) |
| M2 | the `GENERATE` increment ignored (always 1) | I2 (`x2` of 10 nodes), I3 (`E1`, `n1`) |
| M3 | a keyword that is not read is skipped without its note | I1, I3 (notes) |
| M4 | the type test by node count only (`C3D8R` read as C3D8) | R1 |
| M5 | set names compared with their letter case | I3 (`e2` from `e1`, `Left` reopened as `LEFT`, `N1`) |
| M6 | S1's tetrahedron face 2 replaced by the nodes `1-2-3` (face 1) | I2 (patch `xmin` or face zone `mid` differs) |
| M7 | the `.inp` branch of the solid case removed | S1 |
| M8 | `import_mesh` without the CalculiX branch | W1 |

M1 is committed as `crates/rcfd-io/tests/calculix_f1037.mutation.patch` (made with `git diff`), its first line `#
expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test calculix_f1037 --
i1_cantilever_deck_equals_its_gmsh_twin`.

## Decision rule

Done for F-1037 if every clause holds in its registered run with no amendment, the defaults are bit-identical (DE, B1, G1)
and each mutation is caught by a registered check; partial otherwise.

## Not covered

- The flow case, `rcfd check-mesh` and `rcfd convert` do not read `.inp` (open question 3); an imported deck is listed,
  not yet usable as a flow case's `mesh.file`.
- Element types other than C3D4 and C3D8, including C3D8R, C3D8I and the F3D and DC3D names of the same shapes (open
  question 1), and the 2D elements Gmsh writes for a physical surface (open question 2).
- Nodal surfaces (`TYPE=NODE`), `*INCLUDE` (the included file), materials, sections, steps, loads, boundary conditions and
  every other keyword: listed in the notes, not read. A deck that mixes C3D4 and C3D8 reads; the solid case then refuses
  it as `from_mesh` refuses any mixed mesh.
- A node set and a surface of one name in one deck: the mesh reads, the solid case refuses the clash (D6).
- No deck written by CalculiX itself is read (CalculiX is not installed): the samples are written by this item's script
  from S1 and by Gmsh 4.15.2.

## Open questions for the maintainer

1. **Other names of the same shapes.** (a) Read `C3D8R`, `C3D8I`, `F3D8` and `DC3D8` as linear hexahedra and `F3D4` and
   `DC3D4` as linear tetrahedra, with a note that the element formulation is not carried (the solid case uses its own
   elements); (b) keep refusing them, as the acceptance says. Recommended (a): decks written for CalculiX often use C3D8R,
   and the mesh is the same; it widens the item's scope, so it is listed, not taken (rule 6).
2. **Gmsh's surface groups.** (a) A follow-up reads 2D elements of an `.inp` (`CPS3`, `CPS4`, `S3`, `S4`, ...) whose nodes
   form faces of the 3D elements as a surface group named by their element set, as the Gmsh reader reads boundary
   elements; (b) keep refusing, and ask for `*SURFACE` or node sets. Recommended (a): Gmsh writes physical surfaces this way
   and refusing them stops the usual Gmsh-to-`.inp` route with named boundaries.
3. **The flow case and `.inp`.** (a) Add the `.inp` extension to the dispatch F-1127 adds for Exodus (flow case `mesh.file`,
   `rcfd check-mesh`, `rcfd convert`); (b) keep `.inp` for the solid case. Recommended (a): one dispatch for both readers,
   and no file another reader reads today changes path (the extension `.inp` is read by no reader now).

## Addendum 1: results (2026-11-30)

Every check below ran once, in the release profile, on the code of commit 4f951777 (reader, samples, callers and tests),
with no amendment and no limit changed. clippy (`--release --all-targets -- -D warnings` for `rcfd-io`, `rcfd-api` and
`rcfd-workspace`) and `scripts/fmt_check.py` for the three crates passed before the runs.

| Id | Measured | Met |
|---|---|---|
| I1 | 80 cells, 189 points, 0 topology differences from `exodus_cantilever_hex8.msh`; zone `solid` 80; `xmin` 4, `xmax` 4; `Nall` 189; `root_n0` at (0, 0, 0.05), `root_n1` at (0, 0.1, 0.05) bit for bit; 9 of 9 keywords named in the note "keywords not read: *HEADING (line 2), *MATERIAL (line 291), ..., *END STEP (line 301)" | met |
| I2 | 12 cells, 0 differences from `exodus_tet_two_blocks.msh`; `left` 6, `right` 6; patch `xmin` 2; face zone `mid` 2; `corner` the node (0, 0, 0); `x2` the four nodes at x = 2 | met |
| I3 | 3 cells; zones `E1` [0, 2], `Left` [0, 1], `e2` [0, 1, 2]; `Nall` 16, `n1` the 4 nodes at x = 0, `n2` those and (1, 0, 0); `ends` at x 0 and 3, `bottom` 3 faces at z = 0; 12 of 12 named (ten keywords, `SYSTEM of *NODE (line 5)`, `pts (line 46)`) | met |
| I4 | 1139 cells, 351 points; faces, owner and neighbour, patches and face zones equal; zone `solid` equal to the twin's, `Volume1` every cell, node set `solid` every point; max abs coordinate difference / diagonal (2.449) = 2.04e-14 (limit 1e-12) | met |
| R1 | 12 of 12 refused with the stated words, for example `calculix: line 12: *ELEMENT TYPE=C3D10 is not read (C3D4 and C3D8 only)`, `line 10: ... TYPE=C3D8R ...`, `line 356: ... TYPE=CPS3 ...` (the Gmsh-written deck), `element 1 names node 99, which is not defined`, `node set 'nope' is not defined before this line`, `face S7 of element 1 (C3D8) does not exist`, `node 2 is defined twice`, `*ELEMENT without the parameter TYPE`; 1010 of 1010 byte prefixes of `calculix_sets.inp` returned without a panic (325 read, 685 refused) | met |
| U1 | `calculix::tests::face_table_is_the_cell_faces` passed in `rcfd-io --lib` (10 of 10 faces) | met |
| C1 | `Nall` (189), `root_n0` and `root_n1` (1 each) equal in the mesh and the `SolidMesh`; element set `solid` of 80 | met |
| S1 | A (Gmsh twin): 567 displacement values, max abs 1.1265e-3 m; B (`.inp`): relative difference 0 (limit 1e-12) | met |
| S2 | `calculix_c3d10.inp` refused at `mesh.file` naming C3D10; `x.vtk` kept `'x.vtk': only Gmsh .msh files are read`; the quadratic `.inp` and its twin both ran, 135 values, relative difference 0 | met |
| W1 | `import_mesh`: `meshes/calculix_cantilever_hex8.inp`, format `calculix`, 80 cells, zones `[solid]`, patches `xmin`, `xmax`, `defaultFaces`, notes naming `*MATERIAL`; `inspect_mesh`: format `calculix`, cell zone `solid`, patches `xmin`, `xmax`, node sets `Nall` 189, `root_n0` 1, `root_n1` 1 (tags `null`), the node set note; `calculix_c3d10.inp` refused naming C3D10, nothing written | met |
| DE | `--lib`: `rcfd-io` 34 passed, `rcfd-api` 160 (4 ignored before this work), `rcfd-workspace` 27; `gmsh_samples` 1; `gmsh_periodic_f1025` 6 (2 ignored before this work), with `dh_existing_samples_keep_their_hashes`; `exodus_f1036` 5; `native_mesh_f1087` 8; `sb_solid_case` 8 (4); `exodus_solid_f1036` 2; `case_hashes_w48u` 1; `w48v_case_hashes` 0 (its test ignored before this work); `mesh_f272` 7; `exodus_import_f1036` 1; `inspect_mesh_f1023` 9 (4); `inspect_mesh_list_f1023` 1; 0 failed | met |
| B1 | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |
| G1 | `git diff --name-status f3c4a578`: added files and 5 modified (`solid_case.rs` lines 1228 to 1235, `rcfd-io/src/lib.rs`, `inventory.rs` lines 911 to 924, `meshes.rs` lines 417 to 435, `docs/mesh-import.md`); no golden, hash table, existing test, schema text, `Cargo.toml`, `Cargo.lock`, file of `rcfd-mesh` or `rcfd-fem`, `docs/roadmap.json` or `docs/adr/index.md`; S1 the only source | met |

Mutations, each on a `git archive` copy of 4f951777 with `--target-dir target/mutation`, `git diff --stat` one file each
(M5 two lines, the others one), run once against the registered test:

| Id | Caught by |
|---|---|
| M1 | I1 (faces, owners, patches and face zones differ from the twin; `xmin` 2 faces) |
| M2 | I2 (`x2` of 10 nodes) and I3 (`E1` all three cells, `n1` 13 nodes) |
| M3 | I1 (0 of 9 named) and I3 (2 of 12 named) |
| M4 | R1 (`C3D8R` read, not refused; 11 of 12) |
| M5 | I3 (the deck refused: `element set 'e1' is not defined before this line`) |
| M6 | **not caught** by I2: the tetrahedral deck uses the labels S1 and S3 only, so the mutated face S2 is not reached; I2 passed |
| M7 | S1 (B: `only Gmsh .msh files are read`) |
| M8 | W1 (the import is refused by the Gmsh reader) |

7 of 8 caught by their registered check. After M6's miss, M6 was applied once more to the copy and the unit test U1 (a
registered check, not named for M6 in the table) was run once as a diagnosis: it failed (`assertion left == right`, the
face table no longer one to one). This is reported, not counted (open question 4).

Deviations: M4 was written as `t if t.starts_with("C3D8")` (C3D8R read as C3D8), since the type is known before the node
count; it is the registered mutation's effect. W1, S1 and S2 ran on the reader as committed: the patch file of M1 was made
by editing `calculix.rs` in the worktree for a moment while the `rcfd-api` build of these runs was compiling its
dependencies, before it reached `rcfd-io`; the file was restored before that crate was compiled, and S1, which M1 would
fail, passed. Not run: the docs site test and the process report come after this addendum, as rule 7 asks.

Size (actual): partial; 1; 0; 4; 230000.

Decision by the registered rule: **partial**. Every clause held in its registered run with no amendment and the defaults
are bit-identical (DE, B1, G1), but mutation M6 was not caught by a registered check in its registered run.

## Open questions for the maintainer (results)

4. **M6 and U1.** (a) Count U1's diagnosis run as the catch of M6 and record F-1037 as done; (b) keep F-1037 partial and
   close the gap by a follow-up registered under F-1037 (rule 13) with a deck that uses every face label, S1 to S6 and S1
   to S4. Recommended (b): U1 was run on M6 only after I2 missed it, and the gap in the deck-level checks is real.

Questions 1 to 3 above stay open.

### For the lead: roadmap entries

> Status of F-1037: partial.

> ADR 0954, 2026-11-30, partial: rcfd_io::calculix reads CalculiX .inp decks (*NODE, *ELEMENT C3D4 and C3D8, *NSET and *ELSET with GENERATE and set references, *SURFACE of element faces) into cell zones, node sets and patches, names every other keyword, parameter and nodal surface in its notes and refuses other element types with type and line; the hand-written cantilever and tetrahedral decks equal their Gmsh twins bit for bit, a Gmsh-written deck its .msh within 2.0e-14, the solid case reproduces the Gmsh cantilever with difference 0, import_mesh and inspect_mesh list the sets; 7 of 8 mutations caught by their registered check (M6, a tetrahedron face S2, not reached by I2).

> Gap: The registered deck-level checks do not reach every face label: the tetrahedral deck uses S1 and S3 only, so mutation M6 (tetrahedron face S2) was not caught by its registered check I2 (the unit test U1 catches it, run afterwards as a diagnosis). A follow-up registered under F-1037 with a deck that uses every label S1 to S6 and S1 to S4 closes it.

> Follow-up calculix-same-shape-names: "CalculiX reader: C3D8R, C3D8I, F3D8, DC3D8, F3D4 and DC3D4 read as linear hexahedra and tetrahedra", deps F-1037; acceptance: Every limit not stated here is registered in the ADR before the run. rcfd_io::calculix reads elements of type C3D8R, C3D8I, F3D8 and DC3D8 as linear hexahedra and F3D4 and DC3D4 as linear tetrahedra, each with a note that the element formulation is not carried; a deck of each type gives the topology of the same deck written as C3D8 or C3D4 bit for bit; every other type keeps its refusal; the samples of ADR 0954 keep their results.

> Follow-up calculix-surface-elements: "CalculiX reader: 2D elements of an .inp (CPS3, CPS4, S3, S4) as surface groups", deps F-1037; acceptance: Every limit not stated here is registered in the ADR before the run. rcfd_io::calculix reads 2D elements whose nodes form faces of the deck's 3D elements as a surface group named by their element set, as the Gmsh reader reads boundary elements; a Gmsh-written deck with a physical surface gives the patches of the same model written as MSH 2.2, faces equal and coordinates within 1e-12 of the bounding-box diagonal; a 2D element that is no face of a 3D element is refused naming it; the samples of ADR 0954 keep their results.

> Follow-up calculix-flow-case: "CalculiX .inp decks in the flow case, rcfd check-mesh and convert", deps F-1037, F-1127; acceptance: Every limit not stated here is registered in the ADR before the run. The flow case's mesh.file, rcfd check-mesh and rcfd convert read a file with the extension .inp through rcfd_io::calculix, in the dispatch F-1127 adds for Exodus; the decks of ADR 0954 built through a flow case give the topology of their Gmsh twins bit for bit; every file another reader reads today keeps its path and its content_hash, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): questions 1 to 3, option (a), entered as F-1135, F-1136, F-1137; question 4, option (b): F-1037 stays partial, and its gap is closed by ADR 0957, a registration under F-1037 with decks that use every face label.

Merged at bf682e8f.
