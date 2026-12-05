# ADR 1087: F-1159 registration: opt-in CalculiX C3D6 and C3D15 reading into Wedge6 and Wedge15

Status: **REGISTERED 2026-12-05, written before any code of F-1159 and before any run of its checks.** Before this text
nothing of F-1159 was written, compiled or run, apart from the step-0 run of fmt and clippy of `rcfd-io` at the base (both
clean) that the lead asks for. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1159-calculix-wedges-opt-in.md` ([the brief](briefs/f1159-calculix-wedges-opt-in.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1159-calculix-wedges-opt-in`,
base `ba5798913f814f61f25d4b962fbc7c17c89a6a1a` (the brief's commit, on the lead's record commit cb7b9fb0, which holds the
wedge elements of F-1042). Scratch folder `E:/projects/cfd/w49i-work/f1159-calculix-wedges-opt-in-scratch`, cargo target
folder `target` in it, used by this work alone. Parents: [ADR 1000](1000-f1042-registration-wedge6-and-wedge15-elements.md)
(Wedge6, Wedge15, the opt-in Gmsh prism read), [ADR 1064](1064-f1042-registration-m8-run-again-with-caught-defined.md)
(which proposed this item), and the CalculiX reader of [ADR 0954](0954-f1037-registration-calculix-inp-reader.md),
[ADR 0959](0959-f1135-registration-calculix-same-shape-names.md) and [ADR 0961](0961-f1136-registration-calculix-surface-elements.md).

Size (agent): done; 0; 0; 0; 160000

## The item

The acceptance of F-1159, read from `docs/roadmap.json` with a script (the item's record only):

> An opt-in entry of the CalculiX reader reads C3D6 and C3D15 decks into Wedge6 and Wedge15 (mid-edge nodes matched by geometry); the default reader keeps refusing them, so calculix_f1037 r1 and calculix_same_shape_f1135 n3 pass unedited; a deck of prisms gives the mesh of the Gmsh file of the same prisms bit for bit; limits not stated here are registered in the ADR before the run.

Clauses: **c1** an opt-in entry reads C3D6 and C3D15 decks into Wedge6 and Wedge15, the mid-edge nodes matched by
geometry; **c2** the default reader keeps refusing them, `calculix_f1037` `r1` and `calculix_same_shape_f1135` `n3` pass
unedited; **c3** a deck of prisms gives the mesh of the Gmsh file of the same prisms bit for bit.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. ADR 1064 in full (the reading list), ADR
1000 in full, ADR 0954 lines 1 to 170 (its sources and design). Code at the base: `crates/rcfd-io/src/calculix.rs` in full
(931 lines); `crates/rcfd-io/src/gmsh_solid.rs` in full (the opt-in entries `read_bytes_with_prisms` and
`read_file_with_prisms`, lines 76 to 88, and `quadratic`, lines 277 to 390, the geometric match of mid-edge nodes);
`crates/rcfd-io/src/common.rs` lines 120 to 260 (`cell_face_template`, whose prism faces are `[0,1,2]`, `[3,4,5]`,
`[0,1,4,3]`, `[1,2,5,4]`, `[2,0,3,5]`, and `build_mesh`); `crates/rcfd-io/src/gmsh.rs` lines 615 to 700
(`assemble_with`: points in order of first use by the cells' corner nodes, cell groups in name order, surface groups in
order of first appearance, then `build_mesh`); `crates/rcfd-fem/src/convert.rs` lines 25 to 50 and 240 to 370
(`ConvertOptions`, `from_mesh_with`); the signatures of `rcfd_fem::wedge::upgrade_to_wedge15` and
`convert::project_mid_edge_nodes`; `SolidMesh` derives `PartialEq` (`mesh.rs` line 572), the flow `Mesh` derives `Debug`
only, of `Vec` fields (`rcfd-mesh/src/mesh.rs` lines 151 to 165). `crates/rcfd-io/tests/data/gen_wedge_samples_f1042.py`
in full (the 32 prisms of the box, the order of the nodes, the `xmin` faces, the shuffled mid-edge nodes and the
`.nodes` file); `crates/rcfd-io/tests/gmsh_wedge_f1042.rs` lines 1 to 60 (the `Checks` form, `equal` by `==` and
`to_bits`); the first lines of `calculix_same_shape_f1135.rs` and its mutation patch (the form of a patch); the
[tolerance table](../process/tolerances.md); `scripts/process_report.py`, section r.

The base holds 18 `.inp` files in `crates/rcfd-io/tests/data` (counted with `git ls-tree` at the base).

## Sources read

- **S1, the CalculiX ccx user manual**: G. Dhondt, "CalculiX CrunchiX USER'S MANUAL version 2.22", August 5, 2024, the
  open-source project's own documentation, the copy ADR 0954 S1 took (`ccx_2.22.pdf` and its text in the scratch folder
  `E:/projects/cfd/w49i-work/f1037-calculix-inp-reader-scratch/src/`); pages 102, 103 and 391 rendered to images in this
  work's scratch folder (`src/`) and read. The PDF page numbers equal the printed ones. Places used:
  - section 6.2.9 and Figure 64, page 102 (the 6-node wedge C3D6: nodes 1, 2, 3 one triangle, 4, 5, 6 the other, 4 above
    1, 5 above 2, 6 above 3);
  - section 6.2.10 and Figure 65, page 103 (the 15-node wedge C3D15: the corners 1 to 6 as in Figure 64, then the mid-edge
    nodes 7 on 1-2, 8 on 2-3, 9 on 3-1, 10 on 4-5, 11 on 5-6, 12 on 6-4, 13 on 1-4, 14 on 2-5, 15 on 3-6);
  - section 6.11, Figure 157 and the list below it, page 391 (the face numbering of wedge elements: face 1 `1-2-3`, face 2
    `4-5-6`, face 3 `1-2-5-4`, face 4 `2-3-6-5`, face 5 `3-1-4-6`);
  - section 7.49 `*ELEMENT`, pages 486 to 487 (the type list: C3D6 "6-node linear triangular prism element", C3D15
    "15-node quadratic triangular prism element", F3D6, DC3D6 "identical to C3D6", DC3D15 "identical to C3D15").

