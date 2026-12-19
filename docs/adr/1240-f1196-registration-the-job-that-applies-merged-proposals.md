# ADR 1240: F-1196 registration: the job that applies merged roadmap proposals on main

Status: **REGISTERED 2026-12-18, written before any code of F-1196 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Fable 5.2 (`claude-fable-5-2`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1196-apply-proposals-job.md` ([the brief](briefs/f1196-apply-proposals-job.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1196-apply-proposals-job`,
base 835f6de59b3fa180f8b33e3fec9defeb1d47501a (the commit of the brief), worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1196-apply-proposals-job`, scratch folder
`E:/projects/cfd/w49i-work/f1196-apply-proposals-job-scratch`. The item comes from the scoping record
[ADR 1144](1144-a-merge-request-process-scoping-record.md), step 4 of its process.

Size (agent): partial; 1; 0; 2; 150000

(Expected partial: the acceptance's two real merges, and the job running on pushes to main, need the maintainer to turn
the job on; one further registration expected for them; no heavy run; two questions for the maintainer; about 150 000
bytes read.)

## The acceptance (F-1196, read in full from `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. On each push to main one job at a time applies
> the proposal files that push added or changed to docs/roadmap.json, numbers their follow-up items from the next free
> number, regenerates the generated pages, writes the ledger line and commits, by the answer the maintainer gives to
> question 2 of ADR 1144; process_report.py --check passes on its commit. Two merges whose proposals name follow-ups
> give distinct numbers (shown by a test and by two real merges). A proposal whose item changed since its base opens an
> issue and changes nothing on main (shown by a test). In the pull request's check a proposal with status done is
> refused when its ADR records a missed check or an amendment, and the registration states which forms of ADR the rule
> reads and which it cannot, counted over the ADRs of the last 30 days. No pull request edits docs/roadmap.json
> statuses by hand after this is in (stated in docs/process).

## What was read

AGENTS.md, the rules (version 7), the brief, ADR 1144 and `docs/process/lead-process.md`, whole.
`scripts/roadmap_proposals.py`, `scripts/roadmap_progress.py`, `scripts/pr_check.py` and
`.github/workflows/pr-check.yml`, whole. `.github/workflows/ci.yml` lines 1 to 150. ADR 1168 lines 1 to 150 and ADR
1235 lines 1 to 30 (for the form). `scripts/push_main.py`: its constants and `read_ledger`, `ledger_line`,
`append_ledger`. `scripts/process_report.py`: the usage text, `cells`, `tables`, `checks_table`, `kinds_table`,
`load_categories`, `sec_h`, `sec_n`, `main`. The usage texts of `scripts/render_roadmap.py` and
`scripts/roadmap_milestones.py`. The heads of `scripts/test_pr_check.py` and `scripts/test_roadmap_proposals.py`. The
entries of F-1195, F-1196 and F-1198 in `docs/roadmap.json`.

Measured before this file, at the base: `python scripts/process_report.py --check` gives 0 failures (41 s on the busy
machine); `render_roadmap.py --check` and `roadmap_milestones.py --check` exit 0; the four regenerating commands
together take 1.4 s and leave the tree clean; `python -m unittest scripts/test_roadmap_proposals.py
scripts/test_pr_check.py` is OK; `git clone --shared` of the repository takes 4.5 s; the kinds of the ledger's 308
lines are merge 229, gate 40, leftout 38, mutants 1, and the scripts that read the ledger select by kind, so a line of
a new kind is passed over by them.

Question 2 of ADR 1144 (may the job commit to main by itself, or open a pull request): the ADR records the
maintainer's answer of 2026-12-16, "(2) the job on main commits to main by itself". The brief asks that the
recommended option be taken and recorded as the lead's standing instruction, not as a maintainer answer given to this
work: option (a) is taken here on the lead's standing instruction in the brief (take the ADR's recommendation). The
design below is the same under either reading.

No published source is needed: the design is first principles over the repository's own scripts. No vendor document
was read.

### The forms of ADR, counted beforehand (the acceptance's count over the last 30 days)

