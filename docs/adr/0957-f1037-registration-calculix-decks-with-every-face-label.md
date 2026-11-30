# ADR 0957: F-1037 registration: ADR 0954's checks of the CalculiX reader run again, with decks that use every face label

Status: **REGISTERED 2026-11-30, written before any code of F-1037 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files and sources under "What
was read" were read, and two short Python scripts in the scratch folder counted the face labels of the sample meshes
(below, "Arithmetic done beforehand"); nothing of rcfd was built or run. Results go in the addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1037-calculix-every-face.md` ([the brief](briefs/f1037-calculix-every-face.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1037-calculix-every-face`, at
the brief's commit 898342fd. Scratch folder `E:/projects/cfd/w49i-work/f1037-calculix-every-face-scratch`. This is a
further registration of roadmap item F-1037 (rule 13); its parent is
[ADR 0954](0954-f1037-registration-calculix-inp-reader.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 130000

## The item and the lead's decision

The acceptance of F-1037, read from `docs/roadmap.json` with a script (the item's record only), unchanged:

> rcfd-io reads a CalculiX .inp deck: \*NODE, \*ELEMENT of C3D4 and C3D8 (other types refused and named), \*NSET and \*ELSET with GENERATE, and \*SURFACE of element faces; every other keyword is listed in the reader's notes as not read, never dropped silently; sets become node sets, cell zones and patches; a solid case with mesh.file .inp runs and the cantilever sample reproduces the Gmsh result to 1e-12; import_mesh and inspect_mesh list its regions; the source is the CalculiX ccx user manual, read and located, and no commercial solver documentation is used (rule 4); no new crate. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Its gap: "The registered deck-level checks do not reach every face label: the tetrahedral deck uses S1 and S3 only, so
mutation M6 (tetrahedron face S2) was not caught by its registered check I2 (the unit test U1 catches it, run afterwards as
a diagnosis). A follow-up registered under F-1037 with a deck that uses every label S1 to S6 and S1 to S4 closes it."

The lead's decision of 2026-11-30 (in the brief), on the maintainer's standing instruction of 2026-11-26 (go with the
recommended option always): ADR 0954's checks are run again on main and registered again with their limits unchanged; a
new deck check is added so that a hexahedral deck uses every face label S1 to S6 and a tetrahedral deck every label S1 to
S4, each label's faces compared with the Gmsh twin; the mutations M1 to M8 as ADR 0954 registered them, each reaching its
line; new sample decks written by `gen_calculix_samples.py` from the manual; the reader unchanged; no amendment. The
clauses c1 to c12 are ADR 0954's, unchanged. What ADR 0954 names as not covered is not this work's.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0954 in full (its clauses, design D1
to D11, the checks I1 to G1, the mutations M1 to M8, the decision rule, Addendum 1 with M6 not caught, its question 4 and
the lead's answers). Code, at 898342fd:

- `crates/rcfd-io/src/calculix.rs` in full (709 lines): `HEX_FACES` lines 25 to 32 and `TET_FACES` line 34 (the face
  tables), `Sets::open` and `Sets::get` lines 130 to 148 (names in upper case), the `*ELEMENT` type match lines 262 to 266,
  the keyword not read lines 321 to 327, the `GENERATE` loop lines 437 to 441, the surface faces lines 532 to 572, the unit
  test U1 lines 672 to 709.
- `crates/rcfd-io/src/common.rs`: `guess_kind` (lines 132 to 147), `cell_face_template` (150 onwards) and `build_mesh`
  (lines 198 to 264: a face already taken by an earlier surface group is passed over, interior faces become face zones,
  patches in the order of the groups).
- `crates/rcfd-io/src/gmsh.rs` lines 567 to 650 (`assemble`: points in order of first use by the cells, surface groups in
  order of their first element, cell groups in name order, each through `build_mesh`).
- `crates/rcfd-io/tests/calculix_f1037.rs` in full (411 lines; the assertion of each test at lines 130, 166, 242, 282, 388
  and 410), the heads and test names of `crates/rcfd-api/tests/calculix_solid_f1037.rs` (assertions at lines 159 and 201)
  and `crates/rcfd-workspace/tests/calculix_import_f1037.rs` (assertion at line 136), the committed patch
  `crates/rcfd-io/tests/calculix_f1037.mutation.patch` (M1), `crates/rcfd-io/tests/data/gen_calculix_samples.py` and
  `crates/rcfd-io/tests/data/gen_exodus_samples.py` in full (`cantilever()`, `tet_two_blocks()`, `write_msh`).
- The `.inp` branches of `crates/rcfd-api/src/solid_case.rs` (lines 1228 to 1235) and
  `crates/rcfd-workspace/src/meshes.rs` (lines 417 to 435), the sites of M7 and M8.
- `verify_patch` of `scripts/push_main.py`; section r of `scripts/process_report.py`; the
  [tolerance table](../process/tolerances.md), rows "Bit-identity of default output" and "Same discrete problem by two
  routes".

## Sources read (2026-11-30)

- **S1, the CalculiX ccx user manual**: G. Dhondt, "CalculiX CrunchiX USER'S MANUAL version 2.22", August 5, 2024, the
  open-source project's own documentation (http://www.dhondt.de/ccx_2.22.pdf; the copy ADR 0954 fetched, in its scratch
  folder `E:/projects/cfd/w49i-work/f1037-calculix-inp-reader-scratch/src/`, read again for this registration). Places
  used: section 7.128 `*SURFACE`, pages 605 to 607: "Element faces are identified by the surface label Sx where x is the
  number of the face"; hexahedra face 1 `1-2-3-4`, 2 `5-8-7-6`, 3 `1-5-6-2`, 4 `2-6-7-3`, 5 `3-7-8-4`, 6 `4-8-5-1`;
  tetrahedra face 1 `1-2-3`, 2 `1-4-2`, 3 `2-4-3`, 4 `3-4-1`; the data line "Element or element set" and the label.
  Section 6.2.1, Figure 57, page 95 (the 8-node brick: 1, 2, 3, 4 on the bottom face, 5 to 8 above them in the same order)
  and section 6.2.6, Figure 62, page 99 (the 4-node tetrahedron: 1, 2, 3 on the base, 4 the apex). With Figure 57's
  layout on a box aligned with the axes (node 1 at the lowest x, y and z, node 2 along x, node 4 along y), faces 1 to 6 are
  the sides z low, z high, y low, x high, y high and x low; that is what I5 checks besides the twin.

No other source is used. No commercial solver documentation was read; no CalculiX code was read.

## Arithmetic done beforehand

Two scripts in the scratch folder (`explore/labels.py`, `explore/tetrot.py`) took the meshes of `gen_exodus_samples.py`
(`cantilever()` and `tet_two_blocks()`), applied S1's face table and counted, for each label, the faces that belong to one
element only (boundary faces):

- The cantilever (Hex8 20 x 2 x 2, L = 2 m, h = 0.1 m): every label reaches the boundary, each on one side: S1 40 faces at
  z = 0, S2 40 at z = h, S3 40 at y = 0, S4 4 at x = L, S5 40 at y = h, S6 4 at x = 0; 168 boundary faces in all.
- The two cubes of six tetrahedra as ADR 0954 wrote them: the boundary faces carry S1 (10) and S3 (10) only; S2 and S4 are
  the diagonal faces inside the cubes. This is why M6 was not reached.
- The same twelve tetrahedra with the node order of element e (1-based) permuted by the four permutations of the Klein
  group, `(1,2,3,4)`, `(2,1,4,3)`, `(3,4,1,2)`, `(4,3,2,1)`, taken in turn (element e by number `(e - 1) mod 4`): each is
  an even permutation, so every element keeps a positive volume (checked), and the boundary faces carry S1 6, S2 5, S3 4
  and S4 5 times, 20 in all.

## Design

No library change: `crates/rcfd-io/src/calculix.rs`, ADR 0954's tests and its committed patch are not edited.

**E1, the hexahedral deck.** `gen_calculix_samples.py` gains a function that writes
`crates/rcfd-io/tests/data/calculix_every_face_hex8.inp` from S1: the nodes and elements of the cantilever exactly as
`calculix_cantilever_hex8.inp` writes them (`*NODE, NSET=Nall`, `*ELEMENT, TYPE=C3D8`, `*ELSET, ELSET=solid, GENERATE`),
then six surfaces `*SURFACE, NAME=S1` to `*SURFACE, NAME=S6`, surface `Sk` holding, as lines `<element>, Sk`, every
element whose face k is a boundary face (the counts above). The script asserts, from the coordinates, that every face it
writes under `Sk` lies on the side named above and that the six surfaces hold all 168 boundary faces. Its twin
`calculix_every_face_hex8.msh` is written by `gen_exodus_samples.write_msh` (imported, unchanged): the same points and
cells, the cell group `solid`, and surface groups `S1` to `S6` in that order, each the node tuples of the same faces.

**E2, the tetrahedral deck.** A second function writes `calculix_every_face_tet4.inp`: the twelve nodes of
`tet_two_blocks()` and its twelve tetrahedra with the node orders permuted as above, `*ELEMENT, TYPE=C3D4, ELSET=left`
(elements 1 to 6) and `*ELEMENT, TYPE=C3D4, ELSET=right` (7 to 12), then `*SURFACE, NAME=S1` to `*SURFACE, NAME=S4`,
surface `Sk` holding every boundary face of label k. The script asserts the positive volume of every element, that each
label holds at least one face and that the four surfaces hold all 20 boundary faces. Twin `calculix_every_face_tet4.msh` by
`write_msh`: the same points and permuted cells, cell groups `left` and `right`, surface groups `S1` to `S4`.

The twins' surfaces are the deck's faces as node tuples, without labels; the readers find each face of a cell by its
nodes (`build_mesh`). A wrong row of the reader's face table therefore gives the deck a different face for every line of
that label, and a different patch from the twin's. The script's own face table is S1's, written in Python; it is not the
reader's.

`main()` of the script calls the two functions after the existing ones; no existing line of the script changes. The
script is run with an output folder in the scratch folder; the four new files are copied into `tests/data`, and the decks
ADR 0954 wrote by hand are compared byte for byte with the files in the repository (G2).

**E3, the test.** A new test file, `crates/rcfd-io/tests/calculix_every_face_f1037.rs` (header naming ADR 0957 and
F-1037, rule 12): clause c4 has no test on main that reaches every face label, and ADR 0954's test file is not edited. Two
tests, I5 and I6, each printing its numbers and `met` or `MISSED` before its one assertion, as ADR 0954's tests do; the
topology comparison is the same as ADR 0954's (`MeshTopology` by `==`, coordinates bit for bit), written again in the new
file.

**E4, the committed mutation.** ADR 0954's M1 patch stays. In addition M6 is committed as
`crates/rcfd-io/tests/calculix_every_face_f1037.mutation.patch` (made with `git diff`), its first line `# expect-fail:
cargo test -p rcfd-io --release --target-dir target/mutation --test calculix_every_face_f1037 --
i6_tet_deck_uses_every_face_label`.

## Checks

Every check runs in the release profile, once, as registered, on the commit that adds the decks and the test. clippy and
the format check of `rcfd-io` run before them. "Topology equal" means `MeshTopology` equal by `==` and the coordinates
equal bit for bit (ADR 0954). Rows I1 to G1 are ADR 0954's, with its limits and sources; their test and assertion on main
are named.

| Id | Clause | Check (test, assertion) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| I1 | c1, c3, c4, c5, c6 | ADR 0954 I1: `crates/rcfd-io/tests/calculix_f1037.rs`, `i1_cantilever_deck_equals_its_gmsh_twin`, assertion line 130 | 0 differences; 9 of 9 named | ADR 0954 I1 (the tolerance table, row "Same discrete problem by two routes", tightened to exact; the acceptance, c5) | 0; 9 of 9 (ADR 0954) | 1 | code verification |
| I2 | c1, c3, c4, c6 | ADR 0954 I2: `i2_tet_deck_equals_its_gmsh_twin`, line 166 | 0 differences | ADR 0954 I2 | 0 | 1 | code verification |
| I3 | c3, c4, c5, c6 | ADR 0954 I3: `i3_sets_generate_references_and_notes`, line 242 | each as stated in ADR 0954; 12 of 12 named | ADR 0954 I3 (S1 7.53, 7.100, 7.128; c5) | as stated | 1 | code verification |
| I4 | c1, c6 | ADR 0954 I4: `i4_gmsh_written_deck_equals_gmsh_msh`, line 282 | equal; `<= 1e-12` | ADR 0954 I4 (the tolerance table, row "Same discrete problem by two routes") | 2.04e-14 (ADR 0954) | 49 | code verification |
| R1 | c2 | ADR 0954 R1: `r1_other_types_and_bad_decks_are_refused`, line 388 | 12 of 12 named; every prefix without a panic | ADR 0954 R1 (c2) | 12 of 12; 1010 of 1010 | 1 | code verification |
| U1 | D5 of ADR 0954 | ADR 0954 U1: `calculix::tests::face_table_is_the_cell_faces` in `rcfd-io --lib`, `crates/rcfd-io/src/calculix.rs` line 707 | 10 of 10 | S1 7.128 | 10 of 10 | 1 | code verification |
| C1 | c6 | ADR 0954 C1: `c1_convert_passes_the_sets_on`, line 410 | equal | ADR 0954 C1 (c6) | equal | 1 | code verification |
| I5 | c1, c3, c4, c6 | new: `crates/rcfd-io/tests/calculix_every_face_f1037.rs`, `i5_hex_deck_uses_every_face_label`: `calculix_every_face_hex8.inp` read with the report, its twin `calculix_every_face_hex8.msh` by `gmsh::read_file`: topology equal; 80 cells; cell zone `solid` of 80; patches `S1` to `S6` of 40, 40, 40, 4, 40 and 4 faces, together every boundary face; for each label, the faces of patch `Sk` as sorted point lists equal the twin's; every point of the faces of `S1` at the lowest z of the mesh, `S2` the highest z, `S3` the lowest y, `S4` the highest x, `S5` the highest y, `S6` the lowest x; the report's surfaces `S1` to `S6` with those counts, in file order | 0 differences; 6 of 6 labels equal and on their sides | the tolerance table, row "Same discrete problem by two routes", tightened to exact as in ADR 0954 I1; S1 7.128 and Figure 57 (the sides) | 0; 6 of 6 | 1 | code verification |
| I6 | c1, c3, c4, c6 | new: `i6_tet_deck_uses_every_face_label`: `calculix_every_face_tet4.inp` against `calculix_every_face_tet4.msh`: topology equal; 12 cells; cell zones `left` and `right` of 6; patches `S1` to `S4` of 6, 5, 4 and 5 faces, together every boundary face; for each label, the faces of patch `Sk` equal the twin's; the report's surfaces `S1` to `S4` with those counts | 0 differences; 4 of 4 labels equal | as I5 (S1 7.128 and Figure 62) | 0; 4 of 4 | 1 | code verification |
| S1 | c7, c8 | ADR 0954 S1: `crates/rcfd-api/tests/calculix_solid_f1037.rs`, `s1_inp_cantilever_reproduces_gmsh`, line 159 | `<= 1e-12` | the acceptance (c8) | 0 (ADR 0954) | infinite | code verification |
| S2 | c2, c7, c12 | ADR 0954 S2: `s2_solid_case_refusals_keep_their_paths`, line 201 | as stated in ADR 0954 | the acceptance (c2); rule 3 | as stated | 1 | code verification |
| W1 | c9 | ADR 0954 W1: `crates/rcfd-workspace/tests/calculix_import_f1037.rs`, `w1_import_and_inspect_list_inp_regions`, line 136 | as stated in ADR 0954 | the acceptance (c9) | as stated | 1 | code verification |
| DE | c12 | ADR 0954 DE: existing tests, unedited and passing: `--lib` of `rcfd-io`, `rcfd-api`, `rcfd-workspace`; `rcfd-io` `gmsh_samples`, `gmsh_periodic_f1025` and `exodus_f1036`; `rcfd-api` `native_mesh_f1087`, `sb_solid_case`, `exodus_solid_f1036`, `case_hashes_w48u`, `w48v_case_hashes`; `rcfd-workspace` `mesh_f272` and `exodus_import_f1036`; `rcfd-mcp` `inspect_mesh_f1023` and `inspect_mesh_list_f1023` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c12 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | c10, c11, c12 | `git diff --name-status 898342fd` at the tip: added files (this ADR, the proposal file, the new test file and its patch, the four new sample files) and one modified file, `gen_calculix_samples.py`, whose diff adds lines and removes none; no file of `crates/rcfd-io/src`, no test file or patch that existed before, no golden, hash table, `Cargo.toml` or `Cargo.lock`, neither `docs/roadmap.json` nor `docs/adr/index.md`; S1 the only source | as stated | rule 3; rule 9; the brief; the acceptance (c10, c11) | as stated | 1 | unchanged default output |
| G2 | c12 | the script run into the scratch folder: `calculix_cantilever_hex8.inp`, `calculix_tet_two_blocks.inp`, `calculix_sets.inp` and `calculix_c3d10.inp` as written equal the files in the repository byte for byte (the Gmsh-written decks are reported, not counted: Gmsh's mesher is outside this check) | 4 of 4 equal | rule 3 | 4 of 4 | 1 | unchanged default output |

I4's margin is the limit over ADR 0954's measured 2.04e-14. The margins of 1 are equalities or counts.

## Negative controls and mutations (rule 16)

Negative controls are ADR 0954's, in R1 (six bad decks), S2 (the refused type, the unchanged message) and W1 (the refused
import writes nothing). The mutations are ADR 0954's M1 to M8, each run once on a `git archive` copy of the tip in the
scratch folder with `--target-dir target/mutation`, the diff checked with `git diff --stat` (the copy is made a git
repository for that) and the mutated line reached. Which registered check's data reaches each line, read from the decks
and the code before this registration:

| Id | Mutation (line at 898342fd) | Data that reaches the line | Expected to be caught by |
|---|---|---|---|
| M1 | `HEX_FACES` row 6 (`calculix.rs` line 31) replaced by `[1, 2, 3, 4]` | I1's `xmin` (4 lines `<e>, S6`); I5's `S6` | I1, I5 |
| M2 | the `GENERATE` increment ignored: `v += step` (line 440) made `v += 1` | I2's `x2` (`3, 12, 3`); I3's `E1` (`1, 3, 2`) and `n1` (`1, 13, 4`) | I2, I3 |
| M3 | a keyword that is not read skipped without its note: `skipped.push(...)` (line 324) removed | I1's nine keywords; I3's ten | I1, I3 |
| M4 | the type test by node count only: `"C3D8"` (line 264) made `t if t.starts_with("C3D8")`, as ADR 0954 ran it | R1's `C3D8R` deck | R1 |
| M5 | set names compared with their letter case: `to_ascii_uppercase` removed in `Sets::open` and `Sets::get` (lines 131 and 147) | I3's `e1` for `E1`, `LEFT` for `Left`, `N1` for `n1` | I3 |
| M6 | `TET_FACES` row 2 (line 34) replaced by `[1, 2, 3]` | I6's `S2` (5 lines `<e>, S2`); not I2 (S1 and S3 only) | I6 |
| M7 | the `.inp` branch of the solid case removed: `is_inp` (`solid_case.rs` line 1229) made `false` | S1's case B (`calculix_cantilever_hex8.inp`) | S1 |
| M8 | `import_mesh` without the CalculiX branch: `calculix::claims(&src)` (`meshes.rs` line 417) made `false` | W1's import of `calculix_cantilever_hex8.inp` | W1 |

For M1 to M6 both `rcfd-io` test files (`calculix_f1037`, `calculix_every_face_f1037`) are run in full on the mutated
copy; for M7 `calculix_solid_f1037`; for M8 `calculix_import_f1037`. Every test that fails is recorded. For M1 and M6 the
unit test U1 is run too and recorded; it is not the registered catch of either. A mutation counts as caught when a check
in its last column fails in that run.

The patch of E4 (M6) is the one committed here; its command names the test I6, which exists from the code commit on and
which the M6 run executes.

## Decision rule

Done for F-1037 if every clause holds in its registered run with no amendment, the defaults are bit-identical (DE, B1, G1,
G2) and each mutation is caught by a registered check in the last column of its row; partial otherwise.

## Not covered

What ADR 0954 lists as not covered: the flow case, `rcfd check-mesh` and `rcfd convert` (F-1137), element types other
than C3D4 and C3D8 (F-1135), 2D elements of a deck (F-1136), nodal surfaces, `*INCLUDE` and every other keyword, a node set
and a surface of one name, decks written by CalculiX itself (not installed). The label of a surface given through an
element set (`<set>, Sk`) is read by the same face table and is checked by I3 (`E2, S1`), not for every label.
