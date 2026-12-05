# ADR 1009: F-1060 registration: Gmsh periodic links without a node map paired through the file's matrix

Status: **REGISTERED 2026-12-05, written before any code of F-1060 and before any run of its checks.** Before this text
nothing of F-1060 was written in the repository and nothing was run: the files under "What was read" were read and the
`$Periodic` sections of the samples were printed. **The work stops after this registration** (section "Stop after the
registration"): pairing an empty node map on the reader's default path would make an existing test fail, and the brief's
instruction for that case is to register it, stop and report with options. The run waits for the maintainer's answer.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1060-gmsh-periodic-geometric.md` ([the brief](briefs/f1060-gmsh-periodic-geometric.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1060-gmsh-periodic-geometric`,
at the brief's commit 562bc154 (the fixed base of every check of the files this work changes). Scratch folder
`E:/projects/cfd/w49i-work/f1060-gmsh-periodic-geometric-scratch`. Parent: F-1025,
[ADR 0936](0936-f1025-registration-gmsh-periodic-sections-into-periodic-pairs.md), its question 3, answered (b).

Size (agent): done; 0; 0; 1; 150000

## The item

The acceptance of F-1060 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A Gmsh surface link whose node map is empty is paired by matching the two patches' faces through the link's affine matrix and is noted as matched geometrically; on the transfinite hex channel samples of ADR 0936 the pair is made in all four flavours and the matched face centres agree after the transform to 1e-12 relative; a link whose faces do not match is noted and left unpaired; files that read a pair through their node map keep their result.

Clauses: **c1** a surface link whose node map is empty is paired by matching the two patches' faces through the link's
affine matrix, and is noted as matched geometrically; **c2** on the transfinite hex channel samples of ADR 0936
(`periodic_channel_v{2.2,4.1}_{ascii,bin}.msh`) the pair is made in all four flavours; **c3** there the matched face centres
agree after the transform to `1e-12` relative; **c4** a link whose faces do not match is noted and left unpaired; **c5**
files that read a pair through their node map keep their result; **c6** every other limit registered here.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 0936 in full (its D1 to D8, checks, amendment 1, addendum 1
and the answers); the F-1060 entry of `docs/roadmap.json` (by a script); `crates/rcfd-io/src/gmsh.rs` lines 1 to 30, 170
to 260 (`Link`, `Raw`, `PeriodicTransform`, `PeriodicPairMade`, `GmshReport`, the public entry points), 376 to 443
(`read_periodic`, `read_periodic_v2`), 594 to 1003 (`assemble`, `assemble_tagged`, `recover_transform`, `entity_patch`,
`make_pairs`, `check_and_match`) and the unit tests 1000 to 1050 and 1300 to 1513; `crates/rcfd-io/tests/gmsh_periodic_f1025.rs`
in full and its mutation patch; the test file of ADR 1006 on its branch (`gmsh_periodic_f1025_unamended.rs`, the sector
only); `crates/rcfd-io/src/lib.rs` lines 48 to 72 (`read_msh_with_notes`); `crates/rcfd-io/tests/gmsh_shell_solid_f1039.rs`
lines 1 to 3 and 789 to 879 (`old_path_digests`, `base_files`, `c6_new_reader_without_shell_groups_gives_the_old_path`,
`d1_old_path_digests`) and `crates/rcfd-io/tests/data/gmsh_f1039_old_path_digests.tsv`; the generator
`crates/rcfd-io/tests/data/gen_gmsh_periodic_samples.py` lines 1 to 80; the section "Gmsh periodic sections (F-1025)" of
`docs/mesh-import.md`; the [tolerance table](../process/tolerances.md), rows "Bit-identity of default output" and "Same
discrete problem by two routes"; `scripts/process_report.py` (`checks_table`, `sec_r`) and `scripts/roadmap_proposals.py`
(form 1). A search of the repository for `periodic_channel` and for the users of `read_bytes_with_report` and
`read_file_with_report`.

Printed from the samples (no other run): the `$Periodic` section of `periodic_channel_v2.2_ascii.msh` and of
`periodic_channel_v2.2_bin.msh` is `1`, `2 2 1`, `Affine 1 0 0 2 0 1 0 0 0 0 1 0 0 0 0 1`, `0`; that of
`periodic_channel_v4.1_ascii.msh` has nine links, four of points and four of curves with node pairs, and the surface link
`2 2 1`, `16 1 0 0 2 ...`, `0`, an empty node map. ADR 0936's addendum 1 records the same for the 4.1 binary file ("0 of the
4 faces" in each flavour). The surface link's matrix is a translation by `(2, 0, 0)`, the slave `right` at `x = 2`, the
master `left` at `x = 0`: the file confirms ADR 0936's reading of the manual, `x_slave = A x_master`.

No published source beyond those ADR 0936 read is needed: the matching below is first principles (an affine map applied to
points, and coincidence of points within a tolerance).

## Design

**D1. Where the new path runs.** Only in a group of ADR 0936 D3 (the surface links of one (slave patch, master patch)
pair) in which **every** link has an empty node map. A group with any node pair takes ADR 0936's path unchanged (a group
that mixes empty and non-empty maps is checked through the pairs it has, as today). Every refusal before D5 of ADR 0936
(no physical group, same patch, a patch in two links, different matrices, no 16 values, neither a translation nor a
rotation, a screw motion) is unchanged and comes first.

