# ADR 1081: F-1034 registration: immutable case revisions bound to their validation, and start_run gated on it

Status: **REGISTERED 2026-12-05, written before any code of F-1034 and before any run of its checks.** Before this text
nothing of this record was written in the repository and nothing of it was compiled or run: the files under "What was
read" were read, and at step 0 `python scripts/fmt_check.py rcfd-workspace rcfd-mcp` (clean) and
`cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` (exit 0) were run on the base. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1034-case-revisions-run-gate.md` ([the brief](briefs/f1034-case-revisions-run-gate.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1034-case-revisions-run-gate`,
fixed base 35db03cbf2eabe58c259b15356eedada4d1d808f (35db03cbf, the lead's brief commit on main 97400258; never
`origin/main`). Scratch folder `E:/projects/cfd/w49i-work/f1034-case-revisions-run-gate-scratch`, with its own
`CARGO_TARGET_DIR` (`target`), `TMP` and `TEMP` (`tmp`) and `CARGO_BUILD_JOBS=8`. Scoped by
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key
`case-revisions-and-run-gate`); depends on `validate_case` (F-1032, [ADR 1007](1007-f1032-registration-validate-case-resolved-spec-and-coded-diagnostics.md),
[ADR 1018](1018-f1032-registration-validate-case-checks-with-corrected-seeds.md)) and the project trash
([ADR 0736](0736-f829-proposal-a-project-trash-with-restore-and-compare-and-set-for-settings-set.md)).

Size (agent): partial; 1; 1; 2; 160000

## The item

F-1034's acceptance in `docs/roadmap.json` (read with a script), cut into clauses:

- **c1** Every accepted `edit_case`, `new_case` and `define_region` write keeps the written bytes as an immutable revision
  named by the hash the journal records.
- **c2** `validate_case`'s result is stored with the revision it checked.
- **c3** `start_run` validates the revision it starts and refuses it with code 1003 and the located diagnostics when an
  error-level diagnostic stands, queuing nothing.
- **c4** A case that starts today with no error-level diagnostic starts with the same `run.json` and run bytes, and the
  reply gains only a `validation` field `{revision, errors, warnings}`.
- **c5** A revision is removed only through the trash of ADR 0736.
- **c6** The start_run reply golden `start_run_project_f1002.json` gains only that field; that golden edit is additive and
  needs the maintainer's approval.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, first; ADR 1018 in full; F-1034's roadmap entry (by a script);
ADR 0932 lines 115 to 135, 198 to 206 and 278 to 290. Code at 35db03cbf: `crates/rcfd-workspace/src/lib.rs` (all),
`runs.rs` lines 300 to 792 (`start_run`, `start_solid`, `dry_start`, `rerun_run`), `write.rs` (all, `edit_case`),
`create.rs` lines 150 to 249 (`prepare_case` sources, `write_case`, `new_case`), `cases.rs` (all, `create_by`),
`recipes.rs` lines 40 to 163 (`define_region`), `journal.rs` lines 1 to 80, `trash.rs` (all);
`crates/rcfd-project/src/trash.rs` lines 1 to 100 and 230 to 415, `paths.rs` lines 48 to 90, `records.rs` lines 404 to
415 (`hash_bytes`: `fnv64:<16 hex>`); `crates/rcfd-mcp/src/project.rs` lines 430 to 530 (the `validate_case` and
`start_run` descriptors) and 690 to 831 (`validate_case`, `call`); `crates/rcfd-api/src/validate_case.rs` lines 1 to 180
and 930 to 1000 (`Input`, `Report`, `validate`, `page`); `crates/rcfd-api/src/service.rs` line 49 (`VALIDATION` 1003);
the golden `crates/rcfd-mcp/tests/golden/start_run_project_f1002.json` and its test `start_run_golden_f1002.rs` (all);
`crates/rcfd-mcp/tests/project_runs_w48f.rs` lines 1 to 135 and 230 to 330 and the golden `golden/project_shapes.json`
(its `start_run` line); `start_run_default_plan_adr0741.rs` lines 1 to 55, 148 to 156 and 228 to 234;
`new_simulations_f271.rs` lines 1 to 8, 66 and 110 to 130; `crates/rcfd-workspace/tests/solid_run_f990.rs` lines 205 to
230; the "Files you own" lines of the briefs of F-1079 and F-1116; `docs/process/tolerances.md` line 15.

