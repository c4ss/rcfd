# ADR 1253: F-1096 registration: the build recipe of the axial fan passage (ADR 1029) landed on today's main

Status: **REGISTERED 2026-12-21, written before any new code of F-1096 and before any run of the checks below on the merged
head.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1096-land.md` ([the brief](briefs/f1096-land.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1096-land`, base 9a7278cef (main of 2026-12-21, the commit of
the brief); the merge 49d6ed422 brings in the older branch at 8743bf1ae with its history. Scratch folder
`E:/projects/cfd/w49i-work/f1096-land-scratch`, `CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=2`, `TMP` and `TEMP` its
`tmp`, release profile.

Size (agent): partial; 1; 3; 1; 300000

(Expected partial, for the one reason given at K0 below. One further registration, for that row after the maintainer's
answer. Heavy runs: the release build, the opt-in E3, the scratch build of the mutations. One question.)

## What is taken unchanged from ADR 1029

[ADR 1029](1029-f1096-registration-build-recipe-of-the-axial-fan-passage.md) registered this item and recorded it done on
2026-12-05 on its own head. Taken unchanged: the acceptance as quoted there (equal to `docs/roadmap.json` today, read by a
script) and its clauses a1 to a9; the design D1 to D7; the cases R1 to R9; the definitions of K, G0 and K_file; the checks
F1 to F4, E1 to E3, NC1, T1, DE, G1, B1 and N1 with every limit; the mutations MU1 to MU8. Its results are results of the
old head and are not used here: every check is run again, once, on the merged head. No limit is changed. Everything is a
bit comparison with today's generator, so there is no algorithm or reference value to cite (rule 4).

## What changed on main since (c49701bec to 9a7278cef), read before this file

- F-1098 (ADR 1020), the older branch's local base, is on main; the merge had no conflict and `build.rs`, `build/fan.rs`,
  the test file and its patch are those of 8743bf1ae. `fan_case.rs`, `fan.rs`, `fan_mesh.rs`, `fan_cgrid.rs`,
  `native_mesh.rs`, `baseline_hashes.rs` and `rules_w19c.rs` have no commit in that range.
- The files naming the generator: two are new, `crates/rcfd-api/tests/f1191_linux_flow_results.rs` and ADR 1106. Neither is
  in the walk of the inventory as a case file, so the inventory is expected to be the 12 cases of ADR 1029.
- `migrate_case` is still nowhere under `crates` (T1): there is no translator.
- **A test that lists every build family is new**: `crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs` (F-1158, ADR 1074
  and 1088). Its `k0_the_families_built_are_every_build_family` asserts that the names listed by the refusal of an unknown
  family are exactly the 13 the file builds. This item's family is the 14th, and F2 (g) asks that the refusal names it, so
  K0 must fail on any head that holds this item.

## The maintainer's answers, and how far they reach

