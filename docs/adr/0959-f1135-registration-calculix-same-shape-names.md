# ADR 0959: F-1135 registration: the CalculiX reader reads C3D8R, C3D8I, F3D8, DC3D8, F3D4 and DC3D4 as linear hexahedra and tetrahedra

Status: **REGISTERED 2026-11-30, written before any code of F-1135 and before any run of its checks.** Before this text
nothing of F-1135 was written, compiled or run: the files and the source under "What was read" and "Sources read" were
read; nothing of rcfd was built or run. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1135-calculix-same-shape-names.md` ([the brief](briefs/f1135-calculix-same-shape-names.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1135-calculix-same-shape-names`,
at the brief's commit 475d98d0. Scratch folder `E:/projects/cfd/w49i-work/f1135-calculix-same-shape-names-scratch`.
Parents: [ADR 0954](0954-f1037-registration-calculix-inp-reader.md) (F-1037, the reader; its open question 1, answered
(a) by the lead on the maintainer's standing instruction of 2026-11-26, made this item) and
[ADR 0957](0957-f1037-registration-calculix-decks-with-every-face-label.md) (the decks that use every face label, which
this item uses as twins).

Size (agent): done; 0; 0; 1; 140000

## The item

The acceptance of F-1135, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. rcfd_io::calculix reads elements of type C3D8R, C3D8I, F3D8 and DC3D8 as linear hexahedra and F3D4 and DC3D4 as linear tetrahedra, each with a note that the element formulation is not carried; a deck of each type gives the topology of the same deck written as C3D8 or C3D4 bit for bit; every other type keeps its refusal; the samples of ADR 0954 keep their results.

Clauses: **a1** `rcfd_io::calculix` reads elements of type C3D8R, C3D8I, F3D8 and DC3D8 as linear hexahedra and F3D4 and
DC3D4 as linear tetrahedra; **a2** each with a note that the element formulation is not carried; **a3** a deck of each
type gives the topology of the same deck written as C3D8 or C3D4 bit for bit; **a4** every other type keeps its refusal;
**a5** the samples of ADR 0954 keep their results.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0954 in full (the reading list: its
design D1 to D11, checks I1 to G1, mutations M1 to M8, Addendum 1 and the lead's answers); ADR 0957 lines 1 to 140 (its
reading, sources, design E1 to E4 and the head of its table of checks) and its mutation rows of M4. Code, at 475d98d0:

- `crates/rcfd-io/src/calculix.rs` lines 1 to 420 and 480 to 709: the face tables `HEX_FACES` and `TET_FACES` (lines 24 to
  34), `Block::Element` (lines 96 to 103), `Element` (lines 164 to 169), the `*ELEMENT` keyword and its type match (lines
  257 to 274; the refusal `*ELEMENT TYPE={ty} is not read (C3D4 and C3D8 only)` at line 265), the element data lines
  (lines 381 to 418), the empty-deck message (line 496), the cell faces by `cell_face_template` (line 523), the face label
  lookup and its message naming `C3D4` or `C3D8` by shape (lines 541 to 553), the notes (lines 650 to 668) and the unit
  test U1.
- `crates/rcfd-io/tests/calculix_f1037.rs` lines 1 to 30 and 270 to 411 (R1, C1);
  `crates/rcfd-io/tests/calculix_every_face_f1037.rs` lines 1 to 60 (the topology comparison of ADR 0954, written again);
  the committed patches `crates/rcfd-io/tests/calculix_f1037.mutation.patch` (ADR 0954 M1, `HEX_FACES` row 6, hunk at line
  28) and `crates/rcfd-io/tests/calculix_every_face_f1037.mutation.patch` (ADR 0957, `TET_FACES` row 2, hunk at line 31).
- `crates/rcfd-io/tests/data/gen_calculix_samples.py` in full; the decks `calculix_every_face_hex8.inp` (448 lines, its
  one `*ELEMENT, TYPE=C3D8` at line 192) and `calculix_every_face_tet4.inp` (52 lines, `*ELEMENT, TYPE=C3D4, ELSET=left`
  at line 15 and `ELSET=right` at line 22), by their `*ELEMENT` lines.
- `crates/rcfd-mesh/src/mesh.rs`: `node_sets` and `node_set` (lines 760 to 766).
- `docs/mesh-import.md` lines 130 to 142 (the section "CalculiX input decks (F-1037)", which says `C3D8R` is refused).
- `scripts/process_report.py`, section r; the [tolerance table](../process/tolerances.md), rows "Bit-identity of default
  output" and "Same discrete problem by two routes".

A search of `crates/` for the six names (`C3D8R`, `C3D8I`, `F3D8`, `DC3D8`, `F3D4`, `DC3D4`) in `.rs`, `.py` and `.patch`
files found one place: ADR 0954's test R1, `crates/rcfd-io/tests/calculix_f1037.rs`, `r1_other_types_and_bad_decks_are_refused`,
lines 296 to 300, a deck of one `C3D8R` element that must be refused naming `C3D8R` and `line 10` (see "ADR 0954's R1"
below). No test of ADR 0957 names any of them; no test asserts the whole refusal message (a search for `C3D4 and C3D8`
and `is not read (` in `crates/` found only the reader's own line).

## Sources read (2026-11-30)

- **S1, the CalculiX ccx user manual**: G. Dhondt, "CalculiX CrunchiX USER'S MANUAL version 2.22", August 5, 2024, the
  open-source project's own documentation (http://www.dhondt.de/ccx_2.22.pdf; the copy ADR 0954 fetched, copied for this
  work into the scratch folder `src/`, SHA-256 `56963f82...27d19d39`, with its text; read in this conversation). The PDF
  page numbers equal the printed ones. Places used:
  - section 7.49 `*ELEMENT`, pages 486 to 488: the type list. "General 3D solids": C3D4 "4-node linear tetrahedral
    element", C3D6, C3D8 "3D 8-node linear hexahedral element", C3D8I "3D 8-node linear hexahedral element with
    incompatible modes", C3D8R "the C3D8 element with reduced integration", C3D10, C3D10T, C3D15, C3D20, C3D20R. "General
    CFD fluid elements": F3D4 "4-node linear tetrahedral element", F3D6, F3D8 "8-node linear hexahedral element".
    "'ABAQUS' 3D solids for heat transfer (names are provided for compatibility)": "DC3D4: identical to C3D4", DC3D6,
    "DC3D8: identical to C3D8", DC3D10, DC3D15, DC3D20. Then shells S3, S4, S4R, S6, S8, S8R; membranes M3D3, M3D4,
    M3D4R, M3D6, M3D8, M3D8R; plane stress CPS3, CPS4, CPS4R, CPS6, CPS8, CPS8R; plane strain CPE3, CPE4, CPE4R, CPE6,
    CPE8, CPE8R; axisymmetric CAX3, CAX4, CAX4R, CAX6, CAX8, CAX8R; beams B21, B31, B31R, B32, B32R; trusses T2D2, T3D2,
    T3D3; special elements D, GAPUNI, DASHPOTA, SPRING1, SPRING2, SPRINGA, DCOUP3D, MASS and Uxxxx (user element).
  - section 6.2.1 "Eight-node brick element (C3D8 and F3D8)", page 94: the C3D8 node numbering "follows the convention of
    Figure 57"; "The F3D8 element is the corresponding fluid element."
  - section 6.2.2 "Eight-node brick element with reduced integration (C3D8R)", pages 94 to 96: "The shape functions are
    the same as for the C3D8 element ... The node numbering follows the convention of Figure 57"; one integration point.
  - section 6.2.3 "Incompatible mode eight-node brick element (C3D8I)", page 96: "an improved version of the
    C3D8-element ... obtained by supplementing the standard shape functions with so-called bubble functions, which have a
    zero value at all nodes"; with 7.49's "3D 8-node linear hexahedral element with incompatible modes", its eight nodes
    are those of the C3D8 element.
  - section 6.2.6 "Four-node tetrahedral element (C3D4 and F3D4)", page 99: the C3D4 node numbering "follows the
    convention of Figure 62"; "The F3D4 element is the corresponding fluid element."
  - section 7.128 `*SURFACE`, pages 605 to 606: the face numbering is given "For hexahedral elements" and "for tetrahedral
    elements", by element shape, not by type name.

What the reader reads from a deck is the element's nodes and its faces; S1 gives the six names the node order and the face
labels of C3D8 or C3D4 (C3D8R and F3D8 by Figure 57 directly, DC3D8 and DC3D4 as "identical", F3D4 by Figure 62 directly,
C3D8I as the C3D8 element supplemented by functions that vanish at the nodes). What they differ in (integration,
incompatible modes, fluid or heat-transfer unknowns) is the element formulation, which a mesh does not carry.

No other source is used. No commercial solver documentation was read; no CalculiX code was read.

## Design

**F1, the type table.** In `crates/rcfd-io/src/calculix.rs`, the type match of `*ELEMENT` (lines 262 to 266) becomes a
table of eight names, compared after the upper-case conversion it already does: `C3D4` and `C3D8` as now; `F3D4` and
`DC3D4` as `(Shape::Tet, 4)` with the linear name `C3D4`; `C3D8R`, `C3D8I`, `F3D8` and `DC3D8` as `(Shape::Hex, 8)` with
the linear name `C3D8`. Every other name, matched exactly (no prefix), is refused at its line as now; the message's
parenthesis names what is read: `calculix: line <n>: *ELEMENT TYPE=<type> is not read (C3D4 and C3D8 only, and F3D4,
DC3D4, C3D8R, C3D8I, F3D8 and DC3D8 read as them)`. The words a test of ADR 0954 or 0957 checks (`TYPE=<type>`, the type,
`line <n>`) are kept.

**F2, the note (a2).** For each of the six names that occurs in the deck, one note, in order of first appearance, before
the notes the reader writes now: `elements of TYPE=<TYPE> read as linear <hexahedra or tetrahedra> (C3D8 or C3D4); the
element formulation is not carried (<k> elements, line <n>)`, with `lines <n1>, <n2>` where the type opens more than one
`*ELEMENT` block. A deck of C3D4 and C3D8 only gets no new note, so its report is unchanged.

**F3, the face label message.** The element keeps the type name as read (upper case); the message for a label the shape
does not have (lines 548 to 552) names that name, so `C3D4` and `C3D8` elements give the same bytes as now and a `C3D8R`
element gives `face S7 of element 1 (C3D8R) does not exist`. Nothing else of the reader changes: the cells, the faces, the
sets and the surfaces of a read element depend only on its shape and its nodes, as for C3D4 and C3D8. The face tables
and the lines of the two committed patches are not touched, so both patches still apply.

**F4, the decks.** `gen_calculix_samples.py` gains one function, called last from `main()`; no existing line of the
script changes, so ADR 0954's and 0957's decks are written byte for byte as before (G2). It writes, from the text of the
two ADR 0957 decks as the script itself writes them:

- `calculix_same_shape_c3d8r.inp`, `calculix_same_shape_c3d8i.inp`, `calculix_same_shape_f3d8.inp`,
  `calculix_same_shape_dc3d8.inp`: `calculix_every_face_hex8.inp` with its first (comment) line replaced by a comment
  naming ADR 0959 and the type, and `*ELEMENT, TYPE=C3D8` replaced by `*ELEMENT, TYPE=<type>`. Twin:
  `calculix_every_face_hex8.inp` (80 elements, surfaces `S1` to `S6`, 168 faces, cell zone `solid`, node set `Nall`).
- `calculix_same_shape_mixed_hex8.inp`: the same, `*ELEMENT, TYPE=C3D8` kept for elements 1 to 40 and a line
  `*ELEMENT, TYPE=C3D8R` inserted before element 41 (C3D8 and C3D8R in one deck, the element order unchanged). Twin as
  above.
- `calculix_same_shape_f3d4.inp`: `calculix_every_face_tet4.inp` with its comment replaced and both `TYPE=C3D4` replaced
  by `TYPE=F3D4`; `calculix_same_shape_dc3d4.inp`: the same with `TYPE=DC3D4` in the first block and the second block's
  keyword line written in lower case, `*element, type=dc3d4, elset=right`. Twin: `calculix_every_face_tet4.inp` (12
  elements, zones `left` and `right`, surfaces `S1` to `S4`, 20 faces).

The script asserts that each new deck differs from its twin only in the lines named. The twins use every face label (ADR
0957), so every row of each face table is reached through each new type.

**F5, the test.** A new file `crates/rcfd-io/tests/calculix_same_shape_f1135.rs` (header naming ADR 0959 and F-1135, rule
12), with tests N1, N2 and N3 below, each printing its numbers and `met` or `MISSED` before its one assertion. ADR 0954's
and 0957's test files are not edited, except the one recorded change below.

**F6, ADR 0954's R1 (a recorded change).** R1 (`crates/rcfd-io/tests/calculix_f1037.rs`,
`r1_other_types_and_bad_decks_are_refused`, lines 296 to 300) asserts that a deck of one `C3D8R` element is refused
naming `C3D8R` and `line 10`. With F1 that deck reads, so R1 would fail by the acceptance itself (a1). The recorded change:
in that one entry, the name `C3D8R` becomes `S8R` in its three places (the label, `TYPE=S8R` in the deck text, the word
checked); `S8R` is an 8-node element of S1 7.49 (a shell) that stays refused, so the entry keeps its deck of eight nodes,
its refusal at line 10, its purpose (an eight-node type that is not a solid hexahedron is refused; ADR 0954's M4 ran
against it) and R1's limit, 12 of 12. Nothing else of R1 or of the file changes. The `C3D8R` deck moves, as a read, to N1.
**This work stops after this registration** and reports the change to the lead before making it, as the lead asked at
launch; the code, the decks and the runs follow the lead's word (open question 1).

