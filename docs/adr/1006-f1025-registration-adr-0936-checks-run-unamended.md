# ADR 1006: F-1025 registration: ADR 0936's checks of the Gmsh $Periodic reader, run as registered with no amendment

Status: **REGISTERED 2026-12-05, written before any code of F-1025 under this registration and before any run of its
checks.** Before this text nothing of this registration was written or run: the files under "What was read" were read,
the numbers below are taken from ADR 0936's Addendum 1, not measured again, and the spelling of the registered commands was
tested by building the test targets on main and listing their tests (`cargo test ... -- --list`, which runs no test; log
`list.log` in the scratch folder). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1025-gmsh-periodic-unamended.md` ([the brief](briefs/f1025-gmsh-periodic-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1025-gmsh-periodic-unamended`,
at the brief's commit 4633a035 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1025-gmsh-periodic-unamended-scratch`. This is a further registration of roadmap item F-1025
under rule 13; its parent is
[ADR 0936](0936-f1025-registration-gmsh-periodic-sections-into-periodic-pairs.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-1025 (read from `docs/roadmap.json` by a script), unchanged:

> The Gmsh reader reads $Periodic of MSH 2.2 and 4.1, ASCII and binary, and makes each entity pair whose node map covers two named patches a periodic pair through Mesh::set_periodic or set_periodic_rotation, axis, origin and angle recovered from the affine matrix and checked against the node map; a pair it cannot map (a partial patch, a transform neither a translation nor a rotation, an unnamed entity) is listed in the reader's notes and left unpaired, never dropped silently; on a rotational sector sample and a translational channel sample the matched face centres agree after the transform to 1e-12 relative; every existing Gmsh sample without $Periodic reads to the same Mesh::content_hash as before; the section layout comes from the Gmsh reference manual's file-format chapter, read and located in the registration. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Its gap: "Met only after amendment 1: Gmsh 4.15.2 wrote the transfinite hex channel's periodic link without node pairs, so
the registered channel checks P1 and F1 missed (held as known-miss records) and a tet channel sample replaced it. Links
with an empty node map, as Gmsh writes for transfinite periodic surfaces, are noted and left unpaired."

The lead's decision of 2026-11-30 (in the brief): ADR 0936's checks are run again on main in their corrected form,
registered from the start, limits unchanged, each check run once and the mutations as registered, with no code or
existing-test change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). ADR 0936's clauses are kept: **c1** $Periodic
of MSH 2.2 and 4.1, ASCII and binary, read; **c2** each entity pair whose node map covers two named patches made a pair
through `set_periodic` or `set_periodic_rotation`; **c3** axis, origin and angle recovered from the matrix and checked
against the node map; **c4** an unmappable pair (partial patch, transform neither a translation nor a rotation, unnamed
entity) listed in the notes and left unpaired; **c5** on a rotational sector sample and a translational channel sample the
matched face centres agree after the transform to `1e-12` relative; **c6** every existing Gmsh sample without $Periodic
keeps its `Mesh::content_hash`; **c7** the layout from the Gmsh reference manual, read and located; **c8** every limit
registered; new keys optional, cases keep their bits and case hash, generator meshes identical.

