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

## Addendum 1: results (2026-12-22)

Written by Claude Opus 5.6 (`claude-opus-5-6`). Nothing above this addendum is changed. One run on the merged head, release profile: 869 tests passed, 0 failed.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | 0 values differ | 0 of 121300, for `mass` and for `position` | yes |
| A2; A2c | 0; more than 0 | 0 of 242600 (loose) and 0 of 60650 (strong); A2c passes | yes |
| A3 | 8 of 8 | 8 of 8 | yes |
| C1 | 0 | 0 of 475517 (annulus) and 0 of 81127 (sector) with each of the three relaxations | yes |
| C2 | more than 0; more than 1 iteration | 60630 to 60694 (annulus), 10302 to 10319 (sector); 3 to 12 iterations | yes |
| C3 | 0; stops in step 1 | 0 of 237762; stops in step 1 | yes |
| C4 | 9 of 9 | 9 of 9 | yes |
| C5 | none of the 8 keys | none | yes |
| D1; D3 | `0x880c51064d8a2a52`; 0 | equal; 0 | yes |
| C6 | pass; 0, 8, 1 | pass; 0 removed, 8 added, 1 changed; the committed inventory is what the built programs write | yes |
| F | only other merges or this ADR | 6 of 8 files equal 5471a5373; `motions.rs` has F-1074's `axis_and_origin` and F-1261's `resolve_in` besides, `docs/case-schema.md` F-1261's sentence in the row of `inertia` | yes |
| G1 | `validate_case`, `description` | the same, of 81 tools | yes |
| R1 | pass | 0 failed | yes |
| BH | pass, unedited | 3 passed, 1 ignored | yes |
| Q1 | clean | rustfmt and clippy clean, 410 patches apply, proposals pass, `process_report --check` names `docs/adr/index.md` only | yes |

**Mutations.** 3 of 3 caught: MU1 (324461 values differ in C1), MU2 (201242 in C1), MU3 (165200 in A2).

**The merge.** The merge of the held branch alone brought nothing back, as expected: its commits were in the history with their reverts. The difference between ADR 1306's gate
head (474e6296d) and 5471a5373 was applied to the merged tree, with one conflict, the row of `inertia` in `docs/case-schema.md`, where both sides are kept.

Size (actual): done; 0; 0; 0; 150000 (the bytes read are an estimate).

### For the lead: roadmap entries

> F-1070, status: done.

> Note: ADR 1314, 2026-12-22, done: a solved translation takes its mass from mass (or inertia, not both) and starts at initial.position with initial.velocity. A run with mass or position equals the older keys' run bit for bit, and one with a velocity equals the six_dof run bit for bit, loose (200 steps) and strong (50 steps); 8 of 8 wrong uses are refused at their key. The keys, their inventory rows and the rows of motions_connectors_f1069.rs are decision 6 of the maintainer's answer of 2026-12-22. The coupling of a dynamic mesh stays in dynamic_mesh.region_coupling.

> F-1067, status: done.

> Note: ADR 1314, 2026-12-22, done: the implicit coupling of a solved rotation is switched on from the case file with motions.<name>.coupling scheme = implicit and relaxation, first_factor, tolerance, torque_scale and max_iterations. Such a case equals the library setting bit for bit on the annulus and the sector with all three relaxations over 10 steps, and 9 of 9 wrong uses are refused at their key (decision 12 of the maintainer's answer of 2026-12-22). On a sector the light rotor's decay still needs the implicit periodic partner, whose case key is F-1253.

For the notes of F-1118 and F-1074 (no proposal, by the decision rule):

> F-1118: ADR 1314, 2026-12-22: VC261 to VC265 are named in the description of the tool validate_case, its golden and docs/mcp-tools.md (second list of 2026-12-22, 2); nothing of the item is held any more.

> F-1074: ADR 1314, 2026-12-22: CP007 is named in the description of the tool validate_case, its golden and docs/mcp-tools.md (second list of 2026-12-22, 2); this part of the gap is closed, and the verdict on the item is ADR 1307's.

F-1253 stays todo: its coupling keys are in the case file now; the solver key of the implicit periodic partner, the warning for a sector without it and the sector check with it are not.
