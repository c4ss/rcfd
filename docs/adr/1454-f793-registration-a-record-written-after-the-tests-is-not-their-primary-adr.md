# ADR 1454: F-793 registration: a record written after the tests is not their primary ADR

Status: **REGISTERED 2026-12-24, written before any code of F-793 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f793-records-written-after-the-tests.md` ([the brief](briefs/f793-records-written-after-the-tests.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f787-primary-adr-rules`, on top of [ADR 1453](1453-f787-registration-the-primary-adr-of-a-file-that-no-adr-registered.md) (F-787).

Size (agent): partial; 0; 0; 1; 166228

## Acceptance

From `docs/roadmap.json`, F-793.

- **a1** A rule in `scripts/adr_test_index.py`, registered with its mutations, under which the ADR that carries a limits table for a file and says that its tests predate it is the primary of the 35 tests of the eight files of ADR 0705.
- **a2** No primary of any other test changes by more than a registered count.
- **a3** The unit tests of `scripts` pass.

## The acceptance and the maintainer's answer disagree

The item was written on 2026-11-17, before the maintainer answered question 1 of [ADR 0704](0704-f786-registration-a-second-reader-for-the-primary-adr-samples.md). The answer of 2026-11-18, as recorded there, reads:

> The primary is the ADR that decided the file's checks, and where there is none the file has no primary; a record written afterwards to describe the file does not become its primary.

The ADRs that a1 wants as primary are 0706 to 0710. Each says in its first section "These tests predate this ADR" and that it is not a decision taken before the tests. They are the records written afterwards that the answer excludes. No rule can meet both a1 and the answer.

The same text says that F-787 and F-793 "rest on this definition" and may be issued, so the maintainer knew of the item. It does not say that a1 is changed. That is a question for the maintainer (below), not for me.

Also, a1 can no longer be met as written: three of the eight files, with 15 of the 35 tests, were deleted with `rcfd-assistant` (F-838).

## Design

**D1. The answer is followed.** The rule of ADR 1453 already keeps 0706 to 0710 from being a primary. No code is added.

**D2. A test fixes it.** `scripts/test_adr_test_index_f793.py` builds a made-up workspace with an ADR 0707 that has the opening sentence and a limits table for a file. The file has no primary, and its list of ADRs still names 0707, so that a reader of a failing test finds the record.

**D3. The rule of a1 is measured, not built.** A scratch copy of the script gets it: before the tiers of rule H, an ADR with the words "These tests predate this ADR" and a section "Limits carried by" is the source for the files it cites in the paragraph with those words or in a table row with the number of tests. The run says what the maintainer would get by choosing a1.

## Checks

"Before" is the index of ADR 1453. Both runs use the same tree and the saved `cargo metadata`.

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | the answer | the made-up file of D2 under `--primary git`, cited by 0707 alone, then also by an ADR that decided its checks | none with 0707 in `adrs`; then the deciding ADR | the maintainer's answer | as stated | 1 | code verification |
| V2 | the answer | the 20 tests of the five files that are left (4, 2, 7, 2 and 5 of the api `workflow.rs`) | 20 of 20 without a primary and with their group ADR in `adrs` | the maintainer's answer | 20 | 1 | code verification |
| V3 | a1, a2 | the scratch rule of D3 | the 20 tests take their group ADR; 0 other tests change | acceptance a1, a2 | 20; 0 | 1 | code verification |
| V4 | a3 | all unit tests of `scripts` | pass | acceptance a3 | pass | 1 | unchanged default output |

## Mutations

- **M1** (committed as `scripts/test_adr_test_index_f793.mutation.patch`): 0707 taken out of the set of ADR 1453. V1 must fail.
- **M2**: the scratch rule of D3. V1 must fail.

## Decision rule

Partial if V1 to V4 hold, because a1 is not met and only the maintainer can withdraw or restate it. Todo if one of them is missed.

## Not covered

- A later record of the same kind that is not in the set of ADR 1453. It must be added there.

## Open questions for the maintainer

1. F-793 asks for ADRs 0706 to 0710 as primary, and the answer of 2026-11-18 rules that out. Options: (a) the answer holds, and F-793 is closed with the acceptance "ADRs 0706 to 0710 are not the primary of the files they describe"; (b) records with a limits table are an exception to the answer, and the rule of D3 is built. Recommendation: (a). The group ADRs stay in the list of ADRs of each test, so nothing is lost for the reader of a failure.

## Addendum 1: results (2026-12-24)

| Row | Limit | Measured | Met |
|---|---|---|---|
| V1 | none with 0707 in `adrs`; the deciding ADR | as stated | yes |
| V2 | 20 of 20 | 20 of 20 | yes |
| V3 | 20 tests take their group ADR; 0 others change | 20 (0706: 5, 0707: 2, 0708: 7, 0709: 4, 0710: 2); 0 others | yes |
| V4 | pass | 585 run, OK, 11 skipped | yes |

**Files whose primary changes by this item:** none, against ADR 1453. The number of tests with a primary stays 10,260 of 10,642.

**Mutations.** M1 and M2 were each caught by V1. M1 is committed. The tests of ADR 1453 pass with the rule of M2 too, so choosing it later would need no edit there, only of V1.

**Deviations.** None. **Not run:** `docs_site` and any cargo command (the lead's limit for this work); the links of the new files were checked by a script.

Size (agent), actual: partial; 0; 0; 1; about 60000 more than for F-787, which had read most of the list

Decision by the registered rule: **partial**. Clause a1 is not met, because it contradicts the maintainer's answer; a2 and a3 hold.

## For the lead: roadmap entries

> Status: partial.

> ADR 1454, 2026-12-24, partial: ADRs 0706 to 0710 say that the tests they describe predate them, and the maintainer's answer to question 1 of ADR 0704 says that a record written afterwards does not become the primary, so the rule this item asks for was not built; a test fixes that such a record is no primary and stays in the test's list of ADRs. In a scratch copy the rule would give the 20 tests that are left of the 35 their group ADR and change no other test.

> Gap: the acceptance wants ADRs 0706 to 0710 as the primary of the files they describe, and the maintainer's answer to question 1 of ADR 0704 rules that out; the maintainer must say whether the answer holds and the item is closed (recommended), or whether records with a limits table are an exception. 15 of the 35 tests no longer exist.
