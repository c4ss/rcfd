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