**F7, the topic page.** `docs/mesh-import.md`, section "CalculiX input decks (F-1037)": the sentence that names `C3D8R`
among the refused types names the six types as read, with the note, and keeps `C3D10`, shells and `CPS3` as refused.

No new crate, no new dependency, no file of another crate; no golden, schema text, hash table or `Cargo.toml`.

## Checks

Every check runs in the release profile, once, as registered, on the commit that adds the code, the decks and the test.
clippy and the format check (`python scripts/fmt_check.py`) of `rcfd-io` run before them. "Topology equal" means
`MeshTopology` equal by `==` and the point coordinates equal bit for bit, as in ADR 0954.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| N1 | a1, a2, a3 | each of `calculix_same_shape_c3d8r.inp`, `..._c3d8i.inp`, `..._f3d8.inp`, `..._dc3d8.inp` and `..._mixed_hex8.inp` read by `calculix::read_file_with_report` against `calculix_every_face_hex8.inp`: topology equal; node set `Nall` equal; the report's counts (nodes, elements, element sets, node sets, surfaces) equal; exactly one note contains `the element formulation is not carried`, and it names `TYPE=<type>`, `linear hexahedra` and `C3D8`; the other notes equal the twin's in order (`crates/rcfd-io/tests/calculix_same_shape_f1135.rs`, `n1_hexahedral_names_read_as_c3d8`) | 5 of 5 decks with 0 differences | the acceptance (a1 to a3, "bit for bit"); the tolerance table, row "Same discrete problem by two routes", tightened to exact as in ADR 0954 I1 | 5 of 5 | 1 | code verification |
| N2 | a1, a2, a3 | each of `calculix_same_shape_f3d4.inp` and `..._dc3d4.inp` against `calculix_every_face_tet4.inp`: as N1, with zones `left` and `right`, no node set, the note naming `linear tetrahedra` and `C3D4` (the DC3D4 note with `lines 15, 22`) (`n2_tetrahedral_names_read_as_c3d4`) | 2 of 2 decks with 0 differences | as N1 | 2 of 2 | 1 | code verification |
| N3 | a4 | refusals: for each type of S1 7.49 other than the eight read (58 names: C3D6, C3D10, C3D10T, C3D15, C3D20, C3D20R, F3D6, DC3D6, DC3D10, DC3D15, DC3D20, the six shells, six membranes, six plane stress, six plane strain and six axisymmetric elements, five beams, three trusses, D, GAPUNI, DASHPOTA, SPRING1, SPRING2, SPRINGA, DCOUP3D, MASS and U1 for Uxxxx) and four names not in S1 that extend or shorten a read name (C3D8RH, C3D4R, F3D8R, DC3D8R): a deck of the eight nodes of R1 and `*ELEMENT, TYPE=<type>` with one 8-node data line, given to `read_str`, is refused with a message containing `TYPE=<type> is not read` and `line 10`; negative controls: `S7` on a C3D8R element refused naming `S7` and `C3D8R`, `S5` on an F3D4 element refused naming `S5` and `F3D4` (`n3_every_other_type_keeps_its_refusal`) | 64 of 64 | the acceptance (a4); S1 7.49 (the list) | 64 of 64 | 1 | code verification |
| A5 | a5 | ADR 0954's and 0957's tests, passing: `rcfd-io` `--lib` (with U1), `calculix_f1037` (6 tests, R1 with the recorded change F6 only), `calculix_every_face_f1037` (2 tests); `rcfd-api` `calculix_solid_f1037`; `rcfd-workspace` `calculix_import_f1037`; and the two committed patches apply to the new code (`git apply --check`) | 0 failed; 2 of 2 apply | the acceptance (a5); rule 3 | 0 failed; 2 of 2 | 1 | unchanged default output |
| G2 | a5 | `gen_calculix_samples.py` run with an output folder in the scratch folder: the eight hand-written files of ADR 0954 and 0957 (`calculix_cantilever_hex8.inp`, `calculix_tet_two_blocks.inp`, `calculix_sets.inp`, `calculix_c3d10.inp`, `calculix_every_face_hex8.inp` and `.msh`, `calculix_every_face_tet4.inp` and `.msh`) equal the repository's byte for byte, and the seven new decks equal the committed ones | 15 of 15 equal | the tolerance table, row "Bit-identity of default output" | 15 of 15 | 1 | unchanged default output |
| B1 | a5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | a5 | `git diff --name-status 475d98d0` names only: `calculix.rs`, `gen_calculix_samples.py`, the seven new decks, the new test file and its mutation patch, `calculix_f1037.rs` (the three lines of F6), `docs/mesh-import.md`, this ADR and `docs/roadmap/proposals/0959-F-1135.json`; no golden, hash table, schema text, `Cargo.toml`, `Cargo.lock`, `docs/roadmap.json` or `docs/adr/index.md` | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |

Then, as the goal of the brief asks: fmt and clippy of `rcfd-io`, `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check --start 1140` and `python scripts/process_report.py --check`.

## Negative controls and mutations (rule 16)

Negative controls are N3's two face labels and its 62 refused names. Mutations, each run once on a `git archive` copy of
the code commit in the scratch folder with `--target-dir target/mutation`, the diff checked with `git diff --stat`. For
each, the registered check whose data reaches the mutated line is named: the deck or entry that passes through that line.

| Id | Mutation | Data that reaches the line | Expected to be caught by |
|---|---|---|---|
| M1 | `C3D8R` removed from the hexahedron names (refused again) | the `*ELEMENT, TYPE=C3D8R` line of `calculix_same_shape_c3d8r.inp` and of the mixed deck | N1 |
| M2 | `F3D4` moved to the hexahedron names (8 nodes) | `calculix_same_shape_f3d4.inp`, line 15: its elements of 5 entries are incomplete, the deck is refused | N2 |
| M3 | no note for a type whose name starts with `DC` | `calculix_same_shape_dc3d8.inp` and `..._dc3d4.inp` | N1, N2 (the note) |
| M4 | `C3D20R` added to the hexahedron names | N3's `C3D20R` deck (8 nodes on its data line): read, not refused | N3 |
| M5 | the hexahedron names matched by prefix (`t if t.starts_with("C3D8")`) | N3's `C3D8RH` deck | N3 |
| M6 | the face label message names the linear type (`C3D8`), not the type read | N3's control `S7` on a C3D8R | N3 |
| M7 | the note's shape word fixed to `hexahedra` | the tetrahedral decks' note | N2 |