A scratch script (`survey3.py` in the scratch folder, using `process_report.tables`) read every file of `docs/adr`
whose name has the kind word registration and whose first date is from 2026-11-18 to 2026-12-18, at the base: 408
registrations. (The same window holds 24 other ADRs: 16 without a kind word, 2 diagnoses, 2 records, 2 amendments, 1
audit, 1 proposal; a proposal file names a registration, and these are not read.)

| Form | Of 408 registrations | Of the 202 that have a proposal with status done |
| --- | --- | --- |
| Read: a heading "Addendum N ... results" with, below it, a table whose header has a cell that starts "limit" and one that starts "met" | 366 | 187 |
| Not read: such a heading, no such table below it (results in prose, or a table without those two columns) | 38 | 15 |
| Not read: no such heading | 4 | 0 |
| A read row whose "met" cell starts with no, miss, not met or fail | 127 | 11 |
| A heading that starts "Amendment" or "Addendum N: amendment" or "Addendum N: results of amendment" | 166 | 32 |
| Either of the two (what the rule refuses with status done) | 200 | 35 (8 have both) |
| Mentions `_known_miss` anywhere in its text | 208 | 105 |
| Rows of a read table whose cell count differs from the header's | 0 | 0 |

So the rule below would have refused 35 of the 202 proposals with status done that are on main today. By
`docs/process/lead-process.md`, "Status by the registered rule", an item whose check passed only after an amendment is
done all the same when rule 2 was followed, and the lead confirms that against the ADR; the acceptance's rule cannot
confirm it and refuses. That is question 1 below.

## Design

### Where it lives

One new script, `scripts/apply_proposals.py`, with its tests in `scripts/test_apply_proposals.py` (`ci.yml` already
runs every `scripts/test_*.py`); one new workflow, `.github/workflows/roadmap-apply.yml`; one step added to the job
`required check` of `.github/workflows/pr-check.yml`; one new page, `docs/process/roadmap-job.md`.
`scripts/roadmap_proposals.py`, `scripts/push_main.py`, `scripts/process_report.py` and the generators are called,
not changed. No existing test is edited. Python 3.9 standard library only.

### `apply_proposals.py run [--before REV] [--after REV] [--root DIR] [--write] [--refusals FILE]`

1. The range. `--after` is `HEAD` by default. `--before` is, by default, the commit of the newest ledger line of kind
   `roadmap` (the `after` of the run that wrote it): a run then applies everything since the last run that applied
   something, so a run that GitHub drops while another is pending loses nothing. With no such line and no `--before`
   the script exits 2.
2. The proposals of the range: `git diff --name-only --no-renames --diff-filter=AM before after --
   docs/roadmap/proposals/`, the names that end `.json`, read from the working tree by
   `roadmap_proposals.read_proposal`, in the order of (ADR, item number).
3. They are applied one by one to the roadmap in memory by `roadmap_proposals.apply(items, [proposal],
   base_items=git_base_items(root, "HEAD"))` with no `start`, which is "the highest number plus one": the next free
   number of the roadmap as it stands after the proposals before it. Each new id is then added, in the text of
   `scripts/roadmap_progress.py`, to the category list that holds its proposal's item (taken as the recommended option
   on the standing instruction of 2026-11-11: the follow-up of an item starts in the item's category; the lead may
   move it). A proposal that raises a `ProposalError` (stale-item, stale-base, unknown-item, malformed, ...) or whose
   item is in no category (`no-category`) is refused: the roadmap and the category text stay as they were before
   it, and the others go on. A second proposal of the same item in one range is refused as stale-item by this order.
4. Without `--write` (the default, the dry run) the script prints what would change (`roadmap_proposals.summary`),
   the new ids, the ledger line and the refusals, and writes nothing.
