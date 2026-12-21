# ADR 1254: F-1114 registration: the work of ADRs 1055 and 1059 landed on today's main, its checks run again

Status: **REGISTERED 2026-12-21, written after the merge of the older work and before any new code or run of its
checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1114-land.md` ([the brief](briefs/f1114-land.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1114-land`, worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1114-land`, scratch folder `E:/projects/cfd/w49i-work/f1114-land-scratch`.

Size (agent): done; 0; 2; 0; 150000

(Heavy runs: the release tests at the head with the base copy's build, and the four mutation builds.)

## What this lands

The acceptance of F-1114 is the text [ADR 1055](1055-f1114-registration-list-features-returns-every-registry-feature.md)
quotes, with its clauses c1 to c6; it is unchanged in `docs/roadmap.json`. ADR 1055 holds the design (D1 to D6, with its
Addendum 1); [ADR 1059](1059-f1114-registration-adr-1055-checks-run-again-unamended.md) ran its checks again unamended and
met them on 2026-12-05. The work was held for the maintainer's answers and never merged.

BASE is `9a7278cef` (main, the commit this branch starts at). MERGE is `d0ad33032`, the merge of
`f1114-list-features-from-registry` (head e26829107) into it, made before this text as the brief orders. HEAD is the
commit after the deletion below. Every comparison is between fixed commits, never `origin/main`.

**Taken unchanged:** the design, the code, the test file `list_features_f1114.rs`, its mutation patch, every check of ADR
1055 as ADR 1059 lists them, every limit, and the mutations M1 to M4 with their catchers. No new code is planned.

**How the two conflicts were resolved** (a scratch script that asserts main had not changed the entry since the old
base): `tools_list_project_f270.json` is main's file with the `description` of `list_features` alone replaced by the
item's; `docs/mcp-tools.md` is main's file with the `list_features` row alone replaced by the item's. Everything else
merged without conflict.

## What changed on main since (old base 53edc37e to BASE), counted by scripts, no check run

- The registry has 70 features, 42 flow and 28 solid (69, 41 and 28 before): `overset` is new (F-312, ADR 1163) and
  `mixing_plane` changed (F-1230, ADR 1238). `motions` and `connectors` are among its 24 `not_features` (F-1069, ADR
  1241): they are not features, so they are not in the reply.
- At BASE the reply holds 37 entries (36 before; `overset` has a mesh need). The 33 features left out are the same 33.
- The switches: 24 off at a value (24 before), 27 off when empty, 19 off when absent. Features with a conflict, counted
  over the file's features and its five `conditions` lists: 42 (41 before).
- The tool-list golden has 81 tools (80 before).
- The new test's lists compared with today's main: it lists no family and no feature count (R1, N2 and R3 read
  `FeatureRegistry::builtin()`); its by-name rows (`mrf`, `sliding`, the three periodic pairs, `boundary_conditions` and
  the seven patch kinds) copy those of L3, whose file main has not changed. `overset` has no by-name row in it; the
  mesh need of `overset` is held by T1 of `overset_features_f312.rs`, which is added to E1. No edit of the test is needed.
- Test files that read the tool list or `docs/mcp-tools.md` now also include `show_view_case_forms_f1009`; files that read
  the reply also include `overset_features_f312` and, through `validate_case`, `validate_case_feature_rules_f1116`.
- Of every tracked `*.mutation.patch`, one does not apply at MERGE: `list_features_f1026.mutation.patch`, whose line D1
  removed.

## The maintainer's answers used

As the brief gives them, used no further than they reach:

> L2 and L3 of list_features_f1026 are ignored records replaced by R1 and R2, and the tool description changed (the
> maintainer's answer of 2026-12-05, recommended option taken); list_features_f1026.mutation.patch, whose line is gone,
> is deleted (the maintainer's answer of 2026-12-07, recommended option taken).

So three edits of existing test material: (1) the two `#[ignore]` lines, a commit of their own on the old branch
(e1d953304); (2) the `description` of `list_features` in the tool-list golden (in 7ae3a5e52 with the code, re-made in the
merge); (3) the deletion of `crates/rcfd-mcp/tests/list_features_f1026.mutation.patch`, the one commit after this
registration, alone. The committed mutation of rule 16 is ADR 1055's M1.

## Checks (rule 14)