**D2. The opt-in (option (a) of the question below, recommended).** A new public type
`gmsh::GmshOptions { pub periodic_without_node_map: bool }` (`Default` false) and two new functions,
`gmsh::read_bytes_with_options(data, &GmshOptions)` and `gmsh::read_file_with_options(path, &GmshOptions)`, returning
`(Mesh, GmshReport)`. `read_bytes`, `read_file`, `read_bytes_with_report`, `read_file_with_report`, `read_msh_with_notes`
and `gmsh_solid` call the same code with the default options and return what they return at 562bc154, bit for bit.
`GmshReport` and `PeriodicPairMade` get no new field: `d1_old_path_digests` hashes their `Debug` text, so a field would
change the digests of every file with a pair. No case key, CLI flag or MCP tool is added (wiring a pair from a case is
F-1029).

**D3. Geometric node map.** With the option on, for a D1 group, `A` its matrix and `tol = EPS L_ref` (ADR 0936's
`EPS = 1e-8`, the tolerance table's row "Same discrete problem by two routes"; `L_ref` the diagonal of the mesh's bounding
box): for every point `x_m` of the master patch's faces, the image `A x_m` is looked up among the points of the slave
patch's faces in a hash of cells of edge `2 tol` (the cell of the image and its 26 neighbours, so every point within `tol`
is found). The image must have exactly one slave point within `tol`, and no slave point may be the image of two master
points. Each match gives a node pair (slave node tag, master node tag). The pairs then go through ADR 0936's D5 (each pair
checked against the matrix and the recovered transform within `tol`) and D6 (every slave face carried onto exactly one
master face, equal face counts) **unchanged**, so a pair made geometrically meets the same checks as one read from the
file, and its matched faces are D6's.

**D4. Notes.** A pair made by D3 is noted as ADR 0936 D7 notes it, with `, matched geometrically through the matrix (the
node map is empty)` appended. A D1 group whose points or faces do not match is left unpaired with the note
`periodic link of '<slave>' to '<master>' not paired: the faces do not match through the matrix (geometric match, the node
map being empty): <reason>`, the reason being `<k> of the <n> points of '<master>' have no single image on '<slave>'`
when D3 fails, or D5's or D6's own message when they fail after D3. With the option off, a D1 group gets ADR 0936's note
("a partial patch: the node map carries 0 of ...") as today.

**D5. Defaults.** The default options run no new code: the branch on the option is the only change on the default path.
Files whose links carry node maps never reach D3, with the option on or off.

## Stop after the registration

**The conflict.** `crates/rcfd-io/tests/gmsh_shell_solid_f1039.rs`, `d1_old_path_digests` (ADR 0991, F-1039), hashes
`format!("{:?}", gmsh::read_bytes_with_report(..))` (the mesh and the report, notes included) for 32 files, among them the
four hex channel samples (`gmsh_f1039_old_path_digests.tsv`, rows `periodic_channel_v2.2_ascii.msh` to
`periodic_channel_v4.1_bin.msh`, digests `4fee8e61761dee39` and `264d4eb1e4840e43` recorded at d2bcbae8). Pairing an
empty node map on the default path, as the acceptance's "is paired" reads without a condition, replaces those files'
note "not paired: a partial patch" by "periodic pair made" and makes `right` and `left` cyclic: the `Debug` text changes,
so the four rows' digests change and `d1_old_path_digests` fails. Rule 2 forbids editing that test or its table, and the
lead's instruction for this case is: register it, stop after the registration, report with options. The ignored records
P1 and F1 of ADR 0936 assert a pair made on the hex channel; they are not run by default and are not affected in a way
that fails; `h1_pairing_changes_no_content_hash` compares content hashes, which do not include patch kinds or partners,
and holds either way. `c6_new_reader_without_shell_groups_gives_the_old_path` of the same file reads the four samples
through two routes that share the reader and was not examined for (b); no other test reads them.