5. With `--write`: `after` must be `HEAD` and no tracked file may be modified (exit 2 otherwise). If nothing was
   applied, nothing is written. Otherwise the script writes `docs/roadmap.json` and `scripts/roadmap_progress.py`,
   runs, in the root, `process_report.py --write`, `roadmap_progress.py`, `render_roadmap.py` and
   `roadmap_milestones.py`, appends the ledger line (date, kind `roadmap`, commit `after` to 10 characters, the items
   and ADRs applied, result `pass`, detail `applied=<files>;new=<ids>;refused=<file>:<name>,...`), and runs
   `process_report.py --check`. If a command or the check fails, every tracked file is restored to `HEAD`
   (`git checkout HEAD -- .`), nothing is committed, the failure becomes a refusal named `check-failed` and the exit
   status is 1. Otherwise it commits the tracked changes with the subject `Roadmap: proposals of <after> applied
   (<files>)`. It never pushes.
6. `--refusals FILE` writes the refusals as JSON: for each, the title of its issue (`Roadmap proposal refused:
   <file> at <first 8 characters of the file's blob id> (<name>)`) and a body with the message, the range and what the
   lead does next (apply by hand, `docs/process/lead-process.md`).

### `apply_proposals.py issues FILE`

Opens one issue per refusal with `gh issue create`, unless `gh issue list --state all --search` shows an issue of
exactly that title (a refused proposal is seen again by every run until a later run applies something, since a run
that applies nothing writes no ledger line). The blob id in the title makes a corrected file a new issue.

### `apply_proposals.py check --base REV --head REV` (the done/partial rule, in the pull request's check)

For every proposal file added or changed in `base..head`: it must read (`read_proposal`); if its status is done, the
one file `docs/adr/<adr>-*.md` must exist, and the proposal is refused (exit 1, a line `refused-done: <file>: ...`)
when that file has

- a missed check: below the first heading that matches `Addendum N ... results` (any case), a table whose header has
  a cell starting "limit" and a cell starting "met", with a row of the header's cell count whose "met" cell, in lower
  case and without leading `*`, `_` and spaces, starts with `no` as a word, `miss`, `not met` or `fail`; the rows are
  cut by `process_report.cells` (ADR 1145: a `|` in a code span stays in its cell); or
- an amendment: a heading whose text starts with `Amendment`, `Addendum N: amendment` or `Addendum N: results of
  amendment` (any case).

What it cannot read, each passed with a printed line `not read`: an ADR with no such heading or no such table (42 of
408, 15 of the 202 done); a miss stated only in prose; a cell that says "not run" (a clause not run is not told from
a heavy record left out); the word `_known_miss` (208 of 408 mention it, mostly in the decision rule); an amendment
kept in another file (2 files of kind amendment in the window, 8 in all); whether an amendment followed rule 2. A
proposal with status partial or todo is not read at all.

It runs as a step of the job `required check` of `pr-check.yml`, after the verdict, with `if: always()` and
`fetch-depth: 2` on that job's checkout (`HEAD^1..HEAD`, the pull request's merge commit, as the plan job).

### The workflow `roadmap-apply.yml`

Trigger: `workflow_dispatch` only, with the inputs `before` (default empty: the ledger), and `dry_run` (boolean,
default true). Permissions at the top: `contents: read`. Concurrency: the group `roadmap-apply`, `cancel-in-progress:
false` (one at a time). Two jobs: `dry-run` (`if: inputs.dry_run`): checkout with the whole history, `run` without
`--write`, the output to the step summary. `apply` (`if: ${{ !inputs.dry_run }}`, its own permissions `contents:
write` and `issues: write`): checkout of main with the whole history, `run --write --refusals`, `git push origin
HEAD:main` when a commit was made, then `issues`. The write is reached only when a person with write access starts
the workflow by hand and unticks the dry run; the trigger for pushes to main (`push: branches: [main]`), and the
settings of main, are the maintainer's and are not in this work. The workflow is not run by this work. A commit
pushed with the workflow's own token starts no further workflow run, so the job does not start itself.

### The page

`docs/process/roadmap-job.md` says what the job does, how a refusal is handled, and the sentence of the acceptance:
once the job runs on pushes to main, no pull request edits a status of `docs/roadmap.json` by hand. `lead-process.md`
and `agent-rules.md` are the lead's on the maintainer's word and are not edited; the lines they would need are in
the addendum for the lead.