No other source is used. No commercial solver documentation was read; no CalculiX code was read. The design needs no
formula beyond these node orders and the nearest-midpoint rule of ADR 0991 D4, which the Gmsh reader already uses.

## Design

**D1, the entries.** In `crates/rcfd-io/src/calculix.rs`, two new public functions:
`read_str_with_prisms(text: &str) -> Result<(SolidMesh, CalculixReport)>` and
`read_file_with_prisms(path) -> Result<(SolidMesh, CalculixReport)>`. They are the opt-in entry: they read what the
default reader reads and, in addition, `*ELEMENT, TYPE=C3D6` and `TYPE=C3D15`, and they give the finite-element mesh
(`rcfd_fem::SolidMesh`), as `gmsh_solid::read_file_with_prisms` does. Nothing that exists calls them. The default entries
(`read_file`, `read_file_with_report`, `read_str`, `read_str_with_report`) keep their signatures, their texts and their
output: the parser gains a private flag, `false` on every default entry, and each place where the flag is read takes, with
`false`, the code of the base unchanged (the type table, the refusal text `*ELEMENT TYPE=<t> is not read (C3D4 and C3D8
only, and F3D4, DC3D4, C3D8R, C3D8I, F3D8 and DC3D8 read as them)`, the empty-deck text, the surface face table, the
point numbering and the note of unused nodes).

**D2, what the flag changes in the parse.** With the flag: `C3D6` is a prism of 6 nodes and `C3D15` a prism of 15 nodes
whose first 6 are its corners (S1 Figures 64 and 65). Their cell faces are `cell_face_template(6, Shape::Prism)` of the
6 corners, the template of the Gmsh reader: S1's corner order (1, 2, 3 a triangle, 4, 5, 6 above them in the same order)
is the template's prism order (`[0,1,2]`, `[3,4,5]` and the three quadrilaterals between). Only the corner nodes are
numbered into the points of the flow mesh, in order of first use by the elements, as for the other types; the mid-edge
nodes 7 to 15 are kept with their element for D4, and are not counted in the note of nodes used by no element. Any other
type is refused at its line with the text `*ELEMENT TYPE=<t> is not read (C3D4, C3D6, C3D8 and C3D15 only, and F3D4,
DC3D4, C3D8R, C3D8I, F3D8 and DC3D8 read as them)`; F3D6, DC3D6 and DC3D15 are refused on this path too (not covered).
An empty deck reads `the deck defines no C3D4, C3D6, C3D8 or C3D15 element`.