No published source is needed and none is used: the item is bookkeeping (content-addressed copies, a stored check
result, a refusal before a submission), derived from first principles below. The one hash is the project's existing
FNV-1a 64 of `rcfd_project::records::hash_bytes`, the hash the journal already records.

## Finding before any code: the named golden is not the reply, and two other pinned files would change

The acceptance's c6 calls `start_run_project_f1002.json` "the start_run reply golden". It is not: it is `start_run`'s
entry in the project-mode `tools/list` (name, description, annotations, `_meta` and `inputSchema`), held byte for byte by
`start_run_golden_f1002.rs::start_run_live_entry_is_its_golden`. It holds no reply field, so a reply that gains
`validation` leaves it unchanged, and the only way for it to gain a field named `validation` is an input property of
that name.

The reply is pinned in two other places, both existing and not ignored:

- `crates/rcfd-mcp/tests/golden/project_shapes.json`, key `start_run` (`{case, run, state, store}`), compared exactly by
  `project_runs_w48f.rs::f3_f11_project_tools_on_runner_made_runs` (F3, the reply of `start_run {case: cases/cavity.toml}`);
- `crates/rcfd-mcp/tests/start_run_default_plan_adr0741.rs` lines 155, 212, 233 and 253: the sorted keys of four
  `start_run` replies equal `[case, run, state, store]` or `[case, run, state]`.

(`new_simulations_f271.rs` line 123 asserts the same, but its test is ignored as retired by ADR 0741.)

A reply that gains `validation` on every start (c4 as written) makes the F3 test and the ADR 0741 test fail. Rule 2
forbids editing them and rule 3 forbids editing a golden outside the approved additive class, which the maintainer
approves for the one golden c6 names, not for these. By the lead's instruction for this brief ("if another would change,
stop after the registration and report with options and a recommendation"), **this work stops after this registration**:
no code is written until the maintainer answers question 1 below. The design and checks are registered here in full so
that the answer needs only an amendment naming the option.

## Design (from first principles)

**D1 The revision store** (new file `crates/rcfd-workspace/src/revisions.rs`, `pub mod revisions`). A revision is a
file `.rcfd/revisions/<16 hex>`, where `fnv64:<16 hex>` is `hash_bytes` of its bytes, the hash the journal line of the
write records (`new_hash` of `edit_case` and `define_region`, `hash` of `case_created`). `.rcfd/` is not watched and not
read by `Project::validate` (`rcfd-project/src/trash.rs` lines 16 and 17), so a revision adds no change-feed entry and no
project-validation issue. `keep(root, bytes)` creates the file with `rcfd_project::atomic::write_new` (never replacing);
when the name exists with the same bytes it is kept as it is, and with other bytes (an FNV-64 collision) nothing is
written and the call returns an error naming both. The module has no function that removes, renames or rewrites a
revision file.

**D2 Writes keep their revision.** After an accepted write, and only then: `edit_case` (`write.rs`, after
`replace_if_hash_with` returns), `write_case` (`create.rs`, after `create_by`; this covers `new_case` and `start_run
{new_case}`) and `define_region` (`recipes.rs`, after `replace_if_hash_with`) call `keep` with the bytes they wrote. A
failure to keep is not an error of the write (the write and its journal line stand; their replies are unchanged); D4 keeps
the revision again before it validates, so the gate does not depend on it. `refine_case_mesh` writes through `edit_case`
and is covered by it. A dry run and a refused write keep nothing.

**D3 Validation stored with its revision.** `validate_case` (`crates/rcfd-mcp/src/project.rs`), after
`rcfd_api::validate_case::validate`, calls `rcfd_workspace::revisions::record(root, rel, &bytes, &report)`: `keep` of
the bytes it checked, then `.rcfd/revisions/<16 hex>.validation.json` written atomically (replacing the previous result
of the same revision, since the mesh a case reads may change) with `{revision, case, kind, ok, counts, diagnostics}`.
Its reply is unchanged. The diagnostics are `validate_case`'s own; this item adds none and edits none (F-1079 and F-1116
add diagnostics in parallel).

