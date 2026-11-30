# ADR 0945: F-1023 registration: ADR 0938's checks of inspect_mesh run again on main in their corrected form, with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-1023 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0938's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1023-inspect-mesh-unamended.md` ([the brief](briefs/f1023-inspect-mesh-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1023-inspect-mesh-unamended`,
at the brief's commit 5b96221e, which holds `inspect_mesh` (merge 014343ee) and the lead's additive golden edit 1f528915.
Scratch folder `E:/projects/cfd/w49i-work/f1023-inspect-mesh-unamended-scratch`. This is a further registration of
roadmap item F-1023 under rule 13; its parent is
[ADR 0938](0938-f1023-registration-inspect-mesh-region-inventory.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-1023 (read from `docs/roadmap.json` by a script), unchanged:

> A read tool inspect_mesh in project mode takes a case or a meshes/ path and returns, paged under the 36 000-byte budget, every cell zone, patch, face zone and node set with kind, name, integer tag where the format has one, dimension, counts, area or volume, centroid, bounding box, the normal of a planar patch, radial extent and the surface-of-revolution measure about a given axis and origin (the measure of the MRF check of crates/rcfd-api/src/sources.rs, exposed as a query), and adjacency (the zones a patch bounds, zone-to-zone interfaces); suggested roles each carry their evidence and are never applied; on the meshes of the evaluation set the counts, areas and volumes equal the mesh's own sums to 1e-12 relative and the suggestions' score is recorded; nothing is written to the project. The tools-list golden gains only this entry; that golden edit is additive and needs the maintainer's approval. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Its gap: "The inventory's checks hold, but C5 held only after amendment 1 and C11 (the tool list less inspect_mesh
against the golden) missed by defects of its comparison, so MU8 was caught only by the nothing-written check; the
additive golden edit (the inspect_mesh entry, ADDED and the count literals, docs counts 40 and 61) waits for the
maintainer; node sets are listed as none because Mesh carries none."

The lead's decision of 2026-11-30 (in the brief): ADR 0938's checks are run again on main, registered from the start in
their corrected form (C5 and C9 as ADR 0938's amendment 1 ran them, C11 against the golden that now holds
`inspect_mesh`), the others and the mutations MU1 to MU8 as ADR 0938 registered them, limits unchanged; no code change and
no amendment, as ADRs [0855](0855-f683-registration-adr-0611-checks-run-unamended.md),
[0856](0856-f633-registration-adr-0567-checks-run-unamended.md) and
[0874](0874-f528-registration-adr-0543-checks-run-unamended.md) did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). ADR 0938's clauses a1 to a10 are kept as it
states them. Scope that ADR 0938 names as not covered (node sets, tags of OpenFOAM and generator meshes, the import
sidecar, applying a suggestion, a recorded client session) is not this work's.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0938 in full (the acceptance, clauses a1 to a10, D1 to
D8, the checks C1 to C12 and B1 to B4, MU1 to MU8, the decision rule, amendment 1, Addendum 1 and the lead's answers); the
test file on main `crates/rcfd-mcp/tests/inspect_mesh_f1023.rs` (899 lines: its helpers, the bodies' signatures, and the
tests from line 620 to the end in full); the committed patch `crates/rcfd-mcp/tests/inspect_mesh_f1023.mutation.patch`
(MU1; `git apply --check` on 5b96221e: applies); the head of `crates/rcfd-mcp/tests/common/mod.rs` and its `project`,
`server`, `rpc_call` and `binaries`; `crates/rcfd-mcp/tests/project_list_f270.rs` lines 1 to 200 and 370 to 400 (its
`HIDDEN`, `ADDED` with `inspect_mesh`, and how its test `a2_...` compares the binary's list with the golden); the project
golden `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` by a script (77 entries, `export_view` at index 56,
`inspect_mesh` at 65, the 20 names of `ADDED` from index 57); the default golden by a script (37 entries); the line of
`rcfd_mcp::SESSION_ONLY` (16 names); the line of `page_cuts_to_the_budget` in `crates/rcfd-workspace/src/inventory.rs`
(878); the mutation script of ADR 0938 in its scratch folder (`f1023-inspect-mesh-tool-scratch/scripts/mutants.py`), whose
seven text replacements are taken below unchanged and each of whose old texts occurs once on 5b96221e (checked by a
script); `git log` of the inventory, the tool file and the test file (last change 5ef5b453, ADR 0938's own); the sibling
registration [ADR 0939](0939-f1022-registration-adr-0935-checks-run-unamended.md) for the form; the rows "Bit-identity of
default output" and "Same discrete problem by two routes" of [the tolerance table](../process/tolerances.md); the roadmap
entry of F-1023 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0938's measured
number) and the count 77 - 16 = 61 of the golden's names that project mode lists. No published source is used: the
inventory is ADR 0938's, defined from first principles there.

## Design

No design of its own. The design is ADR 0938 D1 to D8; the library code and the tool are those on main, none changed.

C1 to C4, C6 to C8, C10 and C12 have tests on main that are run as registered. C5 and C9 have the corrected tests of ADR
0938's amendment 1 on main, registered here from the start: `c5_revolution_measure_is_the_mrf_check_measure_corrected`
(line 669; the reference geometry built from the mesh with every `Cyclic` patch made `Generic`, so the reference
`FvGeometry` accepts `rotor_sector`) and `c8_nothing_written_corrected` (line 713, calling the corrected C5 body).

C11 has no test on main that compares with the golden as it now is: both C11 tests of ADR 0938 are ignored records and
take `inspect_mesh` off the live list before comparing, while the golden now holds it. So one new test is written, after
this registration and before any run, in the new file `crates/rcfd-mcp/tests/inspect_mesh_list_f1023.rs` (header `ADR
0945`, `F-1023`): `c11_tool_list_gains_only_inspect_mesh_against_the_golden`, on an in-process server of a fresh project
(`common::project`, `common::server`, `Policy::default()`), as ADR 0938's T10. It prints each part with `met` or `MISSED`
and asserts once at the end:

- C11a: `inspect_mesh` is listed exactly once, right after `list_meshes`, with `_meta.rcfd/access` `read` and
  `annotations.readOnlyHint` true (ADR 0938's place and class, unchanged);
- C11b: the live `inspect_mesh` entry equals the golden's `inspect_mesh` entry byte for byte (`serde_json` text);
- C11c: the live list's names, as a set and in number, equal the golden's names less the 16 of `rcfd_mcp::SESSION_ONLY`
  (amendment 1's correction: project mode hides them), 61 and 61; and each live entry whose name is in the golden's part
  after `export_view` (the 20 of `ADDED`, `inspect_mesh` among them) equals the golden's entry byte for byte. The
  golden's other 41 entries are the list of 7c960bb; the live differences there are the changes registered by earlier
  ADRs that `project_list_f270`'s `a2_...` takes off one by one (amendment 1's finding in R1c), so C11c holds them to that
  test, run in R3 under B4, which must pass for C11;
- C11d: the list without a project, less `create_project` (ADR 0731 P3, amendment 1's correction), equals
  `golden/tools_list_default.json` byte for byte.

The comparison is with the golden of 5b96221e. F-1027's `define_region` is not on main at that commit; if it were, it
would be named as the only other difference, as the brief says. The new test is the only file added beside this ADR and
the proposal file.

ADR 0938's ignored records (`c5_..._known_miss`, `c8_nothing_written_known_miss`, `c10_..._known_miss` and
`c10_..._corrected_known_miss`) are held by rule 2 and not run.

The committed mutation of rule 16 is ADR 0938's `inspect_mesh_f1023.mutation.patch` (MU1), which applies to 5b96221e and
whose `# expect-fail:` command names `c3_counts_areas_volumes_equal_the_mesh_sums`, a test that exists and runs; it is
reused and no new patch is committed.

### The tests of the run

- T1 `c1_every_region_listed_through_pages` (line 637, body `body_c1` line 170): C1.
- T2 `c2_fields_and_tags` (line 643, body line 226): C2.
- T3 `c3_counts_areas_volumes_equal_the_mesh_sums` (line 649, body line 336): C3.
- T4 `c4_planar_normals_and_radial_extent` (line 655, body line 420): C4.
- T5c `c5_revolution_measure_is_the_mrf_check_measure_corrected` (line 669, body `body_c5_with` line 491): C5, C6.
- T6 `c6_adjacency` (line 675, body line 549): C7.
- T7 `c7_suggestions_have_evidence_and_are_scored` (line 681, body line 581): C8.
- T8c `c8_nothing_written_corrected` (line 713, body `c8_body` line 717): C9.
- T9 `c9_refusals` (line 763): C10.
- T10r `c11_tool_list_gains_only_inspect_mesh_against_the_golden` (new file): C11.
- U1 `page_cuts_to_the_budget` (`crates/rcfd-workspace/src/inventory.rs` line 878): C12.

## Checks

The registered runs, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after `cargo build --release -p rcfd-cli -p rcfd-runner` (the binaries next to `rcfd-mcp` that
`mesh_setup_f272`'s `c8c` and `project_runs_w48f`'s `f3_f11` need, which ADR 0938's run lacked), after
`python scripts/fmt_check.py rcfd-mcp` and `cargo clippy -p rcfd-workspace -p rcfd-mcp --release --all-targets -- -D
warnings` (the crate of the new test, and the crate of the inventory, which is not changed):

- R1: `cargo test -p rcfd-mcp --release --test inspect_mesh_f1023 --test inspect_mesh_list_f1023 -- --test-threads=1
  --nocapture` (T1 to T10r; the ignored records are not run).
- R2: `cargo test -p rcfd-workspace --release --lib` (U1 and the existing unit tests); `cargo test -p rcfd-mcp --release
  --lib`; `cargo test -p rcfd-mcp --release --test mesh_setup_f272 --test default_f1 --test doc_counts_f1021`;
  `cargo test -p rcfd-api --release --test baseline_hashes`.
- R3: `cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test golden_every_tool_f1001 --test
  tool_list_f275 --test project_w48f --test project_runs_w48f --test tool_list_adr0730` (B4, and the `project_list_f270`
  part of C11c).

Every limit is ADR 0938's, unchanged (C5 and C9 in the form of its amendment 1; C11 against the golden that holds
`inspect_mesh`). Estimates are ADR 0938's measured numbers of its final runs (R1c for C5, C6, C9); margins are limit over
estimate where both are numbers, else 1.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1, a2 | T1: four eval meshes by `path` and `cases/cavity.toml` by `case`, all pages at `limit` 3 joined: names by entity equal the mesh's patches, cell zones and face zones exactly, in order, none twice; no node sets and `node_sets_note` says so; each page at most 36 000 bytes; `next_offset` null on the last page only | 0 differences; 36 000 bytes | the acceptance (a1, a2) | 0; 3 144 bytes | 1; 11 | code verification |
| C2 | a3 | T2: every region has every field of D1; `cad_export` tags from `entity_<dim>_<tag>`, `elementary`; `solid_blade` `blade` 1, `root` 2, `wetted` 3, `physical`; OpenFOAM and generator tags null | as stated | the acceptance (a3) | as stated | 1 | code verification |
| C3 | a7 | T3: on the four eval meshes and the cavity every region's counts equal the mesh's exactly; `area`, `volume` within `1e-12` relative of the test's sum; centroid within `1e-12 L`; bbox equal; patch faces sum to `boundary_faces` | exact; `1e-12` relative | the acceptance (a7); tolerance table, "Same discrete problem by two routes" | 0; centroid `1.3e-16 L` | about 7 700 | code verification |
| C4 | a3 | T4: `rotor_stator_360` `inlet`, `outlet` normals within `1e-12` of `-z`, `+z` (or the reverse); radii `hub` 0.05, `casing` 0.15, both interfaces 0.10, each within `1e-12` relative; `rotor_sector` `blade` normal null (negative control) | `1e-12` | tolerance table, "Same discrete problem by two routes" | `3e-16` | about 3 300 | code verification |
| C5 | a4 | T5c (amendment 1's form): every cell zone of `rotor_sector` and `rotor_stator_360` about `+z` through the origin, and `rotor_stator_360` with origin `[0.01, 0, 0]`: the zone's `revolution` equals `MrfZone { omega: 3.0, cyclic_seams: false }.worst_non_axisymmetry` on `FvGeometry::new` of the mesh with its `Cyclic` patches made `Generic` | absolute difference `<= 1e-12` | the acceptance (a4); tolerance table, "Same discrete problem by two routes" | `1.1e-16` | about 9 000 | code verification |
| C6 | a4 | T5c: `rotor_stator_360` about `+z`: `revolution` of `hub`, `casing`, the two interfaces, `inlet`, `outlet` and both zones at most `1e-12`; negative controls: `hub` about `+x` above `1e-3`; `rotor_sector` `blade` about `+z` above `1e-3` | `1e-12`; `> 1e-3` | ADR 0938 arithmetic (ii); tolerance table, "Same discrete problem by two routes" | `6.9e-16`; 0.605 and 0.967 | about 1 400; about 600 | code verification |
| C7 | a5 | T6: `rotor_stator_360` `rotor_interface` bounds `rotor` only, `stator_interface` `stator` only, `inlet` both, `interfaces` empty; the 12 x 12 two-zone cavity: one interface `left`-`right` of 12 faces, area within `1e-12` relative of the test's sum | exact; `1e-12` relative | the acceptance (a5); ADR 0938 arithmetic (iii); tolerance table, "Same discrete problem by two routes" | as stated; 0 | 1 | code verification |
| C8 | a6, a7 | T7: every suggestion has a non-empty `evidence` object, `applied` false, `kind` in `KINDS`, `feature` in `FEATURES`; the first suggestion of each region scored by `region_roles::score` against each truth file, printed per mesh and over the four; asserted only that each mesh's counts sum to its truth regions | none (recorded); counts sum | the acceptance (a7: the score is recorded); ADR 0938 D5 | 25 of 29 | none | code verification |
| C9 | a8 | T8c (amendment 1's form): the project tree (every path with its bytes) after the calls of C1 to C8 (C5 corrected) and C1 on a `Policy::read_only()` server equals the tree before; `.rcfd/edits.jsonl` unchanged | equal | the acceptance (a8) | equal (31 paths) | 1 | unchanged default output |
| C10 | a1 | T9 (negative control): neither `case` nor `path`, both, `path` `cases/cavity.toml`, `meshes/none.msh`, `axis` `[0, 0, 0]`, `axis` of two numbers, `limit` 0: refused with -32602, -32602, 1004, 1202, -32602, -32602, -32602 | as stated | ADR 0938 D6 | as stated | 1 | code verification |
| C11 | a9 | T10r, C11a to C11d of the design, and `project_list_f270` passing in R3 | as stated | the acceptance (a9); rule 3; ADR 0938 amendment 1 | as stated | 1 | unchanged default output |
| C12 | a2 | U1: 200 synthetic regions of about 1 000 bytes: every page at most `TEXT_BUDGET`, pages joined give the 200 in order, `next_offset` set on every page but the last; `limit` 7 gives pages of 7 | as stated | ADR 0938 D6; the acceptance (a2) | 6 pages | 1 | code verification |
| B1 | a10 | `git diff 5b96221e --stat` lists only this ADR, `docs/roadmap/proposals/0945-F-1023.json` and `crates/rcfd-mcp/tests/inspect_mesh_list_f1023.rs`; no library, golden or existing test | as stated | the brief (owned files); rule 3 | as stated | 1 | unchanged default output |
| B2 | a10 | R2: `baseline_hashes` passes | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B3 | a10 | R2: `rcfd-workspace --lib`, `rcfd-mcp --lib`, `mesh_setup_f272`, `default_f1`, `doc_counts_f1021` pass, none edited | pass | rule 3; rule 7 | pass | 1 | unchanged default output |
| B4 | a9 | R3: `project_list_f270`, `golden_every_tool_f1001`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `tool_list_adr0730`, run once: each passes or fails only at an assertion of the project list's entries or count naming `inspect_mesh` or a count one above the literal (ADR 0938's limit, unchanged; with the golden edit made, all are expected to pass) | as stated | rule 3 (the additive class); ADR 0938 B4 | all pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`),
`python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`. Each is
made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are in C4 (the blade has no normal), C6 (another axis, the blade) and C10 (refusals). The mutations
are ADR 0938's, of `crates/rcfd-workspace/src/inventory.rs` unless named, with the text replacements of ADR 0938's script
unchanged:

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed, ADR 0938) | a face set's `area` as `abs(sum S_f)` instead of `sum abs(S_f)` | C3 |
| MU2 | the revolution measure divided by `abs(r)` instead of `abs(r_perp)` | C5 |
| MU3 | a cell zone's revolution measure also over faces with both sides in the zone | C5 |
| MU4 | a patch's `bounds` taken from the zone of the cell whose index is the face's index, instead of the face's owner | C7 |
| MU5 | `next_offset` left null when a page is cut by `limit` | C1 or C12 |
| MU6 | suggestions given an empty `evidence` object | C8 |
| MU7 | `normal` given for every face set, planar or not | C4 |
| MU8 | the tool's class `write_files` instead of `read` (in `crates/rcfd-mcp/src/project.rs`) | C11 |

They are applied by a script in the scratch folder, one at a time, to a single `git archive` copy of this branch's head
(after the commit of the new test), made a git repository, by exact text replacement (each old text checked to occur
once), the source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat`
in the copy shows the changed source; a mutant that does not compile is not a run and is reported. MU0, the copy without
a mutation, runs first and must pass. Each mutant runs once
`cargo test --release -p rcfd-mcp --target-dir target/mutation --test inspect_mesh_f1023 --test inspect_mesh_list_f1023
--no-fail-fast -- --test-threads=1`, and MU5 also `cargo test --release -p rcfd-workspace --target-dir target/mutation
--lib inventory`. MU1 is applied by `git apply` of the committed patch and its first line's command is run in the copy,
then the command above. A mutant is caught by a check when a test that carries that check fails; the failing tests are
recorded. The copy is deleted when the runs are done.

## Size

Size (agent): done; 0; 0; 0; 150000

(Expected done: the checks held on ADR 0938's final runs and the golden now holds `inspect_mesh`. No further registration
and no heavy run. No question for the maintainer expected. Bytes read: about 150000.)

## Decision rule

- **done** for F-1023: every clause holds in its registered run with no amendment of this registration (C1 to C7 and C9
  to C12 met, C8 recorded); the defaults are bit-identical (B1 to B3, and B4 as stated); and each of MU1 to MU8 is caught
  by the check it must be caught by.
- **partial**: otherwise, with the tests built and the defaults bit-identical: a check missed (recorded as a miss with its
  number and cause, held by rule 2 after an amendment), a check met only after an amendment, a check not run or not
  decided, or a mutation not caught by its check.
- **todo**: the code does not build, or a default (B1 to B3) changes.

## What is not covered

What ADR 0938 names as not covered: node sets (`rcfd_mesh::Mesh` carries none; F-1036), tags of OpenFOAM folders and
generator meshes, the import sidecar and length unit (F-1024), applying a suggestion, a recorded session of a real
client. The independence of the suggestion score from the rules (ADR 0938 question 2, answered (a)) is not tested here.

## Addendum 1: results (2026-11-30)

Commits: 9dc7c289 (this registration, alone), f285af8a (the new test `inspect_mesh_list_f1023.rs` of C11, before any
run), and the commit of this addendum with the proposal file. Runs with `CARGO_TARGET_DIR` in the scratch folder and
`CARGO_BUILD_JOBS=8`; logs `build_clippy.log`, `r1.log`, `r2.log`, `r3.log`, `docs_site.log`, `mutants.log` and
`mutants.out` in `f1023-inspect-mesh-unamended-scratch`. Before R1: `cargo build --release -p rcfd-cli -p rcfd-runner`
exit 0; `python scripts/fmt_check.py rcfd-mcp` first named two lines of the new, uncommitted test, which `rustfmt` put in
the house form before its commit (no check had run), then exit 0; `cargo clippy -p rcfd-workspace -p rcfd-mcp --release
--all-targets -- -D warnings` exit 0.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 0 differences; 36 000 bytes | five inputs, all pages at `limit` 3: names equal, 0 node sets with the note, largest page 3 144 bytes (`cad_export`), `next_offset` null on the last page only | yes |
| C2 | as stated | every field on every region; `cad_export` 10 elementary tags; `solid_blade` 1, 2, 3 physical; OpenFOAM and generator tags null | yes |
| C3 | exact; `1e-12` relative | counts 0 differing; area and volume relative difference 0 on all five; centroid at most `1.32e-16 L`; boxes 0 differing; patch faces equal boundary faces (342, 224, 38, 224, 336) | yes |
| C4 | `1e-12` | inlet `[0, 0, -1]`, outlet `[0, 0, 1]`; radii 0.05, 0.15, 0.10, 0.10 to at most `3e-16` relative; blade normal null | yes |
| C5 | `1e-12` | five zone comparisons, largest difference `1.11e-16` (`rotor_sector` rotor 0.99990; off axis 0.2068 and 0.1014) | yes |
| C6 | `1e-12`; `> 1e-3` | the eight surfaces at most `6.93e-16`; hub about `+x` 0.605, blade 0.967 | yes |
| C7 | exact; `1e-12` | `rotor_interface` bounds rotor, `stator_interface` stator, inlet both, 0 interfaces; two_zones one interface `left`-`right` of 12 faces, area 0.083333 equal | yes |
| C8 | none (recorded) | evidence on every suggestion, `applied` false, in the vocabulary; score 25 of 29 (0.862): `rotor_sector` 7 of 8, `rotor_stator_360` 8 of 8, `solid_blade` 0 of 3 (2 wrong, 1 missing), `cad_export` 10 of 10; counts sum | recorded |
| C9 | equal | 31 paths before and after, none changed, journal unchanged, after C1 to C8 and C1 on a read-only server | yes |
| C10 | as stated | the seven refusals -32602, -32602, 1004, 1202, -32602, -32602, -32602 | yes |
| C11 | as stated | C11a `inspect_mesh` once, index 41, after `list_meshes`, read, `readOnlyHint` true; C11b entry equal to the golden's; C11c 61 live names equal the golden's 77 less 16, the 20 entries after `export_view` equal; C11d list without a project (38) less `create_project` equal to the default golden; `project_list_f270` passed in R3 | yes |
| C12 | as stated | U1 passed in `rcfd-workspace --lib` | yes |
| B1 | as stated | `git diff 5b96221e --stat` before this addendum: the new test (119 lines) and this ADR; with this commit the proposal file | yes |
| B2 | pass | `baseline_hashes` 3 passed, 1 ignored (existing) | yes |
| B3 | pass | `rcfd-workspace --lib` 27 passed; `rcfd-mcp --lib` 18 passed, 1 ignored (existing); `mesh_setup_f272` 2, `default_f1` 2, `doc_counts_f1021` 4 passed (`c8c` decided this time, `rcfd.exe` built) | yes |
| B4 | as stated | all pass: `project_list_f270` 1, `golden_every_tool_f1001` 1, `tool_list_f275` 8, `project_w48f` 10, `project_runs_w48f` 3, `tool_list_adr0730` 2 | yes |

Mutations, on one `git archive` copy of f285af8a in `target/mutation`, each text found once and `git diff --stat`
showing the changed file before its run; MU0 passed (9 passed, 4 records ignored; 1 passed):

| Id | Must be caught by | Failing tests | Result |
|---|---|---|---|
| MU1 | C3 | the committed patch's `expect-fail` command exit 101 (`c3_...`); the full run: `c3_...` | caught by C3 |
| MU2 | C5 | `c5_..._corrected` | caught by C5 |
| MU3 | C5 | `c5_..._corrected` | caught by C5 |
| MU4 | C7 | `c6_adjacency` | caught by C7 |
| MU5 | C1 or C12 | `c1_...` and `inventory::tests::page_cuts_to_the_budget` | caught by both |
| MU6 | C8 | `c7_suggestions_...` | caught by C8 |
| MU7 | C4 | `c4_planar_normals_...` | caught by C4 |
| MU8 | C11 | `c11_...` (C11a access `write_files`, `readOnlyHint` false; C11b and C11c the entry differs) and `c8_nothing_written_corrected` | caught by C11 |

The copy was deleted after the runs. By rule 7: `cargo test -p rcfd-cli --release --test docs_site` 2 passed (on the
ADR before this addendum, which adds no link); `python scripts/roadmap_proposals.py check --start 1127` on the proposal
file and `python scripts/process_report.py --check` are run after this commit and their output is in the report.

Deviations: none from the registered checks, limits or runs. Not run: ADR 0938's four ignored records (held by rule 2,
as registered). Actual size: done; 0 further registrations; 0 heavy runs; 0 questions; about 160000 bytes read.

Decision by the registered rule: **done**. Every clause held in its registered run with no amendment (C1 to C7 and C9 to
C12 met, C8 recorded at 25 of 29), the defaults are bit-identical (B1 to B4) and each of MU1 to MU8 was caught by the
check it must be caught by, MU8 by C11.

Open questions for the maintainer: none; no question of scope arose.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0945, 2026-11-30, done: ADR 0938's checks of inspect_mesh run again on main with no amendment and no library change, C5 and C9 in amendment 1's form and C11 against the golden that holds inspect_mesh (a new test); counts, areas and volumes equal the mesh's sums (relative difference 0), the revolution measure equals the MRF check's within 1.1e-16, nothing is written, the tool list gains only inspect_mesh, suggestions score 25 of 29; defaults bit-identical and eight of eight mutations caught, MU8 by C11.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): no open questions; F-1023 recorded done.

Merged at 1534e2d7.
