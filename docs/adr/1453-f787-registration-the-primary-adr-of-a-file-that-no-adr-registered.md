# ADR 1453: F-787 registration: the primary ADR of a file that no ADR registered

Status: **REGISTERED 2026-12-24, written before any code of F-787 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f787-primary-of-files-no-adr-registered.md` ([the brief](briefs/f787-primary-of-files-no-adr-registered.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f787-primary-adr-rules` at 171f589b5.

Size (agent): done; 0; 0; 1; 180391

## Acceptance

From `docs/roadmap.json`, F-787.

- **a1** In `scripts/adr_test_index.py --primary git` the units of ADR 0685 itself are not a source.
- **a2** A `## Test files (added <date>, ADR dddd)` unit that says its host ADR only names the item, or that no earlier ADR describes the file, gives no primary.
- **a3** The files that change primary are listed, the four H2 files of ADR 0685 and the two `workflow.rs` files of ADR 0704 among them.
- **a4** `--primary registered` and `--primary p0679` are bit-identical, and the attribution data of `gate_attribute.py` is unchanged for the existing consumers.
- **a5** No limit of ADR 0684, 0690, 0701 or 0704 is changed.

The maintainer's answer of 2026-11-18 to question 1 of [ADR 0704](0704-f786-registration-a-second-reader-for-the-primary-adr-samples.md), as recorded there: the primary is the ADR that decided the file's checks, and where there is none the file has no primary; "a record written afterwards to describe the file does not become its primary".

## What was read and measured

One run of the unchanged script on 171f589b5 (`--primary git`, 77 s) was made before this text. The estimates below come from it.

- **Three of the six files of a3 are gone.** `physics_workflow.rs`, `workflow_engine.rs` and `workflow.rs` of `rcfd-assistant` were deleted with that crate (F-838, f59030480).
- **The others no longer get their primary from rule H.** [ADR 0777](0777-f861-registration-the-process-report-checks-four-rules-that-rested-on-convention.md) copied the index's result of that day into 31 files, as a first line `// ADR NNNN: the record of this file, the primary ADR of its tests by scripts/adr_test_index.py (evidence E2).` The index reads that line back as evidence E0, the strongest kind. 23 files have such a line with E2. A change of rule H alone would therefore change none of the files a3 names.
- **Without ADR 0685 the next record takes over.** The units of rule H2 that cite the four files are in ADR 0685, then 0703, 0704, 0705 and the group ADRs 0706 to 0710. ADRs 0703 to 0705 are about the index and quote the files; 0706 to 0710 each say that they are "not a decision taken before the tests".
- ADRs 0704 and 0705 are also the primary of eight files today. Both readers of ADR 0704 rejected a primary for four of them (`pimple.rs`, `run_control.rs`, `cavity.rs`, `step_laminar.rs`).
- No existing test of `scripts` names one of these ADRs as a source, or a header of that form. Rule H2 itself is pinned by `scripts/test_adr_test_index_retro.py` with ADR numbers of a made-up tree, so it stays.

## Design

All three parts act on `--primary git` only, and only on `primary_adr` and `primary_evidence`.

**D1. ADRs that decided no check.** A set of ADR numbers gives no source to rule H: 0685, 0703, 0704, 0705, 0706 to 0710, and 1453 and 1454, which quote the same files. It stands beside `RETRO_EXCLUDED`, which has the same purpose for ADRs 0690 and 0701.

**D2. A note that says so.** A unit gives nothing to rule H when it matches `no earlier ADR describes`, `this ADR only names the item` or `this ADR names F-ddd`. The words are those of the notes in ADR 0067 and ADR 0123. Of the 12 "Test files" sections, only these two match. The notes of ADRs 0024, 0036 and 0088, which say `without an ADR` but whose host describes the feature, do not match.

**D3. A copied result is not evidence.** A leading line of the form above with `(evidence E2)` is not used to choose the primary. The test is treated as one with file citations only, so rules E8 and H decide again. The E0 entry stays in `evidence`, and `adrs` and `items` do not change. Lines with evidence E0 or E1, and lines written by hand (`the primary ADR of its tests.`), count as before.

No test file is edited. The lines that name ADR 0685, 0704, 0705 or 0123 stay as they are; they still satisfy rule 12, which asks for a record and not for the primary.

**Scope.** D1 goes beyond a1 because a1 alone would hand the files to ADR 0703 or 0704, which the maintainer's answer rules out. The eight files that lose 0704 or 0705 are not named in a3; they are listed with the others.

## Estimate: the files that lose their primary