## Checks (rule 14)

New tests in `scripts/test_apply_proposals.py` (ADR 1240, F-1196). "Temporary repository": a git repository made by
the test with a small roadmap, a category file and a ledger, where the regenerating commands and the check are
stand-ins given to `run`. Every row is fast except A2.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | `git log --reverse --stat 835f6de59..HEAD`: this file is the first commit, alone | first and alone | rule 1 | as stated | exact | code verification |
| G0 | `git diff --name-only 835f6de59 <head>` | only this ADR, `scripts/apply_proposals.py`, `scripts/test_apply_proposals.py`, `scripts/test_apply_proposals.mutation.patch`, `.github/workflows/roadmap-apply.yml`, `.github/workflows/pr-check.yml`, `docs/process/roadmap-job.md`, `docs/roadmap/proposals/1240-F-1196.json`; so no existing test, golden, hash table or roadmap file | rules 2, 3 and 9 | as stated | exact | unchanged default output |
| A1 | `test_write_applies_and_commits`: in a temporary repository a merge adds a proposal (partial, a gap, one follow-up); `run` with write | the item's status, gap and note as `roadmap_proposals.apply` gives them; the follow-up present; the stand-in page regenerated; the ledger's last line of kind `roadmap` naming the item, the ADR and the new id; exactly one new commit; no tracked file modified | F-1196 acceptance (first sentence) | as stated | exact | code verification |
| A2 | `test_real_repository`: on a `git clone --shared` of this repository at its HEAD, a commit adds a proposal for the first todo item with one follow-up; `run` with write and the real commands | one new commit; the new id is the highest number plus one and stands in the category of its parent; `python scripts/process_report.py --check` exits 0 on that commit (run by the script, and its exit status asserted) | F-1196 acceptance ("process_report.py --check passes on its commit") | about 60 s | n.a. | code verification |
| A3 | `test_dry_run_writes_nothing` (negative control of A1): the same merge, `run` without write | HEAD and `git status --porcelain` unchanged; the output names the item and the new id | the brief (dry run by default) | as stated | exact | code verification |
| N1 | `test_two_merges_get_distinct_numbers`: two merges, each with a proposal of another item naming two follow-ups, whose branches were both cut before either merge; `run` with write after each | four new ids, all distinct, consecutive from the highest number plus one | F-1196 acceptance (third sentence, "shown by a test") | as stated | exact | code verification |
| N2 | in the same test (negative control of N1): each proposal applied by `roadmap_proposals.apply` to the roadmap of the common base | the same first new id for both: the fault of 2026-12-16 that N1 would show | ADR 1144 ("follow-up items numbered alike on parallel branches") | as stated | exact | code verification |
| S1 | `test_stale_proposal_opens_an_issue_and_changes_nothing`: the item is edited on main after the proposal's base; `run` with write, then `issues` with a stand-in for `gh` | the refusal is named stale-item; HEAD, the roadmap's bytes and the ledger's bytes unchanged, no tracked file modified; `gh issue create` called once, its title naming the file | F-1196 acceptance (fourth sentence, "shown by a test") | as stated | exact | code verification |
| S2 | `test_one_stale_of_two`: a range with one stale and one good proposal | the good one applied and committed; the stale item's entry equal to before; one refusal; the ledger detail names it | the design, step 3 | as stated | exact | code verification |
| S3 | `test_issue_not_opened_twice`: the stand-in lists an issue of the same title | `gh issue create` not called | the design | as stated | exact | code verification |
| C1 | `test_category_text`: on the text of this repository's `scripts/roadmap_progress.py`, a new number added for a parent | the lists read back with `ast` equal the old ones but for the new number at the end of the parent's list; a parent in no list raises `no-category` | the brief ("the category lists of scripts/roadmap_progress.py") | as stated | exact | code verification |
| L1 | `test_range_from_the_ledger`: with no `--before`, after a first run that applied something | the second run reads only the proposals merged since; with no ledger line of kind `roadmap`, exit 2 | the design, step 1 | as stated | exact | code verification |
| F1 | `test_failed_check_restores_the_tree`: the stand-in check exits 1 | exit 1; HEAD unchanged; no tracked file modified; one refusal named check-failed | F-1196 acceptance ("process_report.py --check passes on its commit": a commit that would fail is not made) | as stated | exact | code verification |
| D1 | `test_done_rule`: ADR texts written by the test: (a) done, a results table with a "met" cell "missed"; (b) done, a heading "Amendment 1 (...)"; (c) done, a clean results table; (d) partial with a missed row; (e) done, results in prose; (f) done, a row with "\|" in a code span before a "met" cell "no" | (a), (b), (f) refused, exit 1; (c) passes; (d) passes (negative control); (e) passes with a line "not read" | F-1196 acceptance (fifth sentence) | as stated | exact | code verification |
| D2 | replay in the scratch folder: the rule's function over every registration of the window that has a proposal with status done, at the base | 202 read; 35 refused (11 by a missed row, 32 by an amendment, 8 by both); 15 not read | the table "The forms of ADR" above | as stated | exact | code verification |
| W1 | `test_workflow_text`: `roadmap-apply.yml` read as YAML | its only trigger is `workflow_dispatch`; `dry_run` is a boolean with default true; top-level permissions are `contents: read` alone; only the job `apply` has write permissions and its `if` is `${{ !inputs.dry_run }}`; the concurrency group has `cancel-in-progress: false`; the job `dry-run` passes no `--write`; `pr-check.yml`'s job `required check` runs `apply_proposals.py check --base HEAD^1 --head HEAD` | the brief; F-1196 acceptance ("one job at a time", "in the pull request's check") | as stated | exact | code verification |
| P1 | `test_page_states_the_rule`: `docs/process/roadmap-job.md` | holds "no pull request edits a status of `docs/roadmap.json` by hand" | F-1196 acceptance (last sentence) | as stated | exact | code verification |
| E1 | `python -m unittest scripts/test_roadmap_proposals.py scripts/test_pr_check.py scripts/test_push_main.py`, unchanged | OK | rule 7 (the existing tests of the code called) | OK | exact | unchanged default output |
| E2 | `cargo test -p rcfd-cli --release --test docs_site` | passes | rule 7 (`docs/` touched) | passes | exact | code verification |
| Q1 | `python scripts/roadmap_proposals.py check docs/roadmap/proposals/1240-F-1196.json` and `python scripts/process_report.py --check` | pass; the second may fail only on a generated file that is not current | rules 7 and 9 | pass | exact | code verification |