**D3, element-face surfaces of wedges.** With the flag, a `*SURFACE` label `S1` to `S5` of a C3D6 or C3D15 element is
the row of S1's wedge table (page 391): `WEDGE_FACES = [[1,2,3], [4,5,6], [1,2,5,4], [2,3,6,5], [3,1,4,6]]`; `S6` and
above are refused as for the other types ("does not exist"). As node sets these five rows are the template's five prism
faces in order (face `k` is template face `k - 1`); a unit test checks it one to one (U3). The 2D elements of ADR 0961
(S3, CPS3, S4, CPS4) are read on this path as on the default one, as faces of the 3D elements.

**D4, the solid mesh.** The flow mesh of the parse (`build_mesh`, as the default path) is converted by
`rcfd_fem::convert::from_mesh_with(&mesh, &ConvertOptions::with_prisms())` (ADR 1000 D6): a deck of C3D6 gives one
Wedge6 block; a deck of C3D4 or C3D8 the block `from_mesh` gives; a mixed deck is refused by `from_mesh_with` as today.
When the deck holds a C3D15, every 3D element must be a C3D15, else the deck is refused naming the count of each type
(`calculix: the 3D elements are <n> C3D15 and <m> <type> ...; a deck with C3D15 elements is read only where every 3D element is
one`). Then `upgrade_to_wedge15` of the Wedge6 mesh, and for each element, in deck order: its corners checked against
the solid element built from it (as sets); each of the nine edges of the Wedge15 (`ElementKind::Wedge15.edges()`) takes
the deck element's mid-edge node (entries 7 to 15) nearest to the edge's midpoint, one to one within the element, and the
same node for an edge shared by two elements, else the deck is refused naming the element and the nodes; the deck order of
the mid-edge nodes is not used (S1's Figure 65 order is not needed and a deck that writes them in another order reads the
same). The coordinates are set by `project_mid_edge_nodes`. These are the steps of `gmsh_solid::quadratic` (ADR 0991 D4,
ADR 1000 D6), written again in `calculix.rs` for the deck's element and node numbers; `gmsh_solid.rs` is not touched. A
note says `<n> mid-edge nodes taken from the deck, matched to their edges by geometry (<m> C3D15 elements)`. A node set
that names a mid-edge node of a C3D15 is refused on this path (node sets of mid-edge nodes are not read; not covered).

Why a deck and the Gmsh file give the same `SolidMesh` (c3): with the same nodes (same coordinates as text), the same
elements in the same order with the same corner order, the element set `solid` of all elements and the surface `xmin` of
the same faces in the same order, the parse gives the same points (first use by the corners), the same cell face loops
(the same template), the same surface group `xmin` and cell zone `solid`, and `build_mesh` the same flow mesh; the
conversion and, for C3D15, the upgrade and the geometric match are the same calls on the same inputs. The test checks it
(E1); no part of it is assumed.

**D5, the sample decks.** `crates/rcfd-io/tests/data/gen_calculix_wedge_samples_f1159.py` (Python 3.9; header naming ADR
1087 and F-1159) imports `gen_wedge_samples_f1042.py` from its folder and takes its `prisms()`, `quadratic()` and
`xmin_faces()`, so the prisms are those of the three F-1042 Gmsh files by construction. It writes, coordinates by `repr`:

- `calculix_f1159_wedge6.inp`: `*NODE` with the corner nodes in the order of `gmsh_f1042_wedge6_v4.1.msh`;
  `*ELEMENT, TYPE=C3D6, ELSET=solid` with the 32 prisms in file order; `*SURFACE, NAME=xmin` with one line per face of
  `xmin_faces` in its order, the label `S3`, `S4` or `S5` of the side `(0,1)`, `(1,2)` or `(2,0)` (D3: the loops
  `1-2-5-4`, `2-3-6-5`, `3-1-4-6` are the loops `xmin_faces` writes);
- `calculix_f1159_wedge15_straight.inp` and `calculix_f1159_wedge15_curved.inp`: the nodes of the two quadratic F-1042
  files in their order, `TYPE=C3D15`, the mid-edge nodes of each element in S1's Figure 65 order, the same `xmin`;
- `calculix_f1159_wedge15_curved_shuffled.inp`: as the curved deck with the mid-edge nodes of each element in an order
  shuffled by `random.Random(1159)`.

Each deck starts with a `*HEADING` line naming the script (a keyword not read, so a note).