**The corrected form, and what of it is on main.** The brief names two corrections. (i) The tet channel sample in place of
the transfinite hex channel: on main as amendment 1's samples `periodic_channel_tet_v{2.2,4.1}_{ascii,bin}.msh` and its
tests P1b, F1b and H1b; registered here from the start. (ii) Links with an empty node map paired geometrically, as answered
in ADR 0936's question 3 (b): that answer was entered as the separate item F-1060 ("Gmsh periodic links without a node
map paired through the file's matrix", status todo on main); no code on main pairs such a link (`check_and_match`,
`crates/rcfd-io/src/gmsh.rs` lines 929 to 998, pairs only through the node map), and making it would be a library change,
which the brief excludes. So (ii) is not this work's: the hex channel samples are not an input of a check here, ADR
0936's ignored records `p1_translational_channel_all_flavours_known_miss` and
`f1_matched_face_centres_after_the_transform_known_miss` are not run (rule 2), and clause c2 and c5 on "a translational
channel sample" are checked on the tet channel, which is a translational channel sample as the acceptance reads. This
reading is question 1 below.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 0936 in full (the acceptance and clauses c1 to c8, What was
read with the manual's located sections, D1 to D8, the checks, the controls N1 to N6, the mutations M1 to M7, the decision
rule, amendment 1 with P1b, F1b, H1b and question 3, Addendum 1, the answers); the F-1025 and F-1060 entries of
`docs/roadmap.json` (by a script); the test file on main `crates/rcfd-io/tests/gmsh_periodic_f1025.rs` in full (333 lines)
and its committed patch `gmsh_periodic_f1025.mutation.patch` (M1; `git apply --check` passes on 4633a035);
`crates/rcfd-io/src/gmsh.rs` lines 376 to 442 (`read_periodic`, `read_periodic_v2`), 575 to 593 (`group_names`), 676 to
998 (`recover_transform`, `entity_patch`, `make_pairs`, `check_and_match`) and 1300 to 1513 (the unit tests T1, FX, N1 to
N6 and their fixture helpers); `git diff 74d8a343 4633a035` of `gmsh.rs` and `lib.rs` (since F-1025's merge only F-1039
made items `pub(crate)` and split `read_bytes_with_report` into `parse` and `assemble_tagged`; no line of the periodic code
changed); `crates/rcfd-mesh/src/mesh.rs` lines 710 to 724 (`set_periodic_rotation`: the first patch gets the rotation, the
second its inverse); [ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the form;
`scripts/process_report.py` lines 487 to 570 (`checks_table`, `sec_r`); `scripts/fmt_check.py` (head); the list of
proposal files and `0936-F-1025.json`.

**c7, the layout.** ADR 0936 read and located the Gmsh reference manual's file-format chapter: chapter 10, section 10.1
"MSH file format" (the 4.1 layout of `$Periodic` and its binary rule, and the 4.0 to 4.1 change that always gives
`numAffine`), section 10.3.1 "MSH file format version 2 (Legacy)" (the 2.x layout with the optional `Affine` line), and
the matrix's direction (16 values by row, master point to slave point) from chapter 6, the API entry
`gmsh/model/mesh/setPeriodic` of chapter 7 and tutorial t18. That located reading is the source of the layout here; it is
not fetched again. The reader on main implements it unchanged since ADR 0936 (above), and FX and the samples read in all
four flavours check it in code.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0936's measured
number).

## Design

No design of its own. The design is ADR 0936 D1 to D8 (reading, names, grouping, the transform, the node-map check, the
coverage, the notes and report, the samples); the code is the library on main and the test files on main, none changed.

**One new test, because a clause has no test on main.** Clause c5 on the rotational sector sample was checked by ADR
0936's F1, whose test `f1_matched_face_centres_after_the_transform_known_miss` (line 136) is now an ignored record because
of its channel rows; P2 checks the sector's angle, axis and origin but no face centre. So c5 on the sector has no test on
main that runs. A new test file `crates/rcfd-io/tests/gmsh_periodic_f1025_unamended.rs` (header ADR 1006, F-1025) holds
`f1s_matched_face_centres_sector`: F1's body restricted to the sector, unchanged otherwise. For each of the four sector
files it reads the mesh and the report, takes the report's first pair, and records two rows: every face matched (the
number of matched face pairs equals the size of the master and of the slave patch) and
`max norm(T(c_master) - c_slave) / L_ref` over the matched pairs, `T` the mesh's stored rotation of the master patch
(`apply_point`), `c` the mesh's face centres, `L_ref` the diagonal of the bounding box; a file with no pair records
"a pair to check" as missed. The rows print `met` or `MISSED` before the test's one assertion, as the file on main does.
Its helpers (`data`, `read`, `l_ref`, `Rows`) are copies of the file on main's, since an integration test file cannot
import another.

### The tests of the run

From `gmsh_periodic_f1025.rs` (the two ignored records are not run): P2 `p2_rotational_sector_all_flavours` (line 101),
H1 `h1_pairing_changes_no_content_hash` (line 181), DH `dh_existing_samples_keep_their_hashes` (line 204), P1b
`p1b_translational_tet_channel_all_flavours` (line 255), F1b `f1b_matched_face_centres_tet_channel` (line 285), H1b
`h1b_tet_channel_pairing_changes_no_content_hash` (line 315); from the new file, F1s `f1s_matched_face_centres_sector`;
from the unit tests of `crates/rcfd-io/src/gmsh.rs`: T1 `t1_affine_recovery_closed_form` (line 1379), FX
`fx_fixture_periodic_all_flavours` (line 1426), N1 to N6 (lines 1452, 1459, 1467, 1481, 1490, 1504, each through
`assert_unpaired`, lines 1365 to 1376).

