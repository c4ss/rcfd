# ADR 1071: F-1010 registration: D1 from the registration commit, and RF 17 removed

Status: **REGISTERED 2026-12-05, written before any change of F-1010 under it and before any run of its checks.** It is a
follow-up of F-1010 under rule 13 (it adds no acceptance clause; it remedies the miss of check D1 of
[ADR 1066](1066-f1010-registration-elastic-bbar-key-without-rf-17.md)). Results go in the addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1010-elastic-bbar-key.md` ([the brief](briefs/f1010-elastic-bbar-key.md)) and the lead's instruction of
2026-12-05 that chose option (b) of ADR 1066's open question 1 ("the registered wording decides"; F-1010 stays partial under
ADR 1066), and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. It builds on
[ADR 1010](1010-f1010-registration-elastic-material-takes-the-bbar-formulation.md) (finding 1, open question 1) and ADR
1066 (its checks, Addendum 1). Branch `f1010-elastic-bbar-key`, worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1010-elastic-bbar-key`, scratch folder
`E:/projects/cfd/w49i-work/f1010-elastic-bbar-key-scratch` with its own `CARGO_TARGET_DIR` (`target`),
`CARGO_BUILD_JOBS=8` and `TMP`.

Fixed commits: the ADR 1066 registration `58c9ddfdc917936de29a18fdf94334208206d8ee` (58c9ddfd); ADR 1066's code head
`43c06f6ff9295a34c048a07bed714b3cc86cd5cb` (43c06f6f); the merge base of the work
`a270ea543b49c35ebf540502ab1f8eb23c37e3bd` (a270ea54); ADR 1066's addendum `3efba2afb` (the branch tip before this
commit). **The head** of the checks below is the next commit after this one, which holds the R17 edit and nothing else.

Size (agent): done; 0; 0; 0; 30000

## What was read

