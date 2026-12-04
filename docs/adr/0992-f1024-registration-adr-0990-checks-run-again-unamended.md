# ADR 0992: F-1024 registration: ADR 0990's checks run again on main in their corrected form, with no amendment

Status: **REGISTERED 2026-12-04, written before any code of F-1024 under this registration and before any run of its
checks.** Before this text nothing of this registration was compiled or run: the files under "What was read" were read,
`git fetch` showed `origin/main` at f9e8f3ce (the brief's commit, equal to the branch), and `df -h /e` gave 497 GB free on
E:. Every number below that is not a limit is taken from ADR 0990, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1024-import-mesh-units-unamended.md` ([the brief](briefs/f1024-import-mesh-units-unamended.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1024-import-mesh-units-unamended`, at f9e8f3ce. Scratch folder `E:/projects/cfd/w49i-work/f1024-import-mesh-units-unamended-scratch`,
with `CARGO_TARGET_DIR` its `target` and `CARGO_BUILD_JOBS=8`. This is a further registration of F-1024 under rule 13; its
parent is [ADR 0990](0990-f1024-registration-import-mesh-length-unit-sidecar-and-warnings.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 120000

## The item and the decision it carries out

The acceptance of F-1024, read from `docs/roadmap.json` by a script, is ADR 0990's text, unchanged; its clauses a1 to a7
are ADR 0990's. On main F-1024 is `partial`: ADR 0990 met every clause and caught 11 of 11 mutations, but C2 and C7 (the
tests asked `inspect_mesh` through `Workspace::call`, which does not answer it) and G1 (the golden edit's key order) were
met only after its amendments 1 and 2. The lead's decision of 2026-11-30 in the brief: ADR 0990's checks run again on main,
where the code and the corrected golden edit are merged (e7d88ec3 and the merge 85714ca5), with C2 and C7 in their
corrected form (`amend1_*`) and G1 on the corrected golden registered from the start, limits unchanged, each check run
once, the mutations as registered, and no code change.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 0990 in full (its amendments, addendum and answers
included); [ADR 0987](0987-f1139-registration-adr-0964-checks-run-again-unamended.md) in full, for the form. At f9e8f3ce:
`crates/rcfd-workspace/tests/import_units_f1024.rs` (the list of its tests and assertions, lines 1 to 60 and the
assertion lines below); `crates/rcfd-mcp/tests/import_mesh_units_f1024.rs` lines 1 to 60 and the assertion line;
`crates/rcfd-workspace/src/import_report.rs` lines 1 to 66, 100 to 140 and 182 to 456 (`Census`, `Scan::int`,
`Scan::size`, `census`, `entities`, `elements_v2`, `elements_v4`, `fallback`, `warnings`, `add_new_fields`) and the line of
`u1_warnings_cut_to_the_budget`'s assertion; `crates/rcfd-workspace/src/meshes.rs` lines 380 to 395, 400 to 480 (the
`notes` of each reader), 518 to 630 and 885 to 900; the committed patch
`crates/rcfd-workspace/tests/import_units_f1024.mutation.patch` (ADR 0990's MU2; without its first line it passes
`git apply --check` at f9e8f3ce); the `import_mesh` entry of `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`
(it holds `length_unit` before `name`, as amendment 2 of ADR 0990 placed it). No outside source; none is needed (ADR 0990,
"What was read").

## The tests on main that check each clause

No clause lacks a test on main, so no new test file is written. The two ignored records
`c2_sidecar_holds_unit_hash_inventory_and_warnings` (line 315) and `c7_scale_untouched_and_meshes_without_sidecar_as_before`
(line 654) stay ignored and are not run; their corrected forms are the checks C2 and C7 here. In
`crates/rcfd-workspace/tests/import_units_f1024.rs` (W below) and `crates/rcfd-mcp/tests/import_mesh_units_f1024.rs` (M),
each test prints its rows with `met` or `MISSED` and ends in one assertion:

| Check | Test | Assertion |
|---|---|---|
| C1 | `c1_length_unit_values_and_default` | W line 308 |
| C2 | `amend1_c2_sidecar_holds_unit_hash_inventory_and_warnings` | W line 893 |
| C3 | `c3_each_warning_on_a_sample_that_raises_it` | W line 456 |
| C4 | `c4_named_samples_raise_no_warning` | W line 484 |
| C5 | `c5_census_agrees_with_the_reader` | W line 557 |
| C6 | `c6_existing_fields_keep_their_values` | W line 641 |
| C7 | `amend1_c7_scale_untouched_and_meshes_without_sidecar_as_before` | W line 955 |
| C8 | `c8_write_rule_journal_and_list` | W line 794 |
| C9 | `c9_import_mesh_schema_gains_length_unit_only` | M line 115 |
| U1 | `u1_warnings_cut_to_the_budget` | `crates/rcfd-workspace/src/import_report.rs` line 489 |

## Checks

ADR 0990's rows with its limits, each run once in the release profile on the tip of this branch (the registration's
commit; nothing else is committed before the run). The model is ADR 0990's code as merged; no row is of kind validation,
as the item claims no agreement with a measured case. Every limit is exact, so every margin is 1.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 | ADR 0990 C1: five units recorded in result and sidecar, the default `unknown`, `km`, `M`, empty and 1 refused with -32602 and nothing changed | 5 of 5; default `unknown`; 4 of 4 refused, 0 files changed | the acceptance (a1); ADR 0990 C1 | as stated | 1 | code verification |
| C2 | a2 | ADR 0990 C2 as corrected by its amendment 1 (`inspect_mesh` asked through `Workspace::inspect_mesh`): the sidecars of five imports hold the unit, the source hash, the files, the notes, the warnings and the inventory of `inspect_mesh` | 5 of 5 sidecars equal as stated | the acceptance (a2); the tolerance table, row "Bit-identity of default output"; ADR 0990 C2 | 5 of 5 | 1 | code verification |
| C3 | a3 | ADR 0990 C3: the warnings of `cad_export.msh`, S-v4 and S-dims equal the fixed lists | 3 of 3 exactly as listed | the acceptance (a3); ADR 0990 C3 | 3 of 3 | 1 | code verification |
| C4 | a3 | ADR 0990 C4, negative control: twelve Gmsh samples and `rotor_stator_360` give no warning | 13 of 13 with no warning | the acceptance (a3); ADR 0990 C4 | 13 of 13 | 1 | code verification |
| C5 | a3 | ADR 0990 C5: the census against the reader and the binary samples against their ASCII twins | 15 of 15 equal; 6 of 6 twins equal | the acceptance (a3); the tolerance table, row "Same discrete problem by two routes"; ADR 0990 C5 | as stated | 1 | code verification |
| C6 | a4 | ADR 0990 C6: the keys, the old fields equal to the reader's values, the old fields of a `mm` call equal to those of a call without | 15 of 15 for each part | the acceptance (a4); ADR 0990 C6 | 15 of 15 | 1 | unchanged default output |
| C7 | a5, a7 | ADR 0990 C7 as corrected by its amendment 1: files outside `meshes/` unchanged, `content_hash` and points equal with and without the sidecar, `check_case_mesh` and `inspect_mesh` equal, hashes unchanged after the sidecar is deleted | all equal | the acceptance (a5); the tolerance table, row "Bit-identity of default output"; ADR 0990 C7 | all equal | 1 | unchanged default output |
| C8 | a2 | ADR 0990 C8: the journal line, the repeat that writes nothing, the stale sidecar refused with 1004, `list_meshes` without the sidecar | 3 of 3 as stated | the acceptance (a2); ADR 0187 M5 and ADR 0188 J5; ADR 0990 C8 | 3 of 3 | 1 | code verification |
| C9 | a6 | ADR 0990 C9: `import_mesh`'s schema gains `length_unit` (string, the five values) and nothing else against the golden; a `mm` call writes the sidecar, a `km` call is refused and writes nothing | as stated | the acceptance (a6); ADR 0990 C9 | as stated | 1 | code verification |
| U1 | a4 | ADR 0990 U1: an old result of about 30 000 bytes with 2 000 warnings stays within `TEXT_BUDGET`, old keys unchanged, `warnings` a prefix, `warnings_total` 2 000 | as stated | `TEXT_BUDGET` (ADR 0135 F8); ADR 0990 U1 | as stated | 1 | code verification |
| G1 | a6 | ADR 0990 G1 on the corrected golden of main (its amendment 2): the seven test files that hold the project golden | 0 failed | rule 3; the acceptance (a6); ADR 0990 G1 | 0 failed | 1 | unchanged default output |
| DE | a4, a5, a7 | ADR 0990 DE: the existing tests unedited and passing, `rcfd-workspace` and `rcfd-mcp` `--lib` and the seven named files | 0 failed | rule 3; the acceptance (a4, a5); ADR 0990 DE | 0 failed | 1 | unchanged default output |
| B1 | a7 | `baseline_hashes`, the file unedited | pass | rule 3; ADR 0990 B1 | pass | 1 | unchanged default output |
| N1 | a6, a7 | `git diff --stat origin/main` at the tip after the run names only this ADR and `docs/roadmap/proposals/0992-F-1024.json`; the committed patch passes `git apply --check` without its first line | none else; applies | rule 3; rule 9; rule 2 | none else; applies | 1 | unchanged default output |

