# ADR 0997: F-1026 registration: ADR 0995's checks of list_features run again unamended, on main

Status: **REGISTERED 2026-12-05, written before any code of F-1026 under this registration and before any run of its
checks.** Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1026-list-features-unamended.md` ([the brief](briefs/f1026-list-features-unamended.md)), and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1026-list-features-unamended`, made by the lead at aa4afb998 (main, with `list_features` merged at ed94ac8f9). Scratch
folder `E:/projects/cfd/w49i-work/f1026-list-features-unamended-scratch`, cargo target folder `target` in it, used by
this work alone, `CARGO_BUILD_JOBS=8`. A further registration of roadmap item F-1026 under rule 13; its parent is
[ADR 0995](0995-f1026-registration-adr-0989-checks-run-again-after-build-mesh.md), whose checks it runs again, itself a
re-run of [ADR 0989](0989-f1026-registration-list-features-catalogue-of-region-features.md).

Size (agent): done; 0; 0; 0; 40000

## The item and the lead's decision

The acceptance of F-1026, read from `docs/roadmap.json` at aa4afb998 with a script (the item's record only), is the
text ADR 0989 and ADR 0995 quote; its clauses are theirs: **a1** a read tool `list_features`; **a2** the flow and solid
features that attach to named regions; **a3** each with its case path, region kinds and mesh properties, variants and
validation status with its roadmap item; **a4** built from `case_schema()`, the solid schema and one table; **a5** a test
fails when a catalogue path is not in the schema or an enumeration differs; **a6** nothing is written; **a7** the
tools-list golden gains only this entry (approved by the maintainer on 2026-12-04).

The lead's decision (the brief): F-1026 is partial by ADR 0995 only because G1 missed on a trailing newline the merge
left in the golden (its amendment 1); `list_features` is now merged on main with that golden corrected; this work runs
ADR 0995's checks again on main in their corrected form (G1 on the corrected golden, L1b, DE with
`define_region_f1027`, `inspect_mesh_f1023`, `canvas_view_f976` and `build_mesh_f1088`, the release build of
`rcfd-cli` and `rcfd-runner` first), limits unchanged, each check once, the mutations as registered, with no code or test
change and no amendment.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. ADR 0995 in full. The record of F-1026 in
`docs/roadmap.json` (by a script). ADR 0996's text (the form of a check against fixed commits). In
`crates/rcfd-mcp/tests/list_features_f1026.rs` the names, attributes and assertion lines of every test.
`scripts/process_report.py` lines 488 to 575 (the registration lint). ADR 0995's mutation script
(`E:/projects/cfd/w49i-work/f1026-rerun-scratch/scripts/mutate.py`) and the end of its log. No outside source is needed:
the checks read rcfd's own schemas, registry and tool list, with no algorithm and no reference value. No vendor document
is used.