| Today | Files (tests) |
|---|---|
| 0685 | `crates/rcfd-api/tests/mesh_params.rs` (4), `crates/rcfd-turb/tests/channel_wall_function.rs` (2), `crates/rcfd-cli/tests/physics_cases.rs` (7), `crates/rcfd-core/tests/table_expr.rs` (2) |
| 0123 | `crates/rcfd-api/tests/workflow.rs` (5) |
| 0704 | `crates/rcfd-fv/src/pimple.rs` (8), `crates/rcfd-fv/tests/step_laminar.rs` (7), `crates/rcfd-cli/tests/run_control.rs` (5), `crates/rcfd-fv/tests/cavity.rs` (4), `crates/rcfd-fv/tests/cylinder.rs` (3) |
| 0705 | `crates/rcfd-api/src/sim.rs` (19), `crates/rcfd-core/src/table.rs` (8), `crates/rcfd-api/tests/tables.rs` (5) |

13 files, 79 tests, all to no primary. The other 13 files with a copied line keep their ADR and show evidence E2 instead of E0.

## Checks

"Before" is the script of 171f589b5 and "after" the changed one, both run on the same tree (this branch), with one saved `cargo metadata`. R1 to R4 are one script in the scratch folder; U1 to U4 are `scripts/test_adr_test_index_f787.py`, a made-up workspace.

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | a1, a2, a3 | the files whose primary changes, before to after | exactly the 13 files and 79 tests above, each to none | acceptance a3; the table above | as stated | 1 | code verification |
| R2 | a1 | tests with one of the ADRs of D1 as primary by evidence E2, or by a copied line | 0 | acceptance a1, D1 | 0 | 1 | code verification |
| R3 | a4 | every other field of every test, and `binaries`, `crates`, `items` | 0 differences | acceptance a4 | 0 | 1 | unchanged default output |
| R4 | a4 | the JSON of `--primary registered` and of `--primary p0679` | equal bytes | acceptance a4 | equal | 1 | unchanged default output |
| R5 | a4 | `gate_attribute.py attribute` on a log with one failing test of each of the 13 files, with the index before and after | the output differs in `primary_adr` only; `gate_attribute.py` and the workflows have no diff | acceptance a4 | as stated | 1 | unchanged default output |
| U1 | a1 | a file cited with `without an ADR` by ADR 0685 alone; the same by 0685 and by a later ADR that is not in the set | none; the later ADR | acceptance a1 | as stated | 1 | code verification |
| U2 | a2 | "Test files" notes with each of the three phrases; a note that says `without an ADR` only | none, three times; the host | acceptance a2 | as stated | 1 | code verification |
| U3 | a3 | a copied line with E2 whose ADR rule H confirms, one it does not confirm, one with E0, one written by hand | the ADR by E2; none; the ADR by E0, twice | D3 | as stated | 1 | code verification |
| U4 | a4 | U1 to U3 under `registered`, `p0679` and `git` with `retro=False` | as the script of 171f589b5 | acceptance a4 | as stated | 1 | unchanged default output |
| A1 | a5 | all unit tests of `scripts`; the diff of existing test files | pass; 0 bytes | acceptance a4, a5 | as stated | 1 | unchanged default output |

## Mutations

- **M1** (committed as `scripts/test_adr_test_index_f787.mutation.patch`): 0685 taken out of the set of D1. U1 must fail.
- **M2**: the phrases of D2 never match. U2 must fail.
- **M3**: a copied line counts as E0 again. U3 must fail.

## Decision rule

Done if every row meets its limit. Partial if R1 is missed by files that are then listed and explained. Todo if R3, R4, R5 or A1 is missed.

## Not covered

- Whether the primary of any other file is right. That is F-788.
- The text of the copied lines in the test files.
- The set of D1 is a list. A later ADR that quotes a file and says that it has no ADR can become its primary by rule H2 until it is added.

## Amendment 1 (2026-12-24, before the corrected run of R1 to R5)

The first run, at e7b7dce9f, missed R1: 15 files changed and not 13. `crates/rcfd-io/tests/datapack.rs` (4 tests) and `crates/rcfd-cli/tests/data.rs` (1) went from ADR 0060 to ADR 1110 by rule E8. The commit that added them names F-125. The only registration of F-125 is ADR 1110, a later part of that item, which decided nothing in these files. ADR 0060, named in the copied line and in its own "Test files" note, is right.

The fault is in D3, which sets every copied line aside. D3 is replaced:

**D3a.** A copied line is set aside only where rule H does not confirm it, that is, where no unit that rule H accepts from the ADR of the line cites the file. A confirmed line counts as before, as evidence E0.

The limit of R1 stays: the same 13 files and 79 tests. The other 13 files with a copied line now show no difference at all, where the estimate above said evidence E2 instead of E0. In U3 the expected value of the confirmed line becomes "the ADR by E0". A new row:

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| U5 | a3 | a git workspace: a file with a confirmed copied line, added by a commit that names another ADR which cites the file | the ADR of the line | D3a | as stated | 1 | code verification |