Release profile, target folder `target` in the scratch folder, `CARGO_BUILD_JOBS=2`. Set-up: `cargo build --release -p
rcfd-cli -p rcfd-runner -p rcfd-mcp`, exit 0 required. The test binaries are built once; light ones that do not depend on
each other may run side by side. Each registered run is made once. These local checks are the registered run: by the brief
the lead runs one joint gate over the landed branches, and none is run here.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1 | `list_features_f1114` `r1_every_registry_feature_is_in_the_reply` | names equal to the registry's in order, 3 of 3 calls | F-1114 acceptance; ADR 1055 R1 | 3 of 3 (70, 42, 28) | exact | code verification |
| N2 | c4 | `n2_a_missing_feature_is_named` | the removed feature named, for each feature of the registry | F-1114 acceptance; ADR 1055 N2 | 70 of 70 | exact | code verification |
| R2 | c2 | `r2_every_entry_has_the_fields_of_f1026` | 0 entries not as stated | F-1114 acceptance; ADR 1055 R2 | 0 of 70 | exact | code verification |
| R3 | c2 | `r3_default_and_conflicts_are_the_registry_s` | 0 entries not as stated; at least 1 with conflicts | F-1114 acceptance; ADR 1055 R3 | 0 of 70; 42 | exact | code verification |
| S1 | c3 | `s1_print_the_entries` on a `git archive` copy of BASE with the new test file copied in, and at HEAD; a scratch script compares the lines | every BASE line present byte for byte at HEAD | F-1114 acceptance; ADR 1055 S1 | 37 of 37 | exact | unchanged default output |
| G1 | c5, c6 | `git diff --name-status BASE` to the final head | only: `feature_catalogue.rs`, `project.rs`, `tools_list_project_f270.json`, `list_features_f1026.rs`, `list_features_f1026.mutation.patch` (deleted), `list_features_f1114.rs` and its patch, `docs/mcp-tools.md`, ADRs 1055, 1059 and 1254, proposals 1055, 1059 and 1254; no hash table, other golden, roadmap, ledger or index | the brief; rule 3; ADR 1055 G1 | 14 files | exact | unchanged default output |
| G2 | c5 | the tool-list golden at BASE and HEAD compared as JSON, and the lines of `docs/mcp-tools.md` | only the `description` of `list_features` differs, order kept; only the `list_features` row differs | the brief (the union of both sides); ADR 1055 Addendum 2 | 1 of 81 tools; 1 row | exact | unchanged default output |
| B1 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes`, and the hash tables `case_hashes_w48u` and `w48v_case_hashes` | pass, files unedited | rule 3; F-1114 acceptance c6; ADR 1055 B1 | pass | exact | unchanged default output |
| E1 | c3, c6 | rcfd-mcp `list_features_f1026`, `tool_list_f275`, `project_list_f270`, `overset_features_f312`, `validate_case_feature_rules_f1116`; rcfd-api `planar_pair_tools_f1147 cab_` | pass, L2 and L3 ignored records | rule 2; ADR 1055 E1 | pass | exact | unchanged default output |
| L6 | c1 | L6 of `list_features_f1026.rs`, in E1's run | largest page under 36 000 bytes | ADR 0989 D6 | about 35 600 | 1.01 | code verification |
| E2 | c5 | rcfd-mcp `build_mesh_f1088`, `doc_counts_f1021`, `golden_every_tool_f1001`, `import_mesh_units_f1024`, `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `project_runs_w48f`, `project_w48f`, `show_view_case_forms_f1009`, `show_view_description_f1005`, `show_view_section_f1007`, `solid_tools_f405`; rcfd-api `errors_catalogue_adr0730` | pass | ADR 1055 Addendum 1 | pass | exact | unchanged default output |
| P1 | rule 7 | `python scripts/fmt_check.py rcfd-api` and `rcfd-mcp` (rustfmt on the tracked files); `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`; `--lib` of rcfd-api and rcfd-mcp; rcfd-cli `docs_site`; `python scripts/roadmap_proposals.py check --start 1246 --at 9a7278cef docs/roadmap/proposals/1254-F-1114.json` | exit 0 each | rules 7 and 9; ADR 1055 P1 | exit 0 | exact | code verification |
| A1 | rule 16 | `git apply --check` on every tracked `*.mutation.patch` at HEAD | 0 that do not apply | the brief | 0 | exact | code verification |

`docs_site` and the proposal check are run with the results addendum in the working tree. `python
scripts/process_report.py --check` is run last and its result reported (rule 7); at MERGE its one failure is
`docs/adr/index.md` not current, which is the lead's to regenerate (rule 9).

Added to ADR 1059's list: G2, A1, the two hash tables of B1 (clause c6 names them) and the three newer test files of E1
and E2. Nothing is taken away.

### Mutations (rule 16)

M1 to M4 of ADR 1055, unchanged, each on its own `git archive` copy of HEAD, applied by a script with a guard (the
original text present once, the mutated text present after), then the named test alone, once:

| Id | Mutation | Must fail |
|---|---|---|
| M1 | the skip of ADR 0989 D2 restored in `catalogue()` (the committed patch, applied with `git apply`) | R1 |
| M2 | the last registry feature left out | R1 |
| M3 | `default` is null for a value switch | R3 |
| M4 | `conflicts` always `[]` | R3 |

ADR 1059 built each in a target folder of its own. Here the copies share one new target folder: a workspace crate's cargo
identity holds its path, so each copy compiles its own rcfd crates and only third-party crates are shared. The build
is `cargo test -p rcfd-mcp --release --test list_features_f1114 --no-run`; the log must show `Compiling rcfd-api` from the
copy's own path. A mutation counts as caught only if the named test ran and printed its `MISSED` line.