## Checks

The registered run is, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-io --release --test gmsh_periodic_f1025 --test gmsh_periodic_f1025_unamended -- --test-threads=1 --nocapture` (P2, H1, DH, P1b, F1b, H1b, F1s),
2. `cargo test -p rcfd-io --release --lib -- --test-threads=1 --nocapture` (T1, FX, N1 to N6, and the other unit tests: DE),
3. `cargo test -p rcfd-io --release --test gmsh_samples --test interchange --test w27c_registry` and
   `cargo test -p rcfd-workspace --release --test mesh_f272` (DE),
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B1),
5. `git diff --stat 4633a035 HEAD -- crates` (B3).

Every limit is ADR 0936's (with amendment 1's rows P1b, F1b, H1b), unchanged. Estimates are ADR 0936's measured numbers of
its registered runs (the largest over the flavours); margins are limit over estimate. The line is that of the test
function.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P2 | c1, c2, c3 | sector, all four flavours: exactly one pair, `side_a` and `side_b` both `Cyclic` and each the other's `periodic_with`, `side_a` has a rotation; `abs(angle - pi/6)`; `1 - a . e_z`; the distance of the recovered origin from the line through `(0.3, -0.2, 0)` along `e_z` over `L_ref` (`p2_rotational_sector_all_flavours`, line 101) | pair made 4 of 4; each `<= 1e-12` | the acceptance of F-1025 (c1, c2); tolerance table, row "Same discrete problem by two routes" (`1e-12` where only rounding separates), as ADR 0936 P2 | 4 of 4; `2.22e-16`; `0`; `3.42e-17` | 1; 4.5e3; unbounded; 2.9e4 | code verification |
| F1s | c5 | sector, all four flavours: every face matched, and over the matched face pairs `max norm(T(c_master) - c_slave) / L_ref` with `T` the master patch's stored rotation (`f1s_matched_face_centres_sector`, new file) | every face matched 4 of 4; `<= 1e-12` 4 of 4 | the acceptance of F-1025 (c5), as ADR 0936 F1 | 90 faces each; `4.15e-16` | 1; 2.4e3 | code verification |
| P1b | c1, c2 | tet channel, all four flavours: exactly one pair `right` from `left`, both `Cyclic`, each the other's `periodic_with`, no rotation on either; the report's offset against `(2, 0, 0)`, max abs difference over `L_ref` (`p1b_translational_tet_channel_all_flavours`, line 255) | pair made 4 of 4; `<= 1e-12` | the acceptance of F-1025 (c1, c2); tolerance table, row "Same discrete problem by two routes", as ADR 0936 P1 and amendment 1 P1b | 4 of 4; `0` | 1; unbounded | code verification |
| F1b | c5 | tet channel, all four flavours: every face matched, and `max norm(c_master + d - c_slave) / L_ref` over the matched pairs, `d` the report's offset (`f1b_matched_face_centres_tet_channel`, line 285) | `<= 1e-12`, 4 of 4 | the acceptance of F-1025 (c5), as ADR 0936 amendment 1 F1b | 66 faces each; `4.53e-17` | 1; 2.2e4 | code verification |
| T1 | c3 | the recovery of D4 on matrices built by `PeriodicRotation::matrix` with `t = (I - L) o`: 30, 90, 179 and 180 degrees, three axes, and a pure translation; worst of angle error, `1 - a . a_true` and the origin error (`t1_affine_recovery_closed_form`, gmsh.rs line 1379) | `<= 1e-12` | tolerance table, rows "Agreement with a closed form" and "Same discrete problem by two routes", the tighter, as ADR 0936 T1 | `6.43e-16` | 1.6e3 | code verification |
| FX | c1, c7 | the two-hexahedron fixture with `$Periodic` (inlet master, outlet slave, translation `(2, 0, 0)`) in the layouts of manual sections 10.1 and 10.3.1, five flavours (2.2 ASCII, 2.2 binary little- and big-endian, 4.1 ASCII, 4.1 binary): one pair made and the content hash equal to the fixture without the section (`fx_fixture_periodic_all_flavours`, gmsh.rs line 1426) | 5 of 5 | the acceptance of F-1025 (c1), as ADR 0936 FX | 5 of 5 | 1 | code verification |
| N1 | c4 | fixture, the node map lacking two slave nodes' pairs: no pair, no `Cyclic` patch, a note containing "partial", content hash equal (`n1_partial_patch_noted`, gmsh.rs line 1452) | as stated | the acceptance (c4, "a partial patch"), as ADR 0936 N1 | as stated | 1 | code verification |
| N2 | c4 | fixture, a shear entry `L12 = 0.5`: the same with "neither a translation nor a rotation" (`n2_shear_noted`, line 1459) | as stated | the acceptance (c4), as ADR 0936 N2 | as stated | 1 | code verification |
| N3 | c4 | fixture, the inlet entity without a physical group: the same with "no physical group" (`n3_unnamed_entity_noted`, line 1467) | as stated | the acceptance (c4, "an unnamed entity"), as ADR 0936 N3 | as stated | 1 | code verification |
| N4 | c3, c4 | fixture, the matrix a translation by `(3, 0, 0)` against a node map of the faces at x = 0 and x = 2: the same with "node map disagrees" (`n4_node_map_disagrees_noted`, line 1481) | as stated | the acceptance (c3, "checked against the node map"), as ADR 0936 N4 | as stated | 1 | code verification |
| N5 | c2, c4 | fixture, master and slave in one physical group: the same with "same patch" (`n5_both_sides_in_one_patch_noted`, line 1490) | as stated | the acceptance (c2, "two named patches"), as ADR 0936 N5 | as stated | 1 | code verification |
| N6 | c4 | fixture, a 4.1 binary `$Periodic` cut inside a link: the mesh reads, the same with "$Periodic section not read" (`n6_unreadable_section_noted`, line 1504) | as stated | the acceptance (c4, "never dropped silently"); rule 3, as ADR 0936 N6 | as stated | 1 | code verification |
| H1 | c6, c8 | each of the eight hex channel and sector samples read with its `$Periodic` section cut out of the bytes: no notes and the same `content_hash` as with the section (`h1_pairing_changes_no_content_hash`, line 181) | equal, 8 of 8 | tolerance table, row "Bit-identity of default output", as ADR 0936 H1 | equal | 1 | unchanged default output |
| H1b | c6, c8 | the same on the four tet channel samples (`h1b_tet_channel_pairing_changes_no_content_hash`, line 315) | equal, 4 of 4 | as H1, ADR 0936 amendment 1 H1b | equal | 1 | unchanged default output |
| DH | c6, c8 | the twelve samples `{hex,prism,tet}_v{2.2,4.1}_{ascii,bin}.msh` read through `read_msh_with_notes`: `content_hash`, FNV-64 of the `Debug` text of `patches()` and the number of notes against the values recorded in ADR 0936 on the library at e2943556 (`dh_existing_samples_keep_their_hashes`, line 204) | equal, 12 of 12; notes 0 | the acceptance (c6); tolerance table, row "Bit-identity of default output", as ADR 0936 DH | equal | 1 | unchanged default output |
| DE | c6, c8 | the existing tests unedited and passing: `rcfd-io` `--lib` (all its unit tests), `gmsh_samples`, `interchange`, `w27c_registry`; `rcfd-workspace` `mesh_f272` | 0 failed | rule 3, as ADR 0936 DE | 0 failed | 1 | unchanged default output |
| B1 | c8 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the acceptance (generator meshes identical), as ADR 0936 B1 | pass | 1 | unchanged default output |
| B3 | c8 | `git diff --stat 4633a035 HEAD -- crates` lists only the new test file `crates/rcfd-io/tests/gmsh_periodic_f1025_unamended.rs` | as stated | rule 3; the brief (no library or existing-test change) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. The wide margins are those of checks
where only rounding separates two routes; the limits are the acceptance's and the tolerance table's, not chosen from the
estimate.

Beside these, by rule 7: before the registered run, `python scripts/fmt_check.py rcfd-io` and
`cargo clippy -p rcfd-io --release --all-targets -- -D warnings` (the crate that gets the new test file; no source of it
changes); after it, `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`),
`python scripts/roadmap_proposals.py check --start 1144 docs/roadmap/proposals/1006-F-1025.json` and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again. No golden, case
hash table or `baseline_hashes.rs` is touched; no shared solver file changes.

## Negative controls and planned mutations (rule 16)

N1 to N6 are the negative controls (in the table above). The mutations are ADR 0936's seven, written now against
`crates/rcfd-io/src/gmsh.rs` on main (line numbers of 4633a035), each with its reach (which inputs its changed line can
affect) and the registered rows that must catch it:

| Id | Mutation (site) | Reach | Must be caught by (at least one) |
|---|---|---|---|
| M1 (committed) | the origin of D4 with `a x t` negated: line 740 `cot` replaced by `-cot` | rotations only: the recovered origin of every rotation; translations untouched | P2, T1, F1s |
| M2 | the rotation made from the slave: line 895 `set_periodic_rotation(&p.master, &p.slave, ...)` with the two names swapped | rotational pairs only: `side_a` gets the inverse rotation | P2, F1s |
| M3 | D5's node-map check always passes: line 957 `if worst > EPS * input.l_ref` replaced by `if false` | every link whose node map disagrees with its matrix; positives untouched | N4 |
| M4 | D6's coverage check always passes: line 989 `if faces.len() != ps.size or ps.size != pm.size` replaced by `if false` | every link whose node map covers part of a patch; positives untouched | N1 |
| M5 | D2's "no physical group" refusal removed: line 778 the arm `0 => Err(...)` replaced by `0 => Ok(format!("entity_2_{tag}"))`, the fallback patch name of `group_names` | links of unnamed entities only | N3 |
| M6 | the 2.x reader ignores the `Affine` values: line 424 the `affine.push(...)` replaced by a parse of the value whose result is dropped (`line_rest` still consumed) | every 2.x file with a `$Periodic` section | P2, P1b, F1b, F1s, FX (2.2 flavours) |
| M7 | 4.1 binary `numAffine` read as a 4-byte `int`: line 388 `r.size()?` replaced by `r.int()? as usize` | 4.1 binary files only (in ASCII both read one token) | P2, P1b, F1b, F1s, FX (4.1 binary) |

(In M4 the condition is the code's `faces.len() != ps.size || ps.size != pm.size`, written above with "or" so that this
table's cells carry no bar.)

M1 is already committed (rule 16) as `crates/rcfd-io/tests/gmsh_periodic_f1025.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-io --release --test gmsh_periodic_f1025 -- p2_rotational_sector_all_flavours`
(amendment 1 of ADR 0936); it applies to 4633a035. No second patch is committed: the brief asks for one only if none is
committed yet, and the committed patch is not edited (rule 2).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the new
test's commit) in the scratch folder, made a git repository of its own so that `git diff --stat` shows one file changed
before each run and none after the restore; each is built in the copy's `target/mutation`. For each, steps 1 and 2 of the
run (`gmsh_periodic_f1025`, `gmsh_periodic_f1025_unamended`, `--lib`) are run once with `--no-fail-fast -- --test-threads=1
--nocapture`, and the rows that print `MISSED` and the tests that fail are recorded. M1 is applied by `git apply` of the
committed patch, and its first line's command is run there as well. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 1; 125000

(Expected done: the library and the test files on main are those of ADR 0936's runs, in which P2, the sector rows of F1,
T1, FX, N1 to N6, H1, DH, DE, B1, P1b, F1b and H1b met their limits; no amendment is expected. No further registration.
No heavy run: release tests of a reader on files of a few hundred faces; the mutation builds rebuild `rcfd-io` in one copy.
One question for the maintainer, the scope question below. Bytes to read: the brief's 51852 plus the test file (about
12000), the sites of `gmsh.rs` (about 30000), ADR 0874 and the process report's lint.)

## Decision rule

- **done** for F-1025: every clause (c1 to c8: every row P2, F1s, P1b, F1b, T1, FX, N1 to N6, H1, H1b, DH, DE, B1, B3)
  holds in its registered run, with no amendment of this registration; the defaults are bit-identical (H1, H1b, DH, DE,
  B1, B3); and each of M1 to M7 is caught by at least one of the rows it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only after
  an amendment, a row not run, or a mutation not caught by a row it must be caught by. A mutation that does not compile is
  not a run and is reported as such; it makes the item partial.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0936 lists under "Not covered": a solver run on an imported periodic mesh (F-1029, `mesh.periodic_pairs`);
  periodic links between curves or points; a physical group holding both sides of a link (noted, N5; its split belongs
  with F-1027); `$Periodic` of format 4.0; the OpenFOAM writer's storing of a rotation.
- Links with an empty node map paired geometrically through the matrix (ADR 0936 question 3 (b)): item F-1060, todo, a
  library change (question 1 below). The hex channel samples stay the inputs of ADR 0936's ignored records, which are not
  run.

## Open questions for the maintainer

1. **The brief's "links with an empty node map paired geometrically" in the corrected form.** ADR 0936's question 3 (b)
   was answered by entering F-1060, not by code; no pairing of an empty node map is on main, and the brief excludes a
   library change. (a) Read the correction as F-1060's: F-1025 is decided on the tet channel as its acceptance's
   "translational channel sample", and the hex channel's geometric pairing is checked by F-1060 (recommended; registered
   so here). (b) Hold F-1025 partial until F-1060 is done and its hex channel rows pass. (b) would make F-1025 depend on
   an item that depends on it. This is a question of the item's scope, so it is listed and not taken (rule 6). The
   brief's own terms (no library change) leave only the reading of (a) for this run, so the checks above are those of
   (a); under (b) the lead would read this run's result as partial whatever it gives.

## Addendum 1: results (2026-12-05)

Commits: the registration 30a973b0 (alone); the new test file F1s, 15ba2195; this addendum with the proposal file. No
library file, existing test, sample, golden or committed patch changed, and nothing was amended. Before the run:
`python scripts/fmt_check.py rcfd-io` (27 target files in 1 batch, exit 0) and
`cargo clippy -p rcfd-io --release --all-targets -- -D warnings` (clean). The registered run, made once at 15ba2195 in the
worktree (logs `run1.log`, `run2.log`, `run3a.log`, `run3b.log`, `run4.log` in the scratch folder): step 1
`gmsh_periodic_f1025` 6 passed, 2 ignored (ADR 0936's records, not run), `gmsh_periodic_f1025_unamended` 1 passed; step 2
`rcfd-io --lib` 38 passed; step 3 `gmsh_samples` 1, `interchange` 17, `w27c_registry` 4, `mesh_f272` 7 passed; step 4
`baseline_hashes` 3 passed, 1 ignored (its own, unchanged); 0 failed anywhere.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| P2 | pair made 4 of 4; each `<= 1e-12` | 4 of 4 (90 faces each); `abs(angle - pi/6)` `2.22e-16` in each flavour; `1 - a . e_z` `0`; origin off the axis `3.06e-17` (2.2 ASCII, 2.2 binary, 4.1 ASCII), `3.42e-17` (4.1 binary) | yes |
| F1s | every face matched 4 of 4; `<= 1e-12` 4 of 4 | 90 of 90 faces in each; `4.15e-16`, `3.92e-16`, `4.15e-16`, `3.52e-16` | yes |
| P1b | pair made 4 of 4; `<= 1e-12` | 4 of 4 (66 faces each); offset error `0` | yes |
| F1b | `<= 1e-12`, 4 of 4 | 66 of 66 faces in each; `4.53e-17` in each flavour | yes |
| T1 | `<= 1e-12` | worst `6.43e-16` | yes |
| FX | 5 of 5 | 5 of 5 | yes |
| N1 to N6 | as stated | each: no pair, no cyclic patch, content hash equal, with the notes "a partial patch: the node map carries 0 of the 1 faces", "neither a translation nor a rotation", "entity 2 1 has no physical group (an unnamed entity)", "the node map disagrees with the transform (worst distance 1.000e0 at node 3)", "both sides are in the same patch", "$Periodic section not read: ... unexpected end of binary data" | yes |
| H1 | equal, 8 of 8 | 8 of 8 (channel `252287c64c01ccef`; sector `e5a4dd6954f786cc` ASCII, `06746082b4e7bcbb` binary), no notes without the section | yes |
| H1b | equal, 4 of 4 | 4 of 4 (`b737425e7712e02e` ASCII, `50d965cc0eceaa4c` binary), no notes | yes |
| DH | equal, 12 of 12; notes 0 | 12 of 12 equal to ADR 0936's recorded hashes, 0 notes each | yes |
| DE | 0 failed | 0 failed (counts above) | yes |
| B1 | pass | 3 passed, 0 failed | yes |
| B3 | as stated | `git diff --stat 4633a035 HEAD -- crates`: `crates/rcfd-io/tests/gmsh_periodic_f1025_unamended.rs` only, 86 insertions | yes |

Every number equals ADR 0936's Addendum 1 to its printed digits.

**Mutations** (one `git archive` copy of 15ba2195 made a git repository of its own, `mutate.py`, target `target/mutation`
in the copy; `git diff --stat` showed one file and one line before each mutant and none after the restore; each mutant
compiled; logs `mut_M*.log`):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| M1 (committed patch, `git apply`) | P2, T1, F1s | P2 (no pair in any flavour), F1s (no pair to check), T1 (worst `0.830`); the patch's own first-line command failed (exit 101) | yes |
| M2 | P2, F1s | P2 (`abs(angle - pi/6)` `1.047` in each flavour), F1s (`1.081` in each) | yes |
| M3 | N4 | N4 | yes |
| M4 | N1 | N1 | yes |
| M5 | N3 | N3 | yes |
| M6 | P2, P1b, F1b, F1s, FX | P2, P1b, F1b, F1s (the 2.2 flavours), FX (2 of 5); also N1 | yes |
| M7 | P2, P1b, F1b, F1s, FX | P2, P1b, F1b, F1s (4.1 binary), FX (4 of 5); also N4 | yes |

Seven of seven caught by a registered catcher. All 189 committed `crates/*/tests/*.mutation.patch` files apply to
15ba2195 (`git apply --check`).

**Deviations.** The mutation script's first pass ran M1 and stopped at M2 to M7 before changing the source (Python 3.9's
`Path.write_text` has no `newline` argument); the copy was clean, nothing of M2 to M7 had been built or run, and after the
one-line fix of the script each of M2 to M7 was run once. In F1s a master patch without a stored rotation is recorded as a
missed row where ADR 0936's F1 would panic; no limit differs and no file reached that branch. No limit changed, no test
was edited, ignored or run again, and no registered run was repeated. `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check --start 1144 docs/roadmap/proposals/1006-F-1025.json` and
`python scripts/process_report.py --check` are run after this addendum is committed; their results are in the report to
the lead.

**Not run.** ADR 0936's ignored records `p1_translational_channel_all_flavours_known_miss` and
`f1_matched_face_centres_after_the_transform_known_miss` (rule 2, as registered); the geometric pairing of empty node maps
(F-1060, not on main).

Size (actual): done; 0; 0; 1; 125000

**Decision by the registered rule: done.** Every row P2, F1s, P1b, F1b, T1, FX, N1 to N6, H1, H1b, DH, DE, B1 and B3
holds in its one registered run with no amendment of this registration; the defaults are bit-identical (H1, H1b, DH, DE,
B1, B3); and each of M1 to M7 is caught by a row it had to be caught by. F-1025's acceptance is met clause by clause:
$Periodic of 2.2 and 4.1, ASCII and binary, read (FX 5 of 5, both samples in four flavours); the rotation's angle within
`2.22e-16` and origin within `3.42e-17` of `L_ref`; matched face centres after the transform within `4.15e-16` of `L_ref`
on the sector and `4.53e-17` on the tet channel (limit `1e-12`); unmappable links noted (N1 to N6); the twelve existing
samples keep their hashes. This decision holds under question 1's option (a); under (b) the lead would keep F-1025
partial until F-1060.

### Open questions for the maintainer

1. Question 1 above stays open (scope): recommended (a), the brief's "links with an empty node map paired geometrically"
   is F-1060's, and F-1025 is decided on the tet channel as its translational channel sample.

### For the lead: roadmap entries

> Status of F-1025: done.

> ADR 1006, 2026-12-05, done: ADR 0936's checks run again on main as registered, with the tet channel and a sector-only face-centre check (F1s, new test file) from the start, no amendment and no library or existing-test change; sector angle 2.2e-16, matched face centres 4.2e-16 of L_ref (sector) and 4.5e-17 (tet channel), limit 1e-12; six negative controls noted; defaults bit-identical (12 of 12 hashes, baseline_hashes pass); 7 of 7 mutations caught.
