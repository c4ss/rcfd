# ADR 1512: F-1197 registration: code owners and the settings of main

Status: **REGISTERED 2026-12-24, written before any file of F-1197 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1197-codeowners.md` ([the brief](briefs/f1197-codeowners.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1197-codeowners`, base 366f76e4a
(`f1405-mutation-selection`). The process is [ADR 1144](1144-a-merge-request-process-scoping-record.md)'s. The maintainer's words of
2026-12-24, as the lead passed them on: "use MRs for tests from now on, don't do any tests locally and swarm the roadmap into chained
MRs that merge in automatically when passing".

Size (agent): partial; 1; 0; 2; 16039

(Expected partial: two clauses of the acceptance are shown on the repository after settings that only the maintainer makes, and
push_main.py is removed a week later at the earliest.)

## The files

1. `.github/CODEOWNERS`. Owner: the repository's owner. Patterns, each anchored at the root:
   - `/crates/rcfd-api/tests/baseline_hashes.rs`;
   - the case and mesh hash tables: `/crates/rcfd-api/tests/case_hashes_w48u.rs`, `/crates/rcfd-api/tests/w48v_case_hashes.rs`,
     `/crates/rcfd-api/tests/w48ab_fingerprints.rs`, `/crates/rcfd-api/tests/fixtures/`,
     `/crates/rcfd-fv/tests/overset_fingerprints_adr0748.rs`;
   - the MCP goldens: `/crates/rcfd-mcp/tests/golden/`, `/crates/rcfd-mcp/tests/project_golden/`,
     `/crates/rcfd-mcp/tests/golden_every_tool_f1001.rs`, `/crates/rcfd-mcp/tests/start_run_golden_f1002.rs`;
   - `/docs/process/exceptions/`; and `/.github/CODEOWNERS` itself.
   Not listed: the tests that hold one recorded hash among other checks, and existing tests as such. A pattern names paths, not
   whether a file is new, so a pattern for `tests/` would ask for a review of every new test as well.
2. `docs/process/pull-requests.md`: the process, the chain, the settings, what differs from ADR 1144.
3. `docs/process/agent-rules.md` version 8 (rules 7, 11 and 16), `docs/process/lead-process.md`, `AGENTS.md` and
   `docs/process/README.md`: the pull request is the route to main. `scripts/push_main.py` stays.

No workflow, script or setting is changed.

## Checks (rule 14)

New tests in `scripts/test_codeowners_f1197.py` and `scripts/test_required_checks_f1197.py`; they run in `ci.yml`'s self-test job.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | the first commit after 366f76e4a holds the brief and this file alone | as stated | rule 1 | as stated | exact | code verification |
| O1 | each pattern of CODEOWNERS matches exactly the tracked files a table of the test states: for a file itself, for a folder all files under it | equal, none empty | the acceptance of F-1197 | equal | exact | code verification |
| O2 | no owned file is a source file: none under a `src/`, `scripts/` or `apps/` folder | 0 | the acceptance of F-1197 | 0 | exact | code verification |
| O3 | every tracked file under a `tests/` folder of a crate whose name or folder says golden, baseline_hashes, case_hashes or fingerprints is owned (mutation patches apart) | all | the acceptance of F-1197 ("the goldens") | all | exact | code verification |
| N1 | each name in the page's list of required checks is the name of a job that a workflow starts for `pull_request` with base main, with no path filter and no condition that skips it | all | the brief | all | exact | code verification |
| N2 | negative control: the Windows unit tests are not among the names of a pull request, but are among those of a push to main | as stated | the brief | as stated | exact | code verification |
| N3 | no name in the list is produced by two jobs; no Studio job is in the list | as stated | GitHub, "Troubleshooting required status checks" (job names unique); the brief | as stated | exact | code verification |
| S1 | a pull request that edits baseline_hashes.rs cannot merge without the maintainer's review | shown on the repository | the acceptance of F-1197 | not run here | none (reported) | code verification |
| S2 | one that edits only a source file merges on a green check | shown on the repository | the acceptance of F-1197 | not run here | none (reported) | code verification |
| Q1 | `git apply --check` of every tracked patch; `process_report.py --check` | none refused; no failure | rules 7, 16 | pass | exact | code verification |

Mutations: X1, committed: the pattern of the MCP goldens names a folder that does not exist (O1, O3). X2, committed: the job
`fmt` of ci.yml gets another name (N1).

## Decision rule

Partial while S1, S2 or the removal of push_main.py is open and every other row is met. Todo if the list of required checks cannot be
shown to be produced.

## Addendum 1: results (2026-12-24)

O1 to O3, N1 to N3 and the two mutations run in the pull request's own checks; it cannot merge while one is red.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | as stated | the first commit holds the two files alone | yes |
| S1 | shown on the repository | not shown: it needs the review by code owners switched on, and an author other than the maintainer | open |
| S2 | shown on the repository | not shown: no pull request with a source file alone has merged since the rules were set | open |
| Q1 | none refused; no failure | none refused; 0 failures | yes |

Actual size: partial; 1; 0; 2; 16039. Decision by the rule: partial.

## Open questions for the maintainer

1. Who opens the agents' pull requests? (a) The maintainer's account, as now: then no rule of GitHub can stop a changed golden, only
   the lead's reading. (b) An account or GitHub App of the agents' own, with the review by code owners switched on. Recommended: (b).
2. How does the roadmap reach main? (a) In the pull request of the batch, applied by the lead. (b) By `roadmap-apply.yml` with a GitHub
   App that may bypass the rules. Recommended: (a).

### For the lead: roadmap entries

> F-1197, status partial. ADR 1512, 2026-12-24, partial: .github/CODEOWNERS names the maintainer for baseline_hashes, the hash tables, the MCP goldens and the exception lists; docs/process/pull-requests.md states the route to main, the chain, the settings and the seven required checks, and script tests hold both lists to the repository; agent rules version 8 names the pull request as the route. The code-owner review has no force while agents and the maintainer share one account.

> Gap: not shown on the repository: a pull request that edits baseline_hashes.rs waits for the maintainer's review (needs an account of the agents' own and that rule switched on), and one with only a source file merges on green checks. push_main.py stays until a week of merges by pull requests and the maintainer's word.

## Addendum 2 (2026-12-25): the paths after batches 20 to 22

origin/main at 34ac1badb was merged into the branch. Read there with a script that runs no test: every pattern still matches what it means (8 single
files, one each; the folders 2, 4, 1 and 13 files), 28 files in all; no file under `src/`, `scripts/` or `apps/` is owned; no file that O3 describes lacks an
owner. The settings of main are those of 2026-12-24. No pattern was changed.

**Found and not changed:** 137 test files have `bits` in their name, 127 of them in rcfd-fem and rcfd-api. 134 of them hold recorded 64-bit values, 18 hold 20
or more. These are goldens in kind, but neither the registration nor O3 names them, so an edit of one asks nobody.

Open question 3 for the maintainer: should those with recorded values be owned too? (a) Yes, each by its path, as new lines here and in the test. (b) No: the lead
compares every edit of an existing test with the maintainer's approvals anyway. Recommended: (a), when agents have an account of
their own; before that neither way stops anything.
