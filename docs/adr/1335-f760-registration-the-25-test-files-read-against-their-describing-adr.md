# ADR 1335: F-760 registration: the 25 test files read against the ADR that describes each

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/audit-gaps-1222.md` ([the brief](briefs/audit-gaps-1222.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `audit-gaps-1222`, base 7e7b98342, scratch folder
`E:/projects/cfd/w49i-work/audit-gaps-scratch`.

Size (agent): done; 0; 0; 0; 120000

## What is missing

F-760 asks: "Each of the 25 binaries listed in ADR 0679 addendum 1 is named in the ADR that registered or first described it, found by reading
the code and the git history, with no Rust file edited; the index shows at most 5 unmapped integration binaries with tests; a registered
sample of the new mappings is read." [ADR 0685](0685-f760-registration-adr-text-for-the-25-unmapped-integration-test-binaries.md) named 20 in
an existing ADR and five only in itself, because no ADR described them; of a sample of 8, `workflow_engine` was mapped to an ADR that does
not describe it. ADRs 0706 to 0710 ([ADR 0705](0705-f769-registration-adrs-for-the-five-feature-groups-that-no-adr-describes.md)) have since
been written for these six files and for the two `workflow.rs`.

The gap in the roadmap adds that the index must give the describing ADR as the primary one (F-793). The acceptance does not ask that;
the agent of this ADR wrote that gap and withdraws the condition. The primary is reported here, without a limit.

## The mapping that is read

The files of ADR 0685's first table keep the ADR of that table, except `rcfd-assistant/workflow_engine`, `rcfd-assistant/workflow` and
`rcfd-api/workflow`. Those three and the five of its second table take their group ADR: 0706 (`rcfd-assistant/physics_workflow`,
`rcfd-assistant/workflow_engine`, `rcfd-assistant/workflow`, `rcfd-api/workflow`), 0707 (`rcfd-turb/channel_wall_function`), 0708
(`rcfd-cli/physics_cases`), 0709 (`rcfd-api/mesh_params`), 0710 (`rcfd-core/table_expr`). That is 17 and 8 files.

**The criterion, fixed before the reading.** A mapping agrees if all three hold: (1) the ADR names the file by its path; (2) the ADR's text,
other than a sentence that only lists the file, states the feature that at least one `#[test]` of the file checks; (3) no ADR with a lower number
describes that feature more closely, looked for with `git grep` for the item number and the feature's words. The passage and one test are
written down for every file. An ADR that only names the item number fails (2). A note appended by ADR 0685 counts for (1) only.

Disclosed: ADR 0685's reading of 8 files and [ADR 0704](0704-f786-registration-a-second-reader-for-the-primary-adr-samples.md)'s summary were read
before this text, and the three weak ones ADR 0685 expected (`datapack`, `workflow`, `properties`) are known.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | mappings that agree by the criterion, all 25 read | 25 of 25 | the word "each" of the acceptance | 23 to 25 | none | code verification |
| A2 | unmapped integration binaries with tests that belong to the 25, in `scripts/adr_test_index.py` run once on this branch | 0 | stricter than the acceptance's 5 | 0 | exact | code verification |
| A3 | unmapped integration binaries with tests in the whole index | <= 5 | the acceptance | 0 to 5; the tree has grown since | 1 | code verification |
| A4 | Rust files changed by the commits of ADRs 0685, 0705 to 0710 and this one | 0 | the acceptance | 0 | exact | unchanged default output |
| R | the primary ADR the index gives the 25 | none (reported) | the gap | as in ADR 0705 B6 | n/a | code verification |

**Decision rule.** F-760 is done if A1 to A4 hold; otherwise it stays partial and the files that fail are named. No note is added to an ADR
to make a mapping agree after the reading.

**Not covered**: whether the limits in the files hold; the primary ADR (F-793); files added after ADR 0679.
