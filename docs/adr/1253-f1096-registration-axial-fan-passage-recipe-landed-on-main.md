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

## Addendum 1: results (2026-12-21)

The registered run was made on ac4884d1c (the test change; no product code changed after the merge), each check once, the
test binaries built by one cargo command at a time and run from their crates' folders, the light ones three at a time. The
checks after the proposal were made on 5ed9911ad. Commits: 49d6ed422 (the merge), ac4884d1c (the item's own test),
5ed9911ad (the proposal), and this file before and after them.

| Check | Limit | Measured | Met |
|---|---|---|---|
| F1 | 2 of 2 as stated | R1 (32 keys given) and R3 (14): three files changed, one journal line, 50 params, 0 wrong, the reply equal to G0's (13784 cells, 035748c621de0cb8; 11536, 4b5709913066ec1b) | met |
| F2 | 7 of 7, 0 bytes changed | 7 of 7, 0 files changed | met |
| F3 | every case, none of the 12 missing | 12 files, 0 wrong, none missing | met |
| F4 | 4 of 4 | 4 of 4; (c) differs at the changed byte 2850366 | met |
| E1 | 0 differences, 0 refusals, none missing | 12 cases, 0 with a difference or a refusal, none missing | met |
| E2 | 0 differing values | 0 in each of the four arrays in all 12 | met |
| E3 | every pair equal, the 12 in the set | 12 of 12 equal, none missing (run with `--ignored`, 125 s) | met |
| E3f | every pair equal, the 3 in the set | 3 of 3 equal (4a817b4d00991793, f9ab8135d5e41962, 2b326638b9f200b9), none missing | met |
| TM | reported; E3f under 120 s | the file without `--ignored` 78 s; the runs of E3f 25.1 s, its three mesh builds not in that number | met |
| NC1 | at least one difference each | hash, points, both seam rotations and the derived geometry differ | met |
| T1 | no line at either commit | none at 9a7278cef, none at 5ed9911ad | met |
| RW | 0 failed, file unedited | 8 passed, 1 ignored (its own); 176 case texts; four warnings: SV101 on the C-grid example and `rotating_foundation.rs#60`, SV103 on two others | met |
| DE | 0 failed | `--lib` 33; `build_mesh_registry_f1098` 5; `build_mesh_solid_f1097` 5; `build_mesh_f1088` 9; `build_mesh_same_transform_f1088` 1; `build_mesh_annulus_pipe_f1091` 9; `inspect_mesh_f1023` 9; `inspect_mesh_list_f1023` 1; `inspect_mesh_recipe_f1089` 8; `list_features_f1026` 7; `native_mesh_f1087` 8; `case_hashes_w48u` 1; `w48v_case_hashes` 0 (its one test is ignored, so it shows nothing); `errors_catalogue_adr0730` 5; 0 failed | met |
| K0 | 0 failed | `inspect_mesh_families_f1158`: 8 passed, **1 failed: `k0_the_families_built_are_every_build_family`** | **missed** |
| G1 | 0 failed | `project_list_f270` 1, `tool_list_f275` 8, `tool_list_adr0730` 2, `golden_every_tool_f1001` 1, `doc_counts_f1021` 4 passed | met |
| B1 | pass, file unedited | 3 passed, 1 ignored (its own) | met |
| N1 | as stated | the ten registered files; `build.rs` 5 hunks, 9 lines added, 0 removed; `build.rs`, `fan.rs` and the patch equal 8743bf1ae; 354 of 354 patches apply | met |

Rule 7: `fmt_check.py rcfd-workspace` and clippy of `rcfd-workspace` with `-D warnings` passed; `docs_site` 2 passed;
`roadmap_proposals.py check` accepted the proposal; `process_report.py --check` gives one failure, `docs/adr/index.md` not
current (generated, the lead's, rule 9).

**K0, the diagnosis.** As registered: the test lists 13 families and the refusal now lists 14. The product is as the
acceptance asks. No `*_known_miss` copy is written, since the test is an existing one and may not be edited here.

**Mutations**, on an archive of ac4884d1c with its own target folder, each run once, each failing in the registered test:
MU1 F2 (e); MU2 F3 (fan01, R1); MU3 F3; MU4 F3; MU5 F4 (c), (d); MU6 E1 (R2, R9); MU7 F2 (a); MU8 F1; MU9 E3f (3 of 3
differ). 9 of 9 caught.

**P0, on the scratch copy.** The first form of the proposed edit failed, in `f3_list_meshes_gives_the_origin_of_every_family`,
which also counts the builds (16); with that count at 17 a second run gave 9 passed, 1 ignored, 0 failed. So P0 was run
twice, not once. `f1_flow_families_report_the_file_own` then covers a fan file: 0 differing items, the seam pair with its
rotation. The edit for question 1 (a), 15 lines added and 9 removed:

```diff
--- a/crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs
+++ b/crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs
@@ -124,12 +124,18 @@
             "registry_backward_step",
             json!({"l_in": 10.0, "l_out": 40.0, "h_in": 8.0, "step": 1.0, "depth": 0.1, "n": [40, 160, 32, 8]}),
         ),
+        // ADR 1253: the axial fan passage of F-1096
+        (
+            "a1",
+            "axial_fan_sector",
+            json!({"n_up": 8, "n_chord": 12, "n_down": 8, "n_side": 10, "n_mid": 1, "n_span": 16, "n_gap": 7, "n_bl": 2, "growth": 1.2, "first_cell_height": 1e-3}),
+        ),
     ]
 }
 
-/// ADR 1088: a build of a registry family, whose file's `recipe_counts` is empty.
-fn is_registry(family: &str) -> bool {
-    family.starts_with("registry_")
+/// ADR 1088, ADR 1253: a build of a registry family or of the fan passage, whose file's `recipe_counts` is empty.
+fn no_counts(family: &str) -> bool {
+    family.starts_with("registry_") || family == "axial_fan_sector"
 }
 
 /// The solid builds of Q: (name, family, params).
@@ -245,7 +251,7 @@
         .chain(solid_builds())
         .map(|(_, f, _)| f.to_string())
         .collect();
-    let all = listed == built && built.len() == 13;
+    let all = listed == built && built.len() == 14;
     println!(
         "K0: listed {listed:?}, built {built:?} ({} names): {}",
         built.len(),
@@ -270,7 +276,7 @@
         let pv = &r["provided"];
         let rc = pv["recipe_counts"].as_object().cloned().unwrap_or_default();
         let want_pairs = pairs_of(&m);
-        let iii = nm.provided.recipe_counts.is_empty() == is_registry(family)
+        let iii = nm.provided.recipe_counts.is_empty() == no_counts(family)
             && rc.len() == nm.provided.recipe_counts.len()
             && nm
                 .provided
@@ -324,9 +330,9 @@
     println!(
         "F1: {} builds, {bad} differing items: {}",
         flow_builds().len(),
-        met(bad == 0 && flow_builds().len() == 12)
+        met(bad == 0 && flow_builds().len() == 13)
     );
-    assert_eq!(flow_builds().len(), 12, "F1: the registered builds");
+    assert_eq!(flow_builds().len(), 13, "F1: the registered builds");
     assert_eq!(bad, 0, "F1 missed");
 }
 
@@ -459,9 +465,9 @@
     }
     let r6 = rows.iter().find(|r| r["path"] == "meshes/r6.rcfdmesh");
     let used = r6.is_some_and(|r| r["used_by"] == json!(["cases/r6.toml"]));
-    let all = origins_ok == 16 && want.len() == 16 && others_bad.is_empty() && used;
+    let all = origins_ok == 17 && want.len() == 17 && others_bad.is_empty() && used;
     println!(
-        "F3: {} rows (total {}), {origins_ok} of 16 origins as stated, other rows with another key {:?}, r6 used_by {}: {}",
+        "F3: {} rows (total {}), {origins_ok} of 17 origins as stated, other rows with another key {:?}, r6 used_by {}: {}",
         rows.len(),
         l["total"],
         others_bad,
```

**Deviations.** P0's second run, above. The `ignore` text of E3 says "about 200 s", from ADR 1029; it took 125 s here.

**Not run.** The whole workspace suite and any hosted gate (the lead's). The answer on `rules_w19c` was not used, for the
reason given under "The maintainer's answers": `rules_w19c` passes unedited because of D9, not because the default h_slit
mesh is good. Its skewness of 7.57 stands, and the proposed follow-up holds it beside the C-grid's angle.

Size (actual): partial; 1; 3; 1; 330000

**Decision by the registered rule: partial.** Every check but K0 holds and 9 of 9 mutations are caught. K0 waits for the
maintainer's answer to question 1; with option (a) the edit above is the whole of what is missing.

## For the lead: roadmap entries

> Status: partial.

> Note: ADR 1253, 2026-12-21, partial: the axial_fan_sector family of build_mesh (ADR 1029: the 50 keys of mesh.fan, h_slit and c_grid, today's refusal texts, provided/fan_sector) landed on main of 2026-12-21; on 12 cases (both shipped examples, fan01, R1 to R9) E1 and E2 give 0 differences and E3 12 equal runs of 60 iterations; rules_w19c passes unedited, defaults keep their bits; E3 on 12 cases is opt-in with a fast E3 on the three files; one existing test, K0 of inspect_mesh_families_f1158 (exactly 13 families), fails until the maintainer allows its edit.

> Gap: One existing test fails with the 14th build family: k0_the_families_built_are_every_build_family of crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs asserts exactly 13. Its edit (one fan build added, 13 to 14) is in ADR 1253 and needs the maintainer's word; every other registered check passes.

> Follow-up: Quality of the axial fan passage meshes: the C-grid's non-orthogonality and the h_slit default's skewness. Deps: F-1096. Acceptance: The shipped C-grid example (79.7 degrees) and the c_grid passage with every other key at its default (79.6), and the h_slit passage with every key at its default (73.4 degrees, skewness 7.57), as measured by check-mesh in ADR 1253, are brought by an opt-in key to a maximum non-orthogonality of at most 70 degrees and a maximum skewness of at most 4 (the limits of rules SV101 and SV102), or the ADR names the face family that prevents it with its measured value; defaults keep their bits; every other limit is registered in the ADR before the run.

The same entries are in `docs/roadmap/proposals/1253-F-1096.json`.

## Addendum 2: the maintainer's approval and the registration of the run on the merged code (2026-12-22)

Written before any run of the checks below; `cargo check` of `rcfd-workspace` and `rcfd-mcp` was run to resolve the merge.

**The approval.** On 2026-12-22 the maintainer wrote "i approve all 22 decisions". The lead names the two that release this
item: **decision 1**, `inspect_mesh_families_f1158.rs` builds each new mesh family and its counts go up (question 1, option
(a)); **decision 2**, the default h_slit fan mesh (skewness 7.57, limit 4) is left out of the rule check, its quality tracked
as an item of its own. They are used no further.

- Decision 1 is 097fc2e7e: the fan build `a1`, "no `recipe_counts`" extended to its family, K0 18 to 19 names, F1 17 to 18
  builds, F3 21 to 22 origins. It is the edit shown in addendum 1 on top of F-1090's.
- Decision 2 needs no edit: D9 (ac4884d1c) already leaves that mesh out, and `rules_w19c.rs` stays unedited. The proposal
  names the h_slit default as its own follow-up, apart from the C-grid's.

**The merged code.** 834b92e0b merges eda3ebdc3 (F-1090's branch with the lead's eighth batch and main). One conflict, the
rows of `build_mesh` and `list_features` in `docs/mcp-tools.md`: main's text kept, this item's sentence added at the end of
the first. Compared with today's code before this addendum:

- Families: 18 there and the fan, 19; the only test that lists them all is the one decision 1 edits. F-1090's two tests now
  look up a name that is not a family at run time, and `annulus_3d_cylindrical_interface` is still one.
- `fan_case.rs`, the three fan files of `rcfd-mesh`, `baseline_hashes.rs`, `rules_w19c.rs` and `setup_rules.json` have no
  commit in the range. `mesh.rs`, `native_mesh.rs`, `container.rs` and `sim.rs` have, so F1 to E3 are a new measurement.
- Four new tests and ADR 1257 name the generator; none is a case file of the inventory's walk, which stays at 12 expected.
- `migrate_case` is still nowhere under `crates`.

**The checks run again**, each once, on the commit of this addendum, with the limits of the table above unchanged: F1 to F4,
E1 to E3, E3f, TM, NC1, T1 (at eda3ebdc3 and the head), RW, DE, K0, G1 and B1, and MU1 to MU9 on a new archive copy. K0 now
has the estimate 0 failed; F-1090's five builds in that file are run here for the first time, and a failure of one is
reported and not changed. DE also takes F-1090's `rcfd-mcp` `build_mesh_2d_blocks_f1090`, which shares `build.rs`. N1 has its
base moved: `git diff --name-only eda3ebdc3 <head>` lists the ten files named above and `inspect_mesh_families_f1158.rs`; the
diff of `build.rs` against eda3ebdc3 has 5 hunks and removes 0 lines; `build/fan.rs` and the patch equal 8743bf1ae; every
tracked `*.mutation.patch` applies. Format and clippy now cover `rcfd-workspace` and `rcfd-mcp`.

One check is new, asked for by the lead: **HG**, one hosted full gate (`gate.yml`, windows-latest, 4 shards) of the head on
`gate/f1096-land`, limit 0 failed tests, source the full gate of `docs/test-process.md`, estimate 0, margin 1, kind unchanged
default output. A failed test is named with its cause; none is run again to turn it green.

**Decision rule**, as registered: done if every check holds in this one run, with no amendment after it, and MU1 to MU9 are
caught; partial otherwise.

## Addendum 3: results on the merged code (2026-12-22)

The run of addendum 2, each check once, on 0c905fa8b (the commit of that addendum); N1 and T1 on 050094d8b, which adds the
proposal and changes nothing under `crates`. Limits as registered.

| Check | Measured | Met |
|---|---|---|
| F1, F2, F3, F4 | 2 of 2; 7 of 7 with 0 bytes changed; 12 of 12, none missing; 4 of 4 | met |
| E1, E2 | 12 cases, 0 differences, 0 refusals, none missing; 0 differing values | met |
| E3 | 12 of 12 pairs equal, none missing (`--ignored`, 124 s) | met |
| E3f, TM | 3 of 3 equal; its runs 24.5 s; the file without `--ignored` 79 s | met |
| NC1, T1 | the comparisons see the other mesh; no line at eda3ebdc3 or 050094d8b | met |
| RW | 8 passed, 1 ignored (its own), the file unedited; 180 case texts, SV101 on the C-grid example and `rotating_foundation.rs#60`, SV103 on two others | met |
| DE | 0 failed: `rcfd-workspace` `--lib` 33, `build_mesh_registry_f1098` 5, `build_mesh_solid_f1097` 5; `rcfd-mcp` `build_mesh_f1088` 9, `build_mesh_same_transform_f1088` 1, `build_mesh_annulus_pipe_f1091` 9, `build_mesh_2d_blocks_f1090` 9, `inspect_mesh_f1023` 9, `inspect_mesh_list_f1023` 1, `inspect_mesh_recipe_f1089` 8, `list_features_f1026` 5; `rcfd-api` `native_mesh_f1087` 8, `case_hashes_w48u` 1, `errors_catalogue_adr0730` 5; `w48v_case_hashes` runs nothing (its one test is ignored) | met |
| K0 | `inspect_mesh_families_f1158` 9 passed, 1 ignored (its own): K0 19 names; F1 18 builds with 0 differing items, F-1090's `b1` to `b5` and the fan's `a1` among them; F3 22 of 22 origins | met |
| G1, B1 | 1, 8, 1, 4 and 2 passed, the golden unedited; `baseline_hashes` 3 passed, 1 ignored (its own), the file unedited | met |
| N1 | the eleven files named; `build.rs` 5 hunks, 9 lines added, 0 removed; `fan.rs` and the patch equal 8743bf1ae; 403 of 403 patches apply | met |
| MU1 to MU9 | 9 of 9 fail in the test registered for each | met |
| HG | not run when this was written: it is dispatched on the commit of this addendum | open |

The hashes of E1 and E3 are those of addendum 1 in all 12 cases, so main's changes to the mesh, the file and the runner
between the two runs did not move them. Format and clippy (`-D warnings`) of `rcfd-workspace` and `rcfd-mcp` pass;
`process_report.py --check` names only the generated `docs/adr/index.md` (rule 9).

**Deviations.** None from the checks.

**Decision by the registered rule: done if HG has 0 failed tests**, every other check being met with no amendment after the
run and 9 of 9 mutations caught; partial if HG has one that this work causes or that is not explained. The proposal says
done on that condition, and the lead applies it after reading the gate.

### For the lead: roadmap entries (they replace those of addendum 1)

> Status: done.

> Note: ADR 1253, 2026-12-22, done: build_mesh takes the family axial_fan_sector (ADR 1029: the 50 keys of mesh.fan, h_slit and c_grid, today's refusal texts, provided/fan_sector) on main with F-1090's families; on 12 cases (both shipped examples, fan01, R1 to R9) E1 and E2 give 0 differences and E3 12 equal runs of 60 iterations; rules_w19c passes unedited, defaults keep their bits, 9 of 9 mutations caught; E3 on 12 cases is opt-in with a fast E3 on the three files; inspect_mesh_families_f1158 builds the 19th family by the maintainer's approval of 2026-12-22.

> Follow-up: Quality of the default h_slit axial fan mesh: skewness 7.57 against the limit of 4. Deps: F-1096. Acceptance: The axial_fan_sector passage with every key of mesh.fan at its default (h_slit, 138192 cells; skewness 7.57 and non-orthogonality 73.4 degrees by check-mesh in ADR 1253) is brought by an opt-in key to a maximum skewness of at most 4 and a maximum non-orthogonality of at most 70 degrees (the limits of rules SV102 and SV101), or the ADR names the faces that prevent it with their measured values; defaults keep their bits; every other limit is registered in the ADR before the run.

> Follow-up: Quality of the axial fan C-grid mesh: non-orthogonality 79.7 degrees against the limit of 70. Deps: F-1096. Acceptance: The shipped example cases/axial_fan_cgrid (79.7 degrees by check-mesh in ADR 1253) and the c_grid passage with every other key at its default (79.6 degrees) are brought by an opt-in key to a maximum non-orthogonality of at most 70 degrees with the skewness still at most 4 (the limits of rules SV101 and SV102), or the ADR names the faces that prevent it with their measured values; defaults keep their bits; every other limit is registered in the ADR before the run.

The same entries are in `docs/roadmap/proposals/1253-F-1096.json`; that of ADR 1029 is not to be applied.
