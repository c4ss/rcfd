# ADR 1020: F-1098 registration: the benchmark registry's mesh recipes as build_mesh families, and a registry case on a built file

Status: **REGISTERED 2026-12-05, written before any code of F-1098 and before any run of its checks.** Before this text
nothing of F-1098 was written in the repository. On the lead's instruction for this brief, after this text was written
and before it was committed, the code and the test were drafted in the worktree (uncommitted) and each planned mutation was
compiled on a scratch copy (compiled only; no test of this registration was run). The branch was at 1444569e (main with
the local merges of the done F-1091 and F-1097 branches and the brief) and `df -h /e` gave 450 GB free on E:. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1098-build-recipes-registry.md` ([the brief](briefs/f1098-build-recipes-registry.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1098-build-recipes-registry`, at
the brief's commit 1444569e. Scratch folder `E:/projects/cfd/w49i-work/f1098-build-recipes-registry-scratch`,
`CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=8`, `TMP` and `TEMP` its `tmp`. Roadmap item F-1098 (deps F-1088,
F-006), scoped by [ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md)
(key `build-recipes-benchmark-registry`, its A2 and the equivalence check E1; its question 15, answer (a)). It adds
families to the tool of [ADR 0988](0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md) (F-1088), beside
those of [ADR 1008](1008-f1091-registration-build-recipes-of-the-annulus-and-pipe-family.md) (F-1091, with
[ADR 1014](1014-f1091-registration-adr-1008-checks-run-again-unamended.md)) and
[ADR 1012](1012-f1097-registration-build-recipes-of-the-solid-box-and-fan-blade.md) (F-1097).

Before this registration, on the base 1444569e, as the brief asks: `cargo test --release -p rcfd-mcp --test
build_mesh_annulus_pipe_f1091` gave 9 passed, 1 ignored, 0 failed; `cargo test --release -p rcfd-workspace --test
build_mesh_solid_f1097` gave 5 passed, 1 ignored, 0 failed.

Size (agent): done; 0; 0; 2; 260000

## The item