Not shown here, and the reason the outcome expected is partial: the two real merges, the job running on a push to
main and committing there, an issue opened on GitHub, and a hosted run of the changed `pr-check.yml`. The workflow is
not run and no pull request is opened by this work.

## Negative controls and planned mutations (rule 16)

Negative controls: A3, N2, D1 (d) and (c), S3, and the second half of L1.

Mutations, each run on a scratch copy; the first is committed as `scripts/test_apply_proposals.mutation.patch` with
`# expect-fail: python -m unittest scripts/test_apply_proposals.py`:

- M1: `run` applies without the base lookup (`base_items=None`). Expected: S1 and S2 fail.
- M2: the dry run writes (the write branch taken whatever the flag). Expected: A3 fails.
- M3: the done rule does not look for amendment headings. Expected: D1 (b) fails.
- M4: a new id is not added to the category text. Expected: A2 and C1 fail.
- M5: issues are opened without the look for an existing title. Expected: S3 fails.

## Decision rule

Done: every row met, the job has run on two real merges on main whose proposals name follow-ups and given distinct
numbers, and `process_report.py --check` passed on its commits. Partial: every row that can run here is met and the
real merges are missing (the outcome expected), or a row is missed with a diagnosed cause. Todo: A1, N1 or S1 cannot
be met.

## Not covered

- Turning the job on for pushes to main, the job's right to push to a protected main, and any setting of the
  repository: the maintainer's (ADR 1144, question 1).
