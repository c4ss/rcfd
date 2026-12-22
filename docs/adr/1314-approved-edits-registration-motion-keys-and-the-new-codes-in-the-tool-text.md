# ADR 1314: registration: the held motion keys on the merged code, and VC261 to VC265 and CP007 in the tool text (F-1070, F-1067, F-1118, F-1074)

Status: **REGISTERED 2026-12-22, written before the merge of the held branch, before the edit of the tool text and before any run of their checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It completes [ADR 1306](1306-approved-edits-registration-held-test-golden-and-description-edits.md),
under [its brief](briefs/f1306-approved-edits.md) (`docs/adr/briefs/f1306-approved-edits.md`) and the lead's message of 2026-12-22, and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1314-motion-keys` at 6e3bc5e05, scratch folder
`E:/projects/cfd/w49i-work/f1314-motion-keys-scratch`.

Size (agent): done; 0; 0; 0; 200000

## The approval

As the lead relays it, the maintainer wrote on 2026-12-22, of a second list: "i approve all six changes". This branch uses two of the six:

- **6**: the digest of the whole schema is taken out of `sliding_deforming_case_f1044.rs`. The edit is made on `approved-1222b` (b75b271bb), which is merged as it is. With it,
  decisions 6 and 12 of the first list no longer need an edit that the maintainer did not name.
- **2**: VC261 to VC265 (F-1118) and CP007 (F-1074) are named in the description of `validate_case`, its golden `tools_list_project_f270.json` and `docs/mcp-tools.md`.

`approved-1222b` also has d6c7594f8 (number 4, `sst_true_seams_f1252.rs`); it comes with the merge and is not this ADR's work. Decision 15 (F-1119) still waits and
`participation.rs` is not touched.

## What is done

1. `approved-1222b`, then `f1306-held-keys` (5471a5373), are merged. The reverts of ADR 1306 are in this branch's history, so a merge alone may leave the held code out: every file
   that the held branch changes is compared with 5471a5373 and brought to its content, but for what other branches changed since. The keys, their meaning and their refusals are those of ADR 1306, E1 and E3.
2. The committed mutation of ADR 1306 that is in the branch (MU5) keeps its file; the held one (MU1) becomes `approved_keys_f1306.mu1.mutation.patch`.
3. One sentence in the description, golden and page, only what the codes do today (`participation_checks.rs`, `motion_reference.rs`).

## Checks

The limits are those of ADR 1306 and are not changed; "ADR 1306 A1" names the row there. All are run once on the merged head.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1, A2, A2c, A3 of `approved_keys_f1306` | 0 values differ; 0; more than 0; 8 of 8 | ADR 1306 A1 to A3 | as on the held branch | exact | code verification |
| C1, C2, C3, C4, C5 of the same file | 0; more than 0 and more than 1 iteration; 0 and the stop in step 1; 9 of 9; none of the 8 keys | ADR 1306 C1 to C5 | as on the held branch | exact | code verification |
| D1, D3 of the same file | digest `0x880c51064d8a2a52`; 0 numbers differ | ADR 1306 D1, D3 | equal | exact | unchanged default output |
| C6 `motions_connectors_f1069` as edited; the inventory written again from the built programs against the one of 6e3bc5e05 | pass; 0 rows removed, 8 added, 1 changed | ADR 1306 C6 | as stated | exact | unchanged default output |
| F the held files against 5471a5373 | every difference comes from another merge or from this ADR | the lead's message, 1 | as stated | exact | code verification |
| G1 the tools list against 6e3bc5e05 | only `validate_case`, only `description` | the approval | 1 | exact | unchanged default output |
| R1 the files of ADR 1306 G2, S2 and R1 (the tool list, the motions, the sliding cases, the dynamic mesh, the inventory, the pages), with `sliding_deforming_case_f1044` as approved, `participation_checks_f1118` and the test files of F-1074 | pass, no other file edited | rule 7 | pass | exact | unchanged default output |
| BH `baseline_hashes` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| Q1 rustfmt, clippy (`-D warnings`, all targets), every tracked mutation patch applies, the proposal check, `process_report.py --check` | clean; the last may name `docs/adr/index.md` only | rules 7, 9 | clean | exact | code verification |

**Mutations**, each on the merged code: MU1 (the committed one: the sliding run takes no coupling from the case), MU2 (`least_squares` read as `aitken`), MU3 (`initial.velocity` not
read), as in ADR 1306; caught by C1, C1 and A2.

## Decision rule

F-1070 and F-1067 stay done and get a note when A and C1 to C6, R1 and BH are met; otherwise the keys are taken out again and the miss is kept. F-1118 and F-1074 get no proposal
here: the text for their notes goes to the lead, and the verdict on F-1074 belongs to ADR 1307. F-1253 stays open: the solver key of the implicit periodic partner, the warning for
a sector without it, and the decay on a sector.

## Not covered

What ADR 1306 leaves out under the same heading; the role `excluded` of an excluded zone (decision 15).