**The registered run**, each command once, in the worktree, with
`CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1024-import-mesh-units-unamended-scratch\target` and `CARGO_BUILD_JOBS=8`:

0. before the run, by rule 7: `cargo fmt -p rcfd-workspace -p rcfd-mcp --check`; `cargo clippy -p rcfd-workspace -p
   rcfd-mcp --all-targets -- -D warnings`; `cargo build --release -p rcfd-mcp -p rcfd-cli -p rcfd-runner` (the binaries
   some named tests start; a build, not a check);
1. `cargo test -p rcfd-workspace --release --test import_units_f1024 -- --test-threads=1 --nocapture` (C1 to C8; the two
   ignored records are not run) and `cargo test -p rcfd-mcp --release --test import_mesh_units_f1024 -- --nocapture` (C9);
2. `cargo test --release --no-fail-fast --lib -p rcfd-workspace -p rcfd-mcp -- --nocapture` (U1 and the rest of DE's
   `--lib`); `cargo test -p rcfd-workspace --release --no-fail-fast --test mesh_f272 --test journal_f273 --test
   feed_replay_f275 --test exodus_import_f1036 --test calculix_import_f1037`; `cargo test -p rcfd-mcp --release
   --no-fail-fast --test mesh_setup_f272 --test define_region_f1027` (DE);
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
4. `cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test tool_list_f275 --test
   golden_every_tool_f1001 --test inspect_mesh_f1023 --test inspect_mesh_list_f1023 --test doc_counts_f1021 --test
   solid_tools_f405` (G1);