**The question for the maintainer** (also under "Open questions for the maintainer"):

- (a) **Opt-in** (D2, recommended): the geometric path runs only through `read_*_with_options` with
  `periodic_without_node_map: true`. No existing test or output changes; the acceptance holds when the option is asked
  for, and the default reader still notes the link and leaves it unpaired. Flipping the default later is a separate item
  with the maintainer's approval of the four new `d1` digests.
- (b) **Default on**: the default reader pairs empty node maps. Needs the maintainer's word to re-record the four rows of
  `gmsh_f1039_old_path_digests.tsv` (an edit of an existing test's data, not in the class of additive golden edits), and
  changes the output of `read_msh_with_notes` (CLI, workspace) on such files.
- (c) Leave F-1060 at todo.

Recommended (a): rule 3 asks new behaviour to be opt-in, the brief asks "everything new is opt-in or additive", and (a)
touches no existing test. It is not taken here, because the brief says to stop on this conflict and because it decides
whether the acceptance's unconditional "is paired" is met on the default path, a question of scope (rule 6).

The checks below are registered for (a). Under (b) the same tests would call the default entry, the default-path
control N0 and the mutation M3 would be withdrawn, and the four `d1` rows re-recorded; that would be an amendment, written
before any code.

## Checks

The registered run, once each, in the worktree, with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after the maintainer's answer:

1. `cargo test -p rcfd-io --release --test gmsh_periodic_geometric_f1060 -- --test-threads=1 --nocapture` (G1, G2, G3,
   N0, N1, N2, K1),
2. `cargo test -p rcfd-io --release --lib`, and `cargo test -p rcfd-io --release --test gmsh_periodic_f1025 --test
   gmsh_shell_solid_f1039 --test gmsh_samples --test interchange --test w27c_registry` and
   `cargo test -p rcfd-workspace --release --test mesh_f272` (DE),
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

New test file `crates/rcfd-io/tests/gmsh_periodic_geometric_f1060.rs`, reading ADR 0936's samples in `tests/data` (no new
sample file). `L_ref` is the diagonal of the mesh's bounding box (the hex channel's is `sqrt(6)`). Estimates: the hex
channel's coordinates (`0`, `0.5`, `1`, `1.5`, `2` and the like) and the offset `2` are exact in binary, so its offset and
face-centre errors are `0`; the sector's rotated centres err by rounding, `4.2e-16` of `L_ref` in ADR 0936's addendum 1.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G1 | c1, c2 | hex channel, all four flavours, read with `periodic_without_node_map: true`: exactly one pair, slave `right`, master `left`, both `PatchKind::Cyclic`, each the other's `periodic_with`, no rotation; a note containing `matched geometrically`; the report's offset against `(2, 0, 0)`, max abs difference over `L_ref` (`g1_hex_channel_paired_geometrically_all_flavours`) | pair made 4 of 4; note 4 of 4; `<= 1e-12` | the acceptance (c1, c2); the tolerance table, row "Same discrete problem by two routes" (`1e-12` where only rounding separates) | 4 of 4; 4 of 4; `0` | 1; 1; exact | code verification |
| G2 | c3 | hex channel, all four flavours, the same read: every face of each patch matched (4 of 4 faces), and over the report's matched face pairs `max abs(c_master + d - c_slave) / L_ref`, `c` the mesh's face centres, `d` the report's offset (`g2_hex_channel_matched_face_centres`) | all faces; `<= 1e-12`, 4 of 4 | the acceptance (c3) | all; `0` | 1; exact | code verification |
| G3 | c1, c3 | the rotational sector of ADR 0936, flavours 2.2 ASCII and 4.1 ASCII, with the node pairs of every link removed in the test (the counts set to 0, the matrices kept), read with the option on: one pair `side_b` from `side_a`, a note containing `matched geometrically`, every face matched, and `max abs(R(c_master) - c_slave) / L_ref` with `R` the mesh's stored rotation of `side_a` (`g3_sector_without_node_map_paired_geometrically`) | 2 of 2; `<= 1e-12` | the acceptance (c3's limit, applied to the rotation as well) | 2 of 2; `5e-16` | 1; 2e3 | code verification |
| N1 | c4 | hex channel 2.2 ASCII with its matrix's offset `2` replaced by `3` in the bytes, option on: no pair, no cyclic patch, a note containing `the faces do not match through the matrix` and `have no single image`, the content hash equal to the file read without the option (`n1_faces_not_matching_noted`) | as stated | the acceptance (c4) | as stated | 1 | code verification |
| N2 | c4 | hex channel 2.2 ASCII with the offset `2` replaced by `2.0001` (images `1e-4` from the slave points, `4e-5 L_ref`, far above `tol = 1e-8 L_ref`), option on: no pair, a note containing `the faces do not match through the matrix` and `have no single image` (`n2_near_miss_noted`) | as stated | the acceptance (c4); ADR 0936's `EPS` | as stated | 1 | code verification |
| N0 | c5 | hex channel, all four flavours, read with the default options (`read_bytes_with_report`): no pair, a note containing `a partial patch`, none containing `matched geometrically` (`n0_default_reader_leaves_empty_node_map_unpaired`) | 4 of 4 | rule 3 (new behaviour opt-in); D2 | 4 of 4 | 1 | unchanged default output |
| K1 | c5 | every `.msh` file of `crates/rcfd-io/tests/data` except the four hex channel samples: the `Debug` text of `read_bytes_with_options(.., option on)` equal to that of `read_bytes_with_report` (equal result, or equal error) (`k1_files_with_a_node_map_keep_their_result`) | equal, every file | the acceptance (c5); the tolerance table, row "Bit-identity of default output" | equal | 1 | unchanged default output |
| DE | c5, c6 | the existing tests unedited and passing: `rcfd-io` `--lib`; `gmsh_periodic_f1025` (P2, H1, DH, P1b, F1b, H1b; the records P1 and F1 stay ignored), `gmsh_shell_solid_f1039` (with `d1_old_path_digests` against the digests recorded at d2bcbae8), `gmsh_samples`, `interchange`, `w27c_registry`; `rcfd-workspace` `mesh_f272` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. A margin given as "exact" is that of an
estimate of `0`. Beside these, by rule 7, before the registered run: `python scripts/fmt_check.py rcfd-io` and
`cargo clippy -p rcfd-io --release --all-targets -- -D warnings`; after it: `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check docs/roadmap/proposals/1009-F-1060.json --start 1145` and
`python scripts/process_report.py --check`. Each is made once. Any check of the files this work changes is made against
562bc154 and the work's head, never against `origin/main`.

