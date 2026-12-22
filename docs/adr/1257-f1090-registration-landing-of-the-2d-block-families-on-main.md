# ADR 1257: F-1090 registration: landing the 2-D block families of build_mesh on today's main

Status: **REGISTERED 2026-12-21, written before any code of F-1090 and before any run of its checks.** Before this text
the branch `f1090-build-recipes-2d-blocks` was merged into this one (a registration and a proposal, no code, no
conflict) and files were read; nothing was compiled or run. Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1090-land.md` ([the brief](briefs/f1090-land.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1090-land`, started at
9a7278cef76c457907e84dd1fe9288334e0b5f79 (main); the merge of the old branch, a15fdb2f87fbcdaed83560ace5c51daec1a8f542,
is the base B of every check below. Scratch folder `E:/projects/cfd/w49i-work/f1090-land-scratch`.

Size (agent): partial; 1; 1; 1; 450000

(Expected partial, for the one reason under "A second conflict"; one further registration, that run again after the
maintainer's word; one heavy run, E3h; one question.)

## What is taken from ADR 0999

[ADR 0999](0999-f1090-registration-build-recipes-of-the-2d-block-family.md) registered F-1090 and stopped before any
code. Taken from it unchanged, with every limit: the clauses b1 to b8 of the acceptance (compared today with
`docs/roadmap.json`: the same text), the inventory of 17 cases and the 7 registered values of `baseline_hashes.rs`, the
cases R1 to R12 with their bodies, the definitions of K, the build call, G0 (the mesh), K_file, out of scope, E1, E2 and
E3, the design D1 to D7, the checks P1, P2, P3, V1, E1, E2, E3, E3h, DC, DE, B1, G1 and N1f, and the mutations MV1 to MV7.
What differs is named here and nowhere else.

## The maintainer's answers used

As the brief gives them, and used no further than they reach (the maintainer's answer of 2026-12-05, recommended option
taken; question 1 (b) of ADR 0999):

1. `build_mesh_f1088.rs` C6 (a) takes at run time the first name of the `mesh.generator` enumeration that is not a
   `build_mesh` family.
2. `build_mesh_solid_f1097.rs` S4 (j) the same way.
3. The `build_mesh` tool description is changed later for all families together: it is not changed here.

Edits 1 and 2 are each a commit of its own, before the code. The enumeration is read at run time from
`rcfd_api::schema::case_schema()` (its JSON Schema, `mesh.generator`, `enum`), and the families from the list after
"valid: " in the refusal of the family `nope`, so a family that lives outside `FAMILIES` counts too; when every name is a
family the call uses `nope`. What each case requires (error 1003 at `/family`, the names in the message, nothing
written) is unchanged.

## What changed on main since ADR 0999 (aa4afb99 to B)

Read by `git diff` over the files ADR 0999 names:

- `build.rs`: F-1091 gave `Family` the field `counts` and the reply and `verify_built` use it, so D6, D7 and the struct
  part of D1 are in place; F-1097 and F-1098 added families in `build/solid.rs` and `build/registry.rs`. `FAMILIES` has 7
  entries and becomes 12. The valid list of an unknown family has 13 names and becomes 18: `cavity_2d`, `box_2d`,
  `channel_2d`, `channel_2d_interface`, `wedge_2d`, `nozzle_2d`, `cylinder_ogrid`, `annulus_3d`, `annulus_3d_interface`,
  `annulus_3d_stage`, `annulus_3d_sector`, `pipe_sweep`, `registry_cavity_2d`, `registry_channel`, `registry_box`,
  `registry_backward_step`, `box`, `fan_blade`.
- `check_mesh_options`, `wall_layer_grading`, the five generator branches, `rcfd-mesh` `gen.rs` and `layers.rs`,
  `native_mesh.rs`, `baseline_hashes.rs`, `case_hashes_w48u.rs`, `cases/` and the mesh keys of the five families in
  `schema.rs`: unchanged.
- The inventory, searched again (`cases/`, the two example projects, the fixtures, the `toml` blocks of `docs/`): the same
  17 cases.
- `mesh.generator` still has 16 names. Not a family after this work: `annulus_3d_cylindrical_interface`,
  `annulus_3d_sector_cylindrical_interface`, `axial_fan_sector` (F-1096 lands beside this work), `box_3d`.

**The new test against main's lists** (asked by the brief). P2 (i) of ADR 0999 requires the message to list the six 2-D names
in order; with D1's place after `cavity_2d` they are the head of today's 18, so the check stands as written and a later
family does not break it. P2 (iii) names `box_3d`; it takes the name at run time as edit 1 does, for the same reason, and
today that is a generator that is not a family, so its message part ("not yet a build family") stands.

## A second conflict (found before any code)

`crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs`
([ADR 1088](1088-f1158-registration-inspect-mesh-on-every-build-family-of-main.md)), on main since ADR 0999, has K0,
`k0_the_families_built_are_every_build_family`: the families the refusal of `nope` lists must equal, as a set, the 13 its
project builds. Five new families make it 18, so K0 must miss; no design of b1 avoids it. Leaving the new names out of
the refusal's list, or writing them where K0's parser does not look, would hide the families from a caller to satisfy the
test, and is not done. The maintainer's answers above do not name this file, so rule 2 leaves it unedited. By rule 3's way
of working, everything else is built and checked and this step is left out and reported (question 1). K1 below measures
the proposed edit on a scratch copy, so that the answer can be given on evidence.

## Design

D1 to D7 of ADR 0999 as written there, on today's `build.rs`:

- D1: five entries in `FAMILIES` after `cavity_2d`, with ADR 0999's parameters and counts.
- D2: the call's `nu` is taken out of the `mesh` table and put into the case value as `physics.nu`, only when given;
  its recorded value is `physics.nu` of the case.
- D4: a diagnostic at `physics.nu` maps to `/params/nu` for a family that has `nu`.
- D3, D5, D6, D7: the code of main, unchanged. The lines the committed patches of F-1088 and F-1091 name as context stay.

D8 is dropped by answer 3: `crates/rcfd-mcp/src/project.rs` and the golden are not touched. The `build_mesh` row of
`docs/mcp-tools.md`, which F-1091, F-1097 and F-1098 kept current in the same way, gains the five families. The numbers
come from generators already in the repository; no published source is needed and no vendor document was read.

## Checks

T is `crates/rcfd-mcp/tests/build_mesh_2d_blocks_f1090.rs` (header `ADR 1257`, `ADR 0999`, `F-1090`). Each check runs once,
in the release profile, on the code commit C. No result of the old head exists to be reused.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | b1, b2 | ADR 0999 P1, `p1_each_family_materialises_its_defaults` | 5 of 5 as stated | the acceptance (b1, b2); ADR 0999 P1 | 5 | 1 | code verification |
| P2 | b1, b2 | ADR 0999 P2, `p2_the_families_and_their_parameters`, with (iii)'s name taken at run time | 8 of 8 as stated, 0 bytes changed | the acceptance (b1, b2); ADR 0999 P2 | 8 | 1 | code verification |
| P3 | b3 | ADR 0999 P3, `p3_refusals_keep_todays_text` | 45 of 45 as stated, 0 bytes changed | the acceptance (b3); ADR 0999 P3 | 45 | 1 | code verification |
| V1 | b1 | ADR 0999 V1, `v1_verify_rebuilds_each_family` | 12 of 12 equal, 0 writes, R7 changed gives false | ADR 0942 A2; ADR 0999 V1 | as stated | 1 | code verification |
| E1 | b4 | ADR 0999 E1, `e1_built_file_equals_the_generator_mesh` | 0 differences in every K, 0 refusals other than out of scope, 29 cases | the acceptance (b4); the tolerance table, row "Bit-identity of default output"; ADR 0999 E1 | 0 | 1 | unchanged default output |
| E2 | b5 | ADR 0999 E2, `e2_derived_geometry_bit_for_bit` | 0 differing values in every K | the acceptance (b5); the tolerance table, row "Bit-identity of default output"; ADR 0999 E2 | 0 | 1 | unchanged default output |
| E3 | b6 | ADR 0999 E3, `e3_runs_on_the_built_file_give_the_generator_bits` (at most 2000 cells) | every pair equal, 0 refusals other than out of scope, 12 of 12 R cases started, 7 of 7 registered values | the acceptance (b6); `baseline_hashes.rs` lines 123 to 167; ADR 0999 E3 | 0 differ | 1 | unchanged default output |
| E3h | b6 | ADR 0999 E3h, `e3_heavy_runs_on_the_built_file_give_the_generator_bits_record` (ignored, above 2000 cells) | every pair equal, 0 other refusals | the acceptance (b6); ADR 0999 E3h | 0 differ; 2 pairs | 1 | unchanged default output |
| DC | b8 | ADR 0999 DC, `dc_cavity_2d_writes_the_bytes_it_wrote` | equal bytes, both files | rule 3; the tolerance table, row "Bit-identity of default output"; ADR 0999 DC | equal | 1 | unchanged default output |
| G0 | b8 | in place of ADR 0999's G0 (answer 3): `g0_the_build_mesh_entry_equals_the_golden`, the live list's `build_mesh` entry equals the one of `tools_list_project_f270.json` | equal | rule 3; answer 3 | equal | 1 | unchanged default output |
| G1 | b8 | ADR 0999's ten test files on the worktree itself, the golden unedited: `rcfd-mcp` `project_list_f270`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `golden_every_tool_f1001`, `doc_counts_f1021`, `inspect_mesh_list_f1023`, `import_mesh_units_f1024`, `solid_tools_f405`, `default_f1` | 0 failed | rule 3; ADR 0999 G1 | 0 | 1 | unchanged default output |
| DE | b8 | ADR 0999 DE: `--lib` of `rcfd-workspace` and `rcfd-mcp`; `rcfd-mcp` `build_mesh_f1088`, `build_mesh_same_transform_f1088`, `define_region_f1027`, `inspect_mesh_f1023`, `mesh_setup_f272`; `rcfd-api` `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes`; and what main gained: `rcfd-mcp` `build_mesh_annulus_pipe_f1091`, `inspect_mesh_recipe_f1089`; `rcfd-workspace` `build_mesh_solid_f1097`, `build_mesh_registry_f1098` | 0 failed | rule 3; rule 7; the acceptance (b8); ADR 0999 DE | 0 | 1 | unchanged default output |
| DK | b8 | `rcfd-mcp` `inspect_mesh_families_f1158`, unedited | 0 failed | rule 3; rule 7 | 1 failed (K0) | 0 | unchanged default output |
| K1 | b1 | the same file with question 1's proposed edit, on the scratch copy; evidence for the question, it does not decide | 0 failed | ADR 1088 K0, F1, F3 | 0 | 1 | code verification |
| B1 | b8 | `rcfd-api` `baseline_hashes`, the file unedited | pass | rule 3; the acceptance (b8) | pass | 1 | unchanged default output |
| N1f | b8 | (i) `git diff --name-only B H`, H the head after the results commit, names exactly this ADR, `crates/rcfd-workspace/src/build.rs`, `docs/mcp-tools.md`, T, `build_mesh_2d_blocks_f1090.mutation.patch`, `docs/roadmap/proposals/1257-F-1090.json`, `build_mesh_f1088.rs` and `build_mesh_solid_f1097.rs`; (ii) `git apply --check` of every tracked `*.mutation.patch` at H | (i) these 8 files; (ii) every patch applies that applies at B | rule 2; rule 3; the brief; ADR 0999 N1f | as stated | 1 | unchanged default output |

**The registered run**, in the worktree, `CARGO_TARGET_DIR` the scratch folder's `target`, `CARGO_BUILD_JOBS=2`, one cargo
command at a time. The test binaries are built once (`cargo test --release --no-run` over the files named) and then
started; light binaries that do not depend on each other may run side by side, each once. T runs with
`--test-threads=1 --nocapture`, E3h with `--ignored`. Beside the checks, by rule 7 and the brief: `rustfmt --check` on the
tracked `.rs` files of `rcfd-workspace` and `rcfd-mcp`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets --
-D warnings`; `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` before the tests that start those programs;
after the results commit `rcfd-cli` `docs_site`, `python scripts/roadmap_proposals.py check` and `python
scripts/process_report.py --check`. These are the registered local checks; there is no hosted gate of this branch. A test
that fails on a file refused by the operating system is reported as such, not run again.

## Negative controls and mutations (rule 16)

P2, P3 and V1's changed recipe are the negative controls. ADR 0999's seven mutations, each one change of
`crates/rcfd-workspace/src/build.rs` on a `git archive` copy of C in the scratch folder, run once against the non-ignored
tests of T; their texts on today's code:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| MV1 | the call's `nu` is dropped, not put into `physics.nu` | E1, E2 |
| MV2 | the counts of `channel_2d_interface` are `nx`, `ny` | P1 |
| MV3 | `grading` added to the parameters of `wedge_2d` | P3, P2 |
| MV4 | the call's `periodic_y` is put into the case as `periodic_x` | E1, E2 |
| MV5 | a materialised value is the call's value (null when left out) | P1 |
| MV6 | `verify_built` counts `nx` and `ny` only | V1 |
| MV7 | `physics.nu` is not mapped, so it lands at `/params` | P3 |

MV1 is committed as `crates/rcfd-mcp/tests/build_mesh_2d_blocks_f1090.mutation.patch`, first line `# expect-fail: cargo test
--release -p rcfd-mcp --target-dir target/mutation --test build_mesh_2d_blocks_f1090
e1_built_file_equals_the_generator_mesh` (on one line). A mutation that does not compile is not a run.

## Decision rule

**Done** for F-1090 if every row but K1 is met in its one run with no amendment of this ADR and each of MV1 to MV7 is
caught by a check it names; **partial** otherwise. DK is expected to miss on K0 alone, which makes the outcome partial
until the maintainer answers question 1; a miss of DK on any other test is a miss of its own. A difference in E1 to E3h is
a known miss with a diagnosis, never a tolerance. No limit is changed after a run.

## Not covered

As ADR 0999: the other generators, the translator of F-1102 (no family is enabled there), a case whose `mesh.file` names a
build recipe, adaptation, refinement and the coarse pre-solve on a built file (F-1095, F-1099), the Studio; and the tool
description (answer 3).

## Open questions for the maintainer

1. **`inspect_mesh_families_f1158.rs` counts the build families.** K0 (13 names), F1 (12 flow builds) and F3 (16 origins)
   are written for the families of 2026-12-05, and K0 must miss with five more. Options: (a) add one build of each new
   family to `flow_builds` and raise the three counts to 18, 17 and 21, in a commit of its own (recommended: it keeps K0's
   point, that `inspect_mesh` is checked on every family); (b) K0 requires only that every family it builds is listed; (c)
   K0 becomes an ignored record. Each edits an existing test, so none is taken. F-1096 meets the same three counts with
   its family, so one answer should serve both.

## Addendum 1: results (2026-12-21)

The registration is 889e540b6, alone. The two test edits of the maintainer's answers are 6eb2e8c9b (`build_mesh_f1088.rs`
C6 (a)) and f4ede042f (`build_mesh_solid_f1097.rs` S4 (j)); the code commit C is e76b254a9. Every check ran once, on C,
in the release profile.

| Id | Limit | Measured | Met |
|---|---|---|---|
| P1 | 5 of 5 | 5 of 5 | met |
| P2 | 8 of 8, 0 bytes changed | 8 of 8, 0; the name taken in (iii) is `annulus_3d_cylindrical_interface` | met |
| P3 | 45 of 45, 0 bytes changed | 45 of 45 (38 of (a), 7 of (b)), 0 | met |
| V1 | 12 of 12, R7 changed gives false | 12 of 12, 0 writes, false | met |
| E1 | 0 differences, 29 cases | 0 on 29 cases, none out of scope | met |
| E2 | 0 differing values | 0 on 29 cases | met |
| E3 | every pair equal, 12 of 12 R cases, 7 of 7 registered values | 27 pairs equal, 12 of 12, 7 of 7 | met |
| E3h | every pair equal | 2 pairs equal (`step-re400`, `step-re800`, 8000 cells) | met |
| DC | equal bytes | equal, mesh file and recipe | met |
| G0 | equal | equal | met |
| G1 | 0 failed | 36 passed, 0 failed over ten files, the golden unedited | met |
| DE | 0 failed | 0 failed: `--lib` 18 and 33 passed, the `rcfd-mcp` files 47, the `rcfd-workspace` files 10, the `rcfd-api` files 9 | met |
| DK | 0 failed | 8 passed, 1 failed: K0, 18 families listed against the 13 it builds | **missed** |
| K1 | 0 failed (does not decide) | 9 passed, 0 failed with the proposed edit: K0 18 names, F1 17 builds with 0 differing items, F3 21 of 21 origins | met |
| B1 | pass | 3 passed, the file unedited | met |
| N1f | 8 files; every patch applies | in addendum 2, after this commit | |

So the runs on the built files give the generator's bits on all 29 cases (27 and 2). `w48v_case_hashes` holds one test, an
ignored record of its own item, so in DE it ran nothing. DK's miss is the conflict named in the registration, and no
other test failed.

**Mutations**, each on a `git archive` copy of C, one changed file, compiled and run once:

| Id | Failing tests | Caught as registered |
|---|---|---|
| MV1 | E1, E2, E3, P3 | yes |
| MV2 | P1 | yes |
| MV3 | P2, P3, P1 | yes |
| MV4 | E1, E3, V1 | yes, by E1; E2 passed |
| MV5 | P1, DC | yes |
| MV6 | V1 (R7 and R8) | yes |
| MV7 | P3 | yes |

MV4 was expected to fail E2 too. It does not: which pair is periodic changes the patches' kinds and not a coordinate, so
the derived geometry is equal. The table's expectation was wrong there; E1, the other check it names, caught it.

**Deviations.** None from the checks. The tests were run by `cargo test` one command after another, not side by side.
`rustfmt --check` of the tracked files of `rcfd-workspace` and `rcfd-mcp` and clippy of both with `-D warnings` are clean.

**Question 1, the edit measured by K1** (option (a)): in `flow_builds`, after `g4`, `b1` `box_2d` {`nx` 6, `ny` 4, `ly` 0.5,
`periodic_y` true}, `b2` `channel_2d` {`nx` 12, `ny` 8, `grading` 3.0}, `b3` `channel_2d_interface` {`nx` 6, `ny` 4,
`nx_right` 8, `ny_right` 6}, `b4` `wedge_2d` {`nx` 30, `ny` 10}, `b5` `nozzle_2d` {`nx` 30, `ny` 8}; K0's 13 becomes 18,
F1's 12 becomes 17 (twice), F3's 16 becomes 21 (three times). Nothing else changes. (The copy's `b3` line needs
`rustfmt`.) With F-1096's family merged as well each count is one more. Until the edit is made, a gate over this work
fails at K0.

**Not run.** The translator (F-1102, not built). No hosted gate, by the brief.

Size (agent), actual: partial; 1; 1; 1; about 600000.

**Decision.** By the registered rule: **partial**, because DK missed on K0. Every clause b1 to b8 of the acceptance is met
as measured; what is open is question 1.

### For the lead: roadmap entries

> Status of F-1090: partial.

> ADR 1257, 2026-12-21, partial: build_mesh builds the families box_2d, channel_2d, channel_2d_interface, wedge_2d and nozzle_2d with every option their generators read (physics.nu as the parameter nu); the built file equals the generator's mesh with 0 differences and equal derived geometry on 29 cases, runs on it give the generator's field and flux bits on all 29 (7 registered baseline hashes included), 45 of 45 refusals keep today's text, defaults keep their bits, 7 of 7 mutations caught; one existing test, K0 of inspect_mesh_families_f1158.rs, counts 13 build families and misses with 18, an edit that waits for the maintainer.

> Gap: K0 of crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs (F-1158) requires exactly 13 build families and fails with the five new ones; adding their builds and raising its three counts to 18, 17 and 21 is an existing-test edit that waits for the maintainer (ADR 1257 question 1; measured on a copy, 9 of 9 pass). Every other registered check is met; then the checks are run once more under a new registration.

## Addendum 2: the checks after the results commit (2026-12-21)

N1f: **met**. `git diff --name-only` from B names the 8 registered files and no other; all 354 tracked mutation patches
apply (353 at B, and the new one). `rcfd-cli` `docs_site` passes (0 failed). `roadmap_proposals.py check` accepts the
proposal. `process_report.py --check` names one failure, the generated `docs/adr/index.md` that is not current, which rule
9 leaves to the lead. The decision of addendum 1 stands: partial, on DK alone.

## Addendum 3: the approved edit and the checks to run again on the merged code (2026-12-22, written before any of them)

**The maintainer's answer to question 1.** On 2026-12-22 the maintainer approved the lead's 22 listed decisions ("i approve
all 22 decisions"); by the lead's word, decision 1 is this one, option (a): `inspect_mesh_families_f1158.rs` builds each new
mesh family and its counts go up. It is used no further than that: eda3ebdc3, a commit of its own, holds the edit K1
measured (five builds; 13 to 18, 12 to 17, 16 to 21) and nothing else.

**The merged code.** 90c3033bf merges 5c9d1859b75d6a5a2773bd6206312fc4a9718231 (the lead's eighth batch with main), the new
base B2. One file conflicted, `docs/mcp-tools.md`: the `build_mesh` row is this branch's, the `list_features` row main's.
The results of addenda 1 and 2 are not results of this code. What main changed that these checks reach: the optional table
`[mesh.exclude]` in `build_mesh` of `sim.rs` (F-1119), the readers that keep a refused mesh in `native_mesh.rs` and
`mesh.rs` (F-1248), and the `list_features` entry of the golden list. `build.rs`, the generators, the inventory's cases,
`baseline_hashes.rs` and `case_hashes_w48u.rs` are as before.

**Lists compared with today's code:** the 16 names of `mesh.generator`, the 18 build families, the five families' keys and
the refusals of `check_mesh_options`, and the 17 inventory cases (searched again) are those of the registration. T holds
no list of tools; G0 reads the `build_mesh` entry alone, which main did not change.

**Run again, each once, limits unchanged:** P1, P2, P3, V1, E1, E2, E3, E3h, DC, G0, G1, DE, DK (the file with the approved
edit), B1 as in the table of checks; MV1 to MV7 on a new copy with a target folder of its own; N1f with B2 for B, its list
being the registered 8 files and `inspect_mesh_families_f1158.rs`; and the rustfmt, clippy, `docs_site`, proposal and
process checks. K1 is spent: DK now measures the edit itself. Two rows are added at the lead's word:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| MP | b8 | the committed patches of the three edited existing tests (`build_mesh_f1088`, `build_mesh_solid_f1097`, `inspect_mesh_families_f1158`) on the copy, each with its `# expect-fail:` command | each command fails at the test it names | rule 16 | 3 of 3 | 1 | code verification |
| HG | b8 | one hosted full gate of the branch's head, `gate/f1090-land`, windows-latest, 4 shards | 0 failed | rule 3; the lead's word of 2026-12-22 | 0 | 1 | unchanged default output |

**Decision.** The registered rule, on these runs: done if every row is met and each mutation is caught, partial otherwise.
No limit and no check is amended; the one change is the existing test the maintainer approved. While HG is not read the
verdict is open.

## Addendum 4: results on the merged code (2026-12-22)

Every check of addendum 3 but HG ran once, on 3a604df25 (the code of eda3ebdc3), in the release profile, limits unchanged.

| Id | Limit | Measured | Met |
|---|---|---|---|
| P1, P2, P3 | 5 of 5; 8 of 8; 45 of 45 | 5; 8; 45; 0 bytes changed by a refusal | met |
| V1 | 12 of 12, R7 changed gives false | 12, 0 writes, false | met |
| E1, E2 | 0 differences on 29 cases | 0 and 0 on 29 | met |
| E3, E3h | every pair equal, 12 of 12 R cases, 7 of 7 registered values | 27 and 2 pairs equal, 12, 7 | met |
| DC, G0 | equal | equal | met |
| G1 | 0 failed | 36 passed, 0 failed | met |
| DE | 0 failed | 0 failed: `--lib` 18 and 33 passed, files 47, 10 and 9 | met |
| DK | 0 failed | 9 passed, 0 failed: K0 18 names, F1 17 builds with 0 differing items, F3 21 of 21 | met |
| B1 | pass | 3 passed, the file unedited | met |
| MP | 3 of 3 fail | C6, S2 and F2 fail under their patches | met |
| N1f | (i) 9 files; (ii) every patch applies | (i) 11 files against B2: the 9 and two more; (ii) 402 of 402 apply | (i) **missed**, (ii) met |
| HG | 0 failed | not read when this was written | open |

Every hash E3 and E3h print is the one of the first run. MV1 to MV7, each compiled and run once on a new copy, fail the same
tests as in addendum 1, so 7 of 7 are caught. `w48v_case_hashes` again holds only an ignored record and ran nothing. rustfmt
and clippy are clean; `docs_site` passes; `process_report.py --check` names only `docs/adr/index.md`, left to the lead.

**N1f (i), the miss.** The two further files are ADR 0999 and `docs/roadmap/proposals/0999-F-1090.json`. They are the old
branch's, which the brief had merged first (a15fdb2f8). The first base B already held them; main does not, so changing the
base to B2 in addendum 3 needed a list of 11, and it was written with 9. The set-up of the check is wrong, not the work: no
file is changed that should not be.

**Amendment 1 (the corrected check, N1f').** `git diff --name-only 5c9d1859b75d6a5a2773bd6206312fc4a9718231 H`, H the head
sent to the hosted gate, names exactly the 9 files of addendum 3, ADR 0999 and its proposal. It is written after the miss
was seen and with its answer known; its worth is only that the list is now complete and checked at a fixed commit.

**Decision.** Open until HG is read. The registered rule asks for every row without an amendment, so read strictly this is
**partial** on N1f (i) even with HG green; every check of the work itself is met. Whether a wrong file list in the set-up
keeps the item open is the lead's decision. The proposal file says partial.

## Note of the lead (2026-12-22): F-1090 done, once HG is green

The one miss, N1f (i), is a list of changed files that left out ADR 0999 and its proposal, both of which came in with the old branch.
It is a defect of the set-up and no part of the acceptance, no limit moved, and amendment 1 was committed in b0f7cedab before the lead
repeated the check at that commit: exactly the 11 files. By `docs/process/lead-process.md`, "Status by the registered rule", F-1090 is
**done** when the hosted gate HG, or the joint gate that holds the same commits, has 0 failures; until then partial.