As the brief gives them (the maintainer's answer of 2026-12-05, recommended option taken):

1. "the 252 s test becomes opt-in, with a fast test on the same path": used, D8.
2. "rules_w19c e2 accepts the SV101 and SV102 warnings on the named fan C-grid cases only, in a commit of its own, and a
   follow-up on the C-grid's quality is proposed": **the edit is not made, because it would not reach the warning.** `e2`
   evaluates every string literal under `crates/*/tests` that reads as a case, and accepts SV101 and SV103 anywhere. The
   push of 2026-12-05 failed on three findings; the recorded labels are `cases/axial_fan_cgrid`, `rotating_foundation.rs#60`
   and `build_mesh_axial_fan_f1096.rs#40`. Measured beforehand with an existing `rcfd` binary of main (`rcfd check-mesh`,
   inputs only, no check of this item): the C-grid example has non-orthogonality 79.7 and skewness 0.63 (SV101 only,
   accepted already); #60 is an h_slit text with 78.1 and 3.39 (SV101 only); #40 is the text of the test's
   `schema_defaults`, a case that names the generator and nothing else, so the **h_slit default** passage: 138192 cells,
   73.4 and **skewness 7.57** (SV101 and SV102). A C-grid with every other key at its default gives 79.6 and 0.93. So no
   C-grid case raises SV102, and the one finding that fails `e2` is not a C-grid case. The answer does not permit accepting
   it, and `rules_w19c.rs` is not edited.
3. The runtime non-family name in `build_mesh_f1088.rs` and `build_mesh_solid_f1097.rs` is F-1090's. Both name `box_2d`
   today, which this item does not make a family. Not touched.

## Design of the new code (the item's own test file only)

**D8. E3 opt-in.** `e3_runs_on_the_built_file_give_the_generator_bits` keeps its body, set and limit (12 cases, 60
iterations) and becomes `#[ignore]`d as a heavy record, run once here. A new test
`e3_fast_the_three_files_give_the_generator_bits` runs the same function on the three files of the inventory (the two
shipped examples and fan01), which cover both topologies and the station lists.

**D9. The schema defaults without a case text.** `schema_defaults` reads the defaults of `mesh.fan` through
`Case::from_json` of `{"mesh": {"source": "generator", "generator": "axial_fan_sector"}}` in place of the TOML text. It is
the same reader and the same map. The test never meshes or runs that passage, so the text was never a case of the suite;
without it `e2` has no such literal. This does take the default passage out of what `e2` sees, so its skewness is recorded
here and in a proposed follow-up, not left unsaid. ADR 0113 (its results section) did the same for a C-grid text.

The header of the test file names this ADR beside ADR 1029. No product code is changed after the merge.

## Checks

One row per check. "As ADR 1029" means the row of that id there, word for word, on this branch's head.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | a1 | as ADR 1029, `f1_builds_and_records_every_mesh_fan_key` | 2 of 2 as stated | the acceptance (a1); ADR 1029 | 2 of 2 | 1 | code verification |
| F2 | a1, a2 | as ADR 1029, `f2_refusals_are_located_and_write_nothing` | 7 of 7, 0 bytes changed | the acceptance (a2); ADR 1029 | 7 of 7 | 1 | code verification |
| F3 | a3, a4 | as ADR 1029, `f3_provided_structures_are_recorded` | every case as stated; none of the 12 named missing | the acceptance (a3, a4) | 12 of 12 | 1 | code verification |
| F4 | a1 | as ADR 1029, `f4_verify_rebuilds_the_fan_file` | 4 of 4 | the acceptance of F-1088 (verify); ADR 1029 | 4 of 4 | 1 | code verification |
| E1 | a4, a5 | as ADR 1029, `e1_built_file_equals_the_generator_mesh` | 0 differences in every K, 0 refusals; none of the 12 missing | the acceptance (a5); the tolerance table, row "Bit-identity of default output" | 0 in 12 | 1 | unchanged default output |
| E2 | a6 | as ADR 1029, `e2_derived_geometry_bit_for_bit` | 0 differing values in every K | the acceptance (a6); the same row | 0 in 12 | 1 | unchanged default output |
| E3 | a4, a7 | as ADR 1029, `e3_runs_on_the_built_file_give_the_generator_bits`, run once with `--ignored` | every pair equal, 0 refusals; the 12 named in the set | the acceptance (a7); the same row | 0 of 12 differ | 1 | unchanged default output |
| E3f | a4, a7 | `e3_fast_the_three_files_give_the_generator_bits`: E3 on the three files of the inventory | every pair equal, 0 refusals; the 3 named in the set | the acceptance (a7); the same row | 0 of 3 differ | 1 | unchanged default output |
| TM | - | the wall time of the test file without `--ignored`, as cargo prints it; and of E3f within it | reported; E3f under 120 s on the shared machine | rule 7 ("about two minutes") | 50 s | 2.4 | code verification |
| NC1 | a5 | as ADR 1029, `nc1_the_comparison_sees_a_different_mesh` | at least one difference each | rule 16; ADR 1029 | non-empty | 1 | code verification |
| T1 | a8 | `git grep -n migrate_case <commit> -- crates` at 9a7278cef and at the head | no line at either | the acceptance (a8) | no line | 1 | code verification |
| RW | a9 | `rcfd-api` `rules_w19c`, the file unedited | 0 failed | the goal of the brief; rule 3 | 0 failed | 1 | unchanged default output |
| DE | a9 | the list of ADR 1029 (`rcfd-workspace` `--lib`, `build_mesh_registry_f1098`, `build_mesh_solid_f1097`; `rcfd-mcp` `build_mesh_f1088`, `build_mesh_same_transform_f1088`, `build_mesh_annulus_pipe_f1091`, `inspect_mesh_f1023`, `list_features_f1026`; `rcfd-api` `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes`) and, new on main or named by no list there, `rcfd-mcp` `inspect_mesh_list_f1023`, `inspect_mesh_recipe_f1089`, `rcfd-api` `errors_catalogue_adr0730`; all unedited | 0 failed | rule 3; the acceptance (a9) | 0 failed | 1 | unchanged default output |
| K0 | a9 | `rcfd-mcp` `inspect_mesh_families_f1158`, unedited | 0 failed | rule 3; the acceptance (a9) | **1 failed (`k0_...`), the others pass** | 0 | unchanged default output |
| G1 | a9 | `rcfd-mcp` `project_list_f270`, `tool_list_f275`, `golden_every_tool_f1001`, `doc_counts_f1021`, and `tool_list_adr0730`; the golden unedited | 0 failed | rule 3; the acceptance (a9) | 0 failed | 1 | unchanged default output |
| B1 | a9 | `rcfd-api` `baseline_hashes`, the file unedited | pass | rule 3; the acceptance (a9) | pass | 1 | unchanged default output |
| N1 | a9 | `git diff --name-only 9a7278cef <head>` lists only `build.rs`, `build/fan.rs`, the test file and its patch (all of `rcfd-workspace`), `docs/mcp-tools.md`, ADR 1029, the old brief, `docs/roadmap/proposals/1029-F-1096.json`, this ADR and `docs/roadmap/proposals/1253-F-1096.json`; the diff of `build.rs` has 5 hunks and removes 0 lines; `build.rs`, `build/fan.rs` and the patch equal those of 8743bf1ae; every tracked `*.mutation.patch` passes `git apply --check` | as stated | rules 2, 3 and 9; ADR 1029 | as stated | 1 | unchanged default output |

K0 is registered with the limit an unedited existing test has. Its expected miss is known from reading, not from a run. It
cannot be met here: the product would have to hide the family from its own refusal, which F2 (g) forbids. The edit that
meets it is an edit of an existing test that no answer above reaches, so it is not made (rules 2 and 3; the brief).

**P0, a record, not a check.** On the scratch copy only, the edit proposed in the open question is applied and
`inspect_mesh_families_f1158` is run once, so that the maintainer is asked about a diff that has been seen to work.

**The registered run**, each command once, on the commit of the test change: `python scripts/fmt_check.py rcfd-workspace`;
`cargo clippy -p rcfd-workspace --all-targets -- -D warnings`; `cargo build --release -p rcfd-cli -p rcfd-runner -p
rcfd-mcp`; then the test binaries named above, built first with `cargo test --release --no-run` and run with
`--no-fail-fast` through cargo or as the built binaries from their crate's folder, light ones side by side; the new test
file with `--test-threads=1 --nocapture`, then E3 alone with `--ignored`. After the proposal commit: N1, T1, `rcfd-cli`
`docs_site`, `python scripts/roadmap_proposals.py check`, `python scripts/process_report.py --check`. A test that fails on a
file the operating system refuses under the shared load is reported as such, not run again.

## Negative controls and mutations (rule 16)

NC1, and the seven refusals of F2. MU1 to MU8 of ADR 1029 again, each alone on a `git archive` copy of the head with its own
target folder, the named test run once, each expected to fail. MU1 stays the committed patch, unchanged. One is new:

| Id | Mutation | Must fail |
|---|---|---|
| MU9 | `n_span` dropped from the parameters handed to the generator (always its default) | E3f |

## Decision rule

**Done** if every check above holds in its registered run with no amendment and MU1 to MU9 are caught. **Partial**
otherwise; a miss is recorded with its number and diagnosis. With K0 as estimated the outcome is partial, and what is
missing is that one edit.

## Not covered

As ADR 1029. Also: no improvement of either fan mesh; the tool's description in the goldens, which one later commit changes
for all families (the maintainer's answer of 2026-12-05, item 7 of that day's list, cited by the brief of F-1090).

## Open questions for the maintainer

1. **`inspect_mesh_families_f1158.rs` lists 13 build families and this item adds the 14th.** (a) Add one fan build to its
   `flow_builds`, let its "empty `recipe_counts`" test cover the fan family, and change 13 to 14, in a commit of its own
   (recommended: it only adds a family, and it gives `inspect_mesh` its coverage on fan files); (b) make K0 ask that every
   built family is listed, not that the sets are equal, so later families do not break it, at the price that a family
   without coverage goes unseen; (c) hold the item. F-1090 meets the same assertion with its five families.