**Defaults (rule 3).** No golden, schema, case hash table or `baseline_hashes.rs` is touched; no shared solver file
changes (only `crates/rcfd-io/src/gmsh.rs`, the new test file, its mutation patch and `docs/mesh-import.md`'s periodic
section). No additive golden edit is needed. Under option (b) the four rows of `gmsh_f1039_old_path_digests.tsv` would need
the maintainer's word (above).

## Negative controls and mutations (rule 16)

N0, N1 and N2 are the negative controls. Planned mutations, each run once on a `git archive` copy of the code commit in the
scratch folder with `--target-dir target/mutation`, `git diff --stat` checked before each, each built before it counts:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | D3 looks up the master point itself, not its image `A x_m` | G1, G2, G3 (no pair) |
| M2 | D3 takes the nearest slave point whatever its distance (no `tol`) | N1, N2 (the note gives D5's "node map disagrees", not `have no single image`) |
| M3 | the option ignored: D3 runs on the default path | N0; DE (`d1_old_path_digests`, four rows) |
| M4 | D1's condition dropped: D3 replaces the file's node map in every group | K1 (the note `matched geometrically` on the sector and tet channel) |
| M5 | D4's `matched geometrically` text left out of the note | G1, G3 |

M1 is committed as `crates/rcfd-io/tests/gmsh_periodic_geometric_f1060.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-io --release --test gmsh_periodic_geometric_f1060 -- g1_hex_channel_paired_geometrically_all_flavours`.

## Decision rule

Done for F-1060 if every clause holds in its registered run with no amendment (G1, G2, G3, N0, N1, N2, K1, DE, B1 all
met), the defaults are bit-identical (N0, K1, DE, B1) and each mutation M1 to M5 is caught by a registered check; partial
otherwise. A mutation that does not compile is not a run and makes the item partial. If the maintainer answers (b), the
amendment that registers it makes the item partial by this rule.

## Not covered

The default reader, the CLI, the workspace and cases pairing an empty node map (option (b); a case key is F-1029's). Links
of dimension 0, 1 and 3. A group that mixes empty and non-empty node maps (checked through its pairs, as ADR 0936). Both
sides of a link in one physical group (ADR 0936 question 1). A solver run on the paired mesh.

## Open questions for the maintainer

1. **Pairing an empty node map on the default path or by opt-in.** (a) Opt-in through `gmsh::read_*_with_options` with
   `periodic_without_node_map: true`; the default reader keeps its result and every existing test its data (recommended);
   (b) on by default, which needs the maintainer's word to re-record four rows of `gmsh_f1039_old_path_digests.tsv`
   (`d1_old_path_digests`, ADR 0991) and changes the notes and pairs the CLI and workspace show for such files; (c) leave
   F-1060 at todo. Not taken: the brief says to stop on this conflict, and the answer decides whether the acceptance's
   "is paired" holds on the default path (scope, rule 6). Recommended: (a).

## Addendum 1 (2026-12-05): the answer to question 1, the new base, the set-up

Written before any code of F-1060 and before any run of its checks.

**The answer.** Question 1 is answered (a), opt-in: the maintainer's answer of 2026-12-05, recommended option taken. As
relayed by the lead: files read without the opt-in give the bytes they gave before; the four recorded digest rows of
`gmsh_f1039_old_path_digests.tsv` are not re-recorded; the edits of existing tests that option (a) names are approved as
listed, and any other edit is not. Option (a) names no edit of an existing test, so none is made. The design D1 to D5, the
checks G1, G2, G3, N0, N1, N2, K1, DE, B1, the mutations M1 to M5 and the decision rule are carried out as registered,
unamended.

**The new base.** The branch was brought up to date with `git merge origin/main` (not a rebase). The merge commit
`e3af6ab8a7bacbf71398703cbdbc99393db125ee` is the new fixed base of every check of the files this work changes, in place
of 562bc154; checks are made against that base and the work's head, never against `origin/main`. Between 562bc154 and
that base, `crates/rcfd-io` changed only by the new test file `crates/rcfd-io/tests/gmsh_periodic_f1025_unamended.rs`
(ADR 1006); `crates/rcfd-io/src/gmsh.rs`, the samples, `gmsh_f1039_old_path_digests.tsv`, the named test files,
`docs/mesh-import.md` and `baseline_hashes.rs` are unchanged, and every registered path, test and command exists as
written. K1's set of files ("every `.msh` file of `crates/rcfd-io/tests/data` except the four hex channel samples") is the
same set at the new base.

**Set-up.** Before the registered run: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`, with the
registered `CARGO_TARGET_DIR` (the scratch folder's `target`) and `CARGO_BUILD_JOBS=8`. The proposal check after the run
is made as the lead now asks, `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1009-F-1060.json`,
with the proposal's `base` the full 40-character sha above (the registration's `--start 1145` predates the ids main added
since; the check is a rule 9 form check, not a check of a clause).

## Addendum 2 (2026-12-05): results

The code is commit `1e0c96409` (`crates/rcfd-io/src/gmsh.rs`, the new test file
`crates/rcfd-io/tests/gmsh_periodic_geometric_f1060.rs`, the periodic section of `docs/mesh-import.md`); the committed
mutation M1 is `9edcc5d0630e43895521fe9d8ea4954848b8c994`, the head of the registered run. Base
`e3af6ab8a7bacbf71398703cbdbc99393db125ee` (addendum 1). Each check was run once, in the release profile, with
`CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`, after the set-up build of addendum 1 (exit 0).
Before the run: `python scripts/fmt_check.py rcfd-io` clean and `cargo clippy -p rcfd-io --release --all-targets -- -D
warnings` clean, at the base and at the code commit.

The design was carried out as D1 to D5 state it. `GmshOptions`, `read_bytes_with_options` and `read_file_with_options`
are new; `assemble_tagged` (used by `gmsh_solid`) calls the shared assembly with the default options; on the default path
the only new code is the test of `options.periodic_without_node_map`, and the default notes are built from the same
strings (the geometric suffix empty). `GmshReport` and `PeriodicPairMade` have no new field. D3 counts a master point whose
image has zero or several slave points within `tol`, and each master point whose single slave point is also taken by
another, in the `<k>` of its note.

| Id | Limit | Measured | Met |
|---|---|---|---|
| G1 | pair made 4 of 4; note 4 of 4; offset error `<= 1e-12` of `L_ref` | 4 of 4 (`right` from `left`, both cyclic, no rotation); 4 of 4; `0` in each flavour | met |
| G2 | every face matched; `<= 1e-12` of `L_ref`, 4 of 4 | 4 of 4 faces on each side in each flavour; `0` in each flavour | met |
| G3 | 2 of 2; `<= 1e-12` of `L_ref` | 2 of 2 (90 of 90 faces each, the stripped file unpaired without the option); `4.154e-16` in both flavours | met |
| N1 | no pair, the note, content hash equal | no pair, no cyclic patch; note "... the faces do not match through the matrix (geometric match, the node map being empty): 9 of the 9 points of 'left' have no single image on 'right'"; hash `252287c64c01ccef` both reads | met |
| N2 | no pair, the note | the same note (9 of 9), no pair, hash equal | met |
| N0 | 4 of 4 | 4 of 4 ("a partial patch: the node map carries 0 of the 4 faces", no "matched geometrically") | met |
| K1 | equal, every file | 42 of 42 files equal | met |
| DE | 0 failed | `rcfd-io --lib` 38 passed; `gmsh_periodic_f1025` 6 passed, 2 ignored (the records P1, F1); `gmsh_shell_solid_f1039` 8 passed (`d1_old_path_digests` ok); `gmsh_samples` 1; `interchange` 17; `w27c_registry` 4; `rcfd-workspace` `mesh_f272` 7; 0 failed | met |
| B1 | pass | 3 passed, 1 ignored, 0 failed | met |

**Mutations**, each on the `git archive` copy of `9edcc5d0` in the scratch folder with `--target-dir target/mutation`, a
guard that the mutated text was present, each built before it ran (no compile error), run once:

| Id | Caught by | Result |
|---|---|---|
| M1 | G1, G2, G3 | caught: the three fail (no pair, no note); N0, N1, N2, K1 pass |
| M2 | N1, N2 | caught: both fail, the note gives D5's "the node map disagrees with the transform (worst distance 1.000e0 at node 30)" (N2: `1.000e-4`) |
| M3 | N0; DE (`d1_old_path_digests`) | caught: N0 fails 4 of 4; `d1_old_path_digests` fails on the four hex channel rows (28 of 32 equal); G3's guard row fails too |
| M4 | K1 | caught: K1 fails on the 8 tet channel and sector files |
| M5 | G1, G3 | caught: both fail on the note |

After the run: `cargo test -p rcfd-cli --release --test docs_site`, `cargo test -p rcfd-mcp --release --test
doc_counts_f1021` (it reads `docs/mesh-import.md`), the proposal check and `python scripts/process_report.py --check`;
their results are in the report of this work, made after this addendum is committed.

**Deviations.** None in the design, the checks or the limits. The base moved from 562bc154 to `e3af6ab8` and the proposal
check's `--start` from 1145 to 1154, as addendum 1 records, before any code. G2 and G3 measure the face-centre difference
by its Euclidean norm (as ADR 0936's F1b does), which bounds the largest component the registration's "max abs" could
also mean. Not run: nothing registered was left out.

Size (actual): done; 0; 0; 1; 160000

**Decision by the registered rule: done.** Every clause held in its registered run with no amendment (G1, G2, G3, N0, N1,
N2, K1, DE, B1 met), the defaults are bit-identical (N0, K1, DE, B1) and each mutation M1 to M5 was caught by a registered
check.

### Open questions for the maintainer

None new. Pairing an empty node map on the default reader (option (b) of question 1) stays a separate decision: it needs
the four `d1` digests re-recorded with the maintainer's word.

### For the lead: roadmap entries

> Status of F-1060: done.

> ADR 1009, 2026-12-05, done: Gmsh surface links with an empty node map paired through the link's matrix behind the opt-in reader option periodic_without_node_map (the maintainer's answer (a)); hex channel paired in 4 of 4 flavours with offset and face-centre errors 0, stripped sector 4.2e-16 of L_ref (limit 1e-12); non-matching links noted and left unpaired; 42 of 42 files with node maps unchanged, defaults bit-identical; 5 of 5 mutations caught.
