# ADR 0961: F-1136 registration: the CalculiX reader reads the 2D elements of an .inp deck (CPS3, CPS4, S3, S4) as surface groups

Status: **REGISTERED 2026-11-30, written before any code of F-1136 and before any run of its checks.** Before this text
nothing of F-1136 was written, compiled or run: the files and the source under "What was read" and "Sources read" were
read, the deck generator of ADR 0954 was run once into the scratch folder, and a short Gmsh script in the scratch folder
(`explore/g1.py`) wrote the model of ADR 0954 D10 once more to see the files D9 below adds; nothing of rcfd was built or
run. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1136-calculix-surface-elements.md` ([the brief](briefs/f1136-calculix-surface-elements.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1136-calculix-surface-elements`, at the brief's commit 00660586. Scratch folder
`E:/projects/cfd/w49i-work/f1136-calculix-surface-elements-scratch`. Parents:
[ADR 0954](0954-f1037-registration-calculix-inp-reader.md) (F-1037, the reader; its open question 2, answered (a) by the
lead on the maintainer's standing instruction of 2026-11-26, made this item),
[ADR 0957](0957-f1037-registration-calculix-decks-with-every-face-label.md) (the decks that use every face label) and
[ADR 0959](0959-f1135-registration-calculix-same-shape-names.md) (F-1135, the other names of the same shapes, and the
form of a recorded change to an existing refusal test).

Size (agent): done; 0; 0; 1; 200000

## The item

The acceptance of F-1136, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. rcfd_io::calculix reads 2D elements whose nodes form faces of the deck's 3D elements as a surface group named by their element set, as the Gmsh reader reads boundary elements; a Gmsh-written deck with a physical surface gives the patches of the same model written as MSH 2.2, faces equal and coordinates within 1e-12 of the bounding-box diagonal; a 2D element that is no face of a 3D element is refused naming it; the samples of ADR 0954 keep their results.

Clauses: **a1** `rcfd_io::calculix` reads 2D elements whose nodes form faces of the deck's 3D elements as a surface group
named by their element set, as the Gmsh reader reads boundary elements; **a2** a Gmsh-written deck with a physical surface
gives the patches of the same model written as MSH 2.2, faces equal and coordinates within 1e-12 of the bounding-box
diagonal; **a3** a 2D element that is no face of a 3D element is refused naming it; **a4** the samples of ADR 0954 keep
their results. The item's title names the four types read: CPS3, CPS4, S3 and S4.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0954 in full (the reading list: its
design D1 to D11, checks I1 to G1, mutations M1 to M8, Addendum 1, open question 2 and the lead's answers); ADR 0959 in
full (its recorded change F6 to ADR 0954's R1, made after the lead's word, and its results); ADR 0957 lines 1 to 5. Code,
at 00660586:

- `crates/rcfd-io/src/calculix.rs` in full (759 lines): the face tables (lines 25 to 35), `Block::Element` (lines 98 to
  107), `Element` (lines 167 to 174), `element_type` (lines 218 to 228), the `*ELEMENT` keyword and its refusal (lines 276
  to 306), the element data lines (lines 407 to 450), the empty-deck message (lines 528 to 530), the points renumbered in
  order of first use and the cells (lines 532 to 559), the notes of the same-shape types (lines 560 to 578), the
  element-face surfaces (lines 580 to 622), the element sets as cell zones in name order (lines 624 to 652), the node
  sets and `build_mesh` (lines 654 to 719) and the unit test U1.
- `crates/rcfd-io/src/common.rs` lines 140 to 264 (`cell_face_template`, `Shape`, `SurfaceGroup`, `build_mesh`: a face
  of a surface group is matched to the cells by its sorted node numbers; a boundary face goes to the first group that
  names it, a later group that names it again gets nothing from it, and a group left with no boundary face is no patch;
  interior faces become face zones; a face of no cell is refused as `surface group '<name>' has a face that belongs to no
  cell`).
- `crates/rcfd-io/src/gmsh.rs` lines 560 to 654 (`group_names`, `assemble`: the cells first, then each boundary element's
  nodes as a face of every physical group it is in, the groups in order of first appearance, then `build_mesh`).
- `crates/rcfd-mesh/src/mesh.rs` lines 298 and 355 to 415 (`from_cell_faces`: a patch face takes its node loop and owner
  from the cell, not from the group, so the node order of a surface face does not reach the mesh; patches in group order;
  the faces no group names go to `defaultFaces`).
- `crates/rcfd-io/tests/calculix_f1037.rs` lines 240 to 392 (I4 and R1), `crates/rcfd-io/tests/calculix_same_shape_f1135.rs`
  lines 130 to 200 (N3), `crates/rcfd-io/tests/calculix_every_face_f1037.rs` (its test names), and the three committed
  patches `calculix_f1037.mutation.patch` (`HEX_FACES` row 6, hunk at line 28), `calculix_every_face_f1037.mutation.patch`
  (`TET_FACES` row 2, hunk at line 31) and `calculix_same_shape_f1135.mutation.patch` (`element_type`, hunk at line 222).
- `crates/rcfd-io/tests/data/gen_calculix_samples.py` in full; the deck `calculix_gmsh_surface_group.inp` by its keyword
  lines (`*ELEMENT, type=CPS3, ELSET=Surface1` at line 356 with the 66 elements 1224 to 1289, `*ELEMENT, type=C3D4,
  ELSET=Volume1` at line 423 with the elements 1 to 1139, `*ELSET,ELSET=xmin` at line 1563 listing 1224 to 1289,
  `*ELSET,ELSET=solid`, `*NSET,NSET=xmin`, `*NSET,NSET=solid`).
- `docs/mesh-import.md` lines 128 to 147 (the section "CalculiX input decks (F-1037)", which says the `CPS3` elements Gmsh
  writes are refused).
- `scripts/process_report.py` lines 488 to 580 (section r); the [tolerance table](../process/tolerances.md), rows
  "Bit-identity of default output" and "Same discrete problem by two routes".

A search of `crates/`, `apps/`, `scripts/` and `tests/` for `CPS3`, `CPS4`, `TYPE=S3`, `TYPE=S4`, `"S3"`, `"S4"` and
`calculix_gmsh_surface_group` found two existing tests that assert that one of the four types is refused (see
"Existing tests that assert a 2D type is refused" below); no test of `rcfd-api`, `rcfd-workspace` or `rcfd-mcp` names
any of them.

The run of the generator (Python 3.9, Gmsh 4.15.2 from its Python wheel; CalculiX is not installed) into
`explore/gen0` of the scratch folder wrote its 18 files; the 15 hand-written ones equal the repository's byte for byte, and
the three Gmsh-written ones (`calculix_gmsh_box.inp`, `calculix_gmsh_box.msh`, `calculix_gmsh_surface_group.inp`) differ
only in their line ends: Gmsh writes CR LF on this machine, and the repository holds them with LF (`.gitattributes`: `text
auto`, `eol lf`). With the CR removed they equal the repository's byte for byte. `explore/g1.py`, the model of D10 written
again and then as D9 below says, gave the same three files and two more: the MSH 2.2 file of the model with the physical
surface (`$PhysicalNames` `2 2 "xmin"` and `3 1 "solid"`) and, with the physical volume removed, a deck that holds only the
66 `CPS3` elements of `xmin` and the nodes they use.

## Sources read (2026-11-30)

- **S1, the CalculiX ccx user manual**: G. Dhondt, "CalculiX CrunchiX USER'S MANUAL version 2.22", August 5, 2024, the
  open-source project's own documentation (http://www.dhondt.de/ccx_2.22.pdf; the copy ADR 0954 fetched, copied for this
  work into the scratch folder `src/`, SHA-256 `56963f82...27d19d39`, with its text; read in this conversation, the
  figure pages rendered with `pdftoppm`). The PDF page numbers equal the printed ones. Places used:
  - section 7.49 `*ELEMENT`, page 487: the type list, among it "Shell elements": "S3 (3-node triangular shell element)",
    "S4 (4-node quadratic shell element)", S4R, S6, S8, S8R; "Membrane elements" M3D3 to M3D8R; "Plane stress elements":
    "CPS3 (3-node triangular plane stress element)", "CPS4 (4-node quadratic plane stress element)", CPS4R, CPS6, CPS8,
    CPS8R; then plane strain, axisymmetric, beam, truss and special elements.
  - section 6.2.11 "Three-node shell element (S3)", page 101: "For the node numbering and the direction of the normal to
    the surface the reader is referred to the quadratic six-node shell element (S6) in Figure 66 (just drop the middle
    nodes)".
  - Figure 66 "6-node triangular element", page 104: the corner nodes 1, 2, 3 in order around the triangle, the normal `n`
    on the side from which they run counter-clockwise (4, 5, 6 the middle nodes).
  - section 6.2.12 "Four-node shell element (S4 and S4R)", page 104: "For the node numbering and the direction of the
    normal to the surface the reader is referred to the quadratic eight-node shell element (S8) in Figure 68 (just drop
    the middle nodes)".
  - Figure 68 "8-node quadratic element", page 106: the corner nodes 1, 2, 3, 4 in order around the quadrilateral, the
    normal `n` on the side from which they run counter-clockwise (5 to 8 the middle nodes).
  - section 6.2.19 "Three-node plane stress element (CPS3)", page 112: "This element is very similar to the three-node
    shell element. Figures 66 and 67 apply (just drop the middle nodes)."
  - section 6.2.20 "Four-node plane stress element (CPS4 and CPS4R)", page 113: "This element is very similar to the
    eight-node shell element. Figures 68 and 69 apply (just drop the middle nodes)."
  - section 7.49 `*ELEMENT`, pages 486 to 488 (the parameter `ELSET`: the elements are added to the set) and section 7.53
    `*ELSET`, pages 497 to 498, as ADR 0954 cites them; section 7.128 `*SURFACE`, pages 605 to 606 (face labels are given
    for hexahedral and tetrahedral elements only).