- A proposal file that is deleted or renamed: only added and changed files are read.
- An override for the done rule (question 1) and a reader of amendments kept in other files.
- A retry when main moves between the job's checkout and its push: the push fails, the run is red, and the next run
  starts from the same ledger line and applies the same proposals.
- The wiki ingest after a merge and the lead's own note entry (`lead-process.md`): they stay the lead's.

## Open questions for the maintainer

1. The done rule refuses every proposal with status done whose ADR has an amendment heading or a missed row: 35 of
   the 202 done proposals of the last 30 days, among them items the lead wrote done under "Status by the registered
   rule" of `lead-process.md` (done after an amendment that followed rule 2). Options: (a) keep the acceptance's rule
   and give the lead an override, one line `<adr>-<item>` in a new file `docs/process/exceptions/done-after-amendment.txt`
   that the lead writes after confirming rule 2; (b) keep the rule with no override, so such an item is proposed
   partial and never done by the job; (c) drop the amendment half of the rule and refuse only missed rows.
   Recommended: (a). It changes the scope of the item and the lead's process, so it is not taken here (rule 6); this
   work builds the rule as the acceptance states it, without an override.
2. When is the trigger `push: branches: [main]` added to `roadmap-apply.yml`? Recommended: after one dry run by hand
   on main shows the summary expected for a real merge, together with the settings of ADR 1144 question 1.

## Addendum 1: results (2026-12-18)

Run on the lead's machine (Windows 11, Python 3.9.13, PyYAML 6.0.3) while the lead's push checks ran. The script tests
need no profile; E2 ran in the release profile with `CARGO_BUILD_JOBS=2` and a target directory in the scratch folder.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | this file first and alone | b8dc6cf60 holds this file alone and is the first commit after 835f6de59 | yes |
| G0 | only the eight files named | the eight files named, nothing else | yes |
| A1 | status, gap, note, follow-up, page, ledger line, one commit, clean tree | as stated (`test_write_applies_and_commits` OK) | yes |
| A2 | one commit by the job; new id highest plus one, in its parent's category; `process_report.py --check` exits 0 on it | as stated (`test_real_repository` OK; about 85 s on the busy machine against the 60 s estimated, no limit) | yes |
| A3 | HEAD and status unchanged, the output names the item and the new id | as stated | yes |
| N1 | four new ids, distinct, consecutive | F-004, F-005, F-006, F-007 | yes |
| N2 | the same first new id for both, applied apart | F-004 and F-004 | yes |
| S1 | stale-item; HEAD, roadmap, ledger unchanged; `gh issue create` once, the title naming the file | as stated | yes |
| S2 | the good one applied and committed, the stale entry equal, one refusal in the ledger detail | as stated | yes |
| S3 | `gh issue create` not called | only `gh issue list` called | yes |
| C1 | the lists equal but for the new number at the end of the parent's; `no-category` raised | as stated | yes |
| L1 | the second run reads only the later proposal; exit 2 with no line and no `--before` | 1 proposal file, 1 applied; exit 2 | yes |
| F1 | exit 1, HEAD unchanged, no file modified, one refusal check-failed | as stated | yes |
| D1 | (a), (b), (f) refused; (c), (d), (e) pass, (e) with "not read" | as stated | yes |
| D2 | 202 read over; 35 refused (11, 32, 8 both); 15 not read | 202; 35 (11, 32, 8); 15 (`replay_d2.py` in the scratch folder, with `apply_proposals.adr_record`) | yes |
| W1 | the workflow's text as registered; the step of `pr-check.yml` | as stated | yes |
| P1 | the page holds the sentence | as stated | yes |
| E1 | OK | 139 tests OK | yes |
| E2 | passes | 2 passed, 0 failed | yes |
| Q1 | pass; the process check may fail only on a generated file that is not current | the proposal check passes; `process_report.py --check`: 1 failure, `docs/adr/index.md` not current (left to the lead, rule 7) | yes |