**D6, the topic page.** `docs/mesh-import.md` gains one line on the opt-in entry, outside any generated section.

No new crate or dependency; no file of another crate; no golden, schema, hash table or `Cargo.toml`; no existing test
changed; `gmsh_solid.rs` and `rcfd-fem` unchanged.

## Checks

Every check runs in the release profile, once, as registered, on the commit that adds the code (or the commit of the
committed mutation, which adds only the patch), with `CARGO_TARGET_DIR` the scratch folder's `target`. Set-up, registered:
`cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` before the checks; it is a set-up, not a check, and a
failure of it is recorded and stops the run. New test file `crates/rcfd-io/tests/calculix_wedge_f1159.rs` (header naming
ADR 1087 and F-1159); each test prints its numbers and `met` or `MISSED` per row before one assertion.

**D0, the record of the default output at the base.** After this registration's commit and before any code, on a fresh
`git archive` copy of the base in the scratch folder (`base0/`, a path without the word that names the test folder), a
scratch test file added to the copy computes, for each of the 18 `.inp` files of `crates/rcfd-io/tests/data` in name
order, FNV-1a 64 of the `Debug` text of `calculix::read_file_with_report(path)` (the `Ok` or `Err` value) and writes
`<file>\t<digest in 16 hex digits>` lines. That output is committed, unchanged, as
`crates/rcfd-io/tests/data/calculix_f1159_default_digests.tsv` with the code. D1 below recomputes the digests at the head
with the same function.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | c1 | `a1_c3d6_and_c3d15_decks_read_as_wedges`: the four D5 decks by `read_file_with_prisms`. The C3D6 deck gives one Wedge6 block of 32 elements on 45 nodes; each C3D15 deck one Wedge15 block of 32 elements on 165 nodes with the note of 120 mid-edge nodes; for the curved and the shuffled deck, the node of edge `k` of every element (`ElementKind::Wedge15.edges()`) at the coordinates of that edge's mid-edge node in `gmsh_f1042_wedge15_curved.nodes`, compared by `to_bits` (corners identified by their coordinates in the same file) | 4 of 4 decks as stated; 0 differing nodes | the acceptance (c1) | 4 of 4; 0 | 1 | code verification |
| A2 | c1 | `a2_wedge_face_labels`: a deck of one C3D6 and a deck of one C3D15 (written in the test), each with five surfaces `f1` to `f5` of the labels `S1` to `S5`; the surface set `fk` of the solid mesh holds one face whose corner nodes are at the positions of row `k` of S1's wedge table (page 391) | 10 of 10 | the acceptance (c1); S1 page 391 | 10 of 10 | 1 | code verification |
| U3 | c1 | unit test in `calculix.rs`, `wedge_face_table_is_the_prism_template`: each row of `WEDGE_FACES`, as a node set, is one face of `cell_face_template(6, Shape::Prism)`, one to one and row `k` the face `k - 1` | 5 of 5 | S1 page 391; D3 | 5 of 5 | 1 | code verification |
| R1 | c1 | negative controls on the opt-in path, decks written in the test: a C3D6 and a C3D15 in one deck (refused naming `1 C3D15` and `1 C3D6`); a C3D15 and a C3D8 in one deck (refused naming both counts); a node set naming a mid-edge node of a C3D15 (refused naming the set and the node); `TYPE=F3D6` (refused with `TYPE=F3D6 is not read`) (`r1_opt_in_refusals`) | 4 of 4 refused with their words | the acceptance (c1: what the entry reads, and no other) | 4 of 4 | 1 | code verification |
| E1 | c3 | `e1_prism_decks_give_the_gmsh_meshes`: `read_file_with_prisms` of each D5 deck against `gmsh_solid::read_file_with_prisms` of its Gmsh file (`gmsh_f1042_wedge6_v4.1.msh`; `..._wedge15_straight_v4.1.msh`; `..._wedge15_curved_v4.1.msh` for the curved and the shuffled deck) with `SolidImportOptions::default()`: `==` of the two `SolidMesh` and every node coordinate equal by `to_bits` | 4 of 4 equal | the acceptance (c3, bit for bit); the tolerance table, row "Bit-identity of default output" (exact) | 4 of 4 | 1 | code verification |
| N1 | c2 | `n1_default_reader_refuses_the_wedge_decks`: `calculix::read_file_with_report` (the default) of the four D5 decks: each refused with `*ELEMENT TYPE=C3D6 is not read` or `*ELEMENT TYPE=C3D15 is not read` and `line <n>` of its `*ELEMENT` keyword | 4 of 4 | the acceptance (c2) | 4 of 4 | 1 | unchanged default output |
| D1 | c2 | `d1_default_reader_keeps_its_output`: the digests of D0 recomputed at the head for the 18 files of `calculix_f1159_default_digests.tsv` | 18 of 18 equal | rule 3; the tolerance table, row "Bit-identity of default output" | 18 of 18 | 1 | unchanged default output |
| B1 | c2 | the existing tests unedited, in the worktree: `cargo test -p rcfd-io --release --test calculix_f1037` (`r1` among them), `--test calculix_same_shape_f1135` (`n3` among them), `--test calculix_every_face_f1037`, `--test calculix_surface_elements_f1136`, `--test gmsh_wedge_f1042`, and `cargo test -p rcfd-io --release --lib` | 0 failed; `r1` and `n3` passed | the acceptance (c2); rule 2; rule 3 | 0 failed | 1 | unchanged default output |
| B2 | c2 | the other crates' CalculiX test files: `cargo test --release -p rcfd-api --test calculix_solid_f1037 --test calculix_flow_f1137`, `-p rcfd-workspace --test calculix_import_f1037`, `-p rcfd-cli --test calculix_cli_f1137` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| B3 | c2 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |
| G1 | c2 | `git diff --name-status ba5798913f814f61f25d4b962fbc7c17c89a6a1a <head>` (fixed commits, never `origin/main`) names only: `crates/rcfd-io/src/calculix.rs` (M), the new test file, its mutation patch, the D5 script, the four decks, the D0 table, `docs/mesh-import.md` (M), this ADR and `docs/roadmap/proposals/1087-F-1159.json` | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |

Then, as the goal of the brief asks: fmt (`python scripts/fmt_check.py rcfd-io`) and clippy `-D warnings` of `rcfd-io`
(`--all-targets`), `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check
--start 1162` on the proposal (with the full base sha in it) and `python scripts/process_report.py --check`. Only a
generated file that is not current may fail the last.

## Negative controls and mutations (rule 16)

Negative controls: R1 (four refusals on the opt-in path) and N1 (the default reader on the wedge decks).

Mutations, each on its own fresh `git archive` copy of the code commit in the scratch folder (`mut1087/<id>/`, no
`target` before the run), with `--target-dir target/mutation` in the copy: the mutation applied by a script, a guard that
the mutated text is present in the copy, `git diff --no-index --stat` of the copy's `crates/rcfd-io/src` against the
worktree's, a compile of the named test (`--no-run`), then one run of the named test. **Caught** means: the compile
succeeded, and the named test's line `test <name> ... FAILED` is in the output with a non-zero exit.

| Id | Mutation (in `calculix.rs`) | Data that reaches the line | Named catcher |
|---|---|---|---|
| M1 | D4: the mid-edge node of edge `k` taken as the deck element's entry `7 + k` (deck order), not the nearest to the edge's midpoint | the shuffled curved deck | E1 `e1_prism_decks_give_the_gmsh_meshes` |
| M2 | D1: the default entry `read_str_with_report` given the flag `true` (C3D6 and C3D15 read by default; the flow mesh of a wedge deck returned) | the C3D6 deck of `r1` | `calculix_f1037` `r1_other_types_and_bad_decks_are_refused` |
| M3 | D3: rows 4 and 5 of `WEDGE_FACES` exchanged | A2's decks | A2 `a2_wedge_face_labels` |
| M4 | D4: the refusal of a deck with C3D15 and other 3D types removed | R1's first two decks | R1 `r1_opt_in_refusals` |