**D4 The gate.** `start_run` with `case` or `new_case`, flow or solid, not `dry_run`: after the argument checks it does
today (so every refusal of today keeps its code and message) and before the submission, the case file's bytes are read
once, kept (D1), validated by `rcfd_api::validate_case::validate` with the same `Input` the tool builds (the confinement
of `meshes::resolve_mesh_file`, `solid` by `rcfd_runner::mesh::solid_case`) and recorded (D3). With one or more
diagnostics of severity `error`, the call returns `RpcError {code: 1003, message: "<case>: revision fnv64:...: N
error-level diagnostics; nothing was queued: <code> at <path>: <message>; ...", data: {revision, errors, warnings,
diagnostics}}` with every error-level diagnostic as `validate_case` gives it (code, severity, check, path, region, line
when known, message, suggestion), and nothing is submitted. Otherwise the submission is as today and the reply gains
`validation: {revision, errors: 0, warnings}`. `from_run` (a rerun of a run's `case.snapshot`) is not gated (question 2).
Limit: the bytes validated are read before the submission, which reads the file again; a write between the two is not
detected (the runner's `case.snapshot` records what ran).

**D5 Removal only through the trash.** `Workspace::trash_revision(hash, reason)` (library, no new MCP tool, so no
tools-list golden changes) moves `.rcfd/revisions/<16 hex>` and its `.validation.json` through `rcfd_project::trash`
with kind `revision`, with the journal line `trashed` as the other trash commands; `list_trash`, `restore_trash` and
`empty_trash` handle it as any item. `trash_case` moves the case file only; its revisions stay.

**D6 The golden edit c6** (under option (b) of question 1): `start_run`'s input schema gains the one property
`validation` (`{"type": "boolean", "description": "true: the reply gains validation {revision, errors, warnings}, the
check of the revision started"}`), which keeps every reply of a call that does not ask byte for byte as today. Under option
(a) `start_run_project_f1002.json` is not edited and the reply gains the field always.

## Checks

The new test files are `crates/rcfd-mcp/tests/case_revisions_f1034.rs` (header `ADR 1081`, `F-1034`; through the
`rcfd-mcp` binary in project mode with the real runner) and unit tests in `revisions.rs`. Each prints its numbers and
`met` or `MISSED` before its one assertion. Cases: the 10 shipped examples and the template `lid_driven_cavity` (made by
`new_case`); the seeded cases of `crates/rcfd-mcp/tests/validate_case_corrected_f1032/` read in place (not edited), copied
into the test project by the test.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1 | `r1_every_accepted_write_keeps_its_revision`: new_case by each of its 5 sources, 3 edit_case writes, 2 define_region writes (create, append), 1 start_run new_case; for each, the journal line's hash names a revision file whose bytes equal the file written; a refused edit_case (1200), a refused define_region and an edit_case dry run add none | 11 of 11 kept and equal; 0 revisions added by the 3 refused or dry calls | the acceptance (c1) | 11 of 11; 0 | 1 | code verification |
| R2 | c1 | `revisions::tests::keep_never_replaces` (unit): keep of equal bytes leaves the file's bytes and modified time; keep under an existing name with other bytes is an error and writes nothing | as stated | the acceptance (c1, immutable) | as stated | 1 | code verification |
| R3 | c2 | `r3_validate_case_result_is_stored_with_its_revision`: validate_case on c01 and b05 of the seed folder; the stored record's revision is the hash of the bytes checked, its counts and diagnostics equal the reply's; the reply equals the reply of the base binary on the same project | equal; 0 reply differences | the acceptance (c2); the tolerance table, row "Bit-identity of default output" (exact) | equal; 0 | 1 | code verification |
| R4 | c3 | `r4_start_run_refuses_a_revision_with_an_error`: every seeded case of the folder whose validate_case reply has ok false, by start_run case; each refused with 1003, data.diagnostics equal to validate_case's error-level diagnostics (code and path each), no run folder made, no run line in the journal, the runner not started | all refused; 0 runs queued; 0 differences | the acceptance (c3) | 11 of 11 | 1 | code verification |
| R5 | c4 | `r5_clean_cases_start_with_the_same_bytes`: the 11 cases, each started once by the head binary and once by the base binary (built from a git archive of 35db03cbf in the scratch folder) in two equal projects; `runs/<id>/run.json` with the fields that name the run, its times, process ids and executables removed, `case.snapshot` and the data files equal; the head reply's keys are the base reply's plus `validation`, with `revision` the hash of the case bytes, `errors` 0, `warnings` equal to validate_case's count; sod run to its end in both, its output files equal | 11 of 11; 0 differences | the acceptance (c4); the tolerance table, row "Bit-identity of default output" (exact) | 11 of 11 | 1 | unchanged default output |
| R6 | c5 | `r6_a_revision_leaves_only_through_the_trash`: trash_case of a case leaves its revisions; trash_revision moves one with its record, list_trash lists it with kind revision, restore_trash brings back equal bytes, empty_trash removes it; and a scan of `revisions.rs` finds no call of `remove_file`, `remove_dir`, `remove_dir_all` or `rename` | as stated; 0 calls | the acceptance (c5) | as stated | 1 | code verification |
| G1 | c6 | `git diff 35db03cbf H -- crates/rcfd-mcp/tests/golden/start_run_project_f1002.json`, parsed: the head JSON with `inputSchema.properties.validation` removed equals the base JSON, and the diff changes no other line's content (additive) | 1 key added; 0 other differences | the acceptance (c6); rule 3 (additive class) | as stated | 1 | unchanged default output |
| E1 | c4, c6 | the named existing files, each once: `start_run_golden_f1002`, `project_runs_w48f`, `start_run_default_plan_adr0741`, `new_simulations_f271`, `run_records_adr0734`, `trash_adr0736`, `define_region_f1027`, `edit_case_refused_f978`, `feed_f273`, `validate_case_f1032`, `validate_case_corrected_f1032`, `structural_run_f990`, `case_facts_adr0737` (rcfd-mcp); `new_case_f271`, `store_runs_f834`, `stop_f834` (rcfd-workspace) | 0 failed; ignored as at 35db03cbf; `start_run_golden_f1002` passes only with the G1 edit | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| DE | c4 | `cargo test --release --lib -p rcfd-workspace -p rcfd-mcp` and `cargo test -p rcfd-api --release --test baseline_hashes` | 0 failed; ignored as at 35db03cbf | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| N1 | c4, c6 | at the head H: `git diff --name-only 35db03cbf H` names only the owned files below; `git diff 35db03cbf H` of `crates/*/tests` other than the new files and the G1 golden, and of `crates/rcfd-api/tests/baseline_hashes.rs`, is empty | as stated | rule 2; rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**Owned files, and no other:** this ADR; `crates/rcfd-workspace/src/revisions.rs` (new); `crates/rcfd-workspace/src/lib.rs`
(the module line); the call of `keep` in `write.rs`, `create.rs` and `recipes.rs`; the gate in `runs.rs`;
`trash_revision` in `trash.rs`; the call of `record` in `crates/rcfd-mcp/src/project.rs` (`validate_case`) and, under
option (b), the `validation` property of the `start_run` descriptor there; `crates/rcfd-mcp/tests/case_revisions_f1034.rs`
and its mutation patch (new); `crates/rcfd-mcp/tests/golden/start_run_project_f1002.json` (G1, under option (b));
`docs/roadmap/proposals/1081-F-1034.json`.

**The registered run**, each command once, in the worktree with the scratch folder's `target`, `TMP` and `TEMP` and
`CARGO_BUILD_JOBS=8`. Before it, on the code commit C: `python scripts/fmt_check.py rcfd-workspace rcfd-mcp` and
`cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`.

1. The set-up build on C: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; and the base build for R3 and
   R5: the same command on a `git archive` copy of 35db03cbf in the scratch folder (`base1081`, its own target folder).
2. On C: `cargo test --release --lib -p rcfd-workspace revisions` (R2); `cargo test -p rcfd-mcp --release --test
   case_revisions_f1034 -- --test-threads=1 --nocapture` (R1, R3 to R6).
3. On C: E1; DE.
4. The mutations, on copies.
5. After the results commit: G1; N1; `cargo test -p rcfd-cli --release --test docs_site`;
   `python scripts/roadmap_proposals.py check --start 1159 docs/roadmap/proposals/1081-F-1034.json`;
   `python scripts/process_report.py --check`; `git apply --check` of every committed `*.mutation.patch`.

## Negative controls and mutations (rule 16)

Negative controls: the refused and dry calls of R1; the clean cases of R5 (not refused); a case whose only diagnostics
are warnings and infos (b08, b09 of the seed folder), which R4 holds is started.

Each mutation runs once on a new `git archive` copy of C in the scratch folder (a path with no `tests` in it), with
`--target-dir target/mutation` from a fresh target folder, the mutated text checked present before the build, compiled
first (`cargo test --no-run`; a mutation that does not compile is not a run), the one named catcher run.

| Id | Mutation | Caught by |
|---|---|---|
| MU1 | `edit_case` does not call `keep` | R1 |
| MU2 | the gate counts only diagnostics of code VC100 as errors | R4 |
| MU3 | `validate_case` does not call `record` | R3 |
| MU4 | `keep` replaces an existing file | R2 |
| MU5 | the reply's `validation.revision` is the hash of the empty text | R5 |
| MU6 | `trash_case` also removes the case's revisions | R6 |

MU2 is committed as `crates/rcfd-mcp/tests/case_revisions_f1034.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test case_revisions_f1034 r4_start_run_refuses_a_revision_with_an_error`.

## Decision rule

Done for F-1034 if every clause holds in its registered run with no amendment, the defaults are bit-identical and each
mutation is caught by a registered check; partial otherwise. A mutation that does not compile, a run not made, or work
stopped before the code makes the item partial (or leaves it todo when nothing was built). The G1 golden edit waits for
the maintainer's word at the merge; that wait does not change the verdict.

## Not covered

The Studio's `save_case` (not named by c1); `from_run` reruns (question 2); a write of the case file between the gate's
read and the submission (D4); revisions of files written outside the workspace's commands (they are kept when
`validate_case` or `start_run` first reads them).

## Open questions for the maintainer

1. **The reply field and the pinned replies (blocks the code).** c4 says the reply gains `validation`; c6 names as the
   reply golden a file that holds `start_run`'s input descriptor, and the reply is pinned by `golden/project_shapes.json`
   (F3 of `project_runs_w48f.rs`) and by four key lists of `start_run_default_plan_adr0741.rs`. Options: (a) the reply
   gains `validation` always; the maintainer approves an additive edit of `project_shapes.json` (`start_run` gains
   `validation: {errors: number, revision: string, warnings: number}`) and of the four key lists (each gains
   `validation`), and `start_run_project_f1002.json` is not edited; (b) the gate always runs, and the reply gains
   `validation` when the call gives `validation: true`, a new input property: then `start_run_project_f1002.json` gains
   exactly the one field `validation` (D6), as c6 states, and no other existing test or golden changes; (c) the reply
   field is dropped and only the gate is built. Recommended: (b). It is the only option under which the one golden c6
   names gains exactly one field and nothing else pinned changes, it keeps every call that does not ask byte for byte as
   today (rule 3, the brief's "opt-in or additive"), and the refusal itself, which is the item's purpose, needs no golden.
   Not taken: it changes how c4 is read, a question of scope (rule 6).
2. **Reruns.** Options: (a) `start_run {from_run}` is not gated: it reruns a snapshot that was gated when it first ran,
   and its paths resolve against the run folder, not the case's (recommended); (b) gated as a case. Not taken: scope.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: d9eaf3364
this registration, alone; then this addendum with the proposal file. The work stopped after the registration, as its
section "Finding before any code" says, by the lead's instruction for this brief: the reply field of c4 would change
`golden/project_shapes.json` (held by `project_runs_w48f.rs` F3) and four key lists of
`start_run_default_plan_adr0741.rs`, existing files that rules 2 and 3 forbid editing without the maintainer's word,
and the golden c6 names holds `start_run`'s input descriptor, not its reply.

Run: step 0 only, on the base (before the registration): `python scripts/fmt_check.py rcfd-workspace rcfd-mcp` clean;
`cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` exit 0. Before each commit:
`cargo test -p rcfd-cli --release --test docs_site` 2 passed, 0 failed.

Not run: every check of the table (R1 to R6, G1, E1, DE, N1), the set-up and base builds, and the mutations MU1 to MU6;
no code, test, mutation patch or golden edit was written. G1's edit of `start_run_project_f1002.json` is not made: under
option (a) of question 1 it is not edited at all, under option (b) it gains the input property of D6, and which applies
is the maintainer's answer.

Deviations: none from the registration; the run was not started.

Size (actual): todo; 1; 0; 2; 150000.

Decision by the registered rule: **todo** (nothing built; work stopped before the code). Question 1 above blocks the
code; question 2 does not. The next step is an amendment naming the maintainer's options, then the registered run.

### Open questions for the maintainer

Questions 1 and 2 of the section "Open questions for the maintainer" above, unchanged: 1 recommended (b), the reply gains
`validation` on request and `start_run_project_f1002.json` gains exactly that input property; 2 recommended (a), reruns
not gated.

### For the lead: roadmap entries

> Status: todo.

> Note: ADR 1081, 2026-12-05, todo: registered and stopped before any code, because the reply field the acceptance asks for would change two pinned existing files (golden/project_shapes.json through project_runs_w48f F3, and four key lists of start_run_default_plan_adr0741.rs) while the golden it names, start_run_project_f1002.json, holds start_run's input descriptor; the maintainer's answer to its question 1 is needed.