What the reader takes from S1 for the four types is their nodes: three (S3, CPS3) or four (S4, CPS4) corner nodes in
order around the element. S1 calls S4 and CPS4 "quadratic" in the list of 7.49 and "linear 4-sided" or "four-node" in
6.2.12 and 6.2.20; the data line has four nodes either way. Their formulation (shell, plane stress, the expansion into
wedges or bricks of Figures 67 and 69, the thickness) is not read: a deck read here uses them as faces only.

No other source is used. No commercial solver documentation was read; no CalculiX code was read. The form of a
Gmsh-written deck is taken from the files Gmsh 4.15.2 wrote on this machine, not from a document.

## Design

**D1, the four types.** In `crates/rcfd-io/src/calculix.rs` a new function `face_type(ty)` gives the node count of the
four types read as faces, compared after the upper-case conversion the reader already does: `S3` and `CPS3` 3, `S4` and
`CPS4` 4; every other name `None`. `element_type` and its lines (218 to 228, the context of ADR 0959's committed patch)
are not changed, nor are the face tables (the context of ADR 0954's and 0957's patches). At `*ELEMENT`, a type that
`element_type` does not read and `face_type` does opens a block of 2D elements; a type neither reads keeps its refusal
and its message byte for byte (`*ELEMENT TYPE=<type> is not read (C3D4 and C3D8 only, and F3D4, DC3D4, C3D8R, C3D8I, F3D8
and DC3D8 read as them)`). Every other 2D type of S1 7.49 (S4R, S6, S8, S8R, the membranes, CPS4R, CPS6, CPS8, CPS8R,
plane strain, axisymmetric) stays refused.

**D2, the data lines.** A 2D element is read as a 3D element is (ADR 0954 D3): its number and its 3 or 4 node numbers,
over continuation lines; too many entries, a keyword before it is complete and a number given twice (among all elements,
2D and 3D) are refused as now. `ELSET=` on its `*ELEMENT` line adds it to the set; `*ELSET` lists and `GENERATE` take it
as any element. `CalculixReport::elements` counts it.

**D3, faces, and the refusal (a3).** The 2D elements are not cells: the points are renumbered in order of first use by the
3D elements only, as now, and the cells are the 3D elements, in file order. After the cells are built, each 2D element in
file order is checked: each of its nodes is defined (else `element <e> names node <n>, which is not defined`, as for a 3D
element), and its nodes, as a set, are the node set of a face of a 3D element, that is every node is a point of the mesh
and the sorted point numbers equal the sorted point numbers of a face of `cell_face_template` of some cell (the match
`build_mesh` and the Gmsh reader use). Otherwise the deck is refused at the element's data line:

    calculix: line <data line>: element <e> (*ELEMENT TYPE=<type>, line <keyword line>) is no face of a 3D element of the deck

A deck with 2D elements and no 3D element is refused this way at its first 2D element; a deck with no element at all keeps
the message `the deck defines no C3D4 or C3D8 element`. The node order of a 2D element (S1's normal) is not checked: the
face takes its node loop and owner from the cell (`from_cell_faces`), as a Gmsh boundary element does.

**D4, surface groups named by element sets (a1).** Each element set that holds 2D elements gives a surface group of its
name with the faces of its 2D members, in the order of its members, a face named twice in it kept once. The groups follow
the `*SURFACE` groups in `build_mesh`, so a boundary face becomes a patch face and an interior face a face-zone face, as
for `*SURFACE` (ADR 0954 D5). Order and precedence: first the sets that an `*ELSET` keyword line names, then the sets
named only by `ELSET=` on `*ELEMENT` lines, each class in order of first definition. A face already in a group earlier in
that order is left out of a later one, and a set left with no face gives no group, with the note `element set '<name>'
(line <n>): its faces are in element sets read before it; no surface group`. This is this ADR's choice; S1 does not say
how a face in two sets is named. The reason: Gmsh writes the geometric entity of each element as `ELSET=` on the
`*ELEMENT` line (`Surface1`, `Volume1`) and each physical group as an `*ELSET` (ADR 0954 D10), and the Gmsh reader names a
boundary face by its physical group; a deck written by hand that names its 2D elements only on `*ELEMENT` lines gets those
names. A set that holds 3D elements keeps its cell zone of them, as now (name order); a set of 2D elements only gives no
cell zone and no "has no elements" note; a set of both gives both, with the note `element set '<name>' holds 3D and 2D
elements: a cell zone and a surface group`. A 2D element in no set is a face with no name: its face stays in
`defaultFaces` (or in no face zone), with the note `<k> 2D elements in no element set; their faces are not named`. An
element set of 2D elements whose name equals that of a `*SURFACE` (letters compared in upper case) is refused, `element set
'<name>' of 2D elements has the name of *SURFACE '<name>'`, so two groups of one name never reach `build_mesh`.

**D5, the cell numbers.** With 2D elements in the deck, the index of an element among all elements is no longer its cell
number (Gmsh writes the 2D block first). Cell zones and `*SURFACE` faces take the cell number of each 3D element; an
`*SURFACE` line that names a 2D element is refused with the existing message `face S<k> of element <e> (<type>) does not
exist`.

**D6, the note per type.** For each of the four types in the deck, one note in order of first appearance, after the
same-shape notes of ADR 0959 and before the other notes: `elements of TYPE=<TYPE> read as faces of the 3D elements, not as
cells (<k> elements, line <n>)` (`lines <n1>, <n2>` where the type opens more than one block). A deck without 2D elements
gets no new note and no changed note, and takes no new path to its mesh: its cells, zones, surfaces and notes are built
as now (a4).

**D7, the existing tests that assert a 2D type is refused.** Two tests do; each is named here and, as the lead asked at
launch, reported before it is changed (open question 1). The changes proposed are recorded here before any code:

- **C1**, ADR 0954's R1, `crates/rcfd-io/tests/calculix_f1037.rs`, `r1_other_types_and_bad_decks_are_refused`: its file
  entry `("calculix_gmsh_surface_group.inp", vec!["CPS3"])` (line 354) asserts that the Gmsh-written deck with the
  physical surface `xmin` is refused naming `CPS3`. By a1 and a2 that deck reads, so this entry fails by the acceptance
  itself. Proposed change, that one line: the file becomes `calculix_gmsh_surface_only.inp` (D9: the same Gmsh model
  with the physical surface only, 66 `CPS3` elements and no 3D element, refused by D3) and the words `vec!["CPS3", "no
  face"]`. The entry keeps its purpose (a real Gmsh-written deck that is refused, naming the type) and R1 its limit, 12 of
  12. R1's text entry `S4` (one S4 element of the nodes 1 to 4 and no 3D element, refused naming `S4` and `line 6`) is
  not changed: by D3 it is refused at line 7 with the words `TYPE=S4, line 6`, which name both.
- **C2**, ADR 0959's N3, `crates/rcfd-io/tests/calculix_same_shape_f1135.rs`, `n3_every_other_type_keeps_its_refusal`: its
  list of 62 names holds `S3`, `S4`, `CPS3` and `CPS4`, each given eight node numbers and required to be refused with
  `TYPE=<type> is not read` and `line 10`. By D1 and D2 those four open a block of 2D elements and their eight-node data
  line is refused at line 11 as too many entries, so four entries fail. Proposed change: the four names leave the list,
  the comment's count of S1's types becomes 54 (with the words "and the 2D types S3, S4, CPS3 and CPS4 read as faces,
  F-1136"), and the two places of `64` (the printed row and the assertion) become `60`. N3 keeps its purpose for every
  other type, with its limit all of its entries, now 60 of 60. The refusal of a four-type element with the wrong node
  count moves to E3.

Nothing else of these files changes. ADR 0957's tests and the tests of `rcfd-api` and `rcfd-workspace` are not changed.
**This work stops after this registration** and reports C1 and C2 to the lead before making them; the code, the decks and
the runs follow the lead's word.

**D8, the new test.** A new file `crates/rcfd-io/tests/calculix_surface_elements_f1136.rs` (header naming ADR 0961 and
F-1136, rule 12) with E1, E2 and E3 below, each printing its numbers and `met` or `MISSED` before its one assertion; and
a unit test `calculix::tests::face_types_are_the_four` (U2) in the module.

**D9, the decks.** `gen_calculix_samples.py` gains lines only after its existing ones: two new functions called last from
`main()`, and in `gmsh_decks` two `gmsh.write` calls and one `gmsh.model.removePhysicalGroups` after its last existing
write. No existing line changes, so the 18 existing files are written as before (G2). New files:

- `calculix_surface_elements_hex8.inp`: the text of `calculix_cantilever_hex8.inp` as `cantilever()` writes it, with a
  comment line naming ADR 0961, and two changes. Before `*ELEMENT, TYPE=C3D8`: `*ELEMENT, TYPE=S4, ELSET=Face1`, the
  elements 81 to 84, each the nodes of face S6 (S1 7.128) of one of the four elements at x = 0, in the order of the
  `*SURFACE, NAME=xmin` lines; `*ELEMENT, TYPE=CPS4, ELSET=Face2`, the elements 85 to 88, each the nodes of face S4 of one
  of the four elements at x = L, in the order of the `xmax` lines, written in the reverse order (normal into the element).
  The two `*SURFACE` blocks are replaced by `*ELSET, ELSET=xmin` `81, 82, 83, 84` and `*ELSET, ELSET=xmax, GENERATE` `85,
  88`. Twin: `calculix_cantilever_hex8.inp`. The 2D block first, as Gmsh writes it, reaches D5; `Face1` and `Face2`
  reach D4's precedence; the reversed CPS4 the node-set match of D3.
- `calculix_surface_elements_tet4.inp`: the text of `calculix_tet_two_blocks.inp` with a comment line naming ADR 0961,
  its two `*SURFACE` blocks removed, and after the 3D blocks `*ELEMENT, TYPE=S3, ELSET=xmin` (elements 13 and 14, the
  nodes of the faces of the `xmin` lines, in their order) and `*element, type=cps3, elset=mid` (elements 15 and 16, the
  interior faces of the `mid` lines, lower case). Twin: `calculix_tet_two_blocks.inp`. Names only from `*ELEMENT` lines;
  `mid` reaches the face zone.
- `calculix_gmsh_surface_group.msh`: the model of `calculix_gmsh_surface_group.inp` (ADR 0954 D10), with its physical
  volume `solid` and physical surface `xmin`, written by Gmsh as MSH 2.2 right after that deck.
- `calculix_gmsh_surface_only.inp`: the same model with the physical volume removed, written by Gmsh as `.inp`: the 66
  `CPS3` elements of `xmin`, `*ELSET,ELSET=xmin`, `*NSET,NSET=xmin` and no 3D element (C1, E3).

The two hand-written functions assert that each deck differs from its twin only as stated. The Gmsh-written files are
written with CR LF line ends on this machine, as the existing ones are, and committed with LF by `.gitattributes`.

**D10, the topic page.** `docs/mesh-import.md`, section "CalculiX input decks (F-1037)": the sentence that names `CPS3`
among the refused types says that `S3`, `S4`, `CPS3` and `CPS4` elements whose nodes form faces of the 3D elements are read
as surface groups named by their element sets (with D4's precedence in one sentence), and that one that is no face is
refused.

No new crate, no new dependency, no file of another crate; no golden, schema text, hash table or `Cargo.toml`. The solid
case and `import_mesh` call the same reader, so a deck with 2D elements that was refused there now reads there; that is
the item, and no file read before changes its result.

## Checks

Every check runs in the release profile, once, as registered, on the commit that adds the code, the decks and the test.
`cargo clippy -p rcfd-io --release --all-targets -- -D warnings` and `python scripts/fmt_check.py rcfd-io` run before
them. "Topology equal" means `MeshTopology` equal by `==` and the point coordinates equal bit for bit, as in ADR 0954.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | a1 | each of `calculix_surface_elements_hex8.inp` and `calculix_surface_elements_tet4.inp`, read by `calculix::read_file_with_report`, against its twin `calculix_cantilever_hex8.inp` or `calculix_tet_two_blocks.inp`: topology equal; cell zones equal (names and cells: `solid`; `left` and `right`); node sets equal; patches `xmin` and `xmax` of 4 faces (hex) and `xmin` of 2 faces and face zone `mid` of 2 faces (tet); the notes name `TYPE=S4` and `TYPE=CPS4` (hex) or `TYPE=S3` and `TYPE=CPS3` (tet) with `read as faces`, and (hex) the sets `Face1` and `Face2` with `no surface group` (`crates/rcfd-io/tests/calculix_surface_elements_f1136.rs`, `e1_surface_element_decks_equal_their_surface_twins`) | 2 of 2 decks with 0 differences and every note named | the tolerance table, row "Same discrete problem by two routes", tightened to exact as in ADR 0954 I1: the same numbers read by two routes; the acceptance (a1) | 2 of 2 | 1 | code verification |
| E2 | a2 | the Gmsh-written `calculix_gmsh_surface_group.inp` against `calculix_gmsh_surface_group.msh` read by `gmsh::read_file`: faces, owner and neighbour equal; patches equal (names, starts, sizes: `xmin` and `defaultFaces`); face zones equal; cell zone `solid` equal to the twin's; `max abs(x_inp - x_msh) / d` over all coordinates, `d` the bounding-box diagonal of the twin; the notes name `TYPE=CPS3` and the set `Surface1` with `no surface group` (`e2_gmsh_written_deck_gives_the_msh_patches`) | equal; `<= 1e-12`; both named | the acceptance (a2, 1e-12); the tolerance table, row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates the two) | 2.0e-14 (ADR 0954 I4 measured 2.04e-14 on the same nodes) | 49 | code verification |
| E3 | a3 | decks given as text to `read_str`, each refused with a message containing the words stated: a CPS3 of the nodes 1, 2, 7 of a C3D8 (`element 9`, `TYPE=CPS3`, `no face`); an S4 of the nodes 1, 2, 7, 8 of a C3D8 (`element 9`, `TYPE=S4`, `no face`); an S3 of the nodes 1, 2 and a node 9 that no 3D element uses (`TYPE=S3`, `no face`); an S4 of the four nodes of a C3D4 (`TYPE=S4`, `no face`); a CPS4 with no 3D element (`element 1`, `TYPE=CPS4`, `no face`); the file `calculix_gmsh_surface_only.inp` (`element 1224`, `TYPE=CPS3`, `no face`); negative controls: an `*SURFACE` label `S1` on a CPS3 element (`S1`, `(CPS3)`), a CPS3 data line of 5 entries (`5 entries`), a CPS3 naming the undefined node 99 (`node 99`), an `*ELSET` of 2D elements named as an `*SURFACE` (`*SURFACE`), and the types S4R, CPS4R, M3D4, CPE4, CAX4 and S8 each refused with `TYPE=<type> is not read`; every byte prefix of `calculix_surface_elements_tet4.inp` returns a result or an error without a panic (`e3_elements_that_are_no_face_are_refused`) | 16 of 16 named; n of n prefixes without a panic | the acceptance (a3, "refused naming it"); S1 7.49 (the types that stay refused) | 16 of 16; n of n | 1 | code verification |
| U2 | D1 | unit test `calculix::tests::face_types_are_the_four`: `face_type` gives 3 for `S3` and `CPS3`, 4 for `S4` and `CPS4`, and `None` for the 2D names of S1 7.49 that stay refused (S4R, S6, S8, S8R, M3D3, M3D4, M3D4R, M3D6, M3D8, M3D8R, CPS4R, CPS6, CPS8, CPS8R, CPE3, CPE4, CPE4R, CPE6, CPE8, CPE8R, CAX3, CAX4, CAX4R, CAX6, CAX8, CAX8R) and for `C3D4` and `C3D8` | 32 of 32 | S1 7.49 | 32 of 32 | 1 | code verification |
| A4 | a4 | ADR 0954's, 0957's and 0959's tests, passing: `rcfd-io` `--lib` (U1, U2), `calculix_f1037` (6 tests; R1 with C1 only), `calculix_every_face_f1037` (2), `calculix_same_shape_f1135` (3; N3 with C2 only); `rcfd-io` `gmsh_samples` and `gmsh_periodic_f1025` (the Gmsh reader, unchanged); `rcfd-api` `calculix_solid_f1037`; `rcfd-workspace` `calculix_import_f1037`; and the three committed patches apply to the new code (`git apply --check`) | 0 failed; 3 of 3 apply | the acceptance (a4); rule 3 | 0 failed; 3 of 3 | 1 | unchanged default output |
| G2 | a4 | `gen_calculix_samples.py` run with an output folder in the scratch folder: the 15 hand-written files of ADR 0954, 0957 and 0959 equal the repository's byte for byte; the 3 Gmsh-written ones equal it with CR removed (D9); the 2 new hand-written decks equal the committed ones byte for byte and the 2 new Gmsh-written files with CR removed | 22 of 22 equal | the tolerance table, row "Bit-identity of default output" | 22 of 22 | 1 | unchanged default output |
| B1 | a4 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | a4 | `git diff --name-status 00660586` names only: `calculix.rs`, `gen_calculix_samples.py`, the four new data files, the new test file and its mutation patch, `calculix_f1037.rs` (C1, one line), `calculix_same_shape_f1135.rs` (C2), `docs/mesh-import.md`, this ADR and `docs/roadmap/proposals/0961-F-1136.json`; no golden, hash table, schema text, `Cargo.toml`, `Cargo.lock`, `docs/roadmap.json` or `docs/adr/index.md` | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |

E2's estimate: the two files hold the same nodes, 14 significant digits in the deck against 16 or 17 in MSH (ADR 0954
D10), so the largest difference is about `0.5e-13 * 2 / 2.449 = 4e-14` of the diagonal at most and ADR 0954 measured
2.04e-14; the margin is `1e-12 / 2.04e-14 = 49`.

Then, as the goal of the brief asks: fmt and clippy of `rcfd-io`, `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check --start 1140` and `python scripts/process_report.py --check`.

## Negative controls and mutations (rule 16)

Negative controls are E3's four controls and its six types that stay refused. Mutations, each run once on a `git archive`
copy of the code commit in the scratch folder with `--target-dir target/mutation`, the diff checked with `git diff
--stat`, the test file `calculix_surface_elements_f1136` run once. For each, the data of a registered check that reaches
the mutated line is named.

| Id | Mutation | Data that reaches the line | Expected to be caught by |
|---|---|---|---|
| M1 | D4's precedence removed (all sets in order of first definition) | the Gmsh deck: `Surface1` (line 356) is defined before `xmin` (line 1563) and takes its 66 faces; the hex deck: `Face1` and `Face2` before `xmin` and `xmax` | E2 (patch `Surface1`, not `xmin`), E1 |
| M2 | D5 undone: an element's index among all elements used as its cell number | the hex deck (2D block first: zone `solid` shifted by 8, or refused out of range) and the Gmsh deck (66 elements first) | E1, E2 (zone `solid`) |
| M3 | D3's face check removed (2D elements passed to `build_mesh` unchecked) | E3's first two decks: `build_mesh` refuses with `surface group ... belongs to no cell`, which names no element and no type | E3 |
| M4 | `S3` removed from `face_type` | the tet deck's `*ELEMENT, TYPE=S3` line: refused as a type not read | E1, U2 |
| M5 | D3's match by the node list as written, not as a set | the hex deck's reversed CPS4 elements: refused as no face | E1 |
| M6 | D6's note dropped | the notes of both decks of E1 and of the Gmsh deck | E1, E2 |
| M7 | D4's "left out of a later set" removed (a face kept in every set that names it) | the Gmsh deck: `Surface1` names `xmin`'s faces again; `build_mesh` gives it no patch, and the note on `Surface1` is not written | E2 (the note) |

M1 is committed as `crates/rcfd-io/tests/calculix_surface_elements_f1136.mutation.patch` (made with `git diff`), its first
line `# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test calculix_surface_elements_f1136
-- e2_gmsh_written_deck_gives_the_msh_patches`.

## Decision rule

Done for F-1136 if every clause holds in its registered run with no amendment, the defaults are bit-identical (A4, G2, B1,
G1) and each mutation is caught by a registered check; partial otherwise. The changes C1 and C2 to ADR 0954's R1 and ADR
0959's N3 are recorded here before any code and are not amendments; they are made only on the lead's word (question 1).

## Not covered

- The formulation of the four types (shell, plane stress, thickness, normal direction): a deck read here uses them as
  faces. A 2D element's node order is not checked against the outward normal (D3).
- The other 2D types of S1 7.49 (S4R, CPS4R, S6, S8, the membranes, plane strain and axisymmetric elements, and the
  quadratic CPS6 and CPS8): refused as now (question 2).
- A face named both by a `*SURFACE` and by a set of 2D elements of another name: `build_mesh` gives the boundary face to
  the `*SURFACE`, which comes first, and the set gets no patch from it without a note of its own.
- The solid case, `import_mesh` and `inspect_mesh` are not checked with the new decks: they call the same reader. The
  solid case refuses a deck that has a node set and a patch of one name (as Gmsh writes `*NSET,NSET=xmin` beside the
  physical surface) by `from_mesh`'s duplicate-set message, as ADR 0954 D6 says; the mesh itself reads.
- Wedges, pyramids and quadratic 3D elements, and 2D meshes without 3D elements: refused, as now.

## Open questions for the maintainer

1. **The two existing tests that assert a 2D type is refused (D7).** (a) Make C1 (R1's file entry becomes the Gmsh-written
   `calculix_gmsh_surface_only.inp` with the words `CPS3` and `no face`; R1 keeps 12 of 12) and C2 (N3 without `S3`,
   `S4`, `CPS3` and `CPS4`; 60 of 60), each in its own commit naming this question, and carry out the rest of this
   registration; (b) make reading 2D elements opt-in (a new reader entry, the default `read_str` and `read_file` refusing
   as now), so no existing test changes, and the solid case and `import_mesh` keep refusing Gmsh decks with a physical
   surface until a later item switches them; (c) leave R1 and N3 unedited and let them fail as recorded consequences of
   the acceptance; (d) stop F-1136. Recommended (a): the acceptance makes the default reader read these decks (a1, a2),
   each change keeps its test's purpose for every type and deck that stays refused, and the refusal of a 2D element that
   is no face is checked by E3. Not taken here: the lead asked at launch that such a test be named in the registration and
   reported before it is changed, so this work stops after this commit.
2. **Other 2D types.** (a) A follow-up reads S4R and CPS4R as S4 and CPS4, and M3D3, M3D4, M3D4R, CPE3, CPE4, CPE4R,
   CAX3, CAX4 and CAX4R by their corner nodes, as faces; (b) keep the four types the item names. Recommended (b) until a
   deck that needs them is met: Gmsh writes CPS3 and CPS4, and the item's title names four types. Not taken: it widens the
   scope (rule 6).

## Addendum 1: state when stopped (2026-11-30)

**Question 1 waits for the maintainer.** On 2026-11-30 the lead first answered question 1 with option (a) and question 2
with option (b), on the maintainer's standing instruction of 2026-11-26. The lead then withdrew the answer to question 1:
rule 2 ("Existing tests and ignored records are not edited") has no exception the lead can grant, so editing R1 and N3
needs the maintainer's word. The answer to question 2 (option (b), the four types only) stands. This work stopped on that
word. Nothing after this addendum builds on C1 or C2.

Commits after the registration (19ca24d4), all made before the withdrawal arrived and left on the branch as they are:
c68f73f5 (C1 alone, one line of `calculix_f1037.rs`), 456afec7 (C2 alone, `calculix_same_shape_f1135.rs`), and
e4727db2 (the reader's 2D branch, the generator's new functions and Gmsh writes, the four new data files, the test file
`calculix_surface_elements_f1136.rs`, U2 and the section of `docs/mesh-import.md`). After C1 and C2 and again on
e4727db2, `git apply --check` passed for the three committed patches of ADRs 0954, 0957 and 0959.

Before the runs `python scripts/fmt_check.py rcfd-io` and `cargo clippy -p rcfd-io --release --all-targets -- -D
warnings` passed. The runs below were each made once, in the release profile, on e4727db2, with no limit changed. That
commit holds C1 and C2, so A4 depends on them. E1, E2, E3, U2, G2 and B1 do not touch R1 or N3. They are recorded as
measured and are not a verdict.

| Id | Measured | Met |
|---|---|---|
| E1 | hex deck: 80 cells, 0 differences from `calculix_cantilever_hex8.inp`, node sets equal, `xmin` 4 and `xmax` 4, zones `[solid]`, 4 of 4 notes (S4 and CPS4 at lines 195 and 200, `Face1` and `Face2` with no surface group); tet deck: 12 cells, 0 differences from `calculix_tet_two_blocks.inp`, `xmin` 2, face zone `mid` 2, zones `[left, right]`, 2 of 2 notes | met |
| E2 | 1139 cells, 351 points; patches `xmin` (start 1990, 66 faces) and `defaultFaces` (2056, 510), equal to the MSH 2.2 twin, faces, owner, neighbour and face zones equal; zone `solid` equal; max coordinate difference / diagonal (2.449) = 2.04e-14 (limit 1e-12); notes for `TYPE=CPS3` (66 elements, line 356) and `Surface1` | met |
| E3 | 16 of 16 refused with the stated words, for example `line 13: element 9 (*ELEMENT TYPE=CPS3, line 12) is no face of a 3D element of the deck` and, for the Gmsh-written `calculix_gmsh_surface_only.inp`, `line 50: element 1224 (*ELEMENT TYPE=CPS3, line 49) ...`; 685 of 685 byte prefixes of the tet deck returned without a panic (129 read, 556 refused) | met |
| U2 | `face_types_are_the_four` passed in `rcfd-io --lib` (35 passed) | met |
| A4 | `rcfd-io --lib` 35 passed; `calculix_f1037` 6 passed (R1 12 of 12, with C1); `calculix_every_face_f1037` 2; `calculix_same_shape_f1135` 3 (N3 60 of 60, with C2); `gmsh_periodic_f1025` 6 (2 ignored before this work); `gmsh_samples` 1; `rcfd-api` `calculix_solid_f1037` 2; `rcfd-workspace` `calculix_import_f1037` 1; 0 failed; 3 of 3 patches apply | met, with C1 and C2 |
| G2 | 22 of 22 files: 17 byte for byte, the 5 Gmsh-written ones equal with CR removed | met |
| B1 | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |
| G1 | not run | not run |

Mutations M1 to M7, each once on a `git archive` copy of e4727db2 with `--target-dir target/mutation`. Each diff was one
file (`git diff --stat`), and the test file was run once per mutation:

| Id | Caught by |
|---|---|
| M1 | E2 (patch `Surface1`, not `xmin`) and E1 (`Face1`, `Face2`) |
| M2 | E1 and E2 (`cell zone ... has out-of-range cell`) |
| M3 | E3 (10 of 16; the five decks read, and the Gmsh deck refused by `build_mesh` without the element) |
| M4 | E1 (the tet deck refused at `TYPE=S3`) and E3 |
| M5 | E1 and E2 (each refused as no face) |
| M6 | E1 and E2 (the notes) |
| M7 | E1 and E2 (the notes on `Face1`, `Face2` and `Surface1`) |

7 of 7 caught. Not done: the committed patch of M1 (`calculix_surface_elements_f1136.mutation.patch`), G1, and the
proposal file `docs/roadmap/proposals/0961-F-1136.json`. These come after the maintainer's answer.

Decision by the registered rule: none yet. F-1136 stays todo until the maintainer answers question 1. Under answer (a),
c68f73f5 and 456afec7 can stand as made, and the rest of the registration (M1's patch, G1, the proposal) follows. Under
another answer, those two commits are reverted and the runs that depend on them are made again by an amendment.

## Answers of the maintainer (2026-12-04), written by the lead

Question 1: option (a), the edits C1 (R1's file entry becomes the Gmsh-written surface-only deck) and C2 (N3 without S3, S4, CPS3 and CPS4) of the existing tests are approved, the maintainer's answer of 2026-12-04 ("approve all recommendations", to the lead's decision brief of that day). The work goes on from where it stopped.

## Addendum 2: results (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, after the maintainer's answer above.
Nothing above this addendum is changed, and nothing registered is amended. Under answer (a), c68f73f5 (C1) and 456afec7
(C2) stand as made. `origin/main` (8aa82b72) was merged into the branch (258e0087, no conflict). Then, as Addendum 1 left
it: M1 was committed as `crates/rcfd-io/tests/calculix_surface_elements_f1136.mutation.patch` (5f5d966a, made with `git
diff`, its first line the `# expect-fail:` line registered above), G1 was run, and the proposal file was written.

**Checks.** The registered runs are those of Addendum 1, on e4727db2. As the lead asked, each check ran once more on
5f5d966a (that code with main merged), in the release profile. fmt (`scripts/fmt_check.py rcfd-io`) and clippy (`-p
rcfd-io --release --all-targets -- -D warnings`) passed before them. The first attempt of this second run used a target
folder in which the F-1137 worktree had just built the same crates. Cargo took that worktree's artifacts as current for
this one, because this worktree's sources were older than them. So the attempt ran the reader and the tests of main
without F-1136 (R1 still on `calculix_gmsh_surface_group.inp`; E1, E2 and E3 refused at `TYPE=S4` and `TYPE=CPS3`). It
did not run this branch's code, so it is no result. Its logs are kept in the scratch folder. The run below used a target
folder of its own.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| E1 | 2 of 2 decks with 0 differences and every note named | hex deck 80 cells, tet deck 12 cells, 0 differences from their twins, node sets equal, `xmin` and `xmax` 4 and 4, `xmin` 2 and face zone `mid` 2, every note named (4 of 4, 2 of 2) | met | code verification |
| E2 | equal; `<= 1e-12`; both named | 1139 cells, 351 points; patches `xmin` (1990, 66) and `defaultFaces` (2056, 510) equal to the MSH 2.2 twin's, faces, owner, neighbour and face zones equal, zone `solid` equal; 2.04e-14 of the diagonal (2.449); both notes named | met | code verification |
| E3 | 16 of 16 named; n of n prefixes without a panic | 16 of 16 (the Gmsh-written surface-only deck refused at line 50, element 1224, `TYPE=CPS3`, no face); 685 of 685 prefixes of the tet deck (129 read, 556 refused), 0 panics | met | code verification |
| U2 | 32 of 32 | 32 of 32 | met | code verification |
| A4 | 0 failed; 3 of 3 apply | `rcfd-io --lib` 35 passed; `calculix_f1037` 6 (R1 12 of 12, with C1); `calculix_every_face_f1037` 2; `calculix_same_shape_f1135` 3 (N3 60 of 60, with C2); `gmsh_samples` 1; `gmsh_periodic_f1025` 6 (2 ignored before this work); `rcfd-api` `calculix_solid_f1037` 2; `rcfd-workspace` `calculix_import_f1037` 1; 0 failed; the 3 patches of ADRs 0954, 0957 and 0959 apply, and this ADR's patch too | met | unchanged default output |
| G2 | 22 of 22 equal | 22 of 22: 17 byte for byte, the 5 Gmsh-written ones equal with CR removed | met | unchanged default output |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met | unchanged default output |
| G1 | as stated | `git diff --name-status origin/main HEAD` (main merged, so the base 00660586 of the registration is replaced by main): `calculix.rs`, `gen_calculix_samples.py`, the four new data files, the new test file and its mutation patch, `calculix_f1037.rs` (C1), `calculix_same_shape_f1135.rs` (C2), `docs/mesh-import.md`, this ADR and the proposal file; no golden, hash table, schema text, `Cargo.toml`, `Cargo.lock`, `docs/roadmap.json` or `docs/adr/index.md` | met | unchanged default output |

`cargo test -q -p rcfd-cli --release --test docs_site`: 2 passed. `python scripts/roadmap_proposals.py check --start 1143
docs/roadmap/proposals/0961-F-1136.json`: "F-1136: todo -> done". `python scripts/process_report.py --check`: one failure,
`docs/adr/index.md` not current (a generated file, the lead's, rule 9).

Mutations M1 to M7, each once more on a `git archive` copy of 5f5d966a with `--target-dir target/mutation`, each diff one
file (`git diff --stat`: M1 one line removed, the others one line changed), the test file run once per mutation:

| Id | Caught by |
|---|---|
| M1 | E2 (patch `Surface1`, not `xmin`) and E1 |
| M2 | E1 and E2 (`cell zone 'Volume1' has out-of-range cell`) |
| M3 | E3 (10 of 16) |
| M4 | E1 (the tet deck refused at `TYPE=S3`) and E3 |
| M5 | E1 and E2 (refused as no face) |
| M6 | E1 and E2 (the notes) |
| M7 | E1 and E2 (the notes) |

7 of 7 caught, as in Addendum 1. The committed patch applied to the copy made its `# expect-fail:` command fail (E2
missed, exit 101). The mutation copy is deleted afterwards. Deviations: G1 is taken against `origin/main` instead of
00660586, because main was merged first. Not run: nothing registered was left out.

Size (actual): done; 0; 0; 1; 200000.

Decision by the registered rule: **done**. Every clause held in its registered run (Addendum 1) with no amendment, and
again on the merged code. The defaults are bit-identical (A4, G2, B1, G1), and each of the 7 mutations was caught by a
registered check. C1 and C2 were made on the maintainer's word (question 1, option (a)). Question 2 stands as answered
(b) by the lead, as Addendum 1 records.

### For the lead: roadmap entries

> Status of F-1136: done.

> ADR 0961, 2026-12-04, done: rcfd_io::calculix reads S3, S4, CPS3 and CPS4 elements whose nodes form faces of the deck's 3D elements as surface groups named by their element sets (an *ELSET keyword's sets before those named on *ELEMENT lines); the Gmsh-written deck with the physical surface xmin gives the MSH 2.2 twin's patches with faces equal and coordinates within 2.0e-14 of the diagonal; a 2D element that is no face is refused naming it (16 of 16); the samples of ADR 0954 keep their results, with ADR 0954's R1 and ADR 0959's N3 edited by the maintainer's answer (a) of 2026-12-04; 7 of 7 mutations caught.
