# ADR 1008: F-1091 registration: build recipes of the annulus and pipe family for build_mesh

Status: **REGISTERED 2026-12-05, written before any code of F-1091 and before any run of its checks.** Before this text
nothing of F-1091 was compiled or run: the files under "What was read" were read, the branch was at 562bc154 (the brief's
commit, the fixed base of this work), and `df -h /e` gave 465 GB free on E:. Results go in the addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1091-build-recipes-annulus-pipe.md` ([the brief](briefs/f1091-build-recipes-annulus-pipe.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1091-build-recipes-annulus-pipe`,
based on 562bc154. Scratch folder `E:/projects/cfd/w49i-work/f1091-build-recipes-annulus-pipe-scratch`, with
`CARGO_TARGET_DIR` its `target` and `CARGO_BUILD_JOBS=8`.

Size (agent): done; 0; 0; 1; 260000

## The item

The acceptance of F-1091, read from `docs/roadmap.json` by a script, in clauses:

- **a1** build_mesh takes the six families `cylinder_ogrid`, `annulus_3d`, `annulus_3d_interface`, `annulus_3d_stage`,
  `annulus_3d_sector`, `pipe_sweep` with their options (grading, the `_right` counts, `sector_angle`, `periodic_z`,
  `core_fraction`).
- **a2** The rotational pair `theta_min` / `theta_max` of `annulus_3d_sector` and the `zmin` / `zmax` pair of `pipe_sweep`
  are carried in the file with their rotation or translation and need no case key.
- **a3** A `mixing_plane` case on the built `annulus_3d_stage` mesh names the same patches.
- **a4** E1 of ADR 0942 for each generator of the family and each case of the inventory that uses it (the case files
  `case_hashes_w48u.rs` reads, the inline cases of `baseline_hashes.rs`, read and not edited, and registered cases that
  cover every option of the family): the mesh written by the build tool and read back from its file equals the generator's
  mesh in memory (content hash, the bits of every coordinate, every patch's kind, start, size, periodic partner and
  rotation, every zone).
- **a5** E2: its derived geometry (face centres, area vectors, cell centres, volumes) is equal bit for bit.
- **a6** E3: the case run with `mesh.file` naming the built file gives the field and face-flux bits of the generator path
  after the registered iterations, hashed as `baseline_hashes.rs` hashes them. A difference is a known miss with a
  diagnosis, never a tolerance.