Seen beforehand, to fix the reach of the checks and mutations (no test was run): `git diff --stat 5bcb9ecb8 aa4afb998`
over `crates/rcfd-api/src/feature_catalogue.rs`, `list_features_f1026.rs` and its patch is empty, so the code ADR 0995 ran
is the code on main; the only change under `crates/rcfd-mcp` and `crates/rcfd-api/src` since ADR 0995's correction
(c826c4432) is a new test file of F-1088, `build_mesh_same_transform_f1088.rs`, not a check here. The strings each
mutation replaces stand on main at the lines given below. The golden
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` ends at `}` with no newline (80 167 bytes). `git apply
--check` of `list_features_f1026.mutation.patch` was made once at aa4afb998 to see that the committed mutation reaches
main's code; P1 below is its registered run at the head.

## What this work changes

Nothing but this ADR and, after the run, its addendum and `docs/roadmap/proposals/0997-F-1026.json`. No library, test,
golden, patch or hash table is changed; no test is added (every clause has a test on main). The run is made at the commit
of this registration (R), whose code equals aa4afb998's.

## Checks

Tests in `crates/rcfd-mcp/tests/list_features_f1026.rs` on main, each printing its numbers and `met` or `MISSED` before
its one assertion (`assert!(okk)`); file lines are those of aa4afb998. Estimates are ADR 0995's measured numbers.

| Id | Clause | Check (test, file and line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1b | a1 | `l1b_list_features_is_a_read_tool_after_build_mesh` (line 269, assertion line 315): `list_features` listed once, right after `build_mesh` with `list_meshes` right after it, access `read`, `readOnlyHint` true, `destructiveHint` false, input properties exactly `case`, `offset`, `limit`, `additionalProperties` false, answered by a read-only server | 8 of 8 as stated | the acceptance (a1); ADR 0995 (the place) | 8 of 8 | 1 | code verification |
| L2 | a2 | `l2_the_catalogue_holds_the_region_features` (line 319, assertion line 372) | equal sets and order; 9 of 9; 3 of 3; 2 of 2 filters | the acceptance (a2) | 36 entries | 1 | code verification |
| L3 | a3 | `l3_each_entry_has_path_kinds_needs_variants_and_status` (line 376, assertion line 507) | every entry as stated | the acceptance (a3) | 36 of 36 | 1 | code verification |
| L4 | a4, a5 | `l4_paths_and_enumerations_equal_the_schemas` (line 511, assertion line 547) | 0 problems; equal sets | the acceptance (a5); the tolerance table, row "Bit-identity of default output" (exact) | 87 variants, 0 problems | 1 | code verification |
| N1 | a5 | `n1_the_schema_check_fails_on_a_wrong_catalogue` (line 551, assertion line 615): four altered replies, each fault named | 4 of 4 named | the acceptance (a5, "a test fails") | 4 of 4 | 1 | code verification |
| L5 | a6 | `l5_nothing_is_written` (line 636, assertion line 679) | 5 of 5 calls, 0 bytes changed | the acceptance (a6) | 0 | 1 | code verification |
| L6 | a1 | `l6_pages_stay_under_the_budget` (line 683, assertion line 701) | under 36 000 bytes; equal | `TEXT_BUDGET` of `rcfd-workspace` | 19 383 bytes | 1.86 | code verification |
| G1 | a7 | after the release build of `rcfd-cli` and `rcfd-runner`, the test files that hold the list, unedited: `project_list_f270` (1 test), `tool_list_f275` (8), `project_w48f` (10), `project_runs_w48f` (3), `golden_every_tool_f1001` (1), `inspect_mesh_list_f1023` (1), `doc_counts_f1021` (4), on the corrected golden | 0 failed | rule 3 (additive golden edits); the acceptance (a7) | 0 failed, 28 passed | 1 | unchanged default output |
| DE | a6, a7 | existing tests, unedited: `rcfd-api` and `rcfd-mcp` `--lib`; `rcfd-api` `feature_registry_f1108`; `rcfd-mcp` `default_f1`, `define_region_f1027`, `inspect_mesh_f1023`, `canvas_view_f976`, `build_mesh_f1088` (ignored records stay ignored) | 0 failed | rule 3 | 0 failed | 1 | unchanged default output |
| B1 | a6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| P1 | a5 | at the head, `git apply --check` of `list_features_f1026.mutation.patch`, `doc_counts_f1021.mutation.patch` and `build_mesh_f1088.mutation.patch` | 3 of 3 apply | rule 16 | 3 of 3 | 1 | code verification |
| S1 | a6, a7 | against fixed commits, never `origin/main`: `git diff --name-status aa4afb998 R` names only this ADR, added | this file, added, and none else | rule 2; rule 3; the brief | this file | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is ADR 0995's, unchanged;
S1 is new and exact. L6's margin is the limit over ADR 0995's measured largest page.

**The registered run**, each command once, in the worktree at R, with `CARGO_TARGET_DIR` the scratch folder's `target`
and `CARGO_BUILD_JOBS=8`, every output logged in the scratch folder:

1. by rule 7: `python scripts/fmt_check.py rcfd-api rcfd-mcp` (as ADR 0995 used it; `cargo fmt -p ... --check` stops on
   Windows with os error 206 for these crates) and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`;
