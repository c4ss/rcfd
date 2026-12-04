# ADR 0995: F-1026 registration: ADR 0989's checks of list_features run again unamended, on main with build_mesh, the tool placed after build_mesh

Status: **REGISTERED 2026-12-04, written before any code of F-1026 under this registration and before any run of its
checks.** Before this text the branch merged `origin/main` (e965821f) in the merge commit de91e72a, and that merge was
compiled once (`cargo check -p rcfd-mcp --tests --release`, to see that the resolution builds; no test was run). The files
under "What was read" were read; the numbers below are taken from ADR 0989's Addendum 1, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1026-list-features.md` ([the brief](briefs/f1026-list-features.md)), as issued at e965821f, and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1026-list-features`, at the
merge commit de91e72a (its parents: ef6dc3fa, the last commit of ADR 0989, and e965821f, `origin/main`). Scratch folder
`E:/projects/cfd/w49i-work/f1026-rerun-scratch`, cargo target folder `target` in it, used by this work alone,
`CARGO_BUILD_JOBS=8`. This is a further registration of roadmap item F-1026 (rule 13); its parent is
[ADR 0989](0989-f1026-registration-list-features-catalogue-of-region-features.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 150000

## The item and the lead's decision

The acceptance of F-1026, read from `docs/roadmap.json` on `origin/main` with a script (the item's record only), equal
to the text ADR 0989 quotes; its clauses are ADR 0989's: **a1** a read tool `list_features`; **a2** the flow and solid
features that attach to named regions (at least boundaries by patch kind, `rotating_frame`, `mrf`, `actuator_disk`,
`regions`, `mesh.sliding`, periodic pairs, the solid case's node sets and sets); **a3** each with its case path, region
kinds and mesh properties, variants and validation status with its roadmap item; **a4** built from `case_schema()`, the
solid schema and one table; **a5** a test fails when a catalogue path is not in the schema or an enumeration differs;
**a6** nothing is written; **a7** the tools-list golden gains only this entry (the additive edit approved by the
maintainer on 2026-12-04, ADR 0989's answer to its question 1).

The lead's decision (the brief, "What the lead decided"): F-1026 is partial by ADR 0989 (two amendments: G1's set-up and
the tool's place); since then F-1088 put `build_mesh` right after `import_mesh` on main, so `list_features` goes after
`build_mesh` (`import_mesh`, `build_mesh`, `list_features`, `list_meshes`); first `git merge origin/main` with the
tool-list tests, the golden, `docs/mcp-tools.md` and the doc counts resolved to the combined values; then ADR 0989's
checks registered from the start with the new place, `cargo build --release -p rcfd-cli -p rcfd-runner` before the
tool-list tests, and `define_region_f1027`, `inspect_mesh_f1023`, `canvas_view_f976` and `build_mesh_f1088` named in DE;
L1a's place check replaced by the check of the new place; limits otherwise unchanged; each check run once; the mutations
as registered; no library change and no amendment.

**A reading of the brief, taken on the maintainer's standing instruction of 2026-11-26 (take the recommendation).** The
brief's Task and one sentence of the lead's decision say "ADR 0988's checks", "ADR 0988's" limits and "ADR 0988's
mutations". ADR 0988 registers F-1088 (`build_mesh`), whose own re-run is ADR 0994 by another agent at the same time; the
same paragraph says "ADR 0989's checks registered from the start". This registration runs ADR 0989's checks, limits and
mutations, the checks of F-1026; of ADR 0988 it takes the place of `build_mesh` and its test `build_mesh_f1088`, named in
DE. Recommended over running ADR 0988's checks here, which would duplicate ADR 0994 and leave F-1026 unchecked. It
changes no default, golden or scope.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. ADR 0989 in full (on this branch). ADR
0988's header, checks, mutations, decision rule, amendment 2, addendum 3 and answers (lines 1 to 18, 159 to 300 and 399 to
504). `crates/rcfd-api/src/feature_catalogue.rs` lines 120 to 269 (the variants, `catalogue()` and `list()`: the lines
the mutations change); `crates/rcfd-mcp/tests/list_features_f1026.rs` lines 1 to 265 (header, helpers, L1 and L1a) and
the names of its other tests; `crates/rcfd-mcp/tests/build_mesh_f1088.rs` lines 840 to 850 and 1015 to 1086 (C10 and
C10b: `build_mesh`'s predecessor, and the rest of the list compared with the golden as a set and in order); the merge's
conflicts in `crates/rcfd-mcp/src/project.rs`, the golden, `project_list_f270.rs`, `tool_list_f275.rs`, `project_w48f.rs`,
`project_runs_w48f.rs` and `docs/mcp-tools.md`; `doc_counts_f1021.mutation.patch`; the old mutation script and log of ADR
0989 in `E:/projects/cfd/w49i-work/f1026-list-features-scratch`; `scripts/process_report.py` lines 360 to 420 and 487 to
570 (the registration lint). Every test file of `crates/rcfd-mcp/tests`, `crates/rcfd-workspace/tests` and
`crates/rcfd-cli/tests` was searched for index neighbours on a tool list (`[at - 1]`, `[i + 1]` and the like): the
neighbours of `build_mesh` are held only by `build_mesh_f1088.rs` (C10b: `import_mesh` before it; C10 is the ignored
record with `define_region`) and by `project_list_f270.rs`'s block that takes `build_mesh` off the list (`import_mesh`
before it); no test holds `build_mesh`'s successor, and the four mesh tools of `project_list_f270.rs` are checked
contiguous after both blocks have taken `list_features` and `build_mesh` off.

No published source is needed: the checks read rcfd's own schemas, registry and tool list, with no algorithm and no
reference value. No vendor document is used.

## The merge (de91e72a), done before this registration as the brief orders

Resolved to the combined values, each edit only the entries and counts of `build_mesh` and `list_features`, on the
maintainer's approval of 2026-12-04 (ADR 0989's answer to question 1, and ADR 0988's): the golden is main's with
`list_features`'s entry, unchanged from this branch, inserted after `build_mesh`'s (80 entries); `PROJECT_TOOLS` of
`tool_list_f275.rs` 43 names with `build_mesh` then `list_features`, its count 64; `ADDED` of `project_list_f270.rs` 23
names in the same order, a block taking `list_features` off with `build_mesh` before it, placed before main's block taking
`build_mesh` off, which is kept; `project_w48f.rs` `21 + 43`, the read set keeping `list_features`; `project_runs_w48f.rs`
64 in its two places; `docs/mcp-tools.md` 43 project tools and 64 listed, the row of `list_features` after `build_mesh`'s;
the context lines of `doc_counts_f1021.mutation.patch` 43 and 64 (the same mutation, 43 to 42). In
`crates/rcfd-mcp/src/project.rs` both descriptors and both answers are kept, `list_features`'s descriptor after
`build_mesh`'s, and the comment above it says so; no line of code differs from the two branches'.

## What changes in this branch's own test file, before the run

`crates/rcfd-mcp/tests/list_features_f1026.rs` is this branch's own file (not on main). One commit after this
registration and before any run, citing ADR 0995:

- **L1b** `l1b_list_features_is_a_read_tool_after_build_mesh`: L1a with "right after `build_mesh`, and `list_meshes` right
  after it" for "right after `import_mesh`, and `list_meshes` right after it"; every other item of L1a unchanged.
- L1a becomes an ignored record, `#[ignore]` with the reason "ADR 0995: record of L1a (met in ADR 0989's corrected run);
  build_mesh now stands between import_mesh and list_features, checked by L1b", as ADR 0989's amendment 2 kept L1 (rule 2).
  L1 stays ignored as it is. No other line of the file changes.

No library file changes after the merge, and no other test file.

## Checks

The tests are ADR 0989's (its section "Checks"); each prints its numbers and `met` or `MISSED` per row before its one
assertion. The estimates are ADR 0989's measured numbers.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1b | a1 | the project tool list holds `list_features` once, right after `build_mesh` with `list_meshes` right after it, `_meta.rcfd/access` `read`, `readOnlyHint` true, `destructiveHint` false, input properties exactly `case`, `offset`, `limit`, `additionalProperties` false; a read-only server answers it (`l1b_list_features_is_a_read_tool_after_build_mesh`) | 8 of 8 as stated | the acceptance (a1); the brief (the place) | 8 of 8 | 1 | code verification |
| L2 | a2 | ADR 0989's L2 (`l2_the_catalogue_holds_the_region_features`): the names of all pages equal, in order, the registry's set computed in the test; 9 named features; a solid feature on each of `node_set`, `element_set`, `surface_set`; both `case` filters | equal sets and order; 9 of 9; 3 of 3; 2 of 2 filters | the acceptance (a2) | 36 entries, flow 20, solid 16 | 1 | code verification |
| L3 | a3 | ADR 0989's L3 (`l3_each_entry_has_path_kinds_needs_variants_and_status`) | every entry as stated | the acceptance (a3) | 36 of 36 | 1 | code verification |
| L4 | a4, a5 | ADR 0989's L4 (`l4_paths_and_enumerations_equal_the_schemas`): every path resolves in the test's independent walk of the JSON Schema form, every enumeration equal in order, the variant set equal to D5's | 0 problems; equal sets | the acceptance (a5); the tolerance table, row "Bit-identity of default output" (exact) | 87 variants, 0 problems | 1 | code verification |
| N1 | a5 | ADR 0989's N1 (`n1_the_schema_check_fails_on_a_wrong_catalogue`): four altered replies, each fault named with its path | 4 of 4 named | the acceptance (a5, "a test fails") | 4 of 4 | 1 | code verification |
| L5 | a6 | ADR 0989's L5 (`l5_nothing_is_written`): five calls, the fifth refused with -32602; every file of the project the same bytes, none added or removed | 5 of 5 calls, 0 bytes changed | the acceptance (a6) | 0 | 1 | code verification |
| L6 | a1 | ADR 0989's L6 (`l6_pages_stay_under_the_budget`) | under 36 000 bytes; equal | `TEXT_BUDGET` of `rcfd-workspace` | 19 383 bytes | 1.86 | code verification |
| G1 | a7 | after `cargo build --release -p rcfd-cli -p rcfd-runner`, the existing tests that hold the list: `project_list_f270`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `golden_every_tool_f1001`, `inspect_mesh_list_f1023`, `doc_counts_f1021` | 0 failed | rule 3 (the class of additive golden edits); the acceptance (a7) | 0 failed | 1 | unchanged default output |
| DE | a6, a7 | existing tests, unedited: `rcfd-api` and `rcfd-mcp` `--lib`; `rcfd-api` `feature_registry_f1108`; `rcfd-mcp` `default_f1`, `define_region_f1027`, `inspect_mesh_f1023`, `canvas_view_f976`, `build_mesh_f1088` (ignored records stay ignored) | 0 failed | rule 3 | 0 failed | 1 | unchanged default output |
| B1 | a6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| P1 | a5 | the committed mutation patches apply at the head: `git apply --check` of `list_features_f1026.mutation.patch`, `doc_counts_f1021.mutation.patch` and `build_mesh_f1088.mutation.patch` | 3 of 3 apply | rule 16 | 3 of 3 | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case. Every limit but L6's is exact. L6's
margin is ADR 0989's limit over its measured largest page; ADR 0989 registered 1.2 against its estimate of under 30 000
bytes. L1b's limit is L1a's with the new place, the replacement the brief orders; every other limit is ADR 0989's,
unchanged.

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit of the test change above, every output logged in the scratch folder:

1. by rule 7, before the run: `python scripts/fmt_check.py rcfd-api rcfd-mcp` (as ADR 0989 and ADR 0988 used it: `cargo
   fmt -p ... --check` stops on Windows with os error 206 for these crates) and `cargo clippy -p rcfd-api -p rcfd-mcp
   --all-targets -- -D warnings`;
2. `cargo build --release -p rcfd-cli -p rcfd-runner` (set-up);
3. `cargo test -p rcfd-mcp --release --test list_features_f1026 -- --test-threads=1 --nocapture` (L1b, L2 to L6, N1; L1
   and L1a ignored records);
4. `cargo test --release --lib -p rcfd-api -p rcfd-mcp`; `cargo test -p rcfd-api --release --test
   feature_registry_f1108`; `cargo test -p rcfd-mcp --release --no-fail-fast --test default_f1 --test define_region_f1027
   --test inspect_mesh_f1023 --test canvas_view_f976 --test build_mesh_f1088` (DE);
5. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
6. `cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test tool_list_f275 --test project_w48f
   --test project_runs_w48f --test golden_every_tool_f1001 --test inspect_mesh_list_f1023 --test doc_counts_f1021` (G1);
7. `git apply --check` of the three patches (P1);
8. the mutations (below);
9. after it, by rule 7 and the brief: `cargo test -p rcfd-cli --release --test docs_site`, `python
   scripts/roadmap_proposals.py check --start 1144 docs/roadmap/proposals/0995-F-1026.json` and `python
   scripts/process_report.py --check`.

A command that stops on a file refused by the operating system under the machine's load is reported as such, not run
again to pass.

**Defaults (rule 3).** No schema, CLI help, case hash table, registry, solver file or `baseline_hashes.rs` is touched. The
golden, the four tool-list tests, `docs/mcp-tools.md` and `doc_counts_f1021.mutation.patch` differ from main only by the
approved entry and counts of `list_features` (the merge). The list without a project is unchanged (DE: `default_f1`).

## Negative controls and mutations (rule 16)

N1 and L5's refused call are the negative controls. ADR 0989's mutations, each run once on a `git archive` copy of the
head in the scratch folder (`mut`), with `--target-dir target/mutation` and `CARGO_BUILD_JOBS=8`, `git diff --stat`
recorded before each, the whole file `list_features_f1026` run for each, by ADR 0989's script with the copy's paths.
Reach: every mutated line is in `catalogue()` (lines 151, 192, 218 and the table `MESH_NEEDS` at line 32 of
`feature_catalogue.rs`), in `variants()` (line 136), which `catalogue()` calls for every entry, in `list()` (line 243),
or in the descriptor of `project.rs`; every call of L2 to L6 goes through `list()`, which builds the whole catalogue
before paging, and L1b reads the descriptor through `tools/list`.

| Id | Mutation | Expected to be caught by |
|---|---|---|
| MU1 | D5 lists each enumeration less its last value (line 136) | L4 |
| MU2 | D2 takes features with more than one attachment (line 192; the committed patch) | L2 |
| MU3 | the entry's `validation.status` is always `done` (line 218) | L3 |
| MU4 | the descriptor's access is `write_files` | L1b |
| MU5 | the `mrf` row of `MESH_NEEDS` removed | L3 |
| MU6 | D5 (iii) left out: no variant from the settings tables (line 151) | L4 |
| MU7 | the `case` filter ignored (line 243) | L2 |

MU2 is the committed patch `crates/rcfd-mcp/tests/list_features_f1026.mutation.patch` (already committed by ADR 0989),
first line `# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test list_features_f1026
l2_the_catalogue_holds_the_region_features`; it is not changed.

## Decision rule

Done for F-1026 if every clause holds in its registered run with no amendment (L1b, L2 to L6, N1, G1, DE, B1 and P1 all
met), the defaults are bit-identical (DE, B1) and each mutation MU1 to MU7 is caught by a registered check; partial
otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial.

## Not covered

What ADR 0989 lists under "Not covered" (`mesh.periodic_pairs` and `mesh.interfaces`, the `setup` case kind, features
without an attachment, whether a project's mesh has the regions, writing a toggle, the registry's other conditions, the
Studio). ADR 0988's own checks of `build_mesh` (ADR 0994). `apps/studio-web/capabilities/inventory.json`, which lists the
MCP tools and holds neither `define_region` nor `build_mesh` (ADR 0988 addendum 3), and not `list_features` either: a
Studio file, not this work's. The follow-up of ADR 0989 (the tool-list tests read from the golden) is proposed there and
not repeated here.

## Open questions for the maintainer

None at registration. The reading of "ADR 0988's" as ADR 0989's is recorded above, taken on the maintainer's standing
instruction of 2026-11-26.

## Amendment 1 (2026-12-04): the golden's last byte, written after G1's registered run and before its corrected run

G1's registered command (step 6) was made once at 5bcb9ecb and missed: `golden_every_tool_f1001` (line 44) and
`project_list_f270` `a2_tools_list_with_project_is_the_golden_with_the_f271_changes` (line 166) failed on their first
assertion, that the golden's text equals the serialisation of its value. The other five files passed (`doc_counts_f1021`
4, `inspect_mesh_list_f1023` 1, `project_runs_w48f` 3, `project_w48f` 10, `tool_list_f275` 8). Cause, found by reading
the bytes: the merge de91e72a wrote `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` with a newline after the
JSON (the script that resolved the conflict joined the lines with the empty last line that git's conflict markers left),
where main's golden and this branch's earlier golden end at `}` with no newline. The value of the golden is the intended
one (main's 79 entries with `list_features`'s inserted after `build_mesh`'s: its serialisation equals the file less that
newline). This is a defect of the merge's resolution, not of the code or the tests. The registered result stands as a
miss of G1.

**The correction**, in its own commit after this amendment: the golden's trailing newline removed, nothing else changed
(its bytes then equal the compact serialisation of its value, as on main). **G1a**, the corrected run of the same check,
registered here before it is made: at the correction commit, with the same `CARGO_TARGET_DIR` and the binaries already
built, once `cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test tool_list_f275 --test
project_w48f --test project_runs_w48f --test golden_every_tool_f1001 --test inspect_mesh_list_f1023 --test
doc_counts_f1021`. Limit 0 failed, source and kind as G1's. No test is edited, ignored or skipped. No other check is run
again: L1b, L2 to L6, N1, DE, B1 and P1 do not read the golden's bytes (`build_mesh_f1088` C10b and
`inspect_mesh_list_f1023` parse it, and passed). By the decision rule an amendment makes the item partial whatever G1a
gives.

## Addendum 1: results (2026-12-04)

Commits, in order: de91e72a the merge of `origin/main` (e965821f); 4e687f7e this registration, alone; 5bcb9ecb L1b and
L1a as an ignored record; 047fd092 amendment 1; c826c443 its correction of the golden. Every step of the registered run
was made once at 5bcb9ecb, logs in `E:/projects/cfd/w49i-work/f1026-rerun-scratch`; G1a once at c826c443. Before the run
`python scripts/fmt_check.py rcfd-api rcfd-mcp` (328 and 62 files, clean) and `cargo clippy -p rcfd-api -p rcfd-mcp
--all-targets -- -D warnings` (0 warnings). `cargo build --release -p rcfd-cli -p rcfd-runner` before the tests.

| Id | Limit | Measured | Met |
|---|---|---|---|
| L1b | 8 of 8 as stated | 8 of 8: once, after `build_mesh` with `list_meshes` after it, read, the hints, the three properties, additionalProperties false, answered read-only | met |
| L2 | equal sets and order; 9 of 9; 3 of 3; 2 of 2 filters | 36 entries equal to the 36 expected, in order; 9 of 9; 3 of 3; 2 of 2 | met |
| L3 | every entry as stated | 36 entries, 0 not as stated | met |
| L4 | 0 problems; equal sets | 36 entries, 87 variants, 0 schema problems, 0 entries whose variant set differs | met |
| N1 | 4 of 4 named | 4 of 4, baseline 0 problems | met |
| L5 | 5 of 5 calls, 0 bytes changed | 5 of 5 (`fluid` refused with -32602), 0 files changed | met |
| L6 | under 36 000 bytes; equal | one page of 19 383 bytes; limit 1: 36 pages, largest 2 267; equal byte for byte | met |
| G1 | 0 failed | 2 failed: `golden_every_tool_f1001` (1 of 1) and `project_list_f270` (1 of 1), on the golden's trailing newline (amendment 1); `doc_counts_f1021` 4, `inspect_mesh_list_f1023` 1, `project_runs_w48f` 3, `project_w48f` 10, `tool_list_f275` 8 passed | missed |
| G1a | 0 failed | 7 files, 28 tests passed | met |
| DE | 0 failed | `--lib` rcfd-api 160 (4 ignored), rcfd-mcp 18 (1 ignored); `feature_registry_f1108` 6 (1 ignored); `build_mesh_f1088` 9 (4 ignored records), `canvas_view_f976` 4, `default_f1` 2, `define_region_f1027` 9, `inspect_mesh_f1023` 9 (4 ignored records) passed | met |
| B1 | pass | 3 passed (1 ignored) | met |
| P1 | 3 of 3 apply | 3 of 3 | met |

Mutations, each once on a `git archive` copy of 5bcb9ecb with `--target-dir target/mutation` (log `mutations.log` in
the scratch folder; the copy deleted after), each compiled and each changed line reached: MU1 caught by L4 (87 schema
problems) and N1 (its baseline not clean); MU2 by L2; MU3 by L3 (7 entries); MU4 by L1b (5 of 8); MU5 by L3 (1 entry);
MU6 by L4 (23 entries differ); MU7 by L2 (0 of 2 filters). 7 of 7 caught.

Deviations: amendment 1 and its correction of the golden (the merge's defect); the fmt command, as registered. Not run:
the whole crates' integration tests (rule 7), `npm test` (no Studio file touched). Defaults: no schema, case hash table,
registry or solver file changed; `baseline_hashes` and `default_f1` pass; the golden equals main's value with only
`list_features`'s entry added (checked by a script against `origin/main` at e965821f).

Size (actual): partial; 1 (amendment 1); 0; 0; 150000.

Decision by the registered rule: **partial**. Every clause held, the defaults are bit-identical and 7 of 7 mutations
were caught, but G1 missed in its registered run (the golden's trailing newline left by the merge's resolution) and was
met only in G1a after amendment 1.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0995, 2026-12-04, partial: ADR 0989's checks run again on main with build_mesh, list_features placed after build_mesh; L1b to L6, N1, DE, B1 and P1 met, 36 entries, 87 enumerations equal the schemas, 7 of 7 mutations caught; G1 missed in its registered run on a trailing newline the merge left in the golden, met in G1a after amendment 1.

> Gap: Every clause of F-1026 held (ADR 0995) and 7 of 7 mutations were caught, but G1 missed in its registered run because the merge left a trailing newline in the project golden; amendment 1 removed it and G1a passed. A run of ADR 0995's checks with no amendment on the corrected branch closes it; no code change.
