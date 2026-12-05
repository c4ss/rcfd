# ADR 1097: F-1034 registration: case revisions and the start_run gate, with an opt-in reply field

Status: **REGISTERED 2026-12-05, written before any code of F-1034 and before any run of its checks.** Before this text
no code of F-1034 was written or compiled; [ADR 1081](1081-f1034-registration-case-revisions-and-the-start-run-gate.md)
registered the item and stopped before code on its question 1. Results go in the addenda at the end; nothing above them
is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1034-case-revisions-run-gate.md` ([the brief](briefs/f1034-case-revisions-run-gate.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1034-case-revisions-run-gate`,
fixed base f1adc6e0541f0127758ac543db0d94cf0f544d58 (f1adc6e05, the plain merge of `origin/main` c7260ba40 into the
branch after ADR 1081's commits; never `origin/main`). Scratch folder
`E:/projects/cfd/w49i-work/f1034-case-revisions-run-gate-scratch`, its own `CARGO_TARGET_DIR` (`target`), `TMP` and
`TEMP` (`tmp`), `CARGO_BUILD_JOBS=4` (the lead's instruction of 2026-12-05: about 10 GB of free memory; free memory is
checked before each heavy step).

ADR 1081's two questions are answered: question 1, option (b), and question 2, option (a), the maintainer's answer of
2026-12-05, recommended option taken (relayed by the lead): the gate always runs; the reply gains `validation` only when
the call passes the new input `validation: true`; only `start_run`'s tools-list entry `start_run_project_f1002.json`
gains exactly that one input property, as an additive golden edit; every existing call replies exactly as today;
`from_run` is not gated. The lead's instruction with it: `golden/project_shapes.json` and the four key lists of
`start_run_default_plan_adr0741.rs` must pass unedited, and if anything else pinned changes, stop and report.

Size (agent): todo; 1; 2; 1; 120000

## The item

F-1034's acceptance and its clauses c1 to c6 are ADR 1081's, section "The item", unchanged. Under the answer, c4's
"the reply gains only a validation field" holds for a call with `validation: true`; a call without it replies as today,
and c6's golden gains the input property `validation`.

## What was read

In addition to ADR 1081's list (read for it, at 35db03cbf), at f1adc6e05: `git diff 35db03cbf f1adc6e05` of
`crates/rcfd-api/src/validate_case.rs` (F-1116's `feature_rules::append` and F-1033's `rotor_rules::diagnostics`; `Input`
and `Report` unchanged), of `crates/rcfd-mcp/src/project.rs` (unchanged) and of `crates/rcfd-workspace/src/meshes.rs`
(F-1089's `origin`); `crates/rcfd-mcp/tests/project_list_f270.rs` lines 141 to 300, 398 to 430 and 590 to 660;
`golden_every_tool_f1001.rs` lines 1 to 70; `tool_list_f275.rs` lines 85 to 100; `crates/rcfd-mcp/src/lib.rs` lines 640
to 650 (an argument the schema does not list is refused: `additionalProperties` false). No published source is needed
or used (ADR 1081, "What was read").

## Finding before any code: option (b) changes one more pinned existing test

`project_list_f270.rs::a2_tools_list_with_project_is_the_golden_with_the_f271_changes` (not ignored) takes the live
project-mode tools list apart against `golden/tools_list_project_f270.json`: each later addition to `start_run` is
removed from the live entry by a block of its own (ADR 0739's `site`, lines 266 to 285; ADR 0737's `run_time` and
`dry_run`, lines 353 to 376; ADR 0734's `continue_from`, `max_steps` and `from_run`, lines 398 to 423), and at the end
(lines 620 to 628) the properties the live `start_run` has beyond 7c960bb's must be exactly `[new_case, store]`. A new
input property `validation` is removed by no block, so `added` becomes `[new_case, store, validation]` and a2 fails.
The input property cannot be avoided under option (b): the server refuses an argument its schema does not list
(`rcfd-mcp/src/lib.rs` lines 645 and 646). Every earlier `start_run` property (the eight of ADR 0842) was added with such
a block, an edit of this existing test.

This is a second pinned existing file besides the approved golden. By the lead's instruction, **this work stops after
this registration**; the design and checks below are registered in full so that the answer needs only an amendment.

## Design

ADR 1081's D1 to D5 unchanged, with the base f1adc6e05 (the `Input` that `validate_case` builds is unchanged by the
merge; the gate calls `rcfd_api::validate_case::validate` and so carries F-1116's, F-1033's and F-1079's diagnostics with
no edit of them). Changed by the answer:

**D4' The gate, reply.** As ADR 1081 D4 (refusal 1003 with every error-level diagnostic, nothing queued; `case` and
`new_case`, flow and solid, not `dry_run`, not `from_run`), except that the reply of an accepted start gains
`validation: {revision, errors: 0, warnings}` only when the call gives `validation: true`; with `validation` absent or
false the reply is today's, byte for byte. The refusal does not depend on `validation`. `validation` given with
`from_run` is refused with -32602 as the other case-only arguments are (`rerun_run`'s list), and with `dry_run` it is
ignored (a dry run starts nothing and is not gated).

**D6' The golden edit c6.** `start_run`'s `inputSchema.properties` gains `"validation": {"description": "true: the reply
gains validation {revision, errors, warnings}, the check of the case revision started (the check itself always runs: a
revision with an error-level diagnostic is refused with 1003 and nothing is queued)", "type": "boolean"}`; nothing else
of the entry changes. `golden/start_run_project_f1002.json` is re-recorded with that one property (additive).

**D7 The existing test a2** (only with the maintainer's word, question 1 below): one block in
`project_list_f270.rs`, after ADR 0739's, in its form: `start_run`'s property `validation`, taken out, its type
`boolean`. No other line of the test changes.

## Checks

The new test file `crates/rcfd-mcp/tests/case_revisions_f1034.rs` (header `ADR 1097`, `F-1034`), through the
`rcfd-mcp` binary in project mode with the real runner, and unit tests in `crates/rcfd-workspace/src/revisions.rs`. Each
prints its numbers and `met` or `MISSED` before its one assertion. Cases as ADR 1081.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1 | ADR 1081 R1 (`r1_every_accepted_write_keeps_its_revision`) | 11 of 11 kept and equal; 0 revisions added by the 3 refused or dry calls | the acceptance (c1) | 11 of 11; 0 | 1 | code verification |
| R2 | c1 | ADR 1081 R2 (`revisions::tests::keep_never_replaces`) | as stated in ADR 1081 | the acceptance (c1, immutable) | as stated | 1 | code verification |
| R3 | c2 | ADR 1081 R3 (`r3_validate_case_result_is_stored_with_its_revision`), the base binary built from f1adc6e05 | equal; 0 reply differences | the acceptance (c2); the tolerance table, row "Bit-identity of default output" (exact) | equal; 0 | 1 | code verification |
| R4 | c3 | ADR 1081 R4 (`r4_start_run_refuses_a_revision_with_an_error`), with and without `validation: true` | all refused; 0 runs queued; 0 differences | the acceptance (c3) | all | 1 | code verification |
| R5 | c4 | ADR 1081 R5 (`r5_clean_cases_start_with_the_same_bytes`) against the base binary of f1adc6e05, over those of the 11 cases whose `validate_case` reply at the head has 0 errors (the count printed; a case with an error is checked as R4); each started without `validation` (reply equal to the base reply but for the run id) and with `validation: true` (the base keys plus `validation`, `revision` the hash of the case bytes, `errors` 0, `warnings` validate_case's count) | every such case; 0 differences | the acceptance (c4); the tolerance table, row "Bit-identity of default output" (exact) | 11 of 11 | 1 | unchanged default output |
| R6 | c5 | ADR 1081 R6 (`r6_a_revision_leaves_only_through_the_trash`) | as stated; 0 calls | the acceptance (c5) | as stated | 1 | code verification |
| R7 | c4 | `validation` with `from_run` refused -32602 and nothing queued; with `validation: false` the reply equals the reply without it (`r7_the_reply_field_is_opt_in`) | as stated | the maintainer's answer of 2026-12-05 | as stated | 1 | code verification |
| G1 | c6 | `git diff f1adc6e05 H -- crates/rcfd-mcp/tests/golden/start_run_project_f1002.json`, parsed: the head JSON with `inputSchema.properties.validation` removed equals the base JSON byte for byte as serialised | 1 key added; 0 other differences | the acceptance (c6); rule 3 (additive class) | as stated | 1 | unchanged default output |
| E1 | c4, c6 | the named existing files, each once, unedited but for G1 (and D7 with the maintainer's word): ADR 1081's E1 list, and `project_list_f270`, `golden_every_tool_f1001`, `tool_list_f275`, `start_run_store_description_f862`, `validate_case_feature_rules_f1116`, `rotor_rules_f1033` (rcfd-mcp) | 0 failed; ignored as at f1adc6e05; `project_shapes.json` and the four key lists of `start_run_default_plan_adr0741.rs` pass unedited | rule 2; rule 7; the lead's instruction | 0 failed | 1 | unchanged default output |
| DE | c4 | `cargo test --release --lib -p rcfd-workspace -p rcfd-mcp`; `cargo test -p rcfd-api --release --test baseline_hashes` | 0 failed; ignored as at f1adc6e05 | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| N1 | c4, c6 | at the head H: `git diff --name-only f1adc6e05 H` names only the owned files; the diff of `crates/*/tests` other than the new file, the G1 golden (and D7), and of `crates/rcfd-api/tests/baseline_hashes.rs`, is empty | as stated | rule 2; rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**Owned files, and no other:** ADR 1081's list with this ADR in place of ADR 1081's results; the `validation` property in
`crates/rcfd-mcp/src/project.rs`; `crates/rcfd-mcp/tests/golden/start_run_project_f1002.json` (G1);
`crates/rcfd-mcp/tests/project_list_f270.rs` (D7, only with the maintainer's word); `docs/roadmap/proposals/1097-F-1034.json`.

**The registered run** as ADR 1081's, with base f1adc6e05, `CARGO_BUILD_JOBS=4` and free memory checked before each
build; R7 in step 2; the proposal check `python scripts/roadmap_proposals.py check --start 1168
docs/roadmap/proposals/1097-F-1034.json`.

## Negative controls and mutations (rule 16)

ADR 1081's negative controls, and the calls of R7. Mutations as ADR 1081 (each once on its own `git archive` copy in
the scratch folder under a path with no `tests` in it, a fresh `--target-dir target/mutation`, the mutated text checked
present, compiled first, the one catcher run): MU1 (R1), MU2 (R4, committed as
`crates/rcfd-mcp/tests/case_revisions_f1034.mutation.patch` with the `# expect-fail:` line of ADR 1081), MU3 (R3), MU4
(R2), MU5 (R5), MU6 (R6); and MU7, the reply gains `validation` on every call (caught by R5 and R7). Every committed
`*.mutation.patch` is checked with `git apply --check` before the report.

## Decision rule

ADR 1081's: done for F-1034 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise; todo when work stops before the
code. The G1 golden edit (and D7, if approved) waits for the maintainer's word at the merge.

## Not covered

As ADR 1081, with `from_run` not gated by the answer.

## Open questions for the maintainer

1. **The existing test a2 under option (b) (blocks the code).** Options: (a) the maintainer approves D7, one block of
   `project_list_f270.rs` taking `start_run`'s `validation` out, in the form the eight earlier `start_run` properties
   were added (recommended: the precedent of ADRs 0734, 0737 and 0739, and the block only removes a property the golden
   edit G1 already pins); (b) no input property: the gate always runs, no reply field, and a caller reads the check of
   the revision with `validate_case` (whose result is stored with it); then no pinned file changes, but c4's reply field
   and c6's golden edit are not met and the item is partial by its acceptance; (c) the reply gains `validation` always
   (ADR 1081 option (a)), which edits more pinned files. Not taken: it needs an existing-test edit (rule 2).

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: f1adc6e05 the
plain merge of `origin/main`; dbb14061d this registration, alone; then this addendum with the proposal file. The work
stopped after the registration, as its section "Finding before any code" says, by the lead's instruction (anything else
pinned that changes stops the work): under option (b) the input property `validation` makes
`project_list_f270.rs::a2_tools_list_with_project_is_the_golden_with_the_f271_changes` fail unless that existing test
gains a block (D7), which rule 2 leaves to the maintainer.

Run: before each commit, `cargo test -p rcfd-cli --release --test docs_site` 2 passed, 0 failed, and
`python scripts/process_report.py --check` with one failure, `docs/adr/index.md` not current (the lead's, rule 9). Not
run: every check of the table, the builds and the mutations; no code, test, patch or golden edit was written.

Deviations: none; the run was not started. Size (actual): todo; 1; 0; 1; 60000.

Decision by the registered rule: **todo** (work stopped before the code, on question 1).

### Open questions for the maintainer

Question 1 above, unchanged; recommended (a), approve D7.

### For the lead: roadmap entries

> Status: todo.

> Note: ADR 1097, 2026-12-05, todo: registered under the maintainer's answer to ADR 1081 (opt-in reply field) and stopped before any code, because the new start_run input property validation also needs one block in the existing test project_list_f270.rs a2 (as the eight earlier start_run properties had); the maintainer's word on that edit is needed.