2. `cargo build --release -p rcfd-cli -p rcfd-runner` (set-up);
3. `cargo test -p rcfd-mcp --release --test list_features_f1026 -- --test-threads=1 --nocapture` (L1b, L2 to L6, N1; L1
   and L1a stay ignored records);
4. `cargo test --release --lib -p rcfd-api -p rcfd-mcp`; `cargo test -p rcfd-api --release --test
   feature_registry_f1108`; `cargo test -p rcfd-mcp --release --no-fail-fast --test default_f1 --test define_region_f1027
   --test inspect_mesh_f1023 --test canvas_view_f976 --test build_mesh_f1088` (DE);
5. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
6. `cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test tool_list_f275 --test project_w48f
   --test project_runs_w48f --test golden_every_tool_f1001 --test inspect_mesh_list_f1023 --test doc_counts_f1021` (G1);
7. `git apply --check` of the three patches (P1); `git diff --name-status aa4afb998 R` (S1);
8. the mutations (below);
9. after the results commit, by rule 7 and the brief: `cargo test -p rcfd-cli --release --test docs_site`, `python
   scripts/roadmap_proposals.py check --start 1144 docs/roadmap/proposals/0997-F-1026.json` and `python
   scripts/process_report.py --check` (only a generated file that is not current may fail).

A command that stops on a file refused by the operating system under the machine's load is reported as such, not run
again to pass. The results commit comes after S1 and is not measured by it; its files are named in the report.

**Defaults (rule 3).** No schema, CLI help, case hash table, registry, solver file, golden or `baseline_hashes.rs` is
touched; B1, DE (`default_f1` holds the list without a project) and G1 check the bits; S1 checks that nothing else
changed.

## Negative controls and mutations (rule 16)

N1 and L5's refused call are the negative controls. ADR 0995's mutations MU1 to MU7, each run once on a `git archive`
copy of R in the scratch folder (`mut`), with `--target-dir target/mutation` and `CARGO_BUILD_JOBS=8`, `git diff --stat`
recorded before each, the whole file `list_features_f1026` run for each, by ADR 0995's script with this scratch folder's
paths. Reach: lines of `crates/rcfd-api/src/feature_catalogue.rs` at aa4afb998: line 136 in `variants()`, which
`catalogue()` calls for every entry; lines 151, 218 and the `mrf` row of `MESH_NEEDS` (line 32) in `catalogue()`; line
243 in `list()`; every call of L2 to L6 goes through `list()`, which builds the whole catalogue before paging. MU4 changes
the descriptor of `list_features` in `crates/rcfd-mcp/src/project.rs` (line 341), read by L1b through `tools/list`.

| Id | Mutation | Expected to be caught by |
|---|---|---|
| MU1 | each enumeration listed less its last value (line 136) | L4 |
| MU2 | features with more than one attachment taken (the committed patch) | L2 |
| MU3 | the entry's `validation.status` always `done` (line 218) | L3 |
| MU4 | the descriptor's access `write_files` | L1b |
| MU5 | the `mrf` row of `MESH_NEEDS` removed | L3 |
| MU6 | no variant from the settings tables (line 151) | L4 |
| MU7 | the `case` filter ignored (line 243) | L2 |