`python -m unittest scripts/test_apply_proposals.py`: 13 tests OK in 96.5 s.

Mutations, on a clone in the scratch folder:

| Mutation | Expected to fail | Failed |
| --- | --- | --- |
| M1 (committed) | S1, S2 | S1, S2 and S3 (S3 needs a refusal to list) |
| M2 | A3 | A3 |
| M3 | D1 | D1 |
| M4 | A2 and C1 | A2, A1 and N1; C1 did not fail: it tests `add_to_category` alone, and the mutation drops its result in `plan` |
| M5 | S3 | S3 |

Every mutation was caught. The expectation of M4 named the wrong fast test (A1 and N1 assert the category text, C1
does not pass through `plan`).

Deviations, stated plainly:

- The first run of the test file gave 9 errors from one fault of the new script (`roadmap_shards.read_json` takes a
  `pathlib.Path`, and the script gave it a string). The script was corrected (a function `roadmap`), the tests'
  assertions and every limit stayed as written, and the second run is the one in the table.
- The step of `pr-check.yml` is in the same commit as the script, because W1 asserts it.
- `git apply --check` of the 342 tracked mutation patches: 2 do not apply, the two the brief names as known
  (`apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch`,
  `crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch`); neither is of this work.
- No Rust source or test changed, so no formatting or clippy check applies and no hosted gate was started.

Not run, and not shown:

- The workflow `roadmap-apply.yml` was not run, in either mode. Its YAML is checked by W1 only; the shell of its
  `apply` job (the push, the order of push and issues) has never run.
- `gh` was never called: `issues` is shown against a stand-in, and the search string given to `gh issue list` is
  not verified against GitHub.
- No hosted run of the changed `pr-check.yml`; no pull request was opened.
- The two real merges of the acceptance, and the job on a push to main.

Size (actual): partial; 1; 0; 2; 150000

Decision by the registered rule: **partial**. Every row that can run here is met; the real merges are missing.

Decisions taken as recommended options (the standing instruction of 2026-11-11, and the lead's in the brief): ADR
1144 question 2, option (a), the job commits to main by itself; a follow-up starts in its parent's category; the
range starts at the newest ledger line of kind `roadmap`; a refused proposal does not stop the others of its range;
a run that applies nothing writes no ledger line; the done rule passes what it cannot read, with a printed line.

For the lead, beside the roadmap entries: `docs/process/lead-process.md` ("Merging and pushing", and the table of the
one writer of each shared file) and `docs/process/agent-rules.md` (rule 9) still say that the lead writes the roadmap
and applies proposals; they are the lead's on the maintainer's word and were not edited. When the job is turned on
they need: the job as the writer of statuses, notes, gaps and follow-up items from proposal files; the lead's own
entry after it; a refused proposal applied by hand from its issue. `docs/process/README.md` does not link
`roadmap-job.md` yet.

## For the lead: roadmap entries

Status proposed for F-1196: partial.

> ADR 1240, 2026-12-18, partial: scripts/apply_proposals.py applies the proposal files a range of main added or changed, one by one (status, note, gap, follow-ups numbered from the next free number and put in their parent's category), rewrites the generated pages, appends a ledger line of kind roadmap, requires process_report.py --check and commits, refusing a stale proposal with an issue and no change; shown by script tests in temporary repositories and on a clone of the repository; the workflow roadmap-apply.yml starts by hand only and is a dry run by default, and it was not run; the done rule is a step of pr-check.yml and would have refused 35 of the 202 done proposals of the last 30 days.

Gap:

> Missing: the job turned on for pushes to main by the maintainer (trigger, right to push, settings of main), one run of the workflow on GitHub, the two real merges whose follow-ups get distinct numbers, an issue opened by a real refusal, a hosted run of the changed pr-check.yml. Open: an override of the done rule for an item done after an amendment that followed rule 2 (ADR 1240 Q1), when the push trigger is added (Q2).

No follow-up item is proposed: the real merges are a further registration of F-1196 (rule 13). The same entries are
in `docs/roadmap/proposals/1240-F-1196.json`.