**M4** (a further mutation): every copied line is set aside, as in the first D3. U5 must fail.

## Addendum 1: results (2026-12-24)

R1 to R5 were run at the commit "a copied header line counts where rule H confirms it", with the script of 171f589b5 as "before", on the same tree and the same `cargo metadata`. The run before Amendment 1 missed R1, as told there; its other rows had the values below.

| Row | Limit | Measured | Met |
|---|---|---|---|
| R1 | the 13 files and 79 tests of the estimate, each to none | those 13 files, 79 tests, each to none; no other primary or evidence kind differs (10,642 tests) | yes, second run |
| R2 | 0 | 0 | yes |
| R3 | 0 differences | 0 | yes |
| R4 | equal bytes | equal, both rules | yes |
| R5 | `primary_adr` only | 13 failures, 13 differ in `primary_adr` and in nothing else; no diff in `gate_attribute.py` or the workflows | yes |
| U1 to U5 | as stated | as stated | yes |
| A1 | pass; 0 bytes | 584 run, OK, 11 skipped; no existing test file has a diff | yes |

Tests with a primary: 10,339 before, 10,260 after. No test has one by rule H today.

**Files whose primary changes** (each to no primary):

| File | Tests | Before |
|---|---|---|
| `crates/rcfd-api/tests/mesh_params.rs` | 4 | 0685 |
| `crates/rcfd-turb/tests/channel_wall_function.rs` | 2 | 0685 |
| `crates/rcfd-cli/tests/physics_cases.rs` | 7 | 0685 |
| `crates/rcfd-core/tests/table_expr.rs` | 2 | 0685 |
| `crates/rcfd-api/tests/workflow.rs` | 5 | 0123 |
| `crates/rcfd-fv/src/pimple.rs` | 8 | 0704 |
| `crates/rcfd-fv/tests/step_laminar.rs` | 7 | 0704 |
| `crates/rcfd-cli/tests/run_control.rs` | 5 | 0704 |
| `crates/rcfd-fv/tests/cavity.rs` | 4 | 0704 |
| `crates/rcfd-fv/tests/cylinder.rs` | 3 | 0704 |
| `crates/rcfd-api/src/sim.rs` | 19 | 0705 |
| `crates/rcfd-core/src/table.rs` | 8 | 0705 |
| `crates/rcfd-api/tests/tables.rs` | 5 | 0705 |

Of the six files a3 names, `physics_workflow.rs` and the `workflow.rs` of `rcfd-assistant` no longer exist; the other four are in the table.

**Mutations.** M1 was caught by U1 and U3, M2 by U2, M3 by U3, M4 by U3 and U5. The unchanged copy passed. M1 is committed.

**Deviations.** U3's expected value for a confirmed line was changed in the test by Amendment 1, not kept as an ignored record: it stated the withdrawn D3.

**Not run.** `docs_site` and any cargo command (the lead's limit for this work); the links of the new files were checked by a script. No test was run through `scripts/push_main.py`, which names the first ADR of a failing test's list where it has no primary.

Size (agent), actual: done; 0; 0; 1; about 260000 (one amendment)

Decision by the registered rule: **done**. The limit of R1 was not changed; the first design missed it and the amended one meets it.

## Open questions for the maintainer

1. Ten test files keep a first line that calls ADR 0685, 0704, 0705 or 0123 "the primary ADR of its tests", which the index no longer gives. The line is in an existing test file, so it was not edited. Options: (a) leave it: rule 12 asks for a record, and the index ignores the claim; (b) shorten it in the ten files, for example in `crates/rcfd-api/tests/mesh_params.rs` line 1 from `// ADR 0685, F-760: the record of this file, the primary ADR of its tests by scripts/adr_test_index.py (evidence E2).` to `// ADR 0685, F-760: the record of this file.` Taking (b) needs the index to go on ignoring the shorter line, since any `ADR NNNN` in a leading comment is evidence E0. Recommendation: (a).

## For the lead: roadmap entries

> Status: done.

> ADR 1453, 2026-12-24, done: in `scripts/adr_test_index.py --primary git` a file that no ADR registered beforehand has the ADR that decided its checks, else none: ADRs 0685, 0703 to 0705 and the later records 0706 to 0710 are no source, nor is a "Test files" note that says its ADR does not describe the file, and a header line copied from the index counts only where such a note confirms it. 13 files with 79 tests lose their primary (0685, 0123, 0704 or 0705) and no other test changes; the other two rules are equal byte for byte, and the attribution differs in the primary only.