The acceptance of F-1098, read from `docs/roadmap.json` by a script (equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. The generator names of MeshRecipe in crates/rcfd-io/src/cases.rs (cavity_2d, channel, box, backward_step) are build families of build_mesh with their parameters, backward_step among them; the registry's case.json files can name a built mesh file instead of a generator; for each registry case the mesh built through the tool equals the registry's mesh bit for bit (content_hash and coordinates) at every resolution the registry lists; the registry's validation tests pass unedited. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **a1** the four generator names of `MeshRecipe` (`cavity_2d`, `channel`, `box`, `backward_step`) are build
families of `build_mesh` with their parameters; **a2** a registry `case.json` can name a built mesh file instead of a
generator; **a3** for each registry case, at every resolution the registry lists, the mesh built through the tool equals
the registry's mesh bit for bit (content hash and coordinates); **a4** the registry's validation tests pass unedited;
**a5** defaults keep their bits: what does not use the new capability gives the bytes it gave before, and
`baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; the roadmap entry of F-1098 (by a script);
ADR 0942 in full; ADR 1012 from its title to its section "Open questions for the maintainer" and its amendment, addendum
and roadmap entries (the newest registration of the same tool, the form followed here); `crates/rcfd-io/src/cases.rs` in
full (333 lines); `crates/rcfd-workspace/src/build.rs` in full (518 lines) and `crates/rcfd-workspace/src/build/solid.rs`
in full (374 lines); in `crates/rcfd-mesh/src/gen.rs` the `Grading` enum and `geometric` (lines 1 to 60), `box_mesh`,
`cavity_2d` and `cavity_2d_rect` (215 to 260), `channel`, `StepSpec`, `StepGrading` and `backward_step_graded` (385 to
520); in `crates/rcfd-io/src/native_mesh.rs` the `NativeMesh` and `Provided` structs, `write_file`, `read_file`,
`has_magic` and `mesh_differences` (lines 92 to 117 and 715 to 835); `MeshTopology` and `Mesh` in
`crates/rcfd-mesh/src/mesh.rs` (lines 128 to 165); the six registry files `cases/*/case.json` (their `mesh` members by a
script); the readers of the registry: `cmd_cases` in `crates/rcfd-cli/src/main.rs` (lines 1120 to 1140) and `list_cases`
in `crates/rcfd-mcp/src/lib.rs` (lines 820 to 850), the only callers of `Registry::load` (no caller of `generate_mesh`
outside `cases.rs`); the tests that name a build_mesh family or read the registry (rule 2): the C6 refusals of
`crates/rcfd-mcp/tests/build_mesh_f1088.rs` (lines 330 to 420), the head and S4 of
`crates/rcfd-workspace/tests/build_mesh_solid_f1097.rs` (lines 1 to 140 and 995 to 1030), the lines of
`build_mesh_annulus_pipe_f1091.rs` that name a family or the valid names, the head and test list of
`crates/rcfd-api/tests/registry_setups_w39a.rs`, the head of `crates/rcfd-turb/tests/step_kepsilon.rs`, the `cases list`
lines of `crates/rcfd-cli/tests/data.rs`, the walks of `crates/rcfd-cli/tests/check_inputs_adr0739.rs` (S10, `.toml`
only) and `crates/rcfd-cli/tests/tutorials.rs` (every directory of `cases/` named in the gallery),
`crates/rcfd-api/tests/case_hashes_w48u.rs` (lines 1 to 140: it hashes every `.toml` and `.json` file under `cases/`, the
example projects and every crate's `tests/fixtures/`, and the `toml` blocks of `docs/`); the build_mesh entry of the golden
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`; the build_mesh row of `docs/mcp-tools.md` and the reads of that
page by `doc_counts_f1021.rs` and `errors_catalogue_adr0730.rs`; `docs/process/tolerances.md` row "Bit-identity of default
output". ADRs 0988 and 1008 were read only where 1012 cites them (not in full).

No published source is used: the work is plumbing that calls existing code unchanged, and every check is an equality of
bits against the registry's own build path or the generators called directly (rule 4: first principles; no vendor
material).

### Arithmetic beforehand

The registry (`cases/*/case.json`, six files) and its resolutions. `generate_mesh(level)` selects an entry of `n` for
`cavity_2d` (clamped to the last) and ignores `level` for the other generators, so the resolutions the registry lists are:
`cavity` (`cavity_2d`, `n` [32, 64, 128], `size` 1.0): three, 1024, 4096 and 16384 cells; `heated_cavity` (`cavity_2d`,
`n` [40, 80], `size` 1.0): two, 1600 and 6400 cells; `channel` (`channel`, `n` [40, 60, 1], `l` [6.28, 2.0, 0.1],
`y_grading` {symmetric 10.0}, `two_d` true): one, 2400 cells; `flat_plate` (`channel`, `n` [100, 60, 1], `l`
[2.0, 0.5, 0.01], `y_grading` {expansion 200.0}, `two_d` true): one, 6000 cells; `backward_step` (`backward_step`, `l_in`
10.0, `l_out` 40.0, `h_in` 8.0, `step` 1.0, `depth` 0.1, `n` [40, 160, 32, 8], no `x_ratio` or `y_ratio`): one,
40 x 32 + 160 x (32 + 8) = 7680 cells; `naca0012`: no generator (`generator` null). That is **8 (case, level) pairs** over
five cases. No registry case uses `box`; its family is checked on the registered input P3 below.

Names already taken in `build_mesh`: `cavity_2d` (F-1088, parameters `nx`, `ny`, `lx`, `ly`, a case generator) and `box`
(F-1097, the solid box). The registry's `cavity_2d` takes `n` (a list of resolutions) and `size`; its `box` is the flow box
of `gen::box_mesh`. A family of the same name cannot hold both, so the four registry families take the prefix `registry_`
(D1, decision Q1 below).

Where a file added by this work could change an existing test: a `.toml` or `.json` file under `cases/`, under an example
project or under a crate's `tests/fixtures/` adds a row to the walk of `case_hashes_w48u.rs`; a new directory of `cases/`
fails `tutorials.rs`; a `toml` block in `docs/` is read by `case_hashes_w48u.rs`. This work adds none of them: the test
writes its registry copies in a temporary folder at run time, and no registry `case.json` is edited.

## Design

**D1. Four families, in a module of their own, with the registry's parameters.** A new file
`crates/rcfd-workspace/src/build/registry.rs`, the child module `registry` of `build`, holds the families (parameters
sorted): `registry_cavity_2d` (`level`, `n`, `size`), `registry_channel` (`l`, `n`, `two_d`, `x_grading`, `y_grading`,
`z_grading`), `registry_box` (`l`, `n`, `x_grading`, `y_grading`, `z_grading`) and `registry_backward_step` (`depth`,
`h_in`, `l_in`, `l_out`, `n`, `step`, `x_ratio`, `y_ratio`). Each parameter but `level` is the key of the same name that
`CaseDef::generate_mesh` reads from `mesh.params`, with the same JSON form (`n` of `registry_cavity_2d` is the list of
resolutions, a grading is `{"symmetric": r}` or `{"expansion": r}`); `level` is the argument `level` of `generate_mesh`
(the index into `n`, clamped as the registry clamps it). `build.rs` keeps its shared code; its set-up edits are exactly
four, each a hunk of `git diff -U0 1444569e <head> -- crates/rcfd-workspace/src/build.rs`: (e1) the line `mod registry;`;
(e2) `family_names` lists the registry names between `FAMILIES`' names and the solid names; (e3) in
`Workspace::build_mesh`, the line that calls `build_family` calls `registry::build` instead when `registry` knows the
family (the write, journal and reply code after it is shared unchanged); (e4) in `verify_built`, after the solid branch, a
recorded registry family is rebuilt by `registry` and compared by the same comparison (`solid::compared`, which is the
flow comparison's reply written once). Nothing else of `build.rs` changes.

**D2. The build is the registry's own code, called unchanged.** `registry::build` makes a `CaseDef` (the struct of
`cases.rs`, every field public) whose `mesh` is `MeshRecipe {generator: <the registry name>, params: <the call's
parameters without level and without null members>, note: None, file: None}` and calls `generate_mesh(level)`. So the
tool's mesh is the registry's mesh by construction, through `gen::cavity_2d`, `gen::channel`, `gen::box_mesh` and
`gen::backward_step_graded` with the registry's own reading of the parameters. No line of `rcfd-mesh` or `rcfd-api`
changes; the dispatch of `generate_mesh` for a case that names a generator is not edited (D5).

**D3. Refusals.** Error 1003, nothing written, as ADR 0988 D5: a parameter not of the family is refused at
`/params/<key>` with the valid names; before the registry's code is called, the values it would index out of range or read
silently as absent are refused at their key: `n` and `l` of `registry_box` not arrays of 3 (the registry indexes
`n[2]`), `n` of `registry_backward_step` not an array of 4, `level` not a non-negative integer, `size` not a number,
`two_d` not a boolean, a grading not `null` and not an object with exactly one member `symmetric` or `expansion` holding a
number, `x_ratio` and `y_ratio` not numbers (a `null` is an absent key throughout). An error of the registry's code is
refused with its own message, located at `/params/<k>` when the message names `param '<k>'` with `k` a parameter of the
family, else at `/params`.

**D4. The recipe and the file.** As ADR 0988 D3 and D4: `{form: 1, steps: [{kind: "build", family, params: {p: {value,
default}}, rcfd_version}]}`, every parameter materialised: `level` default 0, `size` default 1.0, `two_d` default false
(the registry's defaults, `unwrap_or` in `generate_mesh`), a grading, `x_ratio` and `y_ratio` default `null` (absent: the
registry's uniform spacing; `null` and not 1.0, since `x_ratio` alone selects `StepGrading::clustered`), the others as
given (required: the registry refuses their absence). The native file is `NativeMesh {mesh, provided: {recipe_counts:
{}}, recipe}` by the shared `native_bytes` (no cell counts are recorded: refine and the coarse pre-solve of F-1099 do not
take registry families). The write, the journal line of kind `mesh_built` and the reply are the shared code of
`build.rs`.

**D5. The registry reads a built file (a2).** `MeshRecipe` gains one optional member, `file`, read from `case.json`
`mesh.file`: a path, or a list of paths one per resolution, each relative to the case's directory (an absolute path is
taken as it is), of a native mesh file (`.rcfdmesh`). It is serialised only when present
(`skip_serializing_if = "Option::is_none"`). In `generate_mesh`, before any existing line: when `file` is present, a
`generator` that is also present is refused ("names both a generator and a built mesh file"); otherwise the entry for
`level` is selected as `n` is for `cavity_2d` (clamped to the last) and the file is read by `native_mesh::read_file`; a
file without a finite-volume mesh is refused. When `file` is absent, `generate_mesh` runs the existing lines unchanged, so
every `case.json` of the repository (none names `file`) gives the mesh and the messages it gave before (a5). The six
registry files are not edited: switching them to built files would change their rows in the case hash table and belongs to
the shipped-examples item (F-1104), on the maintainer's word.

**D6. verify.** As ADR 0988 D8: the recipe's family and values rebuild the bytes, compared with the file's; nothing is
written.

**D7. Documentation.** The build_mesh row of `docs/mcp-tools.md` names the four families, their parameters and the
registry's `mesh.file`. The tool's description and input schema in `crates/rcfd-mcp/src/project.rs`, and so the golden,
are not changed (open question 1, as ADR 1012's question 1).

## Checks

The test file is `crates/rcfd-workspace/tests/build_mesh_registry_f1098.rs` (new; ADR 1020, F-1098 in its header). The
registry is `Registry::load(<repo>/cases)`. For a (case, level) pair, B is the call `build_mesh {family:
"registry_<generator>", params: <the case's mesh.params, with level for registry_cavity_2d>, name}`, F the native file B
writes, read back by `native_mesh::read_file`, R the registry's mesh `case.generate_mesh(level)`, and L the generator
called directly in the test (written again from `cases.rs`, not through it): `gen::cavity_2d(n[level], size)`,
`gen::channel(n, l, gradings, two_d)`, `gen::backward_step(StepSpec)`, `gen::box_mesh(n, l, gradings)`. A comparison
is `native_mesh::mesh_differences` (content hash, the bits of every coordinate, faces, owners, neighbours, each patch's
name, kind, start, size, periodic partner and rotation, zones, derived geometry), equal when empty. The registered inputs:
P1 `registry_cavity_2d` `{n: [32, 64, 128], level: 1}`; P2 `registry_channel` with the params of `cases/channel`; P3
`registry_box` `{n: [4, 3, 2], l: [1.0, 0.5, 0.25], x_grading: {expansion: 2.0}}`; P4 `registry_backward_step` with the
params of `cases/backward_step`.

| Id | Clause | Check (test in `build_mesh_registry_f1098.rs`) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | a1 | in a fresh project, P1 to P4 named `p1` to `p4`, each: a result with its family; the project's bytes differ in exactly `meshes/p<i>.rcfdmesh`, `meshes/p<i>.recipe.json` (new) and `.rcfd/edits.jsonl` (one more line, kind `mesh_built`); the recipe's params have exactly the family's keys of D1, with P1 `level` {1, false}, `n` {[32, 64, 128], false}, `size` {1.0, true}; P2 `two_d` {true, false}, `x_grading` and `z_grading` {null, true}, `y_grading` {{symmetric: 10.0}, false}; P3 `y_grading` and `z_grading` {null, true}; P4 `x_ratio` and `y_ratio` {null, true}, the six given keys false; `read_file` gives a finite-volume mesh, no solid and the recipe equal to the recipe file's JSON; then P1 again: 1004 and no byte changed (`r1_each_family_builds_and_records_its_parameters`) | every item as stated | the acceptance (a1); ADR 0988 C1 to C3 for the tool's write rule | as stated | 1 | code verification |
| R2 | a3 (E1) | for each of the 8 (case, level) pairs of the arithmetic and for P3: F against R and F against L (P3: against L), each comparison empty; the 8 pairs present (`r2_e1_built_file_equals_the_registry_mesh`) | 0 differences in 17 comparisons; 8 pairs | the acceptance (a3: bit for bit); the tolerance table, row "Bit-identity of default output" | 0 | 1 | unchanged default output |
| R3 | a2 | a copy of the registry in a temporary folder of the project, `registry/<id>/case.json` for the six ids, each the original JSON with `mesh` replaced by `{generator: null, file: ...}`: for `cavity` and `heated_cavity` the list of the relative paths `../../meshes/<name>.rcfdmesh` of the files R2 built per level, for the other three generator cases that single relative path; `naca0012` copied unchanged. `Registry::load` of the copy succeeds; for each of the 8 pairs the copy's `generate_mesh(level)` against the original's: empty; `cavity` at level 99 (clamped) against the original's level 99: empty; `naca0012`: both refuse, with the same message. And refused: (a) a copy naming both `generator` and `file`; (b) `file` naming a missing path, the message naming it; (c) `file` naming a native file with a solid mesh only (built by the solid family `box`) (`r3_case_json_names_the_built_file`) | 9 comparisons empty; naca0012 messages equal; 3 of 3 refused | the acceptance (a2, a3); the tolerance table, row "Bit-identity of default output" | 0; 3 of 3 | 1 | code verification |
| R4 | a1 | each refused with 1003 at the stated pointer, the message as stated, and the project's bytes unchanged: (a) `registry_channel` with `level` 1, at `/params/level`, naming `l`, `n`, `two_d`, `x_grading`, `y_grading`, `z_grading`; (b) `registry_channel` without `n`, at `/params/n`, containing the registry's `param 'n' missing`; (c) `registry_box` `n` [4, 3], at `/params/n`; (d) `registry_backward_step` `n` [40, 160, 32], at `/params/n`; (e) `registry_cavity_2d` `level` "a", at `/params/level`; (f) `registry_cavity_2d` `size` "a", at `/params/size`; (g) `registry_channel` `y_grading` {ratio: 2.0}, at `/params/y_grading`; (h) `registry_channel` `n` [40, 60], at `/params`, containing the registry's `channel needs n and l of length 3`; (i) family `backward_step`, at `/family`, naming the four registry families; (j) `registry_cavity_2d` `n` [0], at `/params`, containing the message the registry's own `generate_mesh` gives for that recipe (taken in the test) (`r4_refusals_are_located_and_write_nothing`) | 10 of 10 as stated, 0 bytes changed | the acceptance (a1); ADR 0988 C6 | 10 of 10 | 1 | code verification |
| R5 | D6 | (a) after P1, `{name: "p1", verify: true}`: `equal` true and no byte changed; (b) after P4, verify of `p4`: `equal` true; (c) the last byte of `p1.rcfdmesh` XOR 1: `equal` false, `first_difference` that offset; (d) the recipe of `p2` with `two_d.value` false: `equal` false (`r5_verify_rebuilds_the_registry_file`) | 4 of 4 | the acceptance of F-1088 (verify), carried to these families | 4 of 4 | 1 | code verification |
| R6 | a4 | the registry's validation tests, unedited, on the head: `cargo test -p rcfd-io --release --lib` (its `cases` tests among them), `cargo test -p rcfd-api --release --test registry_setups_w39a`, `cargo test -p rcfd-cli --release --test data` | 0 failed | the acceptance (a4) | 0 failed | 1 | unchanged default output |
| D1 | a5 | unedited and passing on the head (with `--no-fail-fast`): `rcfd-workspace` `--lib` and `build_mesh_solid_f1097`; `rcfd-mcp` `build_mesh_f1088`, `build_mesh_same_transform_f1088`, `build_mesh_annulus_pipe_f1091`, `project_list_f270`, `tool_list_f275`, `golden_every_tool_f1001`, `list_features_f1026`, `doc_counts_f1021`; `rcfd-api` `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes`, `errors_catalogue_adr0730`; `rcfd-cli` `tutorials`, `check_inputs_adr0739` | 0 failed | rule 3; the acceptance (a5) | 0 failed | 1 | unchanged default output |
| D2 | a5 | `git diff --name-only 1444569e <head>` lists only `crates/rcfd-workspace/src/build.rs`, `crates/rcfd-workspace/src/build/registry.rs`, `crates/rcfd-io/src/cases.rs`, `crates/rcfd-workspace/tests/build_mesh_registry_f1098.rs`, `crates/rcfd-workspace/tests/build_mesh_registry_f1098.mutation.patch`, `docs/mcp-tools.md`, this ADR and `docs/roadmap/proposals/1020-F-1098.json`; `git diff -U0 1444569e <head> -- crates/rcfd-workspace/src/build.rs` has exactly 4 hunks (e1 to e4) removing at most 2 lines; `git diff -U0 1444569e <head> -- crates/rcfd-io/src/cases.rs` removes 0 lines; `git diff --stat 1444569e <head> -- crates/rcfd-mesh crates/rcfd-api cases` is empty | as stated | the brief (owned files; the generators called unchanged; a case.json naming a generator keeps its bytes) | as stated | 1 | unchanged default output |
| B1 | a5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass, file unedited | rule 3; the acceptance (a5) | pass | 1 | unchanged default output |

Rule 7 besides: `cargo fmt -p rcfd-workspace -p rcfd-io --check`, `cargo clippy --release -p rcfd-workspace -p rcfd-io
--all-targets -- -D warnings`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py
check --start 1145 docs/roadmap/proposals/1020-F-1098.json` (with the full base sha in the file) and `python
scripts/process_report.py --check`. Each registered run is made once. The rcfd-cli and rcfd-runner release binaries are
built before the tests that need them.

## Negative controls and mutations (rule 16)

Negative controls, in the R2 and R3 tests: **NC1** the comparison of F of (`cavity`, 0) against itself with one
coordinate moved by one unit in the last place (`f64::from_bits(x.to_bits() + 1)`, the mesh rebuilt by
`Mesh::from_topology`): at least one difference; **NC2** the copy of `cavity` with its file list reversed: its level 0
against the original's level 0 not empty. Each printed and asserted in its test.

| Id | Mutation | Reached by | Expected to be caught by |
|---|---|---|---|
| MU1 | in `registry::build`, `generate_mesh(level)` becomes `generate_mesh(0)` (the level ignored) | R2's levels 1 and 2 of `cavity` and level 1 of `heated_cavity` | R2 (and R3, whose files are then the wrong level) |
| MU2 | in `registry::build`, `two_d` dropped from the parameters handed to the registry (always false) | R2's `channel` and `flat_plate` (the `sides` patch `empty` against `symmetry`) | R2 |
| MU3 | in `cases.rs`, the entry of a file list taken at index 0 for every level | R3's `cavity` and `heated_cavity` at levels above 0 | R3 |
| MU4 | in `verify_built` (e4), the registry branch compares the file's bytes with themselves | R5 (c), (d) | R5 |
| MU5 | the refusal of a parameter not of the family removed in `registry::build` | R4 (a) (`level` then ignored by the channel and the call succeeds) | R4 |
| MU6 | in `cases.rs`, a file path taken as it is instead of joined to the case's directory | R3's relative paths | R3 |

MU1 is committed as `crates/rcfd-workspace/tests/build_mesh_registry_f1098.mutation.patch`, made with `git diff`, its
first line `# expect-fail: cargo test --release -p rcfd-workspace --target-dir target/mutation --test
build_mesh_registry_f1098 r2_e1_built_file_equals_the_registry_mesh`. Each mutation is run once on a scratch copy (`git
archive` of the code commit) with its own target folder under the scratch folder; each was compiled there before this
registration was committed. A mutation that does not compile is not a run.

## Decision rule

Done for F-1098 if every clause holds in its registered run with no amendment (R1 to R6, D1, D2 and B1 all met), the
defaults are bit-identical (R6, D1, D2, B1) and each mutation MU1 to MU6 is caught by a registered check; partial
otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial.

## Not covered

The tool's description and schema text in the tools list (open question 1). The six `case.json` files of `cases/` stay on
their generators (D5; F-1104). A registry `file` naming an OpenFOAM or Gmsh mesh (only the native file is read). The
`naca0012` case (no generator). Runs of a solver on registry meshes (the registry's cases are descriptors, not runnable
cases; ADR 0942's E3 is not part of this acceptance). The legacy translator (F-1102) and the Studio.

## Open questions for the maintainer

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation):

- **Q1, the family names.** `cavity_2d` and `box` are already families of build_mesh (F-1088's cavity with `nx`, `ny`,
  `lx`, `ly`; F-1097's solid box). (a) All four registry families take the prefix `registry_`, with the registry's
  parameters (recommended and taken: one rule for the four, the registry's `case.json` params passed as they are, no
  existing family changed); (b) `channel` and `backward_step` unprefixed, the registry's cavity through F-1088's family
  (`n` to `nx` and `ny`, `size` to `lx` and `ly`) and the flow box under another name; (c) rename the solid `box`, which
  changes F-1097's calls.

Not taken (rule 6: a golden):

1. **The tool's description lists only `cavity_2d`.** As ADR 1012's question 1: (a) one later commit, on the maintainer's
   word, changes the description and the `family` and `params` texts of build_mesh and the golden
   `tools_list_project_f270.json` together for every family item of ADR 0942 (recommended); (b) this item changes them
   now, waiting for the maintainer's word at its merge; (c) leave them, with `docs/mcp-tools.md` as the list of families.

## Addendum 1: results (2026-12-05)

Registration ddb0fa43d (alone); code commit a71f55aee (the module `build/registry.rs`, the four set-up edits of
`build.rs`, the `file` member of `MeshRecipe` in `cases.rs`, the test file, the committed mutation patch and the build_mesh
row of `docs/mcp-tools.md`); aba7c4935 (a lint allowance in the test, below); 3bd5f16c9 (the roadmap proposal). Each
registered run was made once, in release, with `CARGO_TARGET_DIR` under the scratch folder, on a71f55aee.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | every item as stated | P1 to P4 each: exactly the two new files and `.rcfd/edits.jsonl` changed, one `mesh_built` line; the params keys of D1 with the registered values and default tags (P1 `size` {1.0, true}, P2 `x_grading` and `z_grading` {null, true}, P3 `y_grading` and `z_grading` {null, true}, P4 `x_ratio` and `y_ratio` {null, true}); each file a finite-volume mesh, no solid, its recipe equal to the recipe file; P1 again 1004, no byte changed | met |
| R2 | 0 differences in 17 comparisons; 8 pairs | the 8 pairs backward_step 0 (7680 cells), cavity 0, 1, 2 (1024, 4096, 16384), channel 0 (2400), flat_plate 0 (6000), heated_cavity 0, 1 (1600, 6400) and P3 (24 cells): 17 comparisons, 0 with differences; NC1 with one coordinate moved one unit in the last place: 2 differences (content hash, coordinate 16) | met |
| R3 | 9 comparisons empty; naca0012 messages equal; 3 of 3 refused | 9 of 9 empty (the 8 pairs and cavity at level 99); naca0012 the same message on both; refused: (a) "names both a generator ('cavity_2d') and a built mesh file", (b) the missing path named, (c) "holds no finite-volume mesh"; NC2 (the list reversed): 14 differences | met |
| R4 | 10 of 10, 0 bytes changed | (a) to (j) 1003 at the registered pointers, with "valid: l, n, two_d, x_grading, y_grading, z_grading", the registry's "param 'n' missing", "n must be a list of 3 values", "n must be a list of 4 values", the level, size and grading texts, the registry's "channel needs n and l of length 3", the four registry names, the registry's "axis needs n >= 1 and positive length"; no file changed | met |
| R5 | 4 of 4 | (a) equal, no byte changed; (b) equal; (c) equal false at byte 1060653, the changed byte; (d) equal false (624255 bytes rebuilt against 624251) | met |
| R6 | 0 failed | `rcfd-io` `--lib` 38 passed; `registry_setups_w39a` 2 passed, 1 ignored (as on main); `rcfd-cli` `data` 1 passed | met |
| D1 | 0 failed | `rcfd-workspace` `--lib` 28, `build_mesh_solid_f1097` 5 (1 ignored); `build_mesh_f1088` 9 (4 ignored), `build_mesh_same_transform_f1088` 1, `build_mesh_annulus_pipe_f1091` 9 (1 ignored), `project_list_f270` 1, `tool_list_f275` 8, `golden_every_tool_f1001` 1, `list_features_f1026` 7 (2 ignored), `doc_counts_f1021` 4; `native_mesh_f1087` 8, `case_hashes_w48u` 1, `w48v_case_hashes` 0 (1 ignored, as on main), `errors_catalogue_adr0730` 5; `tutorials` 5 (1 ignored), `check_inputs_adr0739` 3; 0 failed | met |
| D2 | as stated | at 3bd5f16c9 against 1444569e: the eight registered files and no other; `build.rs` 4 hunks, 1 line removed; `cases.rs` 0 lines removed; `crates/rcfd-mesh`, `crates/rcfd-api` and `cases` unchanged | met |
| B1 | pass, file unedited | 3 passed, 1 ignored, as on main | met |

Mutations, each run once on a `git archive` copy of a71f55aee with the target folder `target-mut` under the scratch folder
(MU1 applied from the committed patch with `git apply`, the others by a script): MU1 caught by R2 (6 comparisons differ)
and R3 (4, and NC2 no longer differs); MU2 caught by R2 (4: channel and flat_plate) and R3 (2); MU3 caught by R3 (4); MU4
caught by R5 ((c) and (d) reported equal); MU5 caught by R4 ((a) not refused); MU6 caught by R3 (9 of 9 refused, the
relative paths read from the current folder). 6 of 6 caught.

fmt and clippy: `cargo fmt -p rcfd-workspace -p rcfd-io --check` clean on a71f55aee. `cargo clippy --release -p
rcfd-workspace -p rcfd-io --all-targets -- -D warnings` failed on a71f55aee with three `approx_constant` errors in the new
test (the registry's channel length 6.28 read as an approximation of tau); aba7c4935 adds
`#![allow(clippy::approx_constant)]` with that reason to the test file, which changes no check, limit or input, and clippy
is clean there (fmt clean again). The registered tests were not run again. `cargo test -p rcfd-cli --release --test
docs_site` 2 passed (on a71f55aee; this addendum adds no link); `python scripts/roadmap_proposals.py check --start 1145
docs/roadmap/proposals/1020-F-1098.json`: "F-1098: todo -> done; note + 675 characters".

Deviations: the clippy correction above (rule 7), made after the registered runs, in the new test file only. Not run:
nothing registered was left out.

Decision by the registered rule: **done**. Every clause holds in its registered run with no amendment (R1 to R6, D1, D2,
B1 met), the defaults are bit-identical (R6, D1, D2, B1) and each mutation MU1 to MU6 was caught by a registered check.

Size (actual): done; 0; 0; 1 (question 1; Q1 taken); about 280000.

## For the lead: roadmap entries

> Status of F-1098: done.

> Note: ADR 1020, 2026-12-05, done: build_mesh builds the benchmark registry's recipes as the families registry_cavity_2d, registry_channel, registry_box and registry_backward_step with the registry's parameters (and level, the resolution), through the registry's own generate_mesh, unchanged; the built file equals the registry's mesh and the generator's with 0 differences (content hash, coordinate bits, patches, derived geometry) at all 8 (case, level) pairs of cases/; a registry case.json can name a built .rcfdmesh, or one per resolution, as mesh.file and gives the same meshes; the registry's tests, baseline_hashes and the case hash tables pass unedited; MU1 to MU6 caught.

The same entries are in `docs/roadmap/proposals/1020-F-1098.json`. Open question 1 above (the tool description in the
golden) stays open.
