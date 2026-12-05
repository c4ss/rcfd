# ADR 1084: F-1080 registration: diagnostic SD, free rigid-body motions of a solid model found before the solve

Status: **REGISTERED 2026-12-05, written before any code of F-1080 and before any run of its checks.** Before this text
nothing of F-1080 was written in the repository and nothing of it was compiled or run: the files under "What was read" were
read; at the base the set-up build `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` was run (exit 0),
`rcfd solid <seed> --check` and `rcfd solid <seed>` (the base binary, which does not contain SD) were run on the candidate
seeds in the scratch folder, with the output quoted below, and the seven tests that pin the solid schema (finding 1) were
run at the base to record their digests. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1080-solid-rigid-modes-diagnostic.md` ([the brief](briefs/f1080-solid-rigid-modes-diagnostic.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1080-solid-rigid-modes-diagnostic`, fixed base e11c9b7fa8f8202324bc9e63c115bdd583a9e8c3 (e11c9b7f, the lead's brief
commit on main 97400258; never `origin/main`). Scratch folder `E:/projects/cfd/w49i-work/f1080-solid-rigid-modes-diagnostic-scratch`
with its own `CARGO_TARGET_DIR` (`target`), `TMP` and `TEMP` (`tmp`), `CARGO_BUILD_JOBS=8`. Step 0 at the base:
`python scripts/fmt_check.py rcfd-api rcfd-mcp` exit 0 and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`
exit 0.

Size (agent): done; 0; 0; 1; 260000

**Stop after this registration (rule 2, the lead's instruction for this item).** The acceptance speaks of "the schema
golden" as one additive edit. No golden file holds the solid case schema: seven existing tests pin digests of it
(finding 1), and the optional key changes all seven. That is not the one golden edit the acceptance names, so no code is
written until the maintainer answers question 1 below. The design, checks and run below are registered for the answer
recommended there, option (a); another answer is followed by an amendment before any code.

## The item

F-1080, acceptance (from `docs/roadmap.json`, read by a script): "Every limit not stated here is registered in the ADR
before the run. validate_case on a solid case runs rcfd_fem::constraint::check_rigid_body_motions before any solve and
reports SD001 (error) for a static, transient or harmonic model with a free rigid-body motion of a connected part, naming
the part by a node and its node count and the free motions, SD101 (warning) for a modal analysis with free rigid modes that
the case does not declare free-free, and SD102 (warning) for a part touched by no support, constraint, load or coupling
surface; a solid case may declare free-free on its modal analysis by an optional key. Checks: a bar with no support, a bar
with one pinned node (rotation about it free), a two-part mesh with one part supported and the cantilever of F-386 give
SD001 with the expected count, SD001 on the free part only, and nothing respectively; the message equals the solver's
RigidBodyMotionFree count on the same model; solid_check and solid_run keep their results. The schema golden gains only the
new keys; that golden edit is additive and needs the maintainer's approval."

Clauses: **a1** the check runs in validate_case on a solid case, before any solve; **a2** SD001 for static, transient and
harmonic, naming part node, node count and free motions; **a3** SD101 for an undeclared modal analysis; **a4** SD102 for
an untouched part; **a5** the optional free-free key; **a6** the four models (bar free, bar pinned, two parts, cantilever);
**a7** the message equals the solver's count on the same model; **a8** solid_check and solid_run keep their results;
**a9** the schema golden gains only the new key, an additive edit for the maintainer.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 1018 in full (the reading list). Code at e11c9b7f:
`crates/rcfd-api/src/validate_case.rs` in full (1001 lines; `solid` at lines 839 to 937); `crates/rcfd-fem/src/constraint.rs`
in full (`prescribed_equations`, `parts`, `check_rigid_body_motions`, `RIGID_TOLERANCE = 1e-10`, `gram`, `rigid_row`);
`crates/rcfd-fem/src/error.rs` lines 225 to 260 and 405 to 430 (`RigidBodyMotionFree` and its text);
`crates/rcfd-fem/src/modal.rs` lines 200 to 260 (a modal analysis with free rigid motions takes an automatic shift);
`crates/rcfd-fem/src/solve.rs` lines 185 to 260 (`solve_static` calls `check_rigid_body_motions` before assembly);
`crates/rcfd-fem/src/mpc.rs` lines 55 to 75 (`uses_transformation`); `crates/rcfd-fem/src/model.rs` lines 60 to 90 (`DofMap`),
498 to 540 (`Constraint`), 741 to 830 (`Load`); `crates/rcfd-api/src/solid_case.rs` lines 1 to 1360 (the schema, `SolidCase`,
`SolidSetup`, `parse_toml_in`, `semantic_errors` to line 1080, the file mesh build), 3411 to 3560 (`[harmonic]`,
`[transient]`, `DynamicAnalysis`); `crates/rcfd-mcp/src/solid.rs` lines 110 to 175 (`solid_check`);
`crates/rcfd-cli/src/cmd_solid.rs` lines 1 to 240; `crates/rcfd-mcp/src/project.rs` lines 443 to 451 and 712 to 776 (the
tool); the solid parts of `crates/rcfd-mcp/tests/validate_case_corrected_f1032.rs` (lines 190 to 245 and 585 to 730) and its
seed `s00.toml`; the schema digest code of the seven tests of finding 1; `crates/rcfd-api/src/features.rs` lines 670 to 720,
`crates/rcfd-api/src/feature_catalogue.rs` lines 80 to 130, `feature_registry_f1108.rs` lines 200 to 240 and
`list_features_f1026.rs` lines 30 to 90 (they read the schema live and pin no digest); ADR 1002 lines 55 to 80 and ADR 0949
(its D5, the precedent of a schema digest edit); `crates/rcfd-api/tests/solid_cases/cantilever_hex8.toml`, `bar_hex8.toml`,
`gmsh_uniaxial_v22.toml`, `solid_cases_si/harmonic_bar_tip.toml` and `transient_bar.toml`; the example projects' cases (none
is a solid case).

No published source is needed and none is used. The one algorithm is `check_rigid_body_motions` of ADR 0275 (D5 and its
arithmetic 1 to 3), called as it is; the counts below are derived from its rows `rigid_row` by first principles.

## Finding 1: the schema golden is seven digest tests

`solid_case::schema()` is pinned by digests (FNV of its JSON Schema text, some with earlier items' keys removed) in seven
existing tests of `crates/rcfd-api/tests`: `f616_superelement_case_default_bits.rs` `s1_schema_without_the_keys`;
`solid_case_reduction_keys_f889.rs` `s1_schema_without_the_new_keys`; `solid_case_fan_blade_f593.rs` `g_schema_and_page`;
`solid_case_hyperelastic_f621.rs` `g_schema_and_page`; `solid_case_nonlinear_default_bits_f973.rs` `s0_schemas_unchanged`;
`solid_node_set_selectors_f1028.rs` `a1_schema_gains_only_the_new_keys`; `solid_case_nl_transient_f1142.rs`
`s1_schemas_gain_only_the_new_keys`. None removes `analysis.free_free`, so a key under `[analysis]` changes the digest each
of them compares. `intermediate_schema()` and `nonlinear_schema()` are not changed. No other pinned file changes: the
feature registry and the list_features catalogue read the schema live and see no new table; no shipped example is a solid
case (V7 of ADR 1018 is unchanged); the F-1032 solid seeds s01 to s03 fail their build (SD needs a built model) and s00 is
clamped at its root and loaded (no SD code expected; check E1). The base state of the seven tests was recorded by
`cargo test -p rcfd-api --release` of the seven files filtered on `schema`, log `base-digests.log` in the scratch folder:
all seven pass at e11c9b7f (7 passed, 0 failed). Printed there: the whole `schema()` digest R0 = 0x979a761322874b6d and
`intermediate_schema()` 0xa2522fa6b9efe42a (F-973 S0, F-1028 A1, F-1142 S1); F-616 S1 0x6815dd29bda83d62; F-889 S1
0x3ec6a70829a1e5d2; F-1028 A1 less its eight keys 0xa82e677d48228c0a; F-593 G1 procedures 0xae3c092e547be3ed and
0x4211527325044547; F-621 G1 procedures 0x72d0c562b8a484fd and 0x9dc410d8122f6237, less F-593's additions
0xc01afe058f94d1ca and 0x12e2175f7491b4aa.

## Design (for option (a) of question 1)

**D1. The key.** `analysis.free_free`, `Schema::boolean(false)`, doc "modal: the case declares a free-free analysis (its
free rigid-body modes are meant; validate_case raises no SD101)". A case without it reads `false`; nothing of the build, the
run or its outputs reads the key, so every solid run keeps its bits. Given with `type` other than `modal` it is refused by
`semantic_errors` at `analysis.free_free` with "applies to type = modal" (only a file that gives the key can reach it).

**D2. Where SD runs.** A new module `crates/rcfd-api/src/validate_case_sd.rs` (`pub mod validate_case_sd;` in `lib.rs`),
with `pub fn diagnostics(case: &SolidCase, text: &str) -> Vec<Value>`; in `validate_case.rs` one added line in `solid`, after
the build's `match` and before the region checks: `out.extend(crate::validate_case_sd::diagnostics(&case, input.text));`. No
existing line of `validate_case.rs` is changed or removed. `diagnostics` builds the case (as `solid` does, inside
`catch_unwind`); a build that fails gives no SD code (VS110 already reports it). Nothing is solved: the module calls
`prescribed_equations`, `parts` and `check_rigid_body_motions` of `rcfd_fem::constraint` only.

**D3. Scope** (taken on the maintainer's standing instruction of 2026-11-11, take the recommendation). SD runs on a built
case whose setup has no superelements, no reduction and none of the tables of ADRs 0863, 0867, 0869, 0872 and 1002, whose
dynamic table is none, `[harmonic]` or `[transient]`, and whose model does not use the transformation
(`rcfd_fem::mpc::uses_transformation` false: displacement constraints only). The analysis is `harmonic` or `transient` by
that table, else `static` or `modal` by `analysis.type`. Any other case gets no SD code (see "Not covered").

**D4. SD001 and SD101.** `fixed = prescribed_equations(model, &[])`; then repeatedly `check_rigid_body_motions(model,
&fixed)`: on `RigidBodyMotionFree { part_node, part_nodes, count, motion }` one diagnostic, then every equation of every node
of that part (by `parts`) is added to `fixed` and the check runs again, so each free part is reported once, the first exactly
as the solver reports it; on `FreeNode { node, .. }` (a node of no element) that node's equations are added with no SD code;
on `Ok` or another error the loop ends. Static, transient, harmonic: code SD001, severity error. Modal with `free_free`
false: SD101, warning; modal with `free_free` true: nothing. The object is ADR 1007 D9's (`code`, `severity`, `check`
`rigid_modes`, `path`, `region` null, `message`, `suggestion`, `line` where the path is in the file) with `part_node`,
`part_nodes`, `free_motions` (the count) and `motion` added. The message is the solver's own text, `err.to_string()`; it
names the part by its smallest node and its node count, the count of free motions and one free motion. Path: SD001
`constraints`, SD101 `analysis.type`.

**D5. SD102.** For every part (by `parts`, in the order of its smallest node), warning SD102 at path `mesh` when none of
its nodes is a node of: a displacement constraint's node set, an elastic support's set, a load's set (node set, or the nodes
of the faces of a surface set); a load with no set (gravity, centrifugal) touches every part. Message: "the part containing
node {n} ({k} nodes) is touched by no support, constraint, load or coupling surface", with `part_node` and `part_nodes`.
SD102 is not raised for a modal analysis declared free-free (taken on the standing instruction: such an analysis has no
support or load by intent; options were to raise it always, or not on a declared free-free analysis, recommended). Within
the scope of D3 no coupling surface exists (superelements are out of scope).

## The seeds

New test file `crates/rcfd-api/tests/solid_rigid_modes_f1080.rs` (header `ADR 1084`, `F-1080`) and its seed folder
`crates/rcfd-api/tests/solid_rigid_modes_f1080/`. The bar is the box generator, Hex8, lengths [1.0, 0.1, 0.1], divisions
[10, 1, 1], steel E = 2.0e11, nu = 0.3, density 7850, outputs empty. `two_cubes.msh` (Gmsh 2.2 ASCII, written for this item):
cube A [0, 1]^3 (nodes 1 to 8) and cube B [2, 3] x [0, 1] x [0, 1] (nodes 9 to 16), one Hex8 each, physical volume `solid`,
quads `a_xmin`, `a_xmax`, `b_xmax`. Each seed was run with the base binary before this text:

| Seed | Model | Expected SD codes | `rcfd solid` at the base |
|---|---|---|---|
| sd01 | bar, no constraint, tip traction on `xmax`, static | SD001, part node 0, 44 nodes, 6 | "ok (static, 44 nodes, 10 elements)"; run: "the part containing node 0 (44 nodes) has 6 unconstrained rigid-body motion(s)" |
| sd02 | sd01 with node set `pin` (the node at the origin) held in x, y, z | SD001, 0, 44, 3 | run: "node 0 (44 nodes) has 3 unconstrained" |
| sd03 | two cubes, `a_xmin` held in x, y, z, tractions on `a_xmax` and `b_xmax`, static | SD001 on B only: part node 8, 8 nodes, 6; no SD102 | "ok (static, 16 nodes, 2 elements)"; run: "node 8 (8 nodes) has 6 unconstrained" |
| cantilever | `crates/rcfd-api/tests/solid_cases/cantilever_hex8.toml`, read in place | none | "ok (static, 2025 nodes, 1280 elements)" |
| sd04 | sd03 without the load on B | SD001 and SD102 on B (part node 8, 8 nodes); nothing on A | run: "node 8 (8 nodes) has 6 unconstrained" |
| sd05 | bar, no constraint, no load, modal, 8 modes | SD101 (0, 44, 6) and SD102 (0, 44) | "ok (modal, ...)"; the run completes (automatic shift) |
| sd06 | sd05 with `free_free = true` | none | refused at the base: "analysis.free_free: unknown setting" |
| sd07 | sd01 with `[transient]` (time_step 1e-6, steps 1, modes 1) | SD001 (0, 44, 6) | "ok (transient, ...)"; the run completes |
| sd08 | sd01 with `[harmonic]` (modes 8, frequencies [100.0]) | SD001 (0, 44, 6) | "ok (harmonic, ...)"; the run completes |
| sd09 | sd02 with `free_free = true` on a static analysis | VS100 at `analysis.free_free`; no SD code | refused at the base (unknown setting) |

The transient and harmonic runs of the free bar complete at the base (the modal paths take free modes); SD001 flags them as
the acceptance asks.

**Arithmetic beforehand.** The bar has 11 x 2 x 2 = 44 nodes in one part, smallest node 0. With nothing prescribed the
rigid-motion Gram matrix is zero, `lmax <= 0`, so all 6 eigenvalues count: 6. With one node held in x, y, z the three rows
`rigid_row(c, y)` of that node are independent and span 3 of the 6 dimensions; the other 3 (the rotations about the node)
have Gram eigenvalue 0: 3. Cube A held in x, y, z at four non-collinear nodes of `a_xmin` has full rank (0 free); B has
nothing: 6, 8 nodes. The cantilever (ADR 0433 D2 support): `x` on the 25 nodes of `xmin` (varying y and z) holds
translation x and the rotations about y and z; `y`, `z` at (0, 0, h/2) hold translations y and z; `z` at (0, h, h/2) with
the other `z` at a different y holds the rotation about x: 0 free.

## Checks

The new test file calls `rcfd_api::validate_case::validate` with `solid: true` on each seed (TOML text, its folder as
`base_dir` and `root`, `confine` accepting), prints its numbers and `met` or `MISSED` per row before its one assertion. "SD
codes" are the diagnostics whose code starts with `SD`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a2, a6 | sd01: SD codes (`c1_bar_without_support`) | exactly one, SD001 error, part_node 0, part_nodes 44, free_motions 6 | the acceptance (a6); the arithmetic above | as the limit | 1 | code verification |
| C2 | a2, a6 | sd02 (`c2_bar_pinned_at_one_node`) | exactly one, SD001, 0, 44, 3 | the acceptance (a6, rotation about it free); the arithmetic above | as the limit | 1 | code verification |
| C3 | a2, a6 | sd03 (`c3_two_parts_one_supported`) | exactly one, SD001, part_nodes 8, free_motions 6, its part_node a node of B (x >= 2) | the acceptance (a6, SD001 on the free part only) | as the limit | 1 | code verification |
| C4 | a6 | the cantilever (`c4_cantilever_gives_nothing`) | 0 SD codes and 0 errors | the acceptance (a6, nothing) | 0 | 1 | code verification |
| C5 | a2 | sd07 and sd08 (`c5_transient_and_harmonic`) | exactly one each, SD001, 0, 44, 6 | the acceptance (a2) | as the limit | 1 | code verification |
| C6 | a3, a5 | sd05 and sd06 (`c6_modal_declared_or_not`) | sd05: one SD101 warning (0, 44, 6), no SD001; sd06: 0 SD codes | the acceptance (a3, a5) | as the limit | 1 | code verification |
| C7 | a4 | SD102 (`c7_untouched_parts`) | sd04: SD001 and SD102, both with a part_node of B, none of A; sd05 one SD102 (0, 44); 0 SD102 in sd01, sd02, sd03, the cantilever, sd06 | the acceptance (a4); D5 | as the limit | 1 | code verification |
| C8 | a7 | the 7 SD001 or SD101 of sd01, sd02, sd03, sd04, sd05, sd07, sd08 against `rcfd_fem::solve::solve_static` of the same built model with `StaticOptions::default()` (`c8_message_equals_the_solver`) | 7 of 7: the solver returns `RigidBodyMotionFree` with equal part_node, part_nodes and count, and the message equals its text | the acceptance (a7) | 7 of 7 | 1 | code verification |
| C9 | a5 | sd09 and the schema node (`c9_the_key`) | VS100 at `analysis.free_free`, no SD code; `analysis.free_free` boolean, default false | the acceptance (a5); D1 | as the limit | 1 | code verification |
| C10 | a1 | the seed folder copied to the scratch folder, every seed validated there (`c10_nothing_is_written`) | 0 files changed, added or removed | the acceptance (a1, before any solve); ADR 1007 a9 | 0 | 1 | code verification |
| G1 | a9 | `schema().to_json_schema()` less `properties.analysis.properties.free_free` (and its `required` entry, if any): digest equal to R0 = 0x979a761322874b6d (finding 1); `intermediate_schema()` digest equal to 0xa2522fa6b9efe42a (`g1_schema_gains_only_the_key`) | equal, both | rule 3 (additive golden edit) | equal | 1 | unchanged default output |
| G2 | a9 | the seven tests of finding 1, once on the code commit | each fails at its digest assertion alone; any other failure in them is a miss | rule 3; finding 1 | 7 of 7 | 1 | unchanged default output |
| E1 | a8, a1 | existing files: `cargo test -p rcfd-mcp --release --test solid_tools_f405 --test validate_case_f1032 --test validate_case_corrected_f1032 -- --test-threads=1` | 0 failed; passed and ignored as at e11c9b7f | rule 2; rule 7; the acceptance (a8) | 0 failed | 1 | unchanged default output |
| E2 | a8 | `cargo test -p rcfd-api --release --test si_solid_case_default_bits --test si_solid_case_dynamic_default_bits --test sb_solid_case` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" (exact) | 0 failed | 1 | unchanged default output |
| DE | all | `cargo test --release --lib -p rcfd-api -p rcfd-mcp`; `cargo test -p rcfd-api --release --test baseline_hashes` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| N1 | a9 | at the head H: `git diff --stat e11c9b7f H` names only the owned files; `git diff --numstat e11c9b7f H -- crates/rcfd-api/src/validate_case.rs` is 1 added, 0 deleted; no existing file under `crates/*/tests` differs | as stated | rule 2; rule 3; the brief's owned files | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**Owned files, and no other:** this ADR; `crates/rcfd-api/src/validate_case_sd.rs` (new); one line in
`crates/rcfd-api/src/lib.rs`; one line in `crates/rcfd-api/src/validate_case.rs`; in `crates/rcfd-api/src/solid_case.rs`
the key of D1 and its refusal; `crates/rcfd-api/tests/solid_rigid_modes_f1080.rs`, its seed folder and its mutation patch
(new); `docs/roadmap/proposals/1084-F-1080.json`. The seven digest constants are not edited on the branch: under option (a)
they are the additive golden edit the lead re-records at the merge (rule 3), with G1 and G2 as its evidence.

**The registered run**, each command once, in the worktree, on the code commit C:
`python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings` before C; then
`cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; `cargo test -p rcfd-api --release --test solid_rigid_modes_f1080 -- --test-threads=1 --nocapture` (C1 to C10, G1); G2; E1; E2; DE; the mutations on a copy; after the results commit: N1,
`cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check --start 1159 docs/roadmap/proposals/1084-F-1080.json`,
`python scripts/process_report.py --check`.

## Negative controls and mutations (rule 16)

Negative controls: the cantilever (C4), sd06 (declared free-free), sd03's supported cube A (C3, C7), the F-1032 seed s00
(E1). Each mutation is run once on a new `git archive` copy of C in the scratch folder (`copy1084`, a path without the word
"tests") with `--target-dir target/mutation`, `git diff --stat` checked before each and the mutated text checked present,
compiled first (`cargo test --no-run` of the new file; a mutation that does not compile is not a run), the named catcher only.

| Id | Mutation | Caught by |
|---|---|---|
| MU1 | D4: `free_motions` and the message's count taken as 6 always | C2 |
| MU2 | D4: the modal branch removed (a modal analysis gives SD001) | C6 |
| MU3 | D4: `free_free` not read | C6 |
| MU4 | D5: load sets do not touch a part | C7 |
| MU5 | D4: `part_node` reported as 0 always | C3 |
| MU6 | D3: `[transient]` and `[harmonic]` out of scope | C5 |

MU2 is committed as `crates/rcfd-api/tests/solid_rigid_modes_f1080.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test solid_rigid_modes_f1080 c6_modal_declared_or_not`.

## Decision rule

Done for F-1080 if every check of this record (C1 to C10, G1, G2, E1, E2, DE, N1) is met in its registered run with no
amendment, the defaults are bit-identical (E1, E2, DE) and each mutation MU1 to MU6 is caught by its named check; partial
otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial. The additive golden
edit waiting for the maintainer does not change the verdict.

## Not covered

SD on cases outside D3 (superelements, reduction, buckling, pre-stressed or rotating modes, cyclic modes, nonlinear, direct
harmonic, the analyses of ADR 0872) and on models with linear constraints, rigid sets, cyclic constraints or elastic
supports (the transformation path has its own check); nodes of no element (D4 holds them silently; the solver's FreeNode
error is unchanged); `docs/solid-case-file.md` and `docs/mcp-tools.md` are not edited (not owned by the brief); the
Studio.

## Open questions for the maintainer

1. **The schema golden** (finding 1). The key changes the digests of seven existing tests, not one golden. Options: (a) add
   `analysis.free_free` to `schema()` as D1, and the lead re-records the seven digest constants at the merge as one additive
   golden edit, with G1 (the schema less the key equals the base) and G2 (each test fails at its digest alone) as evidence
   (recommended: it is what the acceptance describes, the change adds one key and nothing else, and ADRs 0852 and 0949 had
   the same edit of these constants approved); (b) read the key from the raw file outside `schema()`, as `rotating.campbell`
   is read (ADR 0920 D1): no pinned file changes, but the key is unknown to the schema, `rcfd schema`, list_features and the
   spec of validate_case, against the acceptance's "the schema golden gains only the new keys"; (c) a new table split out
   with its own schema, as `[mass_properties]` (ADR 1028 D2): no digest changes, but it is not a key of the modal analysis
   and the feature registry's check A2 of F-1108 needs every table in the catalogue, a further pinned file. Not taken here
   (rule 6: it changes a golden); the work stops after this registration until the answer.