- **a7** The family stays disabled in the translator until E1 to E3 pass.
- **a8** Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave
  before, and `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap entries of F-1091 and F-1088
(by a script). [ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md),
the section "Migration order and its equivalence checks" and the paragraph on the family items (E1 to E3; the
translator is the item `legacy-case-translator`, F-1102, which enables a family only after its E1 to E3);
[ADR 0994](0994-f1088-registration-adr-0988-checks-run-again-unamended.md) lines 1 to 150 for the form; the names of
[ADR 0988](0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md) and
[ADR 0996](0996-f1088-registration-n1-against-fixed-commits.md) and the note of F-1088 that summarises them. At 562bc154:
`crates/rcfd-workspace/src/build.rs` in full (449 lines); `crates/rcfd-mcp/tests/build_mesh_f1088.rs` lines 1 to 200
and 325 to 840 (its helpers `setup`, `snapshot`, `changed`, `refusal`, `legacy_messages`, `walk`, `doc_blocks`,
`inventory`, `with_mesh`, `try_k_file`, `fnv1a`, `run`, and C6, whose case (a) asks for `box_2d` and wants a refusal that
names `cavity_2d`); `build_mesh_same_transform_f1088.rs` lines 1 to 80; `crates/rcfd-api/src/sim.rs` lines 420 to 520
(`check_mesh_options`) and 700 to 1013 (`build_untransformed_mesh`, the six generators' keys); `crates/rcfd-api/src/refine.rs`
lines 10 to 30 (`count_keys`); `crates/rcfd-api/src/mixing_run.rs` lines 40 to 200 (the `mixing_plane` checks read no
generator key); `crates/rcfd-api/src/init.rs` lines 60 to 120; `rcfd_io::native_mesh::mesh_differences` (it compares the
content hash, point bits, faces, owner, neighbour, every patch's name, start, size, kind, partner and rotation bits, the
cell and face zones, and the four derived geometry arrays); `rcfd_mesh::Patch` and `PeriodicRotation`; the case texts of
`crates/rcfd-api/tests/mixing_plane_run.rs` (lines 60 to 120), `pipe_sweep.rs` (lines 1 to 45) and `exp_rot_pc.rs`
(lines 300 to 330); `baseline_hashes.rs` lines 1 to 120 (its inline cases are `cavity_2d` and `box_2d` only, and its hash:
60 iterations, FNV-1a over `ux`, `uy`, `p`, `T` and the face flux); the description of `build_mesh` in
`crates/rcfd-mcp/src/project.rs` line 324 and the row of [the tool page](../mcp-tools.md); `docs/process/tolerances.md`
row "Bit-identity of default output". No outside source: the work calls today's generators unchanged and compares bits,
so there is no algorithm and no reference value to cite (rule 4).

Arithmetic beforehand (read, not run). A search of the inventory folders (`cases`, `example-projects/quick-start` and
`wind-tunnel` cases and meshes, `crates/*/tests/fixtures`, and the fenced `toml` blocks of `docs/**/*.md`) for
`generator = "<one of the six>"` finds `example-projects/wind-tunnel/cases/cylinder-re100.toml` and `cylinder-re200.toml`
(`cylinder_ogrid`, 64 x 48 cells), `example-projects/wind-tunnel/meshes/naca0012-ogrid.recipe.toml` (`cylinder_ogrid`,
128 x 48; it is in the inventory only if the case reader reads it) and one fenced block of `docs/case-schema.md`
(`pipe_sweep`, 17 x 17 core, 12 rings, 8 layers: 8840 cells). The inline cases of `baseline_hashes.rs` use none of the
six. So the inventory of this work is those 3 or 4 cases and the registered cases R1 to R8 below: 11 or 12 cases. These are
estimates, not limits.

## Design

**D1. Six families in `FAMILIES`.** `crates/rcfd-workspace/src/build.rs` gains six entries after `cavity_2d`, each with
the generator of the same name and as parameters exactly the case keys under `mesh` its generator reads in
`build_untransformed_mesh` (sorted):

| Family | Parameters | Counts (`recipe_counts`) |
|---|---|---|
| `cylinder_ogrid` | depth, grading, nx, ny, r_in, r_out | nx, ny |
| `annulus_3d` | grading, lz, nx, ny, nz, r_in, r_out | nx, ny, nz |
| `annulus_3d_interface` | grading, lz, nx, ny, ny_right, nz, nz_right, r_in, r_out | nx, ny, nz, ny_right, nz_right |
| `annulus_3d_stage` | grading, lz, nx, nx_right, ny, ny_right, nz, nz_right, r_in, r_out | nx, ny, nz, nx_right, ny_right, nz_right |
| `annulus_3d_sector` | grading, lz, nx, ny, nz, r_in, r_out, sector_angle | nx, ny, nz |
| `pipe_sweep` | core_fraction, grading, lz, nx, ny, nz, periodic_z, r_out | nx, ny, nz |

The counts are those of `rcfd_api::refine::count_keys` for the generator. `Family` gains a field `counts`; `cavity_2d`'s
is `["nx", "ny"]`, the two names the code tests for today, so its recipe, file, reply and verify are the same bytes (a8).
The three places that test `"nx" | "ny"` (materialising, the reply's `provided.recipe_counts`, the verify rebuild) read
the family's `counts` instead. Nothing else changes: the build still goes through `rcfd_api::sim::build_mesh` of a case
naming the generator, so the generator code runs unchanged, a value it refuses is refused with its own text, and an option
of another family is an unknown parameter whose message adds today's generator text (the existing path of ADR 0988).

**D2. The pairs (a2).** The generators set `theta_min` / `theta_max` (rotation about z by the sector angle) and `zmin` /
`zmax` (translation) on the mesh's patches; the native file of ADR 0944 stores each patch's kind, partner and rotation,
and the case reader takes them from the file, so a case on the built file names no pair key. A3 checks it on the file and
on a case.

**D3. No translator (a7).** At 562bc154 no translator exists (F-1102 is todo; a search of `crates` for the word
`translator` in Rust files found nothing). This work adds none, so no family is enabled in one. T1 checks that this stays so at the head.

**D4. What is not changed.** No generator, solver, reader or case-reader code; no golden. The tool description of
`build_mesh` (`project.rs` line 324, held by the tool-list goldens) says "Families: cavity_2d (params nx, ny, lx, ly)"
and is left as it is: changing it changes an entry of a golden, not only adds one, which is a question for the maintainer
(below). The refusal of an unknown family lists the valid names from `FAMILIES`, so a client finds the six families
there. The row of `build_mesh` in [the tool page](../mcp-tools.md) is updated to list them (a page, not a golden; it holds
no fenced `toml` block, so the inventory of `case_hashes_w48u.rs` does not change).

## The registered cases

Each is a case text in the new test file, run as written. Every option of the family is set to a value other than its
default in at least one case (R1 to R8 together with the inventory). Iterations: 60, as `baseline_hashes.rs`.

| Case | Family and mesh keys | Physics, boundaries, solver |
|---|---|---|
| R1 | `cylinder_ogrid` nx 24, ny 10, r_in 0.5, r_out 5.0, grading 4.0, depth 0.2 | nu 0.05; `cylinder` fixed 0; `farfield` freestream (1, 0, 0); simple, linear_upwind |
| R2 | `annulus_3d` nx 16, ny 4, nz 4, r_in 0.5, r_out 1.0, lz 0.5, grading 2.0 | nu 0.01; `zmin` fixed (0, 0, 1); `zmax` zero_gradient, pressure fixed 0; `inner`, `outer` fixed 0; simplec, upwind |
| R3 | `annulus_3d_interface` nx 16, ny 4, nz 2, ny_right 6, nz_right 3, r_in 0.5, r_out 1.0, lz 0.5, grading 2.0 | as R2 |
| R4 | `annulus_3d_stage` nx 16, ny 4, nz 2, nx_right 24, ny_right 4, nz_right 3, r_in 0.5, r_out 1.0, lz 0.5 | nu 0.1; `zmin` fixed (0, 0, 1); `plane_out` zero_gradient, pressure fixed 0; `plane_in` fixed (0, 0, 1); `zmax` zero_gradient, pressure fixed 0; `inner`, `outer` fixed 0; `[mixing_plane]` enabled, upstream `plane_out`, downstream `plane_in`, bands 4; simplec, upwind |
| R5 | `annulus_3d_stage` as R4 with grading 1.5 and no mixing plane | as R4 without `[mixing_plane]` |
| R6 | `annulus_3d_sector` nx 6, ny 4, nz 3, r_in 0.5, r_out 1.0, lz 0.5, sector_angle 40.0, grading 1.5 | as R2 |
| R7 | `pipe_sweep` nx 5, ny 3, nz 4, r_out 0.5, lz 1.0, core_fraction 0.4, grading 1.5, periodic_z true | nu 0.1; body_force (0, 0, 1); `wall` fixed 0; simplec, upwind |
| R8 | `pipe_sweep` nx 5, ny 3, nz 3, r_out 0.5, lz 1.0 (defaults otherwise) | nu 0.1; `zmin` fixed (0, 0, 1); `zmax` zero_gradient, pressure fixed 0; `wall` fixed 0; simplec, upwind |

**K, G0, K_file, as in ADR 0994.** For a case K of the inventory, the tool builds `meshes/<name>.rcfdmesh` with
`family` the case's generator and `params` every parameter of the family with K's value (read through the case, so
defaults are K's defaults). G0 is `rcfd_api::sim::build_mesh` of K with its `[mesh.transform]` removed; K_file is K with
`mesh.source = "file"`, `mesh.file` the absolute path of the built file, and `generator` and the family's parameters
removed, every other key kept.

## Checks

All in the new file `crates/rcfd-mcp/tests/build_mesh_annulus_pipe_f1091.rs` (header `ADR 1008`, `F-1091`) unless named
otherwise; each test prints a row per item with `met` or `MISSED` and ends in one assertion. Every limit is exact, so every
margin is 1. No row is of kind validation: the item claims no agreement with a measured case.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1 | `a1_each_family_builds_and_records_its_parameters`: build R1, R2, R3, R4, R6, R7 through the tool (one family each); each is a result; the recipe's params are exactly the family's names of D1, each `{value, default}` with the value given (default false) or the schema default (default true); the native file's recipe equals the recipe file; its `recipe_counts` and the reply's `provided.recipe_counts` are the family's counts of D1 with the values; the reply's cells, faces, content hash equal G0's | 6 of 6 families as stated | the acceptance (a1); ADR 0988 C2 and C4 | 6 of 6 | 1 | code verification |
| A2 | a1 | `a2_refusals_are_located_and_write_nothing`: (a) `annulus_3d_sector` without `sector_angle` at `/params/sector_angle`, (b) `pipe_sweep` `core_fraction` 0.9 at `/params/core_fraction`, (c) `annulus_3d` `periodic_z` true at `/params/periodic_z`, (d) `annulus_3d_interface` `nx_right` 8 at `/params/nx_right`, (e) `cylinder_ogrid` r_in 1.0, r_out 0.5 at `/params`; each 1003, its message holding the legacy path's message at that key for (a), (b), (c), (e) (computed in the test from a case naming the generator) and the family's parameter names for (c) and (d); the project's bytes unchanged | 5 of 5 as stated, 0 bytes changed | the acceptance (a1, refusals as F-1088 a7); ADR 0988 C6 | 5 of 5 | 1 | code verification |
| A3 | a2 | `a3_pairs_are_carried_in_the_file`: in the file of R6 read back, `theta_min` and `theta_max` are `Cyclic`, partners of each other, with a rotation about the z axis whose angle bits equal G0's; in the file of R7, `zmin` and `zmax` are `Cyclic`, partners, rotation none; the K_file of R6 and of R7 holds no key whose name contains `periodic` and `Simulation::new` of each is a result | every item as stated | the acceptance (a2) | as stated | 1 | code verification |
| A4 | a3 | `a4_mixing_plane_on_the_built_stage_mesh`: the file of R4 has `plane_out` and `plane_in` with G0's start, size and kind; `Simulation::new` of R4's K_file (its `[mixing_plane]` unchanged) is a result | as stated | the acceptance (a3) | as stated | 1 | code verification |
| A5 | a1 | `a5_verify_rebuilds_each_family`: `verify = true` on each file of A1 reports `equal` true and writes nothing | 6 of 6 equal, 0 bytes changed | the acceptance (a1); ADR 0988 C5 | 6 of 6 | 1 | code verification |
| E1 | a4 | `e1_built_file_equals_the_generator_mesh`: on every case K of the inventory (the walk of `build_mesh_f1088.rs`, written again, for the six generators; the inline cases of `baseline_hashes.rs` hold none; R1 to R8), `mesh_differences(M, G0)` is empty, M the file read back; and the content hash of `build_mesh(K_file)` equals that of `build_mesh(K)`; the cases `cylinder-re100.toml`, `cylinder-re200.toml`, the `docs/case-schema.md` `pipe_sweep` block and R1 to R8 are among the K | 0 differences in every K, 0 refusals; the 11 named cases among the K | the acceptance (a4, E1 of ADR 0942); the tolerance table, row "Bit-identity of default output" | 0; 11 or 12 cases | 1 | unchanged default output |
| E2 | a5 | `e2_derived_geometry_bit_for_bit`: face centres, face area vectors, cell centres and cell volumes of M and G0 as `f64` bits, by the test's own loop, on every K of E1 | 0 differing values in every K | the acceptance (a5, E2 of ADR 0942); the tolerance table, row "Bit-identity of default output" | 0 | 1 | unchanged default output |
| E3 | a6, a3 | `e3_runs_on_the_built_file_give_the_generator_bits`: for every K of E1 whose `Simulation::new(K)` is a result, `Simulation::new(K_file)` is a result and `run(60)` of each gives equal (steps, hash), the hash FNV-1a over `ux`, `uy`, `p`, `T` and the face flux as `baseline_hashes.rs`; R1 to R8 are all in this set | every pair equal, 0 refusals; R1 to R8 in the set | the acceptance (a6, E3 of ADR 0942); the tolerance table, row "Bit-identity of default output" | 11 or 12 runs, 0 differ | 1 | unchanged default output |
| T1 | a7 | `git grep -n migrate_case <commit> -- crates` at 562bc154 and at the head before the addendum | no line at either | the acceptance (a7); ADR 0942 | no line | 1 | code verification |
| NC1 | a4 | `nc1_the_comparison_sees_a_different_mesh`: `mesh_differences` of R2's file against the generator mesh of R2 with grading 1.0, and E2's loop on the same pair | at least one difference each | rule 16 (a negative control) | non-empty | 1 | code verification |
| DE | a8 | unedited: `rcfd-workspace` and `rcfd-mcp` `--lib`; `rcfd-mcp` `build_mesh_f1088` (its C6 (a) asks for `box_2d`, still not a family), `build_mesh_same_transform_f1088`, `define_region_f1027`, `inspect_mesh_f1023`, `mesh_setup_f272`, `default_f1`; `rcfd-api` `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes` | 0 failed | rule 3; the acceptance (a8) | 0 failed | 1 | unchanged default output |
| G1 | a8 | the tool-list and golden tests, unedited, the golden unedited: `rcfd-mcp` `project_list_f270`, `tool_list_f275`, `golden_every_tool_f1001`, `doc_counts_f1021`, `inspect_mesh_list_f1023` | 0 failed | rule 3; the acceptance (a8) | 0 failed | 1 | unchanged default output |
| B1 | a8 | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unedited | pass | rule 3; the acceptance (a8) | pass | 1 | unchanged default output |
| N1 | a8 | `git diff --stat 562bc154 <head before the addendum>` names only this ADR, `crates/rcfd-workspace/src/build.rs`, the new test file, its mutation patch, `docs/mcp-tools.md` and `docs/roadmap/proposals/1008-F-1091.json`; the committed patch passes `git apply --check` at that head without its first line | none else; applies | rule 2; rule 3; rule 9; the brief (files owned) | none else; applies | 1 | unchanged default output |

The fixed commits of N1 and T1 are this work's base 562bc154 and its own head, never `origin/main` (the brief; ADR 0996).
The addendum's own commit changes this ADR alone, which N1 lists.

**The registered run**, each command once, in the worktree, with
`CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1091-build-recipes-annulus-pipe-scratch\target` and `CARGO_BUILD_JOBS=8`,
on the commit of the code, the test file and its patch:

0. by rule 7: `cargo fmt -p rcfd-workspace -p rcfd-mcp --check`; `cargo clippy -p rcfd-workspace -p rcfd-mcp
   --all-targets -- -D warnings`; `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` (the binaries some named
   tests start; a build, not a check);
1. `cargo test -p rcfd-mcp --release --test build_mesh_annulus_pipe_f1091 -- --test-threads=1 --nocapture` (A1 to A5,
   E1 to E3, NC1);
2. `cargo test --release --no-fail-fast --lib -p rcfd-workspace -p rcfd-mcp`; `cargo test -p rcfd-mcp --release
   --no-fail-fast --test build_mesh_f1088 --test build_mesh_same_transform_f1088 --test define_region_f1027 --test
   inspect_mesh_f1023 --test mesh_setup_f272 --test default_f1`; `cargo test -p rcfd-api --release --no-fail-fast --test
   native_mesh_f1087 --test case_hashes_w48u --test w48v_case_hashes` (DE);
3. `cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test tool_list_f275 --test
   golden_every_tool_f1001 --test doc_counts_f1021 --test inspect_mesh_list_f1023` (G1);
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
5. after the proposal commit: `git diff --stat 562bc154 HEAD`, `git apply --check` of the committed patch without its
   first line (N1), `git grep -n migrate_case 562bc154 -- crates` and `git grep -n migrate_case HEAD -- crates` (T1);
   `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1145
   docs/roadmap/proposals/1008-F-1091.json`; `python scripts/process_report.py --check`.

A command of more than two minutes runs in the background and is waited for. A test that fails on a file refused by the
operating system under the shared machine's load is reported as such, not run again.

## Negative controls and mutations (rule 16)

NC1 above, and A2's five refusals (each must refuse, so a tool that accepts everything fails A2). Each mutation is applied
alone to a `git archive` copy of the head in the scratch folder by an exact text replacement in `build.rs`, built with
`--target-dir` a scratch `target/mutation`, and the named test run once; each must fail. Before any run, each mutation
is checked to compile.

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| MU1 (committed) | `annulus_3d_stage`'s `counts` without the three `_right` names | the stage file's `recipe_counts` and the reply's; no mesh changes, verify rebuilds with the same counts | A1 |
| MU2 | `annulus_3d_interface`'s `params` without `ny_right` | a call with `ny_right` is refused | A1, E1 |
| MU3 | `build_family` sets `grading = 1.0` in the generator's case after the call's params | every graded build differs (cavity_2d unchanged: its grading is 1) | E1 |
| MU4 | the verify rebuild uses the counts `nx`, `ny` whatever the family | verify of a 3-D family compares unequal bytes | A5 |
| MU5 | the reply's `provided.recipe_counts` lists only `nx`, `ny` | the reply of a 3-D family | A1 |
| MU6 | the `annulus_3d_sector` family drives the generator `annulus_3d` | the build is refused (`sector_angle` with another generator) | A1, A3 |

MU1 is committed as `crates/rcfd-mcp/tests/build_mesh_annulus_pipe_f1091.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test build_mesh_annulus_pipe_f1091
a1_each_family_builds_and_records_its_parameters`.

## Decision rule

**Done** for F-1091 if every check A1 to A5, E1 to E3, T1, NC1, DE, G1, B1 and N1 holds in its registered run with no
amendment, the defaults are bit-identical and each mutation MU1 to MU6 is caught by a registered check. **Partial**
otherwise. A miss is recorded with its number and its diagnosis, kept as an ignored `*_known_miss` record with its limit
(rule 2).

## Not covered

The tool description in the tool-list goldens (D4, the open question below). The translator (F-1102) and refine and
coarse on built meshes (F-1099). Cases with `[mesh.transform]` on the six generators: the inventory holds none (the E1
case part gives both sides the case's transform, as ADR 0994's C7c, if one appears). Families of other items
(`annulus_3d_cylindrical_interface`, `annulus_3d_sector_cylindrical_interface`: the rotor-stator item F-1093; `box_2d`
and the other 2-D blocks: F-1090).

## Open questions for the maintainer

1. **The tool description of `build_mesh`.** It names `cavity_2d` as the only family; with this work the tool takes
   seven. (a) Leave it until the families of stage M1 are in, then change it once with the maintainer's word; (b) change
   the description and the `family` and `params` descriptions now, in a commit of its own, re-recorded by the lead with
   the maintainer's word (it changes an entry of the golden, so it is not of the class approved in advance by rule 3);
   (c) make the description name no families and point to the refusal's list. Recommendation: (b), at the merge of this
   item, as the brief allows; this work leaves the description unchanged (rule 6: a golden change is not taken).

## Amendment 1 (2026-12-05): A3's key test was defective; A3b

Written after the registered run of 40bcfaf5c and before any code or run of A3b. A3 missed on one part only: "the K_file
of R6 and of R7 holds no key whose name contains `periodic`" was false for both. Every other part of A3 was met in that
run (the pairs in the file, partners, rotation bits, `Simulation::new` a result). Diagnosis, read in
`crates/rcfd-core/src/settings.rs` lines 524 to 551: `SettingsTree::new` fills its data with the schema's defaults and
`to_json` returns that data, so the data of every case holds `mesh.periodic_x`, `mesh.periodic_y` and `mesh.periodic_z`
(false) whether or not the case text names them. The check as written could not hold for any case; it is a defect of the
set-up, not of the code. A3 stays in the file as an ignored record of the registered run (rule 2), its limit unchanged.

**A3b**, the corrected check, in the same test file, `a3b_pairs_are_carried_in_the_file_no_periodic_setting`: A3's
items unchanged, with the key part replaced by: the K_file of R6 and of R7 sets no periodic key to anything but its
default, that is, deleting from its data every key whose name contains `periodic` (at any depth) and reading the result
again with `Case::from_json_in` against the case's folder gives the same data. Limit: every item as stated. Source: the
acceptance (a2). Estimate: as stated. Margin 1. Kind: code verification. Run once:
`cargo test -p rcfd-mcp --release --test build_mesh_annulus_pipe_f1091 a3b_pairs_are_carried_in_the_file_no_periodic_setting
-- --exact --test-threads=1 --nocapture`, on the commit that adds it and marks A3 ignored. By the decision rule an amendment
makes the outcome partial whatever A3b gives. MU6's catcher is A1 (A3 failed without the mutation, so its failure under
MU6 does not count as a catch).

## Addendum 1: results (2026-12-05)

The registered run, steps 0 to 4, on 40bcfaf5c (code, test file and patch); A3b by amendment 1 on acc4e1708; step 5 on
8cdf4f40a (the proposal commit), with `CARGO_TARGET_DIR` the scratch `target` and `CARGO_BUILD_JOBS=8`, release profile.
Each command once, except as stated under "Deviations".

| Check | Limit | Measured | Met |
|---|---|---|---|
| A1 | 6 of 6 families as stated | 6 of 6 (recipe params, defaults tagged, native recipe, `recipe_counts` in file and reply, cells, faces, content hash) | met |
| A2 | 5 of 5 refused as stated, 0 bytes changed | 5 of 5, each 1003 at its pointer with today's text, 0 files changed | met |
| A3 | every item as stated | the pairs met (theta_min and theta_max `Cyclic`, partners, rotation about z of +0.6981317007977318 and -0.6981317007977318 rad, bits equal to G0's; zmin and zmax `Cyclic`, partners, no rotation), `Simulation::new` a result for R6 and R7; "no key containing periodic" false for both (set-up defect, amendment 1) | MISSED |
| A3b | every item as stated | all items met for R6 and R7 | met |
| A4 | as stated | `plane_out` (1256, 64, Wall) and `plane_in` (1320, 96, Wall) in the file and in G0; `Simulation::new` of R4's K_file with its `[mixing_plane]` a result | met |
| A5 | 6 of 6 equal, 0 bytes changed | 6 of 6 equal, 0 files changed | met |
| E1 | 0 differences in every K, 0 refusals, the 11 named among the K | 12 cases (cylinder-re100, cylinder-re200, `naca0012-ogrid.recipe.toml`, the `docs/case-schema.md` block 5e0e9f3117df3e10, R1 to R8), 0 differences, K_file hash equal in all 12, none missing | met |
| E2 | 0 differing values in every K | 0 in all 12 | met |
| E3 | every pair equal, 0 refusals, R1 to R8 in the set | 10 runs (cylinder-re100, cylinder-re200, R1 to R8), 10 equal (steps 60 each); the recipe file and the docs block do not start on the generator path (no boundary condition for their patches), so they are not in the set | met |
| T1 | no line at either commit | none at 562bc154, none at 8cdf4f40a | met |
| NC1 | at least one difference each | 6 differences listed by `mesh_differences`; E2 loop [1899, 1436, 680, 256] differing values | met |
| DE | 0 failed | `--lib` 18 and 28 passed; the six `rcfd-mcp` files and the three `rcfd-api` files passed (F-1088's four ignored records not run) | met |
| G1 | 0 failed | 5 files, 15 tests passed, the golden unedited | met |
| B1 | pass | 3 passed, 1 ignored (its own) | met |
| N1 | none else; applies | `git diff --stat 562bc154 8cdf4f40a` names the six registered files only; the patch applies | met |

Rule 7 checks: `cargo fmt --check` and `cargo clippy --all-targets -D warnings` of `rcfd-workspace` and `rcfd-mcp`
passed on 40bcfaf5c and again on acc4e1708; `cargo test -p rcfd-cli --release --test docs_site` 2 passed;
`python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1008-F-1091.json`: "F-1091: todo ->
partial; gap set"; `python scripts/process_report.py --check`: one failure, `docs/adr/index.md` not current (a generated
file, the lead's, rule 9).

**Mutations**, each alone on a `git archive` copy of 40bcfaf5c with `--target-dir` a scratch `target-mutation`; each
compiled. MU1 (the committed patch, applied without its first line): A1 failed (R4's `recipe_counts`). MU2: A1 failed (R3
refused) and E1 failed. MU3: E1 failed (9 of 12 cases differ: every graded one). MU4: A5 failed (5 of 6 unequal; R1, a
2-D family, equal). MU5: A1 failed. MU6: A1 failed; A3 also failed, which does not count (A3 fails without it). 6 of 6
caught by a registered check.

**Deviations.** `cargo fmt --check` ran once before the code commit (on the same text) and again in step 0. The
`roadmap_proposals.py check` ran once before the proposal commit and again in step 5 after a wording fix of the note.
A3 missed on its set-up; amendment 1 registered A3b before its code and its one run. Nothing else was run again.

**Not run.** The translator (none exists). The tool description of `build_mesh` was not changed (open question 1).

Size (actual): partial; 1; 0; 1; 230000

**Decision by the registered rule: partial.** Every check of the acceptance holds, the defaults are bit-identical and 6 of 6
mutations are caught, but A3 passed only in its amended form A3b, and the rule asks for every clause in its registered run
with no amendment.

## For the lead: roadmap entries

> Status: partial.

> Note: ADR 1008, 2026-12-05, partial: build_mesh takes the six families cylinder_ogrid, annulus_3d, annulus_3d_interface, annulus_3d_stage, annulus_3d_sector and pipe_sweep with every generator option as a parameter; on 12 cases (4 of the inventory, one of them a mesh recipe file, and 8 registered) the built file equals the generator mesh with 0 differences (E1, E2) and all 10 runs of the cases that start give the generator's bits on it (E3), the pairs theta_min / theta_max and zmin / zmax are in the file and a mixing_plane case starts on the built stage mesh; A3 missed on a defective key test (the case data holds every schema default) and its corrected A3b was met by amendment 1; 6 of 6 mutations caught; defaults bit-identical.

> Gap: Every check of ADR 1008 holds, but A3 (the pairs need no case key) passed only in its corrected form A3b of amendment 1, after A3's key test was found defective; the registered rule needs a run with no amendment. The build_mesh tool description still names cavity_2d alone (a golden edit that waits for the maintainer).

No follow-up item: the remedy is a further registration of F-1091 under rule 13 that runs ADR 1008's checks once with
A3b in place of A3 and no amendment, as ADR 0994 did for F-1088.