ADR 1066 in full (it is this agent's own text, with its Addendum 1), ADR 1010 (finding 1, open question 1), the rules
(version 6), AGENTS.md and the brief, in this conversation. `crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` lines
395 to 525 at a270ea54 (`rf_refusals`; RF 17 is the tuple at lines 464 to 469, its count is `cases.len()`, so the row's
removal makes it 25 of 25 with no other edit). ADR 1066's B2 measured that edit on a scratch copy: 25 of 25.

## The change

**R17.** Remove the RF 17 row, lines 464 to 469 of `crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs`:

```text
        (
            17,
            hex(with(ELASTIC, "formulation", "formulation = \"bbar\"")),
            "formulation",
            "formulation =",
        ),
```

as the maintainer answered on 2026-12-05 to ADR 1010's open question 1 (option (a), the recommended one). This is the one
edit; nothing else in that file (its ADR 0864 header line kept) and no other code or test file changes. The edit of an
existing test is the maintainer's word of that day, relayed by the lead, not this agent's choice (rule 2).

## Checks

Run once, at the head. `git diff --name-only 58c9ddfd <head>` includes, besides the code of ADR 1066 and R17, the record
files committed in between (ADR 1066's addendum and its proposal file, and this registration); D1' lists them all.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R17 | `git diff 3efba2afb <head> -- crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` removes exactly the 6 lines above and adds none; `git diff --name-only <this commit> <head>` is that one file | 6 deletions, 0 insertions, one file | the maintainer's answer of 2026-12-05 (option (a)); the lead's instruction | 6, 0, 1 | 1 | code verification |
| D1' | `git diff --name-only 58c9ddfd <head>` | exactly these 8: the 4 of ADR 1066's D1 (`crates/rcfd-api/src/solid_case.rs`, `crates/rcfd-api/tests/solid_case_elastic_bbar_f1010.rs`, `crates/rcfd-api/tests/solid_case_elastic_bbar_f1010.mutation.patch`, `docs/solid-case-file.md`); `crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` (R17); and the records `docs/adr/1066-f1010-registration-elastic-bbar-key-without-rf-17.md` (its addendum), `docs/roadmap/proposals/1066-F-1010.json` and `docs/adr/1071-f1010-registration-d1-from-the-registration-and-rf-17-removed.md` (this file) | the brief (files owned); rule 2; rule 3; the lead's instruction | 8 | 1 | unchanged default output |
| B1' | at the head, `cargo test -p rcfd-api --release --no-fail-fast` with `--lib`, `--test baseline_hashes`, `--test sb_solid_case`, `--test si_solid_case_dynamic`, `--test solid_case_hyperelastic_f621`, `--test solid_case_nonlinear_f973`, `--test solid_case_fan_blade_f593`, `--test solid_case_reduction_keys_f889`, `--test feature_registry_f1112`, `--test feature_registry_f1113` (ADR 1066's B1 list) | every test passes; `rf_refusals` prints "25 of 25" | rule 3; rule 7; ADR 1066 B1 and B2 | as stated | 1 | unchanged default output |
| C0 | `git diff --name-only 43c06f6f <head> -- crates/` | only `crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` | the lead's instruction (no other code or test change) | 1 file | 1 | unchanged default output |
| DOC | `cargo test -p rcfd-cli --release --test docs_site` with this ADR and its addendum | passes | rule 7; the brief | passes | 1 | code verification |
| P2 | `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1071-F-1010.json` | passes | rule 9; the lead's instruction | passes | 1 | code verification |
| PR | `python scripts/process_report.py --check` at the end | no failure but a generated file that is not current | rule 7 | as stated | 1 | code verification |
| FM | `python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --all-targets -- -D warnings` before each commit | clean | rule 7 | clean | 1 | code verification |

No mutation is planned: the change is the removal of one row of an existing test, and ADR 1066's six mutations, all
caught, cover the code. No row is of kind validation.

## Decision rule

- **done** for F-1010: every row of the checks table is met in its single run, with no amendment of ADR 1071 (ADR 1066's
  other checks and mutations stand as its Addendum 1 records them).
- **partial**: otherwise, each miss recorded by rule 2.

## What is not covered

What ADR 1066 lists as not covered stays so. No code of `solid_case.rs`, no new test, no golden.

## Addendum 1: results (2026-12-05)

Commits: this registration da0f23bc, alone; the head 22a5d474 (the R17 edit alone); then this addendum with the proposal
file. Each check was run once, at 22a5d474.

| # | Limit | Measured | Met |
|---|---|---|---|
| R17 | 6 deletions, 0 insertions, one file | `git diff --numstat 3efba2afb 22a5d474`: 0 added, 6 deleted, exactly the six lines of the RF 17 tuple; `git diff --name-only da0f23bc 22a5d474`: that one file | met |
| D1' | exactly the 8 listed files | the 8 listed files, no other | met |
| B1' | every test passes; `rf_refusals` 25 of 25 | `--lib` 160 passed (4 ignored); `baseline_hashes` 3; `sb_solid_case` 8; `si_solid_case_dynamic` 9; `solid_case_hyperelastic_f621` 4 passed, `rf_refusals` "met (25 of 25)"; `solid_case_nonlinear_f973` 4; `solid_case_fan_blade_f593` 4; `solid_case_reduction_keys_f889` 12; `feature_registry_f1112` 6; `feature_registry_f1113` 7; 0 failed | met |
| C0 | only the R17 file under `crates/` | `crates/rcfd-api/tests/solid_case_hyperelastic_f621.rs` only | met |
| DOC | passes | docs_site 2 of 2 passed with this addendum | met |
| P2 | passes | `roadmap_proposals.py check --start 1154` on `1071-F-1010.json`: passed (output in the report) | met |
| PR | only a generated file not current | one failure: `docs/adr/index.md` not current (the lead's file, rule 9) | met |
| FM | clean | `fmt_check.py rcfd-api` clean and clippy `-D warnings` (release profile) clean before each commit | met |

Deviations: none. Not run: nothing registered here was left out.

Size (actual): done; 0; 0; 0; about 30000.

**Decision by the registered rule: done.** Every row is met in its single run, with no amendment of ADR 1071. With ADR
1066's other checks met and its six mutations caught (its Addendum 1), D1 is now met as worded from the registration
commit, and RF 17 is removed as the maintainer answered.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1071, 2026-12-05, done: the rule-13 follow-up of ADR 1066 removed row RF 17 of rf_refusals (25 of 25) as the maintainer answered, and its D1' from the registration commit listed exactly the expected files, with every existing test of ADR 1066's B1 passing and baseline_hashes unchanged, so the elastic material's formulation = "bbar" meets every registered check.

No follow-up items are proposed.