5. after the proposal commit: `git diff --stat origin/main` and `git apply --check` of the patch without its first line
   (N1); `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1143
   docs/roadmap/proposals/0992-F-1024.json`; `python scripts/process_report.py --check`.

A command of more than two minutes runs in the background and is waited for. A test that fails on a file refused by the
operating system under the shared machine's load is reported as such, not run again.

**Defaults (rule 3).** No code, test, golden, hash table or `baseline_hashes.rs` is touched; the files this work commits
are this ADR and its proposal file. B1, DE and G1 are the bit-identity checks.

## Negative controls and mutations (rule 16)

C1's refusals, C4, C8 (b) and C9's refusal are the negative controls. ADR 0990's MU1 to MU11, each once on a `git
archive` copy of the registration's commit in `E:/projects/cfd/w49i-work/f1024-import-mesh-units-unamended-scratch/mut`,
made a git repository there so that `git diff --stat` is shown before each run (one file, one line changed, two for MU2)
and reset after it, with `--target-dir target/mutation`. The committed patch (MU2) is already on main; none is added.
Each mutated line is reached by the test named: MU1 to MU5 and MU9 lie in the census or `warnings`, which every Gmsh
import of C3 and C5 runs; MU6, MU7, MU10 and MU11 in `import_mesh`, which C1, C8, C2 and C6 call; MU8 in `list_meshes`,
which C8 (c) calls. The exact texts (I: `crates/rcfd-workspace/src/import_report.rs`, S: `crates/rcfd-workspace/src/meshes.rs`):

- **MU1** I line 369: `if total - c.untagged == 0 {` becomes `if total == 0 {`.
- **MU2** the committed patch `import_units_f1024.mutation.patch` (I lines 299 and 319: `add(c, etype, first);` becomes
  `add(c, etype, if ntags == 0 { 0 } else { 1 });`); its `# expect-fail:` command is the run.
- **MU3** I line 53: the filter of `dropped` gains `&& **t != 15` at the end of its condition.
- **MU4** I line 407: `if d.len() >= 2 {` becomes `if d.len() >= 3 {`.
- **MU5** I line 423: `fallback(&name)` becomes `fallback(&name).filter(|_| region == "patch")`.
- **MU6** I line 18: `"unknown"` becomes `"m"`.
- **MU7** S line 559: `if std::fs::read(&sidecar_path)` becomes `if false && std::fs::read(&sidecar_path)`.
- **MU8** S line 894: `Ok(t) if t.is_file() && name.ends_with(SIDECAR_SUFFIX)` becomes `Ok(t) if false && t.is_file()
  && name.ends_with(SIDECAR_SUFFIX)`.
- **MU9** I line 291 (the binary branch of `elements_v2`): `let t = r.int()?;` becomes `let t = r.size()? as i64;`.
- **MU10** S line 528: `Frame::new([0.0, 0.0, 1.0], [0.0; 3])` becomes `Frame::new([1.0, 0.0, 0.0], [0.0; 3])`.
- **MU11** S line 624: `"notes": notes,` becomes `"notes": notes.iter().cloned().chain(warnings.iter().filter_map(|w| w["message"].as_str().map(String::from))).collect::<Vec<String>>(),`
  (the messages of the warnings appended to the reader's notes).

| Id | Expected to be caught by | Test run on the mutant |
|---|---|---|
| MU1 | C3 | `c3_each_warning_on_a_sample_that_raises_it` |
| MU2 | C3 | the patch's `# expect-fail:` command (the same test) |
| MU3 | C3 | `c3_each_warning_on_a_sample_that_raises_it` |
| MU4 | C3 | `c3_each_warning_on_a_sample_that_raises_it` |
| MU5 | C3 | `c3_each_warning_on_a_sample_that_raises_it` |
| MU6 | C1 | `c1_length_unit_values_and_default` |
| MU7 | C8 (b) | `c8_write_rule_journal_and_list` |
| MU8 | C8 (c) | `c8_write_rule_journal_and_list` |
| MU9 | C5 | `c5_census_agrees_with_the_reader` |
| MU10 | C2 | `amend1_c2_sidecar_holds_unit_hash_inventory_and_warnings` |
| MU11 | C6 | `c6_existing_fields_keep_their_values` |

Each is run as `cargo test --release --target-dir target/mutation -p rcfd-workspace --test import_units_f1024 <test> --
--test-threads=1 --nocapture` in the copy. A mutation that is not caught is recorded as not caught, with the printed rows
that show its line was reached; a mutation that does not compile is not a run.

## Decision rule

Done for F-1024 if every row of the checks table holds in its one registered run with no amendment of this ADR, the
defaults are bit-identical (DE, B1) and each of MU1 to MU11 is caught by a registered check; partial otherwise. A mutation
that does not compile, or a run not made for lack of disk space, is not a run and makes the item partial. A check that
misses is recorded as a miss with its cause and is not run again; if it can only be corrected by an edit of an existing
test, the work stops there and reports.

## Not covered

As ADR 0990: counted dropped-element warnings for the other readers; a sidecar for a mesh imported before F-1024; reading
the sidecar anywhere (F-1033); conversion of coordinates by the unit; unnamed physical groups; the Studio.

## Addendum 1: results (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. Nothing above this addendum is
changed, and this ADR was not amended. Every check ran once, in the release profile, on the registration's commit
5c89c735 (no other commit before the run), with the registered environment. Step 0: `cargo fmt -p rcfd-workspace -p
rcfd-mcp --check` clean; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` clean; the release
build of `rcfd-mcp`, `rcfd-cli` and `rcfd-runner` finished.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| C1 | 5 of 5; default `unknown`; 4 of 4 refused, 0 files changed | 5 of 5 recorded in result and sidecar; no argument gives `unknown` in both; `km`, `M`, empty and 1 refused with -32602, files unchanged | met | code verification |
| C2 | 5 of 5 sidecars | 5 of 5: `cad_export.msh`, `rotor_stator_360`, `hex_v2.2_bin.msh`, the Exodus and the CalculiX sample, inventories of 10, 8, 4, 6 and 7 regions equal to `inspect_mesh`'s, `source_hash` equal to `filehash` | met | code verification |
| C3 | 3 of 3 exactly | `cad_export.msh` w1 336, w2 336 of 336, 10 fallback names; S-v4 w1 7, 6 fallback names; S-dims w2 4 of 12, w3 5 (type 1 two, type 15 three), w4 `fluid` in 2 and 3, w5 `entity_2_9` | met | code verification |
| C4 | 13 of 13 | 13 of 13 with `warnings` [] | met | code verification |
| C5 | 15 of 15; 6 of 6 twins | 15 of 15 (cells and header totals), 6 of 6 twins | met | code verification |
| C6 | 15 of 15 each | keys 15, reader's values 15, the `mm` call's old keys equal 15 | met | unchanged default output |
| C7 | all equal | files outside unchanged; `content_hash` 3b88f3ad949507b5 and 366d9bff03828925 equal in P and Q; points bit for bit; `check_case_mesh` and `inspect_mesh` equal; hashes unchanged after the sidecar is deleted | met | unchanged default output |
| C8 | 3 of 3 | one `mesh_imported` line with `length_unit` and `sidecar`; the repeat wrote nothing; the stale sidecar refused with 1004, files unchanged; `list_meshes` lists 1 mesh | met | code verification |
| C9 | as stated | `length_unit` string with the five values; the rest equal to the golden's; `required` [`path`]; `mm` writes the sidecar; `km` refused with -32602, nothing written | met | code verification |
| U1 | as stated | old 29 920 bytes, whole 35 987, 129 of 2 000 warnings kept, old keys unchanged | met | code verification |
| G1 | 0 failed | `doc_counts_f1021` 4, `golden_every_tool_f1001` 1, `inspect_mesh_f1023` 9 (4 ignored), `inspect_mesh_list_f1023` 1, `project_list_f270` 1, `solid_tools_f405` 5 (2 ignored), `tool_list_f275` 8 passed, 0 failed | met | unchanged default output |
| DE | 0 failed | `--lib`: `rcfd-mcp` 18 (1 ignored), `rcfd-workspace` 28; `mesh_f272` 7, `journal_f273` 9, `feed_replay_f275` 1, `exodus_import_f1036` 1, `calculix_import_f1037` 1, `mesh_setup_f272` 2, `define_region_f1027` 9 passed, 0 failed | met | unchanged default output |
| B1 | pass | 3 passed, 1 ignored, 0 failed; the file unedited | met | unchanged default output |

N1 and the rule-7 checks after the proposal commit are in Addendum 2.

Mutations, each once on the `git archive` copy of 5c89c735 (made a git repository) with `--target-dir
target/mutation`; each compiled, `git diff --stat` before each showed one file, 1 insertion and 1 deletion (MU2: 2 and
2), and the copy was reset after each:

| Id | Caught by |
|---|---|
| MU1 | C3 (`cad_export.msh`, S-v4; 1 of 3) |
| MU2 | the committed patch's `# expect-fail:` command failed: C3 (`cad_export.msh`, S-dims; 1 of 3) |
| MU3 | C3 (S-dims; 2 of 3) |
| MU4 | C3 (S-dims; 2 of 3) |
| MU5 | C3 (`cad_export.msh`; 2 of 3) |
| MU6 | C1 (no argument gave `m`) |
| MU7 | C8 (b) (files changed) and (c) (`meshes/x.msh` listed) |
| MU8 | C8 (c) (two sidecars listed, total 3) |
| MU9 | C5 (the three binary 2.2 samples, census error; 12 of 15, 3 of 6 twins) |
| MU10 | C2 (0 of 5 inventories equal) |
| MU11 | C6 (`cad_export.msh`, S-dims; values 13 of 15) |

11 of 11 caught. Deviations: none. Not run: nothing registered was left out.

Size (agent), actual: done; 0; 0; 0; 120000

### Decision

By the registered rule: **done**, subject to N1 in Addendum 2. Every row of C1 to C9, U1, G1, DE and B1 held in its one
run with no amendment of this ADR, the defaults are bit-identical (DE, B1) and 11 of 11 mutations were caught by a
registered check.

### For the lead: roadmap entries

> Status of F-1024: done.

> ADR 0992, 2026-12-04, done: ADR 0990's checks run again unamended on main, C2 and C7 in their corrected form and G1 on the corrected golden registered from the start; import_mesh records length_unit (5 of 5, default unknown, 4 of 4 refused) in the result and in meshes/<name>.import.json with the source hash and inspect_mesh's inventory (5 of 5); the five warnings on their samples (3 of 3) and none on 13 named meshes; old fields unchanged (15 of 15); mesh.scale and case hashes untouched; golden tests 0 failed; defaults bit-identical; 11 of 11 mutations caught.

## Addendum 2: N1 and the checks after the proposal commit (2026-12-04)

Run once each at 23a1838c (Addendum 1 and the proposal file). N1: `git diff --stat origin/main` (f9e8f3ce) names this ADR
and `docs/roadmap/proposals/0992-F-1024.json`, nothing else; the committed patch without its first line passes `git apply
--check`: **met**. `cargo test -p rcfd-cli --release --test docs_site`: 2 passed. `python scripts/roadmap_proposals.py
check --start 1143 docs/roadmap/proposals/0992-F-1024.json`: "F-1024: partial -> done; gap removed; note + 566
characters". `python scripts/process_report.py --check`: one failure, `docs/adr/index.md` not current, a generated file
left to the lead (rule 9). Decision by the registered rule, with N1 met: **done**.

## Answers of the maintainer (2026-12-04), written by the lead

No open questions. Merged at 75952edfd; F-1024 recorded done.
