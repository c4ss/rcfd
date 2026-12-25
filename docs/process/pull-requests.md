# Pull requests: the route to main

Written 2026-12-24 (F-1197, [ADR 1512](../adr/1512-f1197-registration-code-owners-and-the-settings-of-main.md)), from the process
scoped in [ADR 1144](../adr/1144-a-merge-request-process-scoping-record.md) and the maintainer's word of that day: "use MRs for tests
from now on, don't do any tests locally and swarm the roadmap into chained MRs that merge in automatically when passing".

## The process

1. An item's branch holds the registration, the code, the tests, the ADR's results and the proposal file. It does not edit
   `docs/roadmap.json` or the pages made from it.
2. The agent opens one pull request for the item, as a draft, against the branch it started from. The body says the result, what was
   missed, what is not proven, and each existing test it changes with the approval it rests on.
3. The checks run on GitHub, not on the maintainer's machine: `ci.yml`, and `pr-check.yml` with the tests and mutation patches
   the change selects and `baseline_hashes`.
   A job of `ci.yml` that the change does not concern starts, says so in its first step and skips the rest, so its name still
   reports ([ADR 1519](../adr/1519-f1407-registration-a-pull-request-runs-the-tests-its-change-can-affect.md)). Its green then means
   "not concerned", not "passed".
4. The lead reads the report, compares changes of existing tests with the maintainer's approvals, removes the draft mark, and sets
   automatic merging. An agent does neither.
5. A push to main starts `ci.yml` there. The daily full gate and the weekly runs find what the selection left out.
6. The roadmap: see "The roadmap job" below.

`scripts/push_main.py` is no longer the route to main, since main takes no direct push. The script stays until one week of merges
has gone through pull requests and the maintainer says it can go.

### The Windows unit tests

`ci.yml` runs the unit tests of every crate on Ubuntu for a pull request, and on Windows only after the merge. On a pull request
Windows is covered by the job `tests` of `pr-check.yml`: in mode `all` it runs every library, binary and integration test there; in
mode `list` it runs the selected ones, among them the unit tests of each crate the change touches and of the crates that depend
on it. The unit tests of crates that the change does not reach run on Windows only after the merge.

## The chain

A pull request may be based on the branch of another one. When its parent has merged, the lead's script moves it to main and only
then sets automatic merging.

**Automatic merging is set only when the base is main.** The rules protect main alone. A pull request against any other branch
has no required check, so GitHub would merge it at once, unchecked.

Moving a pull request to main starts no check: a workflow runs by default when a pull request is opened, reopened or gets a new
commit ([events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)). The earlier
results stay with its newest commit and count. They were made on the merge of the child into its parent's branch. That is the
same tree as the merge into main when all of these hold:

- the parent was merged with a merge commit, not squashed or rebased;
- the child's last check ran on the parent's final commit;
- main received nothing else in between.

Where one does not hold, merge main into the child before automatic merging is set; the push starts the checks again.

## The settings of main

Only the maintainer changes them (Settings, Rules, "Main protection"). Read on 2026-12-24 and, unchanged, on 2026-12-25:

| Setting | Now | Recommended |
| --- | --- | --- |
| Deletion and force pushes blocked; pull request required; nobody may bypass | yes | keep |
| Approvals required | 0 | 0 while there is one account (below) |
| Review by code owners | off | on once agents have an account of their own (below) |
| Merge methods | merge, squash, rebase | merge only: a squashed parent breaks the chain |
| Branch up to date before merging | off | off: on, each merge would start the checks of all other pull requests again |
| Extra approval for unattributed changes | on | no effect at 0 approvals |
| Automatic merging allowed | yes | keep |

### Required checks

The names must be exactly these. A name that no workflow produces blocks every merge; `scripts/test_required_checks_f1197.py`
compares this table with the workflows. For each, choose "GitHub Actions" as the source.

| Name | Workflow |
| --- | --- |
| `fmt` | ci.yml |
| `clippy (all targets, warnings are errors)` | ci.yml |
| `unit tests, ubuntu-24.04 (integration tests run only in the full gate)` | ci.yml |
| `type-checks with Rust 1.90 (README minimum; the Studio needs 1.95)` | ci.yml |
| `dependency licences and sources (cargo deny)` | ci.yml |
| `gate and release script self-tests` | ci.yml |
| `required check` | pr-check.yml |

On 2026-12-24 the rules hold these seven. One thing differs: `required check` accepts any source, so any app or token that
may write a status can satisfy it.

The jobs `tests` and `mutations` are not listed: their names and number change with the pull request, and `required check` is red
when one of them did not pass.

The two `studio-web` jobs are not required yet. Of the ten runs of `ci.yml` from 2026-12-23 21:25 to 2026-12-24 11:48 UTC in which
both ended, three were green on both systems. To be required they need:

- no known failure left (the repairs of F-1382 reached main with pull request 96, whose two jobs were green): `runs.spec.ts:334` when a run passes 10 000 iterations, and the 50 ms limit
  of `run-control.spec.ts:145` on a hosted machine (F-1403);
- ten runs in a row, green on both systems, on commits without a Studio defect. This number is proposed, not decided.

## What differs from ADR 1144

**One account cannot approve its own pull request.** "Pull request authors cannot approve their own pull requests"
([GitHub](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/approving-a-pull-request-with-required-reviews)).
The agents open theirs from the maintainer's account, so a required review would block every pull request, and
[CODEOWNERS](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners)
has no force today: it names the files, and the lead has to look. Two ways:

- (a) Leave it at 0 approvals. A changed golden is stopped by the lead's reading alone.
- (b) Give the agents an account or a GitHub App of their own, which opens the pull requests, and switch on the review by code
  owners. Only then can GitHub tell the maintainer from an agent. Whether that review is enforced with 0 general approvals has
  to be tried on a test pull request first; with 1 approval, every pull request would wait for the maintainer.

Recommended: (b), and (a) until then.

**There is no merge queue for this repository.** It is offered for public repositories owned by an organization
([GitHub](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue)),
and this one belongs to a user. ADR 1144 did not plan one. Two pull requests that pass apart and fail together are found after the merge.

**The setting for unattributed changes** asks for one more approval on pull requests of GitHub's Copilot that no person is
named for, and "has no effect if the ruleset requires zero approvals"
([GitHub](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)).
It cannot block anything now.

### The roadmap job

`roadmap-apply.yml` ends with a push to main. The rules demand a pull request and let nobody bypass, so that push should be
refused; this is concluded from the rules, it was not tried. A pull request that the job opened with its own token would not start
its checks by itself either. Until one of these is chosen, the lead applies the proposal files in a pull request, as part of a batch:

- (a) keep it so: the roadmap changes with the batch that carries the work;
- (b) a GitHub App of the maintainer's that may bypass the rules, used by this job alone.

Recommended: (a). It needs no key that can write to main unchecked.