## Decision rule

**done** for F-1114 if every check above is met in its registered run and each of M1 to M4 is caught by its named
catcher, with no amendment of this ADR; **partial** otherwise, naming the check that missed or was not run. A missed limit
is recorded with its number and held as a `*_known_miss` record (rule 2).

## Not covered

- What ADR 1055 does not cover: the registry's `requires` and `checked_by` in the reply; a `setup` feature (none exists).
- The whole crates' integration suites (rule 7) and the hosted gate, which the lead runs.

## Addendum 1 (2026-12-21): results

HEAD is `66a611502`. Commits: d0ad33032 (the merge), 031c56427 (this registration alone), 66a611502 (the deletion of
`list_features_f1026.mutation.patch` alone), then this addendum with the proposal file. No code was written after the merge.
Set-up build: finished without error.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | equal in order, 3 of 3 calls | 3 of 3 (70, 42 flow, 28 solid) | met |
| N2 | the removed feature named, for each | 70 of 70, baseline 0 problems | met |
| R2 | 0 entries not as stated | 0 of 70 | met |
| R3 | 0 not as stated; at least 1 with conflicts | 0 of 70 (24 value switches); 42 with conflicts | met |
| S1 | every BASE line at HEAD | 37 of 37 (70 lines at HEAD) | met |
| G1 | only the registered files | the 14 files, no other | met |
| G2 | one description; one row | 81 tools at both, order kept, only the `description` of `list_features` differs; only line 268 of `docs/mcp-tools.md` differs | met |
| B1 | pass, files unedited | baseline_hashes 3 passed, 1 ignored (an existing record); case_hashes_w48u 1 passed; w48v_case_hashes: BASE and HEAD print the same 43 lines (deviation 1) | met |
| E1 | pass, L2 and L3 ignored records | list_features_f1026 5 passed, 4 ignored (L1, L1a, L2, L3); tool_list_f275 8; project_list_f270 1; overset_features_f312 1; validate_case_feature_rules_f1116 7; planar_pair_tools_f1147 cab_ 1 passed | met |
| L6 | largest page under 36 000 bytes | 35 488 bytes, 3 pages; largest page of one entry 26 310 | met |
| E2 | pass | build_mesh_f1088 9, doc_counts_f1021 4, golden_every_tool_f1001 1, import_mesh_units_f1024 1, inspect_mesh_f1023 9, inspect_mesh_list_f1023 1, project_runs_w48f 3, project_w48f 10, show_view_case_forms_f1009 5, show_view_description_f1005 4, show_view_section_f1007 7, solid_tools_f405 5, errors_catalogue_adr0730 5 passed; 0 failed | met |
| P1 | exit 0 each | rcfd-api --lib 161 and rcfd-mcp --lib 18 passed; fmt 371 and 78 target files, no difference; clippy no warning; docs_site and the proposal check with this addendum, exit 0 | met |
| A1 | 0 that do not apply | 0 of 353 | met |

| Id | Caught by | What it printed |
|---|---|---|
| M1 | R1 | 0 of 3 calls equal; 37 entries of 70 |
| M2 | R1 | 1 of 3 calls equal; `missing mesh_map` |
| M3 | R3 | 24 of 70 not as stated |
| M4 | R3 | 42 of 70 not as stated, 0 with conflicts |

4 of 4 caught; each build log shows rcfd-api compiled from the copy's own path, and each named test failed on its
`MISSED` line.

**Deviations.** (1) B1's row says "pass" for `w48v_case_hashes`, but its one test is ignored: it is a tool that prints the
case hashes for comparing two commits. In the registered command it ran nothing (0 passed, 1 ignored). It was then run
as its header says, with `--ignored`, on the BASE copy and at HEAD: the two outputs are byte for byte equal. No limit was
changed. (2) The scratch scripts printed "exit 0" for every command, failing ones included, because `$(date)` in the same
`echo` reset the status. Those printed codes are not used: the results above are read from the logs (cargo's `Finished`,
the `test result` lines, no error or warning), and `fmt_check.py` was called once more for its exit code, 0.

**Seen, not a check.** The entry of `boundary_conditions` alone takes about 26 000 bytes, 24 012 of them its conflicts. A
page always holds at least one entry, so an entry that grew past 36 000 bytes would break L6, which would report it.

**Not run.** The whole crates' integration suites (rule 7) and the hosted gate (the lead's joint gate).

**Decision by the registered rule: done.** Every check met, M1 to M4 each caught by its named catcher, no amendment.

Size (actual): done; 0; 2; 0; 170000

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Status: done.

> ADR 1254, 2026-12-21, done: the work of ADRs 1055 and 1059 landed on today's main and every check run again: list_features returns all 70 registry features (42 flow, 28 solid, in registry order) with the fields of F-1026, the schema's default of the switch and the registry's conflicts (42 with conflicts); the 37 entries returned before keep their bytes, a missing feature is named (70 of 70), baseline_hashes and the case hashes are unchanged, 4 of 4 mutations caught.
