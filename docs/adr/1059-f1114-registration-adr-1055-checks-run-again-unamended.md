# ADR 1059: F-1114 registration: ADR 1055's checks of list_features run again unamended

Status: **REGISTERED 2026-12-05, written before any code of F-1114 under this registration and before any run of its
checks.** This registration changes no code and no test. Results go in the addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1114-list-features-from-registry.md` ([the brief](briefs/f1114-list-features-from-registry.md)) and
the lead's instruction of 2026-12-05, and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)),
version 6. A further registration of roadmap item F-1114 under rule 13; its parent is
[ADR 1055](1055-f1114-registration-list-features-returns-every-registry-feature.md), whose checks it runs again. Branch
`f1114-list-features-from-registry`, worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1114-list-features-from-registry`,
scratch folder `E:/projects/cfd/w49i-work/f1114-list-features-from-registry-scratch`, cargo target folder `target` in
it, `CARGO_BUILD_JOBS=8`.

Size (agent): done; 0; 2; 0; 20000

## The item and the lead's decision

The acceptance of F-1114 is the text ADR 1055 quotes, with its clauses c1 to c6. The lead's decision of 2026-12-05:
F-1114 is partial under ADR 1055 on the strict reading of its decision rule, because its Addendum 1 widened G1's list of
files and added the check E2 after the registration (both by the maintainer's answers of 2026-12-05); it is closed under
rule 13 by running every check of ADR 1055, as it stands after its Addendum 1, again with the same limits, under this
registration, with no amendment.

## What was read

ADR 1055 in full, with its Addenda 1 and 2, the brief and the rules (version 6). The code is that of commit
`7a103d799b012b46046a052f936e8fa5b400b27c` (7a103d79), the head of ADR 1055's work: `crates/rcfd-api/src/feature_catalogue.rs`,
`crates/rcfd-mcp/tests/list_features_f1114.rs` and its mutation patch, as ADR 1055's run used them.

## Design

None. The code and the tests are those of 7a103d79, unchanged; this branch adds only this ADR, its addenda and the
proposal file `docs/roadmap/proposals/1059-F-1114.json`. BASE is `53edc37ed18da26c19975ddc4ec7da365bc39e5c`
(53edc37e, ADR 1055 Addendum 1's base); CODE is `7a103d799b012b46046a052f936e8fa5b400b27c`. Every comparison is between
these two fixed commits, never `origin/main`.

**Set-up.** `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` in the scratch target folder, before the
tests (the tests of rcfd-mcp start rcfd-runner); exit 0 required.

## Checks (rule 14)

Every check of ADR 1055 after its Addendum 1, with its limit unchanged. The tests of `list_features_f1114.rs` run on a
fresh project made by the helpers of `tests/common`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1 | `cargo test -p rcfd-mcp --release --test list_features_f1114` test `r1_every_registry_feature_is_in_the_reply` | names equal to the registry's in order, 3 of 3 calls (without `case`, flow, solid) | F-1114 acceptance c1; ADR 1055 R1 | 3 of 3 (69, 41, 28) | exact | code verification |
| N2 | c4 | `n2_a_missing_feature_is_named` | the removed feature named, for each of the 69 | F-1114 acceptance c4; ADR 1055 N2 | 69 of 69 | exact | code verification |
| R2 | c2 | `r2_every_entry_has_the_fields_of_f1026` | 0 entries not as stated | F-1026 and F-1114 acceptances; ADR 1055 R2 | 0 | exact | code verification |
| R3 | c2 | `r3_default_and_conflicts_are_the_registry_s` | 0 entries not as stated; at least 1 with conflicts | F-1114 acceptance c2; ADR 1055 R3 | 0; 41 | exact | code verification |
| S1 | c3 | `s1_print_the_entries` on a `git archive` copy of BASE with the test file of CODE copied in, and at CODE; the scratch script `s1_compare.py` compares the lines | each BASE line (36) present byte for byte at CODE | F-1114 acceptance c3; ADR 1055 S1 | 36 of 36 | exact | unchanged default output |
| G1 | c5, c6 | `git diff --name-only 53edc37e 7a103d79` | exactly the 9 files of ADR 1055 Addendum 2: `feature_catalogue.rs`, `project.rs`, `tools_list_project_f270.json`, `list_features_f1026.rs`, `list_features_f1114.rs`, `list_features_f1114.mutation.patch`, ADR 1055, `docs/mcp-tools.md`, `docs/roadmap/proposals/1055-F-1114.json`; no hash table, other golden, roadmap, ledger or index | the brief's owned files; rule 3; ADR 1055 Addendum 1 | 9 | exact | unchanged default output |
| B1 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; F-1114 acceptance c6 | pass | exact | unchanged default output |
| E1 | c3, c6 | `cargo test -p rcfd-mcp --release --test list_features_f1026 --test tool_list_f275 --test project_list_f270`; `cargo test -p rcfd-api --release --test planar_pair_tools_f1147 cab_` | pass, L2 and L3 of list_features_f1026 ignored records | rule 2; ADR 1055 E1 | pass | exact | unchanged default output |
| L6 | c1 | L6 of `list_features_f1026.rs`, in E1's run | largest page under 36 000 bytes | ADR 0989 D6 | 35 619 bytes | 1.01 | code verification |
| E2 | c5 | `cargo test -p rcfd-mcp --release` with the test files `build_mesh_f1088`, `doc_counts_f1021`, `golden_every_tool_f1001`, `import_mesh_units_f1024`, `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `project_runs_w48f`, `project_w48f`, `show_view_description_f1005`, `show_view_section_f1007`, `solid_tools_f405`; `cargo test -p rcfd-api --release --test errors_catalogue_adr0730` | pass | ADR 1055 Addendum 1 (the maintainer's answer to question 2) | pass | exact | unchanged default output |
| P1 | rule 7 | `python scripts/fmt_check.py rcfd-api` and `rcfd-mcp`; `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`; `cargo test -p rcfd-api --release --lib`; `cargo test -p rcfd-mcp --release --lib`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1154 --at 53edc37ed18da26c19975ddc4ec7da365bc39e5c docs/roadmap/proposals/1059-F-1114.json` | exit 0 each | rule 7; rule 9 | exit 0 | exact | code verification |

The margin is the limit divided by the estimate; "exact" where the limit is an equality or a pass. The rcfd-mcp test
files of R1 to S1, E1 and E2 run in one cargo command at CODE. `python scripts/process_report.py --check` is run last
and its result reported (rule 7). Each registered run is made once.

### Negative controls and mutations (rule 16)

N2 is the negative control of c4. M1 to M4 of ADR 1055, unchanged in text, each on its own `git archive` copy of CODE,
applied by the scratch script `mutate.py` with a guard that the original text is present once and the mutated text is
present after, built with `cargo build --release -p rcfd-mcp --tests` into its own fresh target folder (a folder no
earlier build used), then the named test alone, once:

| Id | Mutation | Must fail |
|---|---|---|
| M1 | the skip of ADR 0989 D2 restored in `catalogue()` | R1 |
| M2 | the last registry feature left out | R1 |
| M3 | `default` is null for a value switch | R3 |
| M4 | `conflicts` always `[]` | R3 |

The committed mutation is ADR 1055's `crates/rcfd-mcp/tests/list_features_f1114.mutation.patch` (M1), unchanged; its
`git apply --check` on CODE must succeed.

## Decision rule

**done** for F-1114 if every check above is met in its registered run and each of M1 to M4 is caught by its named
catcher, with no amendment of ADR 1059; **partial** otherwise, naming the check that missed or was not run. A missed limit
is recorded with its number and held as a `*_known_miss` record (rule 2).

## Not covered

- What ADR 1055 does not cover: the registry's `requires` and `checked_by` in the reply; a `setup` feature (none exists).
- The whole crates' integration suites (rule 7).

## Addendum 1 (2026-12-05): results

The registered run, each check once, after the registration's commit 96d65752 (alone). The working tree's code was that
of 7a103d79 (`git diff --stat 7a103d79 HEAD -- crates` empty). Set-up `cargo build --release -p rcfd-cli -p rcfd-runner
-p rcfd-mcp` in the scratch target folder: exit 0.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | equal in order, 3 of 3 calls | 3 of 3 (69, 41, 28) | met |
| N2 | the removed feature named, 69 of 69 | 69 of 69, baseline 0 problems | met |
| R2 | 0 entries not as stated | 0 of 69 | met |
| R3 | 0 not as stated; at least 1 with conflicts | 0 of 69 (24 value switches); 41 with conflicts | met |
| S1 | 36 of 36 BASE lines at CODE | 36 of 36 (69 lines at CODE); the BASE side on a new `git archive` copy of 53edc37e with its own new target folder | met |
| G1 | exactly the 9 listed files | the 9 listed files, no other | met |
| B1 | pass | 3 passed, 1 ignored (an existing record) | met |
| E1 | pass, L2 and L3 ignored records | list_features_f1026 5 passed, 4 ignored (L1, L1a, L2, L3); tool_list_f275 8; project_list_f270 1; planar_pair_tools_f1147 cab_ 1 passed | met |
| L6 | largest page under 36 000 bytes | 35 619 bytes | met |
| E2 | pass | build_mesh_f1088 9, doc_counts_f1021 4, golden_every_tool_f1001 1, import_mesh_units_f1024 1, inspect_mesh_f1023 9, inspect_mesh_list_f1023 1, project_runs_w48f 3, project_w48f 10, show_view_description_f1005 4, show_view_section_f1007 7, solid_tools_f405 5 passed (existing ignored records only); errors_catalogue_adr0730 5 passed | met |
| P1 | exit 0 each | rcfd-api --lib 160 passed, rcfd-mcp --lib 18 passed; fmt, clippy, docs_site and the proposal check with this addendum, all exit 0 | met |

Mutations, each on its own new `git archive` copy of 7a103d79 with its own new target folder (the script asserts the
folder does not exist before the build), guarded, built (exit 0 each), the named test alone, once:

| Id | Caught by | What it printed |
|---|---|---|
| M1 | R1 | 0 of 3 calls equal; solid misses fatigue, nonlinear, mesh_map and others |
| M2 | R1 | 1 of 3 calls equal; `missing mesh_map` |
| M3 | R3 | 24 of 69 not as stated |
| M4 | R3 | 41 of 69 not as stated, 0 with conflicts |

4 of 4 caught by their named catchers. The committed patch of ADR 1055 (M1): `git apply --check` on 7a103d79 applies.

**Deviations.** None. No amendment of this ADR; no limit changed; no check run twice.

**Not run.** The whole crates' integration suites (rule 7).

**Decision by the registered rule: done.** Every check met, M1 to M4 each caught by its named catcher, no amendment.

Size (actual): done; 0; 2; 0; 20000.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Status: done.

> ADR 1059, 2026-12-05, done: ADR 1055's checks run again unamended on the code of 7a103d79: list_features returns all 69 registry features (41 flow, 28 solid, in registry order) with the fields of F-1026, the schema's default of the switch and the registry's conflicts (41 with conflicts); the 36 earlier entries keep their bytes, a missing feature is named (69 of 69), baseline_hashes and every reader of the tool list and docs pass, 4 of 4 mutations caught each from its own fresh build.