M1 is committed as `crates/rcfd-io/tests/calculix_wedge_f1159.mutation.patch` (made with `git diff`), its first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test calculix_wedge_f1159 --
e1_prism_decks_give_the_gmsh_meshes`. Before the report every committed `*.mutation.patch` of the repository is checked
to apply at the head (`git apply --check`); that of canvas-f1150 already fails at the base, which is known.

## Decision rule

Done for F-1159 if every clause holds in its registered run with no amendment (A1, A2, U3, R1, E1, N1, D1, B1, B2 met),
the defaults are bit-identical (N1, D1, B1, B2, B3, G1) and each mutation is caught by its named catcher; partial
otherwise.

## Not covered

- F3D6, DC3D6 and DC3D15 (S1 7.49 names them; the opt-in path refuses them as the default does); C3D10, C3D20 and every
  other quadratic type; a deck that mixes C3D15 with other 3D types; node sets of mid-edge nodes.
- A flow mesh of wedges from a deck (the opt-in entry gives the finite-element mesh only); the solid case (no key reads
  decks through this entry; F-1155 proposed the Gmsh key); `import_mesh` and `inspect_mesh`.
- The 2D face elements of ADR 0961 on wedge faces beyond what the shared parse gives (no registered check).

## Open questions for the maintainer

None. The restriction of the entry to C3D6 and C3D15 is the acceptance's wording, not a choice of scope.

## Addendum 1 (2026-12-05): results

The code is commit `4ac03fa91`, the committed mutation `4b5d233f6633ff967de4ab3216e58a08e1042556`; every check below ran
once on `4b5d233f`, in the release profile, with the scratch folder's `target`. D0 ran after the registration's commit and
before any code, on a `git archive` copy of the base (`base0/`): 18 files, its output committed unchanged as
`calculix_f1159_default_digests.tsv`. The registered set-up (`cargo build --release -p rcfd-cli -p rcfd-runner -p
rcfd-mcp`) ran twice: once after the registration's commit, while the code was being written (so of no defined source
state), and once at `4b5d233f` before the checks, exit 0. Logs are in the scratch folder (`run1087/`, `mut1087/`).

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1 | 4 of 4 as stated; 0 differing | C3D6 deck: 1 Wedge6 block, 32 elements, 45 nodes; three C3D15 decks: 1 Wedge15 block, 32 elements, 165 nodes, note of 120 mid-edge nodes; curved and shuffled decks 0 differing mid-edge nodes | met |
| A2 | 10 of 10 | 10 of 10 (S1 to S5 of a C3D6 and of a C3D15, one face each at the table's corners) | met |
| U3 | 5 of 5 | 5 of 5 | met |
| R1 | 4 of 4 with their words | 4 of 4: `the 3D elements are 1 C3D15, 1 C3D6`; `1 C3D15, 1 C3D8`; `node set 'm' names node 7, a mid-edge node`; `line 8: *ELEMENT TYPE=F3D6 is not read` | met |
| E1 | 4 of 4 equal | 4 of 4: `==` true and 0 coordinates differing by bits (45, 165, 165 and 165 nodes) | met |
| N1 | 4 of 4 | 4 of 4: `line 49: *ELEMENT TYPE=C3D6 is not read`, `line 169: *ELEMENT TYPE=C3D15 is not read` (three decks) | met |
| D1 | 18 of 18 equal | 18 of 18 | met |
| B1 | 0 failed; r1 and n3 passed | `calculix_f1037` 6 passed (`r1` ok), `calculix_same_shape_f1135` 3 (`n3` ok), `calculix_every_face_f1037` 2, `calculix_surface_elements_f1136` 3, `gmsh_wedge_f1042` 3, `rcfd-io --lib` 39; 0 failed | met |
| B2 | 0 failed | `rcfd-api` `calculix_solid_f1037` 2 and `calculix_flow_f1137` 2, `rcfd-workspace` `calculix_import_f1037` 1, `rcfd-cli` `calculix_cli_f1137` 3; 0 failed | met |
| B3 | pass | `baseline_hashes` 3 passed (1 ignored, as before) | met |
| G1 | as stated | 11 paths against the base: `calculix.rs` and `docs/mesh-import.md` (M), the test file, its patch, the script, the four decks, the D0 table and this ADR (A); the proposal follows | met |

Also run: `docs_site` 2 passed; fmt (`scripts/fmt_check.py rcfd-io`) clean; clippy `-D warnings` of `rcfd-io`
(`--all-targets`) clean.

**Mutations**, each on a fresh `git archive` copy of `4b5d233f` (no `target` before the run), the guard found the
mutated text once, `git diff --no-index --stat` showed 1 file changed, 1 insertion and 1 deletion, the compile exited 0:

| Id | Named catcher | Result |
|---|---|---|
| M1 | E1 | caught: `e1_prism_decks_give_the_gmsh_meshes ... FAILED`, exit 101; 1 of 4 equal, the three C3D15 decks refused (`element 2: an edge has the mid-edge node 56 here and 46 in an earlier element`): the corners of a Wedge15 built by `from_mesh_with` are not in the deck's order, so even a deck in Figure 65 order needs the geometric match |
| M2 | `calculix_f1037` `r1` | caught: `r1_other_types_and_bad_decks_are_refused ... FAILED`, exit 101 (`R1 C3D6: "read, not refused"`) |
| M3 | A2 | caught: `a2_wedge_face_labels ... FAILED`, exit 101 (S4 and S5 of both decks) |
| M4 | R1 | caught: `r1_opt_in_refusals ... FAILED`, exit 101 (a panic at the matching step on the mixed deck) |

**A defect found after the run, by the check of the committed patches.** Before the report every committed
`*.mutation.patch` was checked with `git apply --check` at the head: 258 patches, two fail, `canvas-f1150` (known, fails
at the base) and `crates/rcfd-io/tests/calculix_every_face_f1037.mutation.patch` (ADR 0957), which applies at the base.
Its hunk has the line after `TET_FACES` as context; this work put the `WEDGE_FACES` constant right after `TET_FACES`, so
the context no longer matches and the lead's push script could not apply that patch. Addendum 2 corrects it.

## Addendum 2 (2026-12-05): amendment, the constant moved; written before the change

Written and committed before the change it covers. No check, limit, test or decision rule above is changed.

**The change.** In `crates/rcfd-io/src/calculix.rs`, the three lines of `WEDGE_FACES` (its two comment lines and the
constant) move from after `TET_FACES` to after the function `wedge_type`, unchanged. Nothing else changes.

**Its checks**, run once on the commit of the change (`CARGO_TARGET_DIR` the scratch folder's `target`):

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P1 | `git diff 4b5d233f6633ff967de4ab3216e58a08e1042556 <new head> -- crates` | only `calculix.rs`, 3 lines removed and the same 3 lines added | this addendum | as stated | 1 | unchanged default output |
| P2 | `git apply --check` of every committed `*.mutation.patch` at the new head | every patch applies but `canvas-f1150` | rule 16; the brief | as stated | 1 | code verification |
| P3 | fmt (`scripts/fmt_check.py rcfd-io`) and clippy `-D warnings` of `rcfd-io` (`--all-targets`) | clean | rule 7 | clean | 1 | code verification |

The tests of Addendum 1 are not run again: P1 shows that the change moves a constant's text and changes no token of it.

**Decision rule, read with this amendment.** Every clause held in its registered run of Addendum 1, before this
amendment, which changes no check and no code path. The agent proposes done if P1 to P3 are met; if the lead counts this
amendment as one under the decision rule, the rule gives partial.

## Addendum 3 (2026-12-05): results of the amendment, decision

The change is commit `7cdb8b4ff`; P1 to P3 ran once on it (logs in the scratch folder, `amend1087/`).

| Id | Limit | Measured | Met |
|---|---|---|---|
| P1 | only `calculix.rs`, the same 3 lines moved | 1 file changed, 3 insertions, 3 deletions; the removed and the added lines are identical | met |
| P2 | every patch applies but `canvas-f1150` | 258 patches, only `canvas-f1150` fails (`calculix_every_face_f1037` applies again) | met |
| P3 | clean | fmt clean, clippy `-D warnings` clean | met |

Deviations: (1) the defect of Addendum 1 and this amendment; (2) the set-up build ran twice (Addendum 1). Not run: nothing
registered was left out. `python scripts/process_report.py --check` is run after this addendum and reported to the lead.

Size (actual): done; 0; 0; 0; 180000.

**Decision by the registered rule.** Every clause held in its registered run (Addendum 1), the defaults are bit-identical
(N1, D1, B1, B2, B3, G1) and each of the four mutations was caught by its named catcher: **done**. Addendum 2 came after
that run and changed no check and no code path (P1); if the lead counts it as an amendment under the rule, the rule gives
partial.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Status of F-1159: done.

> Note: ADR 1087, 2026-12-05, done: calculix::read_file_with_prisms reads C3D6 and C3D15 decks into Wedge6 and Wedge15 with the mid-edge nodes matched by geometry, four decks give the SolidMesh of their F-1042 Gmsh files bit for bit, the default reader keeps refusing them with its output unchanged on 18 decks (r1 and n3 unedited), 4 of 4 mutations caught; an amendment after the run only moved a constant so that the patch of ADR 0957 applies.
