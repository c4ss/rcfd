# ADR 1168: F-1195 registration: the pull request's required check (selected tests, baseline_hashes, committed mutations)

Status: **REGISTERED 2026-12-16, written before any code of F-1195 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent of the lead. It answers the lead's brief for
F-1195 (given in the agent's prompt; no file under `docs/adr/briefs/` names this item) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1195-pr-required-check`, base
58195c682 (the lead's batch 4, which holds F-1186's `scripts/select_tests.py` and the `select_base` input of `gate.yml`;
origin/main is 5e699d995, an ancestor), worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1195-pr-required-check`,
scratch folder `E:/projects/cfd/w49i-work/f1195-pr-required-check-scratch`. The item comes from the scoping record
[ADR 1144](1144-a-merge-request-process-scoping-record.md), step 2 of its process; the maintainer's answers recorded
there bind this work (the settings of main are made by the maintainer once F-1195 and F-1196 have each shown one green
run on a pull request).

Size (agent): partial; 1; 0; 3; 160000

(Expected partial: the acceptance's four hosted pull requests need the workflow on main or four pull requests, and this
work may open one; one further registration expected for those runs; no heavy local run (script tests and selector
replays, no Rust built); three questions for the maintainer; about 160 000 bytes read.)

## The acceptance (F-1195, read in full from `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. A workflow runs on every pull request against
> main and is green only if: the integration test binaries the selector of F-1186 selects from the pull request's diff
> pass (a selector fault selects all, shown by a test); baseline_hashes passes whatever is selected; every committed
> mutation patch of a changed crate, and every committed mutation patch that patches a changed file, is caught. Shown on
> hosted runners by pull requests the registration names beforehand: one that changes one crate (the selected set and
> the minutes stated), one that breaks a test of a dependent crate (red), one that leaves a committed mutation uncaught
> in the way the merge of F-1131 did on 2026-12-16 (red), one that changes no Rust (no test binary built). gate.yml's
> scheduled run, every existing test and baseline_hashes.rs are unchanged.

## What was read

AGENTS.md and the rules (version 6), whole. ADR 1144, whole. The entries of F-1186, F-1187, F-1195, F-1196 and F-1197 in
`docs/roadmap.json`. `scripts/select_tests.py`, whole. `scripts/gate_test.py`: the usage text, `parse_names`,
`resolve_selection`, `main` up to the selection. `scripts/push_main.py`: the usage text (lines 1 to 70), `expect_fail`,
`patch_paths`, `unpatched_adrs`, `sh`, `verify_patch` and the mutation loop of the run. `.github/workflows/gate.yml` and
`.github/workflows/ci.yml`, whole. ADR 1141 lines 1 to 60 (Windows is the platform of record; 122 tests fail on Linux
against Windows records). ADR 1156 (the newest registration, for its form). The ledger lines and history of
`crates/rcfd-fv/tests/vof_dambreak_amg.mutation.patch` (ADR 0749): its command is `cargo test --release -p rcfd-fv --test
vof_dambreak_amg`, and the branch `f1131-amg-hierarchy-reuse` (ADR 1098) is the change whose merge push_main refused
because that command passed with the patch applied (ADR 1144, "What exists").

Measured before this file, at the base, `python -m unittest scripts/<file>.py`: `test_select_tests.py` 9 OK,
`test_gate_selection_f1186.py` 23 OK (5 skipped), `test_gate_shards.py` 10 OK, `test_push_main.py` 91 OK,
`test_gate_test.py` 9 OK (2 skipped). `git ls-files '*.mutation.patch'`: 296 patches, 27 under `apps/studio-web/`, 26
under `scripts/`, the rest under `crates/`. `scripts/gate_schedule_only.tsv` has no row of `baseline_hashes`, so a run of
everything runs it.

No published source is needed: the design is first principles over the repository's own scripts. No vendor document
was read.

## Design

### Where it lives

A workflow of its own, `.github/workflows/pr-check.yml` ("Pull request check"), on `pull_request` with `branches:
[main]` (opened, synchronize, reopened; drafts included). `gate.yml` is not touched: `scripts/test_gate_selection_f1186.py`
pins its rendered plan against a fixed commit and `scripts/test_gate_shards.py` its job list, and the branches
`f1190-gate-build-time` and `f858` change it. `scripts/gate_test.py` and `scripts/select_tests.py` are called, not
changed (`f1190-gate-build-time` changes `gate_test.py`; the check uses only its options `--only-file`, `--shard`,
`--timeout-min`, `--limits`, `--tsv`, `--heartbeat`, `--no-doc` and `--resolve-selection`'s function). The logic that is
new is one script, `scripts/pr_check.py`, with its tests in `scripts/test_pr_check.py`; `ci.yml` already runs every
`scripts/test_*.py`.

### The diff

The pull request's merge commit (`refs/pull/N/merge`, what `actions/checkout` checks out for this event) is the head; its
first parent, `HEAD^1`, is the tip of main it merges into, and is the base. `base..head` is then exactly what the merge
would bring to main, whatever main has gained since the branch was cut. `fetch-depth: 2` gives both commits.

### Jobs

1. `plan` (ubuntu-24.04, the toolchain 1.99.0 for `cargo metadata --no-deps`): `python3 scripts/pr_check.py plan --base
   HEAD^1 --head HEAD` writes its outputs:
   - the selection, by `gate_test.resolve_selection("", base, head, scripts/select_tests.py)`, ADR 1134's function:
     the selector's names give mode `list`; `ALL` gives mode `all`; any fault of the selector (a non-zero exit, a
     malformed line, `ALL` beside names, the script missing, a time-out) gives mode `all`. A list with no name is mode
     `none`: no test binary is built (the acceptance's fourth pull request).
   - `baseline_hashes`: `rcfd-api/baseline_hashes` is added to every list that is not empty. In mode `all` it runs as one
     binary of everything (it is not on the schedule-only list). In mode `none` it does not run; see question 1.
   - the mutation patches: every tracked `*.mutation.patch` of the head that (a) is itself in the diff, (b) lies under the
     directory of a crate the diff touches (`push_main.touched_crates` on the `cargo metadata` crates), or (c) names a
     changed file in one of its `diff --git a/X b/Y` lines. A fault of this step (git, metadata) selects every patch.
   - `shards`: `[1]` for a list, `[1, 2, 3, 4]` for all (the scheduled gate's 4, ADR 0653 Amendment 4); the split is by
     count (no order file), as `gate_test.py --shard` does without `--order-dir`.
   - `hooks`: true when `rcfd-project/edit_lock_f755` is listed or the mode is `all` (the test-hooks build of ADR 0681, as
     gate.yml runs it, in shard 1).
   - `studio`: true when a selected patch lies under `apps/studio-web/` (its command needs Node, `npm ci` and the engine).
2. `tests` (windows-latest, the platform of record, ADR 0653 and ADR 1141; skipped in mode `none`; one job per shard):
   `python scripts/gate_test.py --limits scripts/gate_limits.tsv --tsv ... --heartbeat 300` with `--only-file` in mode
   `list` and `--shard k/4 --timeout-min 3600` in mode `all`, as gate.yml's test step; then the test-hooks step when
   `hooks`. Logs uploaded as an artifact (14 days).
3. `mutations` (windows-latest, skipped when no patch is selected): `python scripts/pr_check.py mutations` over the
   selected patches, each by `push_main.verify_patch` (apply, its `# expect-fail:` command must fail, remove): the same
   function push_main uses, so a patch that no longer applies, or whose command passes, is a failure. Every patch is
   tried and all failures are listed; a patch that cannot be removed stops the job. With `studio`, Node 22.19.0, the
   engine build of `ci.yml`'s studio job and `npm ci` come first.
4. `required check` (ubuntu-24.04, `if: always()`, needs the three): `python3 scripts/pr_check.py verdict` reads the
   plan's outputs and the needs' results: green only if `plan` succeeded, `tests` succeeded (or was skipped in mode
   `none`) and `mutations` succeeded (or was skipped with no patch selected). Any failure, cancellation or unexpected
   skip is red. This job's name is the one check the maintainer would require.

Permissions: `contents: read` only. Concurrency: one run per pull request, a newer push cancels the older run (as
`ci.yml`). The workflow text carries no private detail (the repository is public).

## Checks (rule 14)

New tests in `scripts/test_pr_check.py` (ADR 1168, F-1195). Replays R1 to R4 are a scratch script `replay.py` in the
scratch folder, against a scratch clone for the synthetic commits, with the head's `scripts/` on the path.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | `git log --reverse --stat 58195c682..HEAD`: this file is the first commit, alone | first and alone | rule 1 | as stated | exact | code verification |
| G0 | `git diff --name-only 58195c682 <head>` | only `.github/workflows/pr-check.yml`, `scripts/pr_check.py`, `scripts/test_pr_check.py`, `scripts/test_pr_check.mutation.patch`, this ADR, `docs/roadmap/proposals/1168-F-1195.json`; so `gate.yml`, every existing test and `baseline_hashes.rs` unchanged | F-1195 acceptance (last sentence); rule 3 | as stated | exact | unchanged default output |
| S1 | `test_selector_fault_selects_all`: a selector that exits 1, one that prints `ALL` beside a name, and a missing selector each give mode `all`, 4 shards | mode `all` in each case | F-1195 acceptance ("a selector fault selects all, shown by a test") | as stated | exact | code verification |
| S2 | `test_baseline_hashes_joins_every_selection`: a selector printing one name gives mode `list` with that name and `rcfd-api/baseline_hashes`; one printing `ALL` gives mode `all` | as stated | F-1195 acceptance ("baseline_hashes passes whatever is selected") | as stated | exact | code verification |
| S3 | `test_empty_selection_builds_nothing` (negative control of S2): a selector printing nothing gives mode `none`, no name, `baseline_hashes` not added | as stated | F-1195 acceptance (the fourth pull request: "no test binary built") | as stated | exact | code verification |
| P1 | `test_patch_selection`: in a temporary repository, patches (a) in the diff, (b) under a touched crate, (c) patching a changed file outside its crate, (d) a script patch patching a changed script are selected; (e) a patch of an untouched crate patching an unchanged file is not (negative control) | a, b, c, d selected; e not | F-1195 acceptance ("every committed mutation patch of a changed crate, and every ... that patches a changed file") | as stated | exact | code verification |
| P2 | `test_patch_fault_selects_every_patch`: metadata that cannot be read selects every patch | every patch | ADR 1144 step 2 (a fault selects all); the design | as stated | exact | code verification |
| M1 | `test_mutations_red_when_uncaught` (the F-1131 way): in a temporary repository a patch whose command passes with the patch applied gives exit 1 and names it; the tree is clean after | exit 1, clean tree | F-1195 acceptance (third pull request, red) | as stated | exact | code verification |
| M2 | `test_mutations_green_when_caught` (negative control of M1) and `test_mutations_red_when_patch_does_not_apply` | exit 0 when the command fails; exit 1 when `git apply` fails | F-1195 acceptance ("is caught"); push_main's rule | as stated | exact | code verification |
| V1 | `test_verdict`: green for (plan success, tests success, mutations success or skipped with no patch) and for (mode `none`, tests skipped); red for a tests failure, a mutations failure, a cancelled job, a plan failure, tests skipped in mode `list` or `all`, mutations skipped with patches selected | as stated | F-1195 acceptance ("green only if") | as stated | exact | code verification |
| W1 | `test_workflow_text`: `pr-check.yml` triggers on `pull_request` to `main` only (no schedule, no push), permissions `contents: read`, the job `required check` needs `plan`, `tests`, `mutations` with `if: always()`, `tests` and `mutations` run on `windows-latest`, base `HEAD^1` | as stated | F-1195 acceptance ("on every pull request against main"); the design | as stated | exact | code verification |
| E1 | the existing script tests named in "What was read", unchanged | the base counts, all OK | F-1195 acceptance ("every existing test ... unchanged") | as stated | exact | unchanged default output |
| R1 | replay, one crate: `plan` over 2883a5919^1..2883a5919 (rcfd-turb only) | mode `list`; every name of rcfd-turb or of a crate that depends on it, plus `baseline_hashes`; the count and the recorded minutes of the set (from the newest `times.tsv` available in the scratch folders of the gate work) stated | F-1195 acceptance (first pull request: "the selected set and the minutes stated") | about 10 to 60 names | n.a. | code verification |
| R2 | replay, a root crate: 3d5770122^1..3d5770122 (rcfd-linalg) | the list holds at least one binary of a crate that depends on rcfd-linalg (rcfd-fv) | F-1195 acceptance (second pull request: a dependent crate's test is selected, so its break is red) | as stated | exact | code verification |
| R3 | replay, F-1131: merge-base..`f1131-amg-hierarchy-reuse` | `crates/rcfd-fv/tests/vof_dambreak_amg.mutation.patch` among the selected patches | F-1195 acceptance (third pull request) | as stated | exact | code verification |
| R4 | replay, no Rust: a scratch commit on the base changing one comment line of `scripts/process_report.py` only | mode `none` (no binary built); the patches that patch `process_report.py` selected | F-1195 acceptance (fourth pull request) | as stated | exact | code verification |
| R5 | replay, negative control: a scratch commit changing one comment line of `.github/workflows/ci.yml` only | mode `all` | `select_tests.py` rule 1 | as stated | exact | code verification |
| H1 | the one draft pull request from this branch against main (below) | the run appears on the pull request; `plan` gives mode `all` with a reason naming a file under `.github/`; `tests` runs 4 shards on windows-latest; `mutations` runs the selected patches, `scripts/test_pr_check.mutation.patch` among them, and each is caught; `required check` is green exactly when the other three are | F-1195 acceptance ("a workflow runs on every pull request against main and is green only if") | as stated; wall time about 60 to 120 min | n.a. | code verification |
| Q1 | `python scripts/roadmap_proposals.py check` on the proposal and `python scripts/process_report.py --check` | pass; the second may fail only on a generated file that is not current | rules 7 and 9 | pass | exact | code verification |

**The hosted pull request (H1), stated beforehand.** This branch is pushed to origin and one draft pull request is
opened from it against main, titled plainly, and closed (not merged) after its run is read. Its diff holds
`.github/workflows/pr-check.yml`, so `select_tests.py` rule 1 gives `ALL`: the run is the "selector selects all" path
on hosted runners, every binary the daily gate runs (the schedule-only rows excepted, as there), in 4 shards on
Windows, and the mutations of the changed files. If batch 4 is not on origin/main when it is opened, its files are in
the diff too and their patches are selected. A test that fails on main at that commit makes `tests` red; that is the
check working, and it is recorded with the failing names, not counted against the check's logic. The H1 limit is met
when every job behaves as stated above, whatever the tests' outcome.

**What is not shown here and stays for the item.** The acceptance's four hosted pull requests need diffs that hold only
their scenario, so the workflow must be on main first (a `pull_request` run takes the workflow from the merge commit,
and any diff touching `.github/` selects everything). They are named now, for the next registration:

- PR-A, one crate: a comment line in `crates/rcfd-turb/src/lib.rs`. Expected green, the list of R1, minutes stated
  from the run.
- PR-B, a dependent's test broken: a change in `crates/rcfd-linalg/src/` that a test of `rcfd-fv` detects (chosen in
  that registration from a test that fails under it locally). Expected red, by a test of `rcfd-fv`.
- PR-C, F-1131's way: the change of `f1131-amg-hierarchy-reuse` (ADR 1098) on main. Expected red in `mutations`:
  `vof_dambreak_amg.mutation.patch`'s command passes with the patch applied.
- PR-D, no Rust: a comment line in `scripts/process_report.py`. Expected mode `none`, no test binary built, the
  `process_report` patches run, green.

## Negative controls and mutations (rule 16)

S3, P1 (e), M2 and R5 are the negative controls. Planned mutations, each on a scratch copy of `scripts/` against
`scripts/test_pr_check.py`:

- X1: `baseline_hashes` not added to a list. Expected caught by S2. **Committed** as
  `scripts/test_pr_check.mutation.patch`, first line `# expect-fail: python -m unittest scripts/test_pr_check.py`.
- X2: rule (c) dropped (a patch is selected only by its crate or the diff). Expected caught by P1.
- X3: the verdict accepts `tests` skipped whatever the mode. Expected caught by V1.
- X4: `mutations` exits 0 when a patch is uncaught. Expected caught by M1.
- X5: an empty list kept as mode `list`. Expected caught by S3.
- X6: a fault of the patch step selects no patch. Expected caught by P2.

## Decision rule

Done if every row above is met with no amendment and the four hosted pull requests PR-A to PR-D have run as expected.
Since PR-A to PR-D cannot run before the workflow is on main, the expected outcome of this registration is partial:
every local row met, H1 met, each mutation caught.

## Not covered

PR-A to PR-D (above). The settings of main (branch protection, the required check), which only the maintainer makes,
and only after F-1195 and F-1196 have each shown a green run on a pull request (ADR 1144, answer 1); they are listed in
the addendum, left off. F-1196's job on main and F-1197's CODEOWNERS. A merge queue (ADR 1144, "Not in the proposal").
`npm test` of the Studio on a pull request, which `ci.yml` runs already. The split of a run of everything by recorded
times (by count here; `gate.yml`'s order download is not copied).

## Addendum 1: local results (2026-12-16)

Commits after the registration cb7e9aea0: fb3f8e26d (`pr-check.yml`, `scripts/pr_check.py`, `scripts/test_pr_check.py`),
then the committed mutation, then this addendum with the proposal file. Every local check ran once, on the code of
fb3f8e26d, with no amendment. H1 is in addendum 2, after its run.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | first and alone | cb7e9aea0 holds this file only, first after 58195c682 | met |
| G0 | owned files only | `pr-check.yml`, `pr_check.py`, `test_pr_check.py`, its `.mutation.patch`, this ADR, the proposal | met |
| S1 | mode `all` for each fault | exit 1, `ALL` beside a name and a missing selector each give `all`, 4 shards | met |
| S2 | `baseline_hashes` with every list; `ALL` is `all` | ok | met |
| S3 | empty list is mode `none`, no `baseline_hashes` | ok | met |
| P1 | a, b, c, d selected; e not | ok | met |
| P2 | every patch on a fault | ok | met |
| M1 | exit 1, clean tree | ok | met |
| M2 | exit 0 caught; exit 1 when `git apply` fails | ok (both) | met |
| V1 | 4 green and 8 red cases | ok | met |
| W1 | the workflow's text as registered | ok | met |
| E1 | base counts, all OK | 9; 23 (5 skipped); 10; 91; 9 (2 skipped); all OK | met |
| R1 | list of rcfd-turb and its dependents plus `baseline_hashes`; count and minutes stated | 534 names (rcfd-turb, rcfd-fv, rcfd-api, rcfd-cli, rcfd-mcp, rcfd-workspace), `baseline_hashes` in; 223.6 recorded test minutes in Windows run 49802544622; 1 patch (`f043_sst_channel_replica`) | met |
| R2 | a binary of rcfd-fv in the list | 1 301 names, 218 of rcfd-fv; 5 rcfd-linalg patches | met |
| R3 | `vof_dambreak_amg.mutation.patch` selected | selected (base 5e699d995, the merge-base) | met |
| R4 | mode `none`; the `process_report` patches | `none`, 0 names; `test_process_report.convention`, `.measures`, `test_process_report_f1198` | met |
| R5 | mode `all` | `all` ("ALL from select_tests.py") | met |
| Q1 | pass, or only generated files | see below | missed (one lint) |

Q1: `python scripts/process_report.py --check` gives three failures: `docs/adr/index.md` and `docs/reference-data.md`
not current (generated, left to the lead, rule 9), and "r: registration cites no brief file" for this ADR. No file
under `docs/adr/briefs/` exists for F-1195 (the brief was the lead's prompt); the lint is met once the lead commits the
brief and an amendment here names its path. `roadmap_proposals.py check` is in the report.

Mutations, each on a scratch copy (`mutate.py` in the scratch folder) against `scripts/test_pr_check.py`: X1
(`baseline_hashes` not added) caught by `test_baseline_hashes_joins_every_selection`, also as the committed patch
applied in the worktree (1 failure of 10); X2 (rule (c) dropped) by `test_patch_selection` and
`test_empty_selection_builds_nothing`; X3 (tests skipped accepted) by `test_verdict`; X4 (exit 0 when uncaught) by
`test_mutations_red_when_uncaught` and `test_mutations_red_when_patch_does_not_apply`; X5 (empty list kept) by
`test_empty_selection_builds_nothing`; X6 (a fault selects no patch) by `test_patch_fault_selects_every_patch`. Six of
six caught.

Finding (no limit): a list runs in one job. R1's one-crate change selects 224 recorded minutes and R3's 646; at three
tests at once that is about 75 and 215 minutes of tests in one Windows job against the step's 290 minutes. See question 2.

Not run: fmt, clippy, `baseline_hashes` and `docs_site` locally (no Rust changed; `docs/` gains this ADR and the
proposal only). The hosted runs PR-A to PR-D (they need the workflow on main).

## Open questions for the maintainer

1. A pull request that selects no test binary (mode `none`, PR-D): `baseline_hashes` is not run. The acceptance asks
   both "baseline_hashes passes whatever is selected" and "no test binary built" for such a pull request; the code
   takes the reading that satisfies both. Options: (a) as built, `baseline_hashes` with every selection that builds
   anything; (b) always, which builds one binary for every pull request and drops "no test binary built".
   Recommended: (a).
2. A long selected list runs in one job. Options: (a) shard a list by count once it is over a registered size, in the
   next registration of this item; (b) keep one job and raise its limits. Recommended: (a).
3. The four hosted pull requests PR-A to PR-D need the workflow on main. Options: (a) merge this work as partial, and the
   lead opens the four draft pull requests (closed after their runs) under the next registration; (b) wait with the
   merge. Recommended: (a); the workflow changes nothing on main until the maintainer requires its check.

The settings of main that only the maintainer makes, left off (ADR 1144, answer 1: when F-1195 and F-1196 have each
shown a green run on a pull request): a branch protection rule or ruleset on `main` with "require a pull request before
merging" (no approvals until F-1197), "require status checks to pass" with the check `required check` of the workflow
"Pull request check" (and whichever of `ci.yml`'s job names the maintainer wants beside it), "require branches to be up
to date" off (no merge queue, ADR 1144), and a decision whether the maintainer's own pushes may bypass it. F-1196's
right to push to main and F-1197's code-owner review are those items' settings.

## Addendum 2: H1, the hosted run (2026-12-17)

Run 49915694901 of "Pull request check" on draft pull request #55 (head e0900c609, merge commit aac0d4b07 over main
5e699d995; batch 4 was in the diff, as foreseen). Read from its job list, its logs and its four artifacts (copied to
`h1/` in the scratch folder). Wall time 22:07 to 00:18 UTC, 2 h 11 min (estimate 60 to 120 min).

| Part of H1 | Registered | Measured | Met |
| --- | --- | --- | --- |
| the run appears on the pull request | yes | yes, `pull_request` event | met |
| `plan` | mode `all`, the reason naming a file under `.github/` | mode `all`, 19 s; the summary reads "ALL from select_tests.py over 5e699d995..aac0d4b07": `resolve_selection` carries no reason, so no file is named (the diff holds `.github/workflows/gate.yml` and `pr-check.yml`) | partly: mode met, the named reason not shown |
| `tests` | 4 shards on windows-latest | 4 shards, 1 744, 1 744, 1 743, 1 743 of 6 974 tests, 0 failed in each `test.log`, 1 399 binaries built per shard, 55 to 72 min of tests; the test-hooks step ran in shard 1 (0 failed) | the tests met; the jobs missed |
| `mutations` | the selected patches, `test_pr_check.mutation.patch` among them, each caught | 80 of 80 caught in 1 h 40 min, the Studio patch `packaged-solid-run-f1003` and `test_pr_check.mutation.patch` among them | met |
| `required check` green exactly when the other three are | as stated | red, "tests: failure", because shards 2 to 4 ended in failure | met as logic |

**H1: missed, by a fault of the check itself.** Shards 2, 3 and 4 failed in their `summary` step, not in their tests:
`cat pr-out/test.log pr-out/test_hooks.log` exits 1 where `test_hooks.log` does not exist (it is written in shard 1
only), and the runner's `bash -eo pipefail` makes that the step's result. Every run that builds tests would have been
red: in mode `all` shards 2 to 4 always, in mode `list` whenever the test-hooks binary is not selected. A first real pull
request would have seen a red required check that its author cannot fix. No test failed: none of the known reds of older
bases (write_new_f998 n3, sa_beam_opt_ins_default_f672_bits b_m, feature_registry_f1112/f1113 z3c, rcfd_workspace
u2_f1006) and none of the known flaky tests failed in this run.

Correction, f0b87259b, before any further run: the `summary` block ends `>> "$GITHUB_STEP_SUMMARY" 2>/dev/null || true`
(as `gate.yml`'s), and a new script test, `test_summary_step_cannot_fail_the_job`, runs the step's text under `bash
-eo pipefail` with no `test_hooks.log`: it failed on the old text (exit 1, the negative control) and passes on the new.
`scripts/test_pr_check.py`: 11 tests OK; the committed mutation still caught (1 failure of 11). H1 is not re-run here:
it was registered once, and a corrected run belongs to the next registration with PR-A to PR-D (rule 2). Pull request
#55 was closed without merging, before this commit was pushed, so no further run started.

With the correction, the base of this run is green on Windows for all 6 974 tests, so a first pull request would see red
only for its own failures, or for a flaky test: `gate_test.py` does not run a failed test again, as `push_main.py` does
(question 4).

Size (actual): partial; 1; 0; 4; 200000.

Decision: **partial**, by the registered rule: the local rows met except Q1's brief-file lint, H1 missed by a fault
since corrected, PR-A to PR-D not run.

## Open questions for the maintainer (addendum 2)

4. A flaky test makes the required check red with nothing for the author to fix. Options: (a) run each failed test
   once more in the check and report it as flaky when it passes, as `push_main.py` does (RETRIES); (b) leave it to a
   re-run of the job by hand. Recommended: (a), in the next registration.
5. The plan's summary names no reason for a selection of everything. Options: (a) pass `--explain`'s first reason
   through; (b) leave it. Recommended: (a), small.

## Amendment (lead, 2026-12-17): the brief file

It changes no check, limit, case or rule. The item was issued by a message without a committed brief; the lead wrote
`docs/adr/briefs/f1195-pr-required-check.md` afterwards to record what was asked.

## Addendum 3 (2026-12-24): the acceptance changed by the maintainer, and two parts of the design replaced

The maintainer answered "yes pls do" on 2026-12-24 (item 78, passed on by the lead) to: "May planted faults in pull requests run only
if their test was also chosen for the change, with a weekly run of all planted faults on `main` as a safety net?" The clause
"every committed mutation patch of a changed crate ... is caught" is therefore read as: of a changed crate, those whose test
binary the selection holds. A patch that patches a changed file, or is in the diff, runs as before. F-1405
([ADR 1517](1517-f1405-registration-planted-faults-run-where-their-test-is-chosen-and-all-of-them-weekly.md)) builds it.
F-1401 ([ADR 1511](1511-f1401-registration-the-committed-mutations-of-a-pull-request-run-in-shards.md)) runs the mutations and long
lists of tests in shards (question 2 above, option (a)) and removes the filter on the base branch.