M1 is committed as `crates/rcfd-io/tests/calculix_same_shape_f1135.mutation.patch` (made with `git diff`), its first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test calculix_same_shape_f1135 --
n1_hexahedral_names_read_as_c3d8`.

## Decision rule

Done for F-1135 if every clause holds in its registered run with no amendment, the defaults are bit-identical (A5, G2, B1,
G1) and each mutation is caught by a registered check; partial otherwise. The change F6 to ADR 0954's R1 is recorded here
before any code and is not an amendment.

## Not covered

- The element formulation of the six types (reduced integration, incompatible modes, fluid and heat-transfer unknowns): a
  mesh does not carry it; the solid case uses its own elements, as for C3D4 and C3D8.
- Other names of other shapes (C3D6, F3D6, DC3D6 wedges; quadratic C3D10, C3D20 and their variants): refused, as now.
- The solid case, `import_mesh` and `inspect_mesh` are not checked with the new decks: they call the same reader, and a
  deck read as here gives them the mesh of its twin.
- The empty-deck message `the deck defines no C3D4 or C3D8 element` is not changed.

## Open questions for the maintainer

1. **ADR 0954's R1 entry `C3D8R`.** (a) Change that one entry to `S8R` as F6 says (a recorded change of three lines, R1's
   limit 12 of 12 kept) and carry out the rest of this registration; (b) leave R1 unedited and let it fail as a recorded
   consequence of the acceptance; (c) stop F-1135. Recommended (a): the brief names this change as allowed and recorded,
   R1 keeps its purpose and its limit, and the read of `C3D8R` is checked by N1. Not taken here: the lead asked at launch
   that a refusal test of ADR 0954 naming one of these types be named in the registration and reported before it is
   changed, so this work stops after this commit.

## Addendum 1: results (2026-11-30)

The lead's answer to question 1, sent to this agent on 2026-11-30: option (a), taken by the lead on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). R1's `C3D8R` entry in
`crates/rcfd-io/tests/calculix_f1037.rs` becomes `S8R` (the same eight nodes, refused at line 10, R1 keeps 12 of 12), in
its own commit naming this question and answer; ADR 0954's committed patch is checked to apply after it; the rest of this
registration is carried out from 870424c8 as registered.

Commits after the registration (870424c8): b62c0420, the change F6 alone (lines 297 to 299 of `calculix_f1037.rs`; after
it `git apply --check` passed for `calculix_f1037.mutation.patch` and `calculix_every_face_f1037.mutation.patch`);
eb72d713, the code, the decks, the test and the topic page. Every check below ran once, in the release profile, on
eb72d713, with no amendment and no limit changed. Before them `python scripts/fmt_check.py rcfd-io` passed (25 target
files) and `cargo clippy -p rcfd-io --release --all-targets -- -D warnings` passed.

| Id | Measured | Met |
|---|---|---|
| N1 | 5 of 5 decks (C3D8R, C3D8I, F3D8, DC3D8, mixed C3D8 and C3D8R) with 0 differences from `calculix_every_face_hex8.inp` (80 cells; topology, `Nall`, report counts, other notes); one note each, for example `elements of TYPE=C3D8R read as linear hexahedra (C3D8); the element formulation is not carried (80 elements, line 192)`, the mixed deck's `(40 elements, line 233)` | met |
| N2 | 2 of 2 decks (F3D4, DC3D4 with a lower-case block) with 0 differences from `calculix_every_face_tet4.inp` (12 cells); notes `... read as linear tetrahedra (C3D4); ... (12 elements, lines 15, 22)` | met |
| N3 | 64 of 64: the 58 other types of S1 7.49 and the 4 near-names refused at line 10 naming `TYPE=<type> is not read`; `S7` on a C3D8R refused naming `(C3D8R)`, `S5` on an F3D4 naming `(F3D4)` | met |
| A5 | `rcfd-io --lib` 34 passed (U1 among them); `calculix_f1037` 6 passed (R1 12 of 12, its `S8R` entry refused at line 10); `calculix_every_face_f1037` 2 passed; `rcfd-api` `calculix_solid_f1037` 2 passed; `rcfd-workspace` `calculix_import_f1037` 1 passed; 0 failed; both committed patches apply | met |
| G2 | 15 of 15 files written by the script into the scratch folder equal the repository's byte for byte (8 of ADR 0954 and 0957, 7 new) | met |
| B1 | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |
| G1 | `git diff --name-status 475d98d0`: the files F1 to F7 name and this ADR and the proposal file, nothing else | met |

Mutations M1 to M7, each once on a `git archive` copy of eb72d713 with `--target-dir target/mutation`, `git diff --stat`
one file each, the test file `calculix_same_shape_f1135` run once:

| Id | Caught by |
|---|---|
| M1 | N1 (the C3D8R and mixed decks refused); also N3 (its C3D8R control refused at the type) |
| M2 | N2 (the F3D4 deck refused); also N3 (its F3D4 control) |
| M3 | N1 and N2 (no note for DC3D8 and DC3D4) |
| M4 | N3 (`C3D20R` read) |
| M5 | N3 (`C3D8RH` read) |
| M6 | N3 (the C3D8R control names `C3D8`) |
| M7 | N2 (the tetrahedral notes say hexahedra) |

7 of 7 caught by their registered check. M1 is committed as `crates/rcfd-io/tests/calculix_same_shape_f1135.mutation.patch`
(the same one-line edit, made with `git diff`; `git apply --check` passed).

Deviations: none in the checks. The script's run for G2 also rewrote the three Gmsh-written decks of ADR 0954 D10 into
the scratch folder; they differ from the repository's copies. They are not in G2's list and the repository's copies are
unchanged (the script writes them only where it is pointed). In the first draft of the code, two Rust strings and two
Python lines were written wrongly by a shell quoting fault and corrected before the code commit; nothing had been built or
run on them.

Not run: nothing registered was left out. `docs_site`, `roadmap_proposals.py check` and `process_report.py --check` run
after this addendum.

Size (actual): done; 0; 0; 1; 150000.

Decision by the registered rule: **done**. Every clause held in its registered run with no amendment, the defaults are
bit-identical (A5, G2, B1, G1) and each of the seven mutations was caught by a registered check.

### For the lead: roadmap entries

> Status of F-1135: done.

> ADR 0959, 2026-11-30, done: rcfd_io::calculix reads C3D8R, C3D8I, F3D8 and DC3D8 as linear hexahedra and F3D4 and DC3D4 as linear tetrahedra, one note per type that the element formulation is not carried; seven decks (each type, and C3D8 mixed with C3D8R) equal their C3D8 or C3D4 twins of ADR 0957 bit for bit, 64 of 64 other types and controls refused naming type and line, ADR 0954's and 0957's tests pass with R1's C3D8R entry changed to S8R (question 1 (a)); 7 of 7 mutations caught.

## Answers of the maintainer (2026-11-30), written by the lead

Question 1 answered by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): option (a), R1's C3D8R entry changed to S8R (b62c0420). Merged at d7734d95; F-1135 recorded done.

## Answer of the maintainer (2026-12-04)

The edit of the existing test R1 of `crates/rcfd-io/tests/calculix_f1037.rs` (C3D8R to S8R, commit b62c0420, merged with F-1135) is approved by the maintainer after the fact. The lead had answered it on the standing instruction of 2026-11-26, which does not cover an edit of an existing test (agent rule 2); the maintainer's word now covers it.