MU2 is the committed patch `crates/rcfd-mcp/tests/list_features_f1026.mutation.patch` (ADR 0989), first line
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test list_features_f1026
l2_the_catalogue_holds_the_region_features`, a test that exists and runs; it is not changed and no new patch is
committed.

## Decision rule

Done for F-1026 if every clause holds in its registered run with no amendment (L1b, L2 to L6, N1, G1, DE, B1, P1 and S1
all met), the defaults are bit-identical (DE, B1, G1) and each mutation MU1 to MU7 is caught by a registered check;
partial otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial.

## Not covered

What ADR 0989 and ADR 0995 list under "Not covered". The follow-up F-1143 (the tool-list tests read the golden), run by
another agent at the same time. The other test files that read the golden and are not in ADR 0995's G1
(`build_mesh_f1088`, which is in DE, `inspect_mesh_f1023`, in DE, `import_mesh_units_f1024`, `solid_tools_f405`).

## Open questions for the maintainer

None at registration.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed, and this ADR was not amended. The
registration is f14525641, alone; every step of the registered run was made once at it, logs in
`E:/projects/cfd/w49i-work/f1026-list-features-unamended-scratch`. Before the tests `python scripts/fmt_check.py
rcfd-api rcfd-mcp` (328 and 63 files, clean) and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`
(0 warnings); `cargo build --release -p rcfd-cli -p rcfd-runner` before the tests.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| L1b | 8 of 8 as stated | 8 of 8 | met | code verification |
| L2 | equal sets and order; 9 of 9; 3 of 3; 2 of 2 filters | 36 entries equal to the 36 expected, in order; 9 of 9; 3 of 3; 2 of 2 | met | code verification |
| L3 | every entry as stated | 36 entries, 0 not as stated | met | code verification |
| L4 | 0 problems; equal sets | 36 entries, 87 variants, 0 schema problems, 0 entries whose variant set differs | met | code verification |
| N1 | 4 of 4 named | 4 of 4, baseline 0 problems | met | code verification |
| L5 | 5 of 5 calls, 0 bytes changed | 5 of 5 (`fluid` refused with -32602), 0 files changed | met | code verification |
| L6 | under 36 000 bytes; equal | one page of 19 383 bytes; limit 1: 36 pages, largest 2 267; equal byte for byte | met | code verification |
| G1 | 0 failed | 7 files, 28 passed, 0 failed (`doc_counts_f1021` 4, `golden_every_tool_f1001` 1, `inspect_mesh_list_f1023` 1, `project_list_f270` 1, `project_runs_w48f` 3, `project_w48f` 10, `tool_list_f275` 8) | met | unchanged default output |
| DE | 0 failed | `--lib` rcfd-api 160 (4 ignored), rcfd-mcp 18 (1 ignored); `feature_registry_f1108` 6 (1 ignored); `build_mesh_f1088` 9 (4 ignored records), `canvas_view_f976` 4, `default_f1` 2, `define_region_f1027` 9, `inspect_mesh_f1023` 9 (4 ignored records); 0 failed | met | unchanged default output |
| B1 | pass | 3 passed (1 ignored) | met | unchanged default output |
| P1 | 3 of 3 apply | 3 of 3 | met | code verification |
| S1 | this file, added, and none else | `A docs/adr/0997-f1026-registration-adr-0995-checks-run-again-unamended.md`, nothing else | met | unchanged default output |

Mutations, each once on a `git archive` copy of f14525641 with `--target-dir target/mutation` (log `mutations.log` in the
scratch folder; the copy deleted after), each compiled and each with its one-file diff recorded: MU1 caught by L4 (87
schema problems) and N1 (0 of 4, its baseline not clean); MU2 by L2 (6 of 9 named, sets differ); MU3 by L3 (7 entries);
MU4 by L1b (5 of 8); MU5 by L3 (1 entry); MU6 by L4 (23 entries differ); MU7 by L2 (0 of 2 filters). 7 of 7 caught, each
by its expected check.

Deviations: none. Not run: the whole crates' integration tests (rule 7), `npm test` (no Studio file touched). The checks
after the results commit (`docs_site`, the proposal check, `process_report.py --check`) are in the report to the lead.

Size (agent), actual: done; 0; 0; 0; 40000

### Decision

By the registered rule: **done**. Every clause held in its one registered run with no amendment, the defaults are
bit-identical (DE, B1, G1) and 7 of 7 mutations were caught by registered checks.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 0997, 2026-12-05, done: ADR 0995's checks run again unamended on main with list_features merged; L1b to L6, N1, G1 on the corrected golden, DE, B1, P1 and S1 met in one run, 36 entries, 87 enumerations equal the schemas, 7 of 7 mutations caught.
