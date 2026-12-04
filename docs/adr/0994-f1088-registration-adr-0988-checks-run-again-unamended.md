# ADR 0994: F-1088 registration: ADR 0988's checks run again on main in their corrected form, with no amendment

Status: **REGISTERED 2026-12-04, written before any code of F-1088 under this registration and before any run of its
checks.** Before this text nothing of this registration was compiled or run: the files under "What was read" were read,
`git fetch` showed `origin/main` at e965821f (the brief's commit, equal to the branch), and `df -h /e` gave 491 GB free on
E:. Every number below that is not a limit is taken from ADR 0988, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1088-build-mesh-unamended.md` ([the brief](briefs/f1088-build-mesh-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1088-build-mesh-unamended`, at
e965821f. Scratch folder `E:/projects/cfd/w49i-work/f1088-build-mesh-unamended-scratch`, with `CARGO_TARGET_DIR` its
`target` and `CARGO_BUILD_JOBS=8`. This is a further registration of F-1088 under rule 13; its parent is
[ADR 0988](0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 180000

## The item and the decision it carries out

The acceptance of F-1088, read from `docs/roadmap.json` by a script, is ADR 0988's text, unchanged; its clauses a1 to a10
are ADR 0988's. On main F-1088 is `partial`: ADR 0988 met C1 to C6, C8, C9b, C10b, G1, DE and B1 and caught 8 of 8
mutations, but C7, C9 and C10 missed on their set-up (corrected by its amendment 1), the tool moved after `import_mesh` by
its amendment 2, and C7b missed on its own definition: G was built with the case's `[mesh.transform]` removed while K_file
kept it, so on the one inventory case with a transform (the `docs/case-schema.md` block 46e761937bab06b8, `rotate_z_deg =
-4.0`) the two hashes differ although the built file equals G with 0 differences. The lead's decision of 2026-11-30 in the
brief: ADR 0988's checks run again on main, where `build_mesh` and the golden edit are merged (c76d55dfe), in their
corrected form registered from the start (C7b, C9b, C10b, the place after `import_mesh`), with C7b defined so that both
sides of each comparison use the same `[mesh.transform]`; limits unchanged, each check run once, the mutations as
registered, no library change.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0988 in full (its amendments 1 and
2, addenda 1 to 3 and the answers); [ADR 0992](0992-f1024-registration-adr-0990-checks-run-again-unamended.md) in full,
for the form; the roadmap entry of F-1088 (by a script). At e965821f: `crates/rcfd-mcp/tests/build_mesh_f1088.rs` in full
(1087 lines; its tests, its inventory walk `walk`, `doc_blocks`, `inventory`, the helpers `built_inventory`, `try_k_file`,
`out_of_scope`, `NAMED`, and the assertion lines below); `crates/rcfd-workspace/src/build.rs` in full (449 lines); the
committed patch `crates/rcfd-mcp/tests/build_mesh_f1088.mutation.patch` (ADR 0988's MU3; without its first line it passes
`git apply --check` at e965821f); `crates/rcfd-mcp/tests/common/mod.rs` lines 1 to 15 and its public functions;
`crates/rcfd-api/src/sim.rs` lines 685 to 740 (`build_mesh` is `build_untransformed_mesh` followed by
`mesh_transform::apply(case, mesh)`, on the generator and the file branch alike); the root `Cargo.toml` lint table
(warnings do not fail a build); `scripts/process_report.py` lines 480 to 560 (the checks table of a registration);
`docs/process/tolerances.md` row "Bit-identity of default output". No outside source; none is needed (ADR 0988, "What
was read").

Arithmetic beforehand (read, not run). `git diff --stat 59f10badc e965821f` over `docs`, `cases`, `example-projects` and
the test fixtures adds no fenced `toml` block and no case file, so the inventory walk of `build_mesh_f1088.rs` finds the
cases ADR 0988's addendum 3 measured at 59f10badc: 18 cavity cases (5 inline cases of `baseline_hashes.rs`, 3 case files,
10 docs blocks), of which `cases/cavity/adapt_re100.toml` is out of scope for the parts that read or run K_file (refused at
its read: `[mesh.adapt]` with a mesh file, F-1095) and 6 docs blocks are not in the E3 set (the generator case does not
start). These are the estimates of C7c and C9b, not limits.

## The definition of C7c (the corrected C7b)

C7b (`build_mesh_f1088.rs` line 910, an ignored record) compares two things: the built file M with G, the generator mesh
of K less `[mesh.transform]` (the E1 file comparison), and the content hash of `rcfd_api::sim::build_mesh(&K_file)` with
G's. K_file keeps K's `[mesh.transform]`, G does not. Because `build_mesh` applies the case's transform after the
untransformed mesh on both branches (`sim.rs` lines 687 to 690), the two sides of the second comparison agree only when
both carry the same transform. C7c keeps the first comparison and gives the second the case's transform on both sides:

- **E1 file part**: for every case K, `mesh_differences(M, G0)` is empty, where M is `native_mesh::read_file` of the file
  `build_mesh` wrote for K and G0 is `rcfd_api::sim::build_mesh` of K with its `[mesh.transform]` removed (C7b's G,
  unchanged; the tool builds no transform, ADR 0988 D2).
- **E1 case part**: for every K whose K_file is read (C7b's `try_k_file`: K with `mesh.source = "file"`, `mesh.file` the
  absolute path of the built file, and `generator`, `nx`, `ny`, `lx`, `ly` removed, every other key kept, the transform
  included), the content hash of `rcfd_api::sim::build_mesh(&K_file)` equals that of `rcfd_api::sim::build_mesh(&K)` (K
  as it is, its transform included). A K_file refused with one of the two out-of-scope messages of C9b (`out_of_scope`)
  is listed as out of scope; any other refusal, or a failure of either `build_mesh`, is a miss.
- The 9 cases ADR 0988 names (`NAMED`) are among the K.

For a case without a transform the case part is C7b's comparison unchanged (G0 is G). The test is new, in
`crates/rcfd-mcp/tests/build_mesh_same_transform_f1088.rs` (header `ADR 0994`, `F-1088`), because rule 2 does not allow
an edit of `build_mesh_f1088.rs`, now an existing test. It repeats the inventory walk and helpers of that file (written
again, unchanged; the file is read and not edited), and its one test `c7c_e1_built_file_equals_the_generator_mesh_same_transform`
prints a row per case with `met` or `MISSED` and ends in one assertion. It is committed alone after this registration and
before any run.

## The tests on main that check each clause

In `crates/rcfd-mcp/tests/build_mesh_f1088.rs` (F below), each test prints its rows with `met` or `MISSED` and ends in one
assertion. The ignored records `c7_e1_built_file_equals_the_generator_mesh` (line 659),
`c9_e3_runs_on_the_built_file_give_the_generator_bits` (line 764), `c10_the_tool_list_gains_build_mesh` (line 840) and
`c7b_e1_built_file_equals_the_generator_mesh_known_miss` (line 910) stay ignored and are not run.

| Check | Clauses | Test | Assertion |
|---|---|---|---|
| C1 | a1, a3 | `c1_one_call_writes_two_files_and_one_journal_line` | F line 149 |
| C2 | a2 | `c2_the_recipe_materialises_and_tags_defaults` | F line 190 |
| C3 | a4 | `c3_never_replaces_a_file` | F line 215 |
| C4 | a5, a1 | `c4_the_reply_lists_regions_as_import_mesh_does` | F line 282 |
| C5 | a6 | `c5_verify_rebuilds_and_compares_bytes` | F line 326 |
| C6 | a7 | `c6_refusals_are_located_and_write_nothing` | F line 431 |
| C7c | a8 (E1) | `c7c_e1_built_file_equals_the_generator_mesh_same_transform` | the new file, its one assertion |
| C8 | a8 (E2) | `c8_e2_derived_geometry_bit_for_bit` | F line 735 |
| C9b | a8 (E3) | `c9b_e3_runs_on_the_built_file_give_the_generator_bits` | F line 1019 |
| C10b | a9 | `c10b_the_tool_list_gains_build_mesh` | F line 1086 |
| G1 | a9 | the seven test files that hold the project golden and list | each file's own |
| DE | a10 | `--lib` and seven named test files | each file's own |
| B1 | a10 | `crates/rcfd-api/tests/baseline_hashes.rs` | its own |

## Checks

ADR 0988's rows with its limits, each run once in the release profile on the commit of the new test file (nothing else is
committed before the run). The model is ADR 0988's code as merged. No row is of kind validation, as the item claims no
agreement with a measured case. Every limit is exact, so every margin is 1.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1, a3 | ADR 0988 C1: call P is a result; exactly `meshes/p.rcfdmesh`, `meshes/p.recipe.json` and `.rcfd/edits.jsonl` change; one line `mesh_built` by `build_mesh` with both paths and each file's bytes and hash | 3 files, 1 line, fields as stated | the acceptance (a1, a3); ADR 0173 D6; ADR 0988 C1 | as stated | 1 | code verification |
| C2 | a2 | ADR 0988 C2: the recipe of P (form 1, one `build` step of `cavity_2d`, `nx` {8, false}, `ny` {5, false}, `lx` {2.0, false}, `ly` {1.0, true}, `rcfd_version`), the native file's recipe and `recipe_counts` {8, 5} | every item as stated | the acceptance (a2); ADR 0988 C2 | as stated | 1 | code verification |
| C3 | a4 | ADR 0988 C3: P again, P as `P`, `q` over a placed recipe, `r` over a placed mesh file, each 1004 with the project's bytes unchanged | 4 of 4 refused, 0 bytes changed | the acceptance (a4); ADR 0988 C3 | 4 of 4 | 1 | code verification |
| C4 | a5, a1 | ADR 0988 C4: the reply of P against the legacy mesh of `nx = 8`, `ny = 5`, `lx = 2.0` (patches, zones, sets, counts, content hash, provided, `mesh_file`) | every item equal | the acceptance (a5); the tolerance table, row "Bit-identity of default output"; ADR 0988 C4 | equal | 1 | code verification |
| C5 | a6 | ADR 0988 C5: verify equal on P with nothing written; equal false after `nx.value` 9 and after the last byte XOR 1 (with that offset); 1004 on a name with no files | 4 of 4 as stated | the acceptance (a6); ADR 0988 C5 | 4 of 4 | 1 | code verification |
| C6 | a7 | ADR 0988 C6: (a) to (i) refused with 1003 at the stated pointers, with the valid names and today's generator texts, the project's bytes unchanged | 9 of 9 refused as stated, 0 bytes changed | the acceptance (a7); ADR 0988 C6 | 9 of 9 | 1 | code verification |
| C7c | a8 (E1) | ADR 0988 C7b with the case part on the same transform on both sides (section "The definition of C7c"): the file part on every K, the case part on every K in scope, the 9 named cases among the K | 0 differences in every K, 0 other refusals; the 9 named cases among the K | the acceptance (a8, E1 of ADR 0942); the tolerance table, row "Bit-identity of default output"; ADR 0988 C7 | 0; 18 cases, 17 in scope | 1 | unchanged default output |
| C8 | a8 (E2) | ADR 0988 C8: face centres, face area vectors, cell centres and cell volumes of M and G0 as `f64` bits, by the test's own loop | 0 differing values in every K | the acceptance (a8, E2 of ADR 0942); the tolerance table, row "Bit-identity of default output"; ADR 0988 C8 | 0; 18 cases | 1 | unchanged default output |
| C9b | a8 (E3) | ADR 0988 C9b: for every K of the E3 set, `Simulation::run(60)` of K and of K_file give equal (steps, hash); the K_file pairs of the inline cases equal the values of `baseline_hashes.rs`; the out-of-scope list holds `adapt_re100.toml` | every pair equal, 0 other refusals; 5 of 5 registered values on Windows (4 of 4 elsewhere) | the acceptance (a8, E3 of ADR 0942); `baseline_hashes.rs` lines 104 to 117; ADR 0988 C9 | 11 runs, 0 differ | 1 | unchanged default output |
| C10b | a9 | ADR 0988 C10b: `build_mesh` listed once, right after `import_mesh`, `write_files`, both hints false, required `["name"]`, `additionalProperties` false; the others are the golden's names less `SESSION_ONLY`, in its order | as stated | the acceptance (a9); ADR 0988 C10 and its amendments 1 and 2 | as stated | 1 | code verification |
| G1 | a9 | ADR 0988 G1 on the golden of main: `project_list_f270`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `golden_every_tool_f1001`, `doc_counts_f1021`, `inspect_mesh_list_f1023` | 0 failed | rule 3; the acceptance (a9); ADR 0988 G1 | 0 failed | 1 | unchanged default output |
| DE | a10 | ADR 0988 DE: `rcfd-workspace` and `rcfd-mcp` `--lib`; `rcfd-mcp` `define_region_f1027`, `inspect_mesh_f1023`, `mesh_setup_f272`, `default_f1`; `rcfd-api` `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes`, all unedited | 0 failed | rule 3; the acceptance (a10); ADR 0988 DE | 0 failed | 1 | unchanged default output |
| B1 | a10 | `baseline_hashes`, the file unedited | pass | rule 3; the acceptance (a10); ADR 0988 B1 | pass | 1 | unchanged default output |
| N1 | a10 | `git diff --stat origin/main` at the tip after the run names only this ADR, the new test file and `docs/roadmap/proposals/0994-F-1088.json`; the committed patch passes `git apply --check` without its first line | none else; applies | rule 2; rule 3; rule 9 | none else; applies | 1 | unchanged default output |

**The registered run**, each command once, in the worktree, with
`CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1088-build-mesh-unamended-scratch\target` and `CARGO_BUILD_JOBS=8`, on the
commit of the new test file:

0. by rule 7: `cargo fmt -p rcfd-workspace -p rcfd-mcp --check`; `cargo clippy -p rcfd-workspace -p rcfd-mcp
   --all-targets -- -D warnings`; `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` (the binaries some
   named tests start; a build, not a check);
1. `cargo test -p rcfd-mcp --release --test build_mesh_f1088 -- --test-threads=1 --nocapture` (C1 to C6, C8, C9b, C10b;
   the four ignored records are not run) and `cargo test -p rcfd-mcp --release --test build_mesh_same_transform_f1088 --
   --test-threads=1 --nocapture` (C7c);
2. `cargo test --release --no-fail-fast --lib -p rcfd-workspace -p rcfd-mcp`; `cargo test -p rcfd-mcp --release
   --no-fail-fast --test define_region_f1027 --test inspect_mesh_f1023 --test mesh_setup_f272 --test default_f1`; `cargo
   test -p rcfd-api --release --no-fail-fast --test native_mesh_f1087 --test case_hashes_w48u --test w48v_case_hashes`
   (DE);
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
4. `cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test tool_list_f275 --test project_w48f
   --test project_runs_w48f --test golden_every_tool_f1001 --test doc_counts_f1021 --test inspect_mesh_list_f1023` (G1);
5. after the proposal commit: `git diff --stat origin/main` and `git apply --check` of the committed patch without its
   first line (N1); `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check
   --start 1144 docs/roadmap/proposals/0994-F-1088.json`; `python scripts/process_report.py --check`.

A command of more than two minutes runs in the background and is waited for. A test that fails on a file refused by the
operating system under the shared machine's load is reported as such, not run again.

**Defaults (rule 3).** No library code, existing test, golden, hash table or `baseline_hashes.rs` is touched; the files
this work commits are this ADR, the new test file and the proposal file. C7c, C8, C9b, DE, B1 and N1 are the bit-identity
checks.

## Negative controls and mutations (rule 16)

C3, C5 (b) to (d) and C6 are the negative controls. ADR 0988's MU1 to MU8, each once on a `git archive` copy of the commit
of the new test file in `E:/projects/cfd/w49i-work/f1088-build-mesh-unamended-scratch/mut`, made a git repository there so
that `git diff --stat` is shown before each run (one file, one line changed; MU2 two lines) and reset after it, with
`--target-dir target/mutation`. The committed patch (MU3) is already on main; none is added. ADR 0988 named its mutations
without their texts; the texts below are fixed here, each a change of `crates/rcfd-workspace/src/build.rs` at e965821f,
written to compile without error:

- **MU1** line 137: `json!({"value": v, "default": !params.contains_key(*p)})` becomes `json!({"value": v, "default": false})`.
- **MU2** line 325: `if path.exists() {` becomes `if false && path.exists() {`; line 347:
  `atomic::write_new(&mesh_path, &built.bytes).map_err(|e| write_error(&mesh_rel, e))?;` becomes
  `std::fs::write(&mesh_path, &built.bytes).map_err(|e| err(INTERNAL, format!("build_mesh: {e}")))?;`.
- **MU3** the committed patch `build_mesh_f1088.mutation.patch` (lines 109 to 111: the return of the unknown-parameter
  refusals becomes `let _ = out;`); its `# expect-fail:` command is the run.
- **MU4** line 104: `m.push_str(&format!("; today's generator says: {said}"));` becomes `m.push_str(&said[..0]);`.
- **MU5** line 441: `"equal": first.is_none(),` becomes `"equal": true,`.
- **MU6** line 112: `let mut m = params.clone();` becomes, on one line,
  `let mut m: Map<String, Value> = params.iter().map(|(k, v)| (match k.as_str() { "nx" => "ny".to_string(), "ny" => "nx".to_string(), _ => k.clone() }, v.clone())).collect();`.
- **MU7** line 366: `append(root, "mesh_built", &self.origin("build_mesh", reason), line);` becomes `let _ = (line, reason);`.
- **MU8** line 169: `recipe: Some(recipe.clone()),` becomes `recipe: Some(recipe.clone()).filter(|_| false),`.

Reach: every call of C1 to C6 goes through `Workspace::build_mesh` (line 276). MU1, MU6 and MU8 lie in `build_family` and
`native_bytes`, which call P of C1, C2 and C4 runs (lines 112, 137, 148, 169); MU3 and MU4 in the unknown-parameter branch
(lines 100 to 111), which C6 (c) to (e) run with `nz`, `grading` and `wall_layers`; MU2 in the existence check and the
mesh write (lines 324 to 347), which C3 (a) runs with P again; MU5 in `verify_built`, which C5 (b) and (c) run; MU7 in the
journal append (line 366), which C1 runs.

| Id | Expected to be caught by | Test run on the mutant |
|---|---|---|
| MU1 | C2 | both files, below |
| MU2 | C3 | both files, below |
| MU3 | C6 | the patch's `# expect-fail:` command |
| MU4 | C6 | both files, below |
| MU5 | C5 | both files, below |
| MU6 | C4, C2 | both files, below |
| MU7 | C1 | both files, below |
| MU8 | C2 | both files, below |

Each but MU3 is run as `cargo test --release --target-dir target/mutation -p rcfd-mcp --no-fail-fast --test
build_mesh_f1088 --test build_mesh_same_transform_f1088 -- --test-threads=1` in the copy, and every test that fails is
recorded. A mutation that is not caught by its expected check is recorded as not caught, with the printed rows that show
its line was reached; a mutation that does not compile is not a run.

## Decision rule

Done for F-1088 if every row of the checks table (C1 to C6, C7c, C8, C9b, C10b, G1, DE, B1, N1) holds in its one
registered run with no amendment of this ADR, the defaults are bit-identical (C7c, C8, C9b, DE, B1) and each of MU1 to MU8
is caught by a registered check; partial otherwise. A mutation that does not compile, or a run not made, is not a run and
makes the item partial. A check that misses is recorded as a miss with its cause and is not run again; if it can only be
corrected by an edit of an existing test, the work stops there and reports.

## Not covered

As ADR 0988: the other generators and the solid box and fan blade (F-1090 to F-1098); a case whose `mesh.file` names a
build recipe (ADR 0988 question 2, answered (a)); `define_region` steps after a `build` step; `inspect_mesh` listing the
recipe and the provided structures (F-1089); adaptation and the coarse pre-solve on a built file (F-1095, F-1099); the
legacy translator (F-1102); the Studio, including `apps/studio-web/capabilities/inventory.json`, which lacks
`define_region` and `build_mesh` (ADR 0988 addendum 3; a Studio file, not this work's; question 1).

## Open questions for the maintainer

1. **The Studio capabilities inventory.** F-1088's gap on main names it, but it is outside the acceptance and a Studio
   file. (a) A Studio item (or the lead's update) adds `define_region` and `build_mesh` to
   `apps/studio-web/capabilities/inventory.json`, apart from F-1088 (recommended: the acceptance of F-1088 does not name
   the Studio, and the brief forbids Studio files here); (b) keep F-1088 partial until the inventory is updated. Taken
   for this registration: (a), on the maintainer's standing instruction of 2026-11-11 (take the recommendation); it does
   not change the decision rule above.

## Addendum 1: results (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. Nothing above this addendum is
changed, and this ADR was not amended. The registration is 24aa99355, alone; the new test file (C7c) is 2547472c9, alone;
every check ran once, in the release profile, on 2547472c9, with the registered environment. Step 0: `cargo fmt -p
rcfd-workspace -p rcfd-mcp --check` clean; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` with
0 warnings; the release build of `rcfd-cli`, `rcfd-runner` and `rcfd-mcp` finished. Before the commit of the registration,
`cargo test -p rcfd-cli --release --test docs_site` gave 2 passed (the brief's link check).

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| C1 | 3 files, 1 line, fields as stated | a result; `edits.jsonl`, `p.rcfdmesh`, `p.recipe.json` changed; one line `mesh_built` by `build_mesh`, both paths, 12250 and 461 bytes with their hashes | met | code verification |
| C2 | every item as stated | form 1, one `build` step of `cavity_2d`; `nx` {8, false}, `ny` {5, false}, `lx` {2.0, false}, `ly` {1.0, true}; `rcfd_version` 0.1.0; the native recipe equal, `recipe_counts` {nx 8, ny 5}, no other structure | met | code verification |
| C3 | 4 of 4 refused, 0 bytes changed | (a) to (d) 1004, no file changed | met | code verification |
| C4 | every item equal | patches lid 8, walls 18, frontAndBack 80; no zone or set; 40 cells, 173 faces, 67 internal, 108 points; content hash ca8aae63ade09e09 equal; provided and `mesh_file` as stated | met | code verification |
| C5 | 4 of 4 as stated | (a) equal, no file changed; (b) equal false; (c) equal false at byte 12249, the changed byte; (d) 1004 | met | code verification |
| C6 | 9 of 9 refused as stated, 0 bytes changed | (a) to (i) 1003 at the stated pointers with the valid names and today's texts, no file changed | met | code verification |
| C7c | 0 differences in every K, 0 other refusals; the 9 named cases among the K | 18 cases, the 9 named among them; the file against G0 0 differences in all 18; the K_file hash equal to the generator case's in all 17 in scope, the `docs/case-schema.md` block 46e761937bab06b8 included (9fc84ec17fad179d on both sides); `adapt_re100.toml` out of scope at the K_file read; 0 other refusals | met | unchanged default output |
| C8 | 0 differing values in every K | 18 cases, 0 differing values | met | unchanged default output |
| C9b | every pair equal, 0 other refusals; 5 of 5 registered values on Windows | 11 runs compared, 0 differ, 0 other refusals; 5 of 5 values of `baseline_hashes.rs` on the built file; out of scope `adapt_re100.toml` | met | unchanged default output |
| C10b | as stated | 63 tools; `build_mesh` once, at 40, after `import_mesh`; `write_files`, both hints false, required `["name"]`, `additionalProperties` false; the 62 others are the golden's names less `SESSION_ONLY`, in its order | met | code verification |
| G1 | 0 failed | `doc_counts_f1021` 4, `golden_every_tool_f1001` 1, `inspect_mesh_list_f1023` 1, `project_list_f270` 1, `project_runs_w48f` 3, `project_w48f` 10, `tool_list_f275` 8 passed | met | unchanged default output |
| DE | 0 failed | `--lib` `rcfd-mcp` 18 (1 ignored), `rcfd-workspace` 28; `default_f1` 2, `define_region_f1027` 9, `inspect_mesh_f1023` 9 (4 ignored records), `mesh_setup_f272` 2, `case_hashes_w48u` 1, `native_mesh_f1087` 8 passed, `w48v_case_hashes` 1 ignored as on main | met | unchanged default output |
| B1 | pass | 3 passed, 1 ignored as on main; the file unedited | met | unchanged default output |

N1 and the rule-7 checks after the proposal commit are in Addendum 2.

**Mutations**, each once on the `git archive` copy of 2547472c9 (made a git repository) with `--target-dir
target/mutation`, applied by a script that replaces each registered text exactly once; each compiled, `git diff --stat`
before each showed one file with 1 insertion and 1 deletion (MU2: 2 and 2; MU3, the committed patch: 1 and 3), and the
copy was reset after each and deleted at the end. C7c, run on every mutant but MU3, passed on each (no mutation changes
the mesh of a square inventory case).

| Id | Caught by |
|---|---|
| MU1 | C2 (`ly` tagged `default` false) |
| MU2 | C3 ((a) `p.rcfdmesh` removed by the failed recipe write; (d) files written over the placed mesh) |
| MU3 | the committed patch's `# expect-fail:` command failed: C6 (6 of 9) |
| MU4 | C6 (7 of 9: (d) and (e) without today's message) |
| MU5 | C5 ((b) and (c) equal true) |
| MU6 | C2 (`nx` 5, `ny` 8), C4 (lid 5 faces), C5 (a) and (c), C6 (7 of 9) |
| MU7 | C1 (no journal line) |
| MU8 | C2 (no recipe in the native file) |

8 of 8 caught, each by the check registered for it.

**Deviation.** C7c's row prints `transform true` for every case: the test reads `mesh.transform` through `Case::get`,
which gives the schema's materialised default table where a case has none. The print is not part of the check; the
assertion compares the two content hashes, which agree in every case in scope, and the one case with a rotation shows its
rotated hash (9fc84ec17fad179d) on both sides against G0's f706d550c5b4ea25. Not run: nothing registered was left out;
`npm test` (not touched, not allowed).

Size (agent), actual: done; 0; 0; 0; 200000

### Decision

By the registered rule: **done**, subject to N1 in Addendum 2. Every row of C1 to C6, C7c, C8, C9b, C10b, G1, DE and B1
held in its one run with no amendment of this ADR, the defaults are bit-identical (C7c, C8, C9b, DE, B1) and 8 of 8
mutations were caught by a registered check.

### Open questions for the maintainer

1. The Studio capabilities inventory (registered above): taken (a), on the maintainer's standing instruction of
   2026-11-11 (take the recommendation); proposed below as a follow-up item.

### For the lead: roadmap entries

> Status of F-1088: done.

> ADR 0994, 2026-12-04, done: ADR 0988's checks run again unamended on main, with C7b corrected before the run so that the case on the built file and the case on the generator carry the same mesh transform (C7c); the built file equals the generator mesh with 0 differences on 18 cavity cases, the case hashes agree on all 17 in scope and runs on the file give the generator's bits on 11, the 5 baseline hashes included; tool list, recipe, refusals and verify as registered; defaults bit-identical; 8 of 8 mutations caught.

> Follow-up: Studio capabilities inventory lists define_region and build_mesh; deps F-1088, F-1027; acceptance: Every limit not stated here is registered in the ADR before the run. apps/studio-web/capabilities/inventory.json lists the MCP tools define_region and build_mesh as the engine's tools/list reports them, its spec that compares the committed inventory with what the engine reports passes, and no other entry of the inventory changes.

## Addendum 2: N1, the checks after the proposal commit, and the decision (2026-12-04)

Run once each at b9c585199 (Addendum 1 and the proposal file). `git fetch` showed `origin/main` at cd60ab93b, one
commit after e965821f made by the lead during this work: "Studio capability inventory: add mcp:define_region and
mcp:build_mesh", which changes `apps/studio-web/capabilities/inventory.json` and `docs/studio-coverage.md`.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| N1 | none else; applies | `git diff --stat origin/main` (cd60ab93b) named this ADR, the new test file, the proposal file and the two files of cd60ab93b, which this branch does not have (`git diff --stat e965821f HEAD`, the `origin/main` the status line of this registration names, names only the three); the committed patch without its first line passes `git apply --check` | missed (set-up: `origin/main` moved during the work) | unchanged default output |

The miss is recorded as a miss: the command as registered names two files that are not this work's. Its cause is that
the registration names `origin/main`, a reference that moved, not the fixed base e965821f; this branch changes no file
beyond its three. N1 is not run again.

`python scripts/roadmap_proposals.py check --start 1144 docs/roadmap/proposals/0994-F-1088.json` on the proposal of
b9c585199 gave "F-1088: partial -> done; gap removed; note + 521 characters" and "F-1144: new, todo, phase 8, deps
F-1088, F-1027: Studio capabilities inventory lists define_region and build_mesh". That follow-up is withdrawn: cd60ab93b
already adds both tools to the Studio inventory, which answers question 1. The proposal file is corrected in this commit
(status by the rule below, no follow-up) and checked once more after it; `cargo test -p rcfd-cli --release --test
docs_site` and `python scripts/process_report.py --check` run on that commit. Their results are in the report to the
lead.

### Decision

By the registered rule: **partial**. Every check of the item's acceptance (C1 to C6, C7c, C8, C9b, C10b, G1, DE, B1) held
in its one run with no amendment, the defaults are bit-identical and 8 of 8 mutations were caught; N1 missed on its
set-up, and the rule asks every row of the table to hold.

### Open questions for the maintainer

2. **N1 against a moved `origin/main`.** (a) The lead reads N1 against e965821f, the `origin/main` the registration's
   status line names, where it holds, and records F-1088 done (recommended: N1 checks that this branch touches only its
   own files, which `git diff --stat e965821f HEAD` shows, and no clause of the acceptance missed); (b) F-1088 stays
   partial until a further registration runs N1 against a fixed commit. Not taken: it decides the item's status, which
   is the lead's.

### For the lead: roadmap entries (replacing those of Addendum 1)

> Status of F-1088: partial.

> ADR 0994, 2026-12-04, partial: ADR 0988's checks run again unamended on main, C7b corrected before the run so that both sides carry the case's mesh transform (C7c); the built file equals the generator mesh with 0 differences on 18 cavity cases, case hashes agree on all 17 in scope, runs on the file give the generator's bits on 11 (5 baseline hashes included); every acceptance check met, defaults bit-identical, 8 of 8 mutations caught; N1 missed only because origin/main moved during the work.

> Gap: every acceptance check of F-1088 met in ADR 0994; only N1, the branch-diff check, missed, run against origin/main after the lead's commit cd60ab93b moved it; against the registration's base e965821f the branch changes only its own three files. Question 2 of ADR 0994 asks whether that reading closes the item.
