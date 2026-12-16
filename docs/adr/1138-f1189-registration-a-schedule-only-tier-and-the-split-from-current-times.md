# ADR 1138: F-1189 registration: a schedule-only tier and the split from current times

Status: **REGISTERED 2026-12-16, written before any code of F-1189 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1189-schedule-only-tier.md` ([the brief](briefs/f1189-schedule-only-tier.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1189-schedule-only-tier`,
base c7d19d74a43b07b74169b22603e4937227be3fd4 (main, with the brief), worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1189-schedule-only-tier`, scratch folder
`E:/projects/cfd/w49i-work/f1189-schedule-only-tier-scratch`. It is one of three parts of F-1189 and F-1190; this part is
the schedule-only tier and the split from current times. The scoping record is
[ADR 1137](1137-the-gates-longest-tests-and-its-build-time-scoping-record.md).

Size (agent): partial; 1; 0; 1; 200000

(Expected partial: the clause "fix the cause" of the split cannot be done in the files this part owns, see "The split";
one further registration expected, for that fix; no heavy run on the shared machine; one question for the maintainer;
about 200 000 bytes read, logs of three gate runs included.)

## What was read

AGENTS.md, the rules (version 6) and the brief, whole. ADR 1137 whole, with the maintainer's answers. The entry of F-1189
in `docs/roadmap.json` (by a script). `scripts/gate_test.py`, `scripts/gate_shards_check.py`, `scripts/gate_limits.tsv`
(the model for a list file, ADR 0740), `.github/workflows/gate.yml` whole, the triggers of the other four workflows,
`docs/test-process.md` sections 3 (option 15) and 7, the head of `scripts/test_gate_test.py` and its `Shard` and
`TimeLimit` classes, the readers of `times.tsv` in `scripts/` (by search), the scouts' note
`E:/projects/cfd/w49i-work/gate-time-scoping/1-longest-tests.md` (the lines on the split). GitHub's documentation of the
events that trigger workflows (docs.github.com, "Events that trigger workflows"), fetched in this conversation: section
`workflow_dispatch`, "This event will only trigger a workflow run if the workflow file exists on the default branch";
section `schedule`, "Scheduled workflows will only run on the default branch"; the page's introduction, that the `push`
event runs "workflows that are not merged into the default branch". It is a document of the CI host, not of a CFD vendor,
and gives no algorithm.

The artifacts `gate-windows-latest-*` of the gate runs 49337360703, 49646095945 and 49802544622 (all at c7260ba40, all
four shards of each with a `times.tsv` of 6 852 result rows) were downloaded to the scratch folder. The SHA-256 of the four
`times.tsv` of run 49646095945, shards 1 to 4: b07757e4..., 872c8f3c..., a195c061..., 9b31c3e3....

## Arithmetic done beforehand: why run 49646095945 was unequal

Done before this registration with scratch scripts (`analyse.py`, `quant.py` in the scratch folder), from the recorded
times only:

1. **The record was the latest one.** The job `decide` of 49646095945 logged "test times from run: 49337360703", the run
   just before it on main, at the same commit, complete (four shards, 6 852 rows). The brief's premise, a split "from
   older times", does not hold: `decide` already takes the newest completed run on main that has a `times.tsv`.
2. **The split was the one planned.** Replaying `shard_of` on 49337360703's times puts 6 830 of 6 852 tests in the shard
   they ran in (the 22 others are ties that the manifest path, not in `times.tsv`, orders), with planned loads of
   11 589 s in each shard.
3. **The four virtual machines of one run differ in speed.** In 49646095945 the tests of shard 1 took a median 0.611 of
   their recorded seconds, those of shard 4 a median 1.005 (tests over 5 s; 204 and 206 tests). The same build
   (`cargo test --workspace --release --no-run`, 1 372 binaries) took 23:46 on shard 1's machine and 38:25 on shard 4's,
   a ratio of 1.62 against 1.64 for the tests. In 49337360703 the four builds took 37:46 to 38:41 and the shards' test
   seconds were within 16 % of each other. In 49802544622 (split from 49646095945's times) the builds took 28:25, 34:37,
   22:15, 23:35 and the test steps 54.3, 67.9, 37.9, 39.5 min: the slowest builder ran the longest shard again.
4. **What a split could still correct.** Times recorded on machines of different speed distort the next split. Normalising
   each shard's times by its build time and splitting for equal machines gives a longest shard of 1.049 of the even share
   with the raw record of 49646095945 and 1.004 with that of 49337360703 (against 1.000 with a normalised record). The
   rest, 64.8 min against the 53.0 min of ADR 1137, comes from the machines of the run itself, which no split made before
   the run can know: 53.0 min is the split of 49646095945 by its own times, known only afterwards.

## Design

### The list file

`scripts/gate_schedule_only.tsv`, committed with a comment block, the header line and no row. Lines that are empty or
start with `#` are skipped; the first other line is the header `crate	binary	test	reason	adr	approved` (tab-separated,
the interface fixed by the brief). `binary` is the stem `gate_test.py` writes in `times.tsv` (as in `gate_limits.tsv`),
`crate` the package (`-p`) that builds it, `approved` the maintainer's words and date. A row with fewer than six cells or
an empty `crate`, `binary`, `test` or `approved`, or a test named twice, ends the run with a message naming the line.

### Its reading in `gate_test.py`

- `--schedule-only FILE`: the list. Without the option it is `scripts/gate_schedule_only.tsv` when the selection is the
  default (`--workspace`, no words given) and that path exists from the working folder; otherwise there is no list. So
  the daily and the dispatched gate, which run `python scripts/gate_test.py --limits ... --tsv ...` from the workspace
  root without a selection, read it without a change to `gate.yml`; the test-hooks step (`-p rcfd-project ...`) and the
  end-to-end tests of `scripts/test_gate_test.py` (a temporary crate, another working folder) read none.
- In a gate (no `--scheduled`): every listed test is left out before the shard split, so `gate_shards_check.py`'s sums
  still hold. A line `gate_test: schedule-only FILE: R rows, L tests left out of this run; they run weekly in
  .github/workflows/gate-weekly.yml` goes to stdout (`test.log`, so the gate's summary step, which prints every
  `^gate_test:` line, shows it) and to stderr.
- `--scheduled`: run exactly the listed tests. Without selection words the build is `cargo test -p <crate> ...` for each
  distinct `crate` of the list; with zero rows it prints that the list is empty and exits 0 without building.
- In both modes a row that names no non-ignored test of the run's listing ends the run (exit status 2, through
  `SystemExit`) with a message naming the row, before any test runs.

With the committed list (no row) a gate runs exactly the tests it ran before; the one added output is the summary line.

### The weekly workflow

`.github/workflows/gate-weekly.yml`, name "Weekly schedule-only tests": on `schedule` (cron `0 5 * * 6`, Saturdays 05:00
UTC, after the daily gate of 02:00) and `workflow_dispatch` (input `os`, as the gate's). One job on `windows-latest`:
checkout, the gate's toolchain, Python, then `python scripts/gate_test.py --scheduled --no-doc --limits
scripts/gate_limits.tsv --tsv gate-out/times.tsv --heartbeat 300 > gate-out/test.log`, a summary step like the gate's,
the upload of `gate-out/` as the artifact `gate-weekly-<os>-<sha>` (a name the gate's `decide` pattern `gate-<os>-*` does
not match), and on a failure of the test step the gate's attribution step (`scripts/gate_attribute.py attribute ...
--rerun`, base empty, so the last first-parent commits are the candidates). Failures are reported as a scheduled gate's
are: a red run, the failed tests in the job summary, the logs and the attribution as artifacts. It has no issue job and
no `issues: write`: the gate opens issues only on a dispatch that asks for them, and the brief forbids an issue from this
work's run. A list naming a test it cannot find fails the test step (the exit status above).

### The split

The shard split stays as it is: it deals from the latest completed run's times already (finding 1), and it is the
greedy split whose bound is derived below. The fix of the cause (finding 4: normalise each shard's recorded times by its
machine's speed, for which the build time of the same job is the measure at hand) needs either a line of `gate.yml`'s
test step (the order loader there concatenates the `times.tsv` files and drops which shard each row came from) or a new
line in `times.tsv`, which `gate_shards_check.py`, `gate_attribute.py`, `gate_limit_check.py` and `push_main.py` read.
Neither is a file of this part (the brief: stop at that point and report the lines needed). It is not done here and is
the question for the maintainer in the results.

**The margin, from first principles.** `shard_of` deals the tests longest first, each to the shard with the least load
so far. Let shard M end with the largest load and let j be the last test dealt to it. If j is among the first N tests,
M held nothing before j, and M's load is t_j <= t_1. Otherwise t_j <= t_(N+1), the (N+1)-th longest time, and before j
the load of M was the least of N loads that summed to at most T - t_j (T the sum of all), so at most (T - t_j)/N. Then
load(M) <= (T - t_j)/N + t_j = T/N + (1 - 1/N) t_j <= T/N + (1 - 1/N) t_(N+1). So the planned longest shard is at most
B = max(t_1, T/N + (1 - 1/N) t_(N+1)). For run 49646095945's record, N = 4: T/N = 9 533.7 s, t_1 = 2 656.8 s,
t_5 = 1 262.8 s, B = 10 480.8 s, 1.099 of the even share.

## Checks (rule 14)

All script tests run with `python -m unittest` on this machine (no cargo beyond the existing `TimeLimit` tests of
`test_gate_test.py`, which build a one-file crate). New tests in `scripts/test_gate_schedule_only.py` (ADR 1138, F-1189).

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | `git log --reverse --stat c7d19d74a..HEAD`: this file is the first commit, alone | first and alone | rule 1 | as stated | exact | code verification |
| G0 | `git diff --name-only c7d19d74a HEAD` | only `scripts/gate_schedule_only.tsv`, `scripts/gate_test.py`, `.github/workflows/gate-weekly.yml`, `docs/test-process.md`, `scripts/test_gate_schedule_only.py`, `scripts/test_gate_schedule_only.mutation.patch`, this ADR, `docs/roadmap/proposals/1138-F-1189.json` | the brief's list of owned files | as stated | exact | unchanged default output |
| L1 | `test_the_committed_list_has_its_header_and_no_row` | the file parses, 0 rows | the brief ("committed with its header and no row") | as stated | exact | code verification |
| L2 | `test_a_bad_list_ends_the_run_naming_the_line` | wrong header, short row, empty approved, a test twice: each `SystemExit` naming the line | ADR 1138 (this design) | as stated | exact | code verification |
| A1 | `test_a_gate_leaves_out_the_listed_tests_and_counts_them` | of 5 tests with 2 listed, 3 kept, the 2 listed absent, left-out count 2 | F-1189 acceptance ("not in a dispatched or daily gate") | as stated | exact | code verification |
| A2 | `test_the_summary_line_says_how_many_and_where` | the line holds the row count, the left-out count and `.github/workflows/gate-weekly.yml` | the brief ("a line in the summary ... how many ... where they run") | as stated | exact | code verification |
| A3 | `test_a_row_that_names_no_test_ends_the_run` | gate and scheduled mode: `SystemExit` naming the row; a row naming an ignored test likewise | the brief ("a row that names no existing test is an error"; "fails when the list names a test it cannot find") | as stated | exact | code verification |
| A4 | `test_the_scheduled_run_keeps_exactly_the_listed_tests` and `test_the_scheduled_build_selects_the_crates_of_the_list` | kept = the 2 listed; selection `-p` of each distinct crate in list order; empty list: no selection words and a stop | the brief ("runs exactly the listed tests") | as stated | exact | code verification |
| A5 | `test_an_empty_list_keeps_every_test` and `test_the_default_list_only_for_a_workspace_run_from_the_root` | empty list: kept list equal to the input, 0 left out; default path only with no selection words and the file present | rule 3 (defaults unchanged) | as stated | exact | unchanged default output |
| W1 | `test_the_weekly_workflow` (text of `gate-weekly.yml`) | a weekly `cron` with a day-of-week field, `workflow_dispatch`, `gate_test.py --scheduled`, the upload step, no `issues: write`, no `push:` trigger | the brief; F-1189 acceptance ("at least weekly") | as stated | exact | code verification |
| S1 | `test_the_greedy_split_stays_within_its_bound` | for 200 random records (seed fixed) and N in 2, 3, 4, 6, 8: planned longest <= B (derivation above), every test in one shard | the derivation in "The split" | as stated | exact | code verification |
| P1 | scratch script `plan.py`: the split of `shard_split` (this head's `gate_test.py`) from the times of the latest finished full run, 49802544622 (4 shards, 6 852 rows), for N = 4 | planned longest shard <= B of that record; the ratio to the even share is recorded | the derivation in "The split"; F-1189 acceptance ("within a registered margin of the even share", "shown by the plan computed from recorded times") | <= 1.01 | about 1.09 | code verification |
| E1 | existing script tests, unchanged: `test_gate_test.py`, `test_gate_shards.py`, `test_gate_limits_f849.py`, `test_gate_attribute.py`, `test_gate_hooks_f761.py` | OK with the counts at the base: 9 (2 skipped), 10, 28 (2 skipped), 10 (1 skipped), 8 | the brief (existing script tests unchanged and passing); counts measured at the base in this conversation | as stated | exact | unchanged default output |
| H1 | the hosted run (below): the job of `gate-weekly.yml` on `gate/f1189-schedule-only-tier` | conclusion success; `test.log` shows exactly 2 test processes, both `ok`, the two listed tests; no issue opened in the repository between the push and the end of the run | the brief ("one dispatched run of the weekly workflow with a list of two fast tests"; "opens no issue") | as stated | exact | code verification |
| Q1 | `python scripts/roadmap_proposals.py check --start 1195` and `python scripts/process_report.py --check` | pass; the second may fail only on a generated file that is not current | rules 7 and 9 | pass | exact | code verification |

The defaults' bits: no Rust file, `baseline_hashes`, golden or hash table is touched (G0). `gate.yml` is not changed;
with no row a gate's set of tests is unchanged (A5) and its `test.log` gains one `gate_test:` line.

A full gate run on GitHub is **not needed**: this part changes only scripts, a new workflow and docs; no crate's code or
test changes, so the full gate would run the same tests as main's red gate (base run 49646095945) plus one summary line,
which A2 and H1 check. The brief's paragraph on the agents of this wave sets the script tests and the run of the weekly
workflow as the registered run.

### The hosted run (H1)

GitHub runs `workflow_dispatch` only for a workflow on the default branch, so `gh workflow run` cannot start
`gate-weekly.yml` from a branch. The run is made by a `push` trigger instead: on the final head of this branch, one
further commit that exists only on the gate branch adds `push: branches: [gate/f1189-schedule-only-tier]` to the
workflow and two rows to the list (`rcfd-core`, `table_expr`, `bad_calls_are_rejected_with_a_span` and `rcfd-core`,
`tabular`, `t3_extrapolation`, 0.01 s each in run 49646095945; approved: "brief F-1189 of 2026-12-16: two fast tests on
the gate branch only, not merged"). That commit is pushed once as `gate/f1189-schedule-only-tier`, the push starts the
one run, and the branch is deleted from origin after the run is read. No other workflow fires on a push to that name
(`ci.yml` pushes on `main` only). The local branch never holds that commit, so its workflow has no `push:` trigger (W1).
This is a run on the hosted runners of the same job a dispatch would start; only the event differs.

## Negative controls and mutations (rule 16)

Run on a scratch copy of `scripts/` in the scratch folder, each against `scripts/test_gate_schedule_only.py`:

- M1: the gate mode keeps the listed tests (the filter dropped). Expected caught by A1.
- M2: the check of rows that name no test removed. Expected caught by A3. **Committed** as
  `scripts/test_gate_schedule_only.mutation.patch`, first line `# expect-fail: python -m unittest
  scripts/test_gate_schedule_only.py`.
- M3: the scheduled mode keeps every test. Expected caught by A4.
- M4: the header check of the list removed. Expected caught by L2.
- M5: `shard_of` deals to the most loaded shard. Expected caught by S1.
- M6: the default list applied also with selection words. Expected caught by A5.

Negative control: A3 is itself the negative control of the hosted run's success (a list naming an unknown test must end
the run).

## Decision rule

Done for this part if every check above is met with no amendment, the defaults are as stated (G0, A5) and each mutation
is caught; partial otherwise. The clause "fix the cause" of the split is not done by this part (see "The split"), so the
verdict of this part is partial whatever the checks give. F-1189 itself is done only when its whole acceptance is met;
the table of the 30 longest tests is the other agent's part.

## Not covered

The normalisation of recorded times by machine speed (the question above). The weekly run of real rows: rows are the
maintainer's and the other agent's. The attribution step of the weekly workflow on a failure (H1's tests pass, so it
does not run). The linux runner. Any change to `gate.yml`.

## Amendment 1 (2026-12-16): A3's set-up

Written after the first run of the new tests at 128d393a4 and before any further run. In that run A3
(`test_a_row_that_names_no_test_ends_the_run`) ended in an error of the test's own set-up, not of `gate_test.py`:
`dict(ROWS, **{("mms", "gone"): "rcfd-fv"})` raises `TypeError: keywords must be strings`, before `schedule_filter` is
called. This is recorded as A3's result of the registered run: **not met (set-up defect)**. The corrected test, A3',
builds the same table as `{**ROWS, ("mms", "gone"): "rcfd-fv"}`; its name, its cases and its limit are A3's. A3' is run
once, on the commit after this one. In the same commit `test_the_weekly_workflow` closes its file (`with open`), which
removes a ResourceWarning and changes none of its assertions. The other 11 new tests passed in the first run and are not
counted again. By the decision rule, an amendment leaves this part partial.

## Addendum 1: results (2026-12-16)

Commits after the registration a68c6bd9b: 128d393a4 (code, list, workflow, tests), df70282a0 (amendment 1), 35a874de6
(A3' set-up), e8601b282 (the committed mutation), c0a5370e0 (`docs/test-process.md`), then this addendum with the
proposal file. All checks ran on the code of 128d393a4 (unchanged since in `scripts/gate_test.py`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | first and alone | a68c6bd9b holds this file only, first after c7d19d74a | met |
| G0 | owned files only | `gate_test.py`, `gate_schedule_only.tsv`, `test_gate_schedule_only.py`, its `.mutation.patch`, `gate-weekly.yml`, `docs/test-process.md`, this ADR, the proposal | met |
| L1 | parses, 0 rows | ok | met |
| L2 | four bad lists each end the run naming the line | ok | met |
| A1 | 3 kept, 2 left out | ok | met |
| A2 | count, rows and the weekly workflow in the line | ok | met |
| A3 | `SystemExit` naming the row | error in the test's set-up (`TypeError`), amendment 1 | **not met** |
| A3' | as A3 | ok (one run at 35a874de6) | met |
| A4 | exactly the listed tests; `-p` per crate | ok (both tests) | met |
| A5 | empty list keeps all; default only for a workspace run from the root | ok (both tests) | met |
| W1 | weekly cron, dispatch, `--scheduled`, upload, no issue permission, no push trigger | ok | met |
| S1 | longest <= B for 200 records x 5 N | ok | met |
| P1 | longest planned shard <= B of run 49802544622's record | 8 986.2 s = 1.0000 of the even share (8 986.2 s of process time, about 49.9 min on 3 workers); B = 9 546.5 s = 1.0624 | met |
| E1 | 9 (2 skipped), 10, 28 (2 skipped), 10 (1 skipped), 8, all OK | the same counts, all OK | met |
| H1 | success; 2 test processes, both ok; no issue | run 49847951119 (event push, head 23521bfd2, job "schedule-only tests, windows-latest" success, 16:40:37 to 16:41:39); `test.log`: `bad_calls_are_rejected_with_a_span ... ok`, `t3_extrapolation ... ok`, "2 test processes, 3 binaries"; build `-p rcfd-core` 21 s; attribution skipped; 0 issues created after 16:35:09Z | met |
| Q1 | pass, or only a generated file not current | in the report | see report |

Mutations, each on a scratch copy against `scripts/test_gate_schedule_only.py`: M1 caught by
`test_a_gate_leaves_out_the_listed_tests_and_counts_them`; M2 by `test_a_row_that_names_no_test_ends_the_run` (and as
the committed patch, applied in the worktree: 1 failure of 12); M3 by
`test_the_scheduled_run_keeps_exactly_the_listed_tests`; M4 by `test_a_bad_list_ends_the_run_naming_the_line`; M5 by
`test_the_greedy_split_stays_within_its_bound`; M6 by `test_the_default_list_only_for_a_workspace_run_from_the_root`.
Six of six caught.

Not registered, run once as a smoke test in a one-file crate in the scratch folder: the gate mode left out the listed
test and printed the line, `--scheduled` ran only it, and a row naming an unknown test ended the run before any test.

Deviations. (1) The design said a row naming no test ends the run with exit status 2; `SystemExit` with a message exits
with 1. The run fails either way, which is what the brief and W1 ask. (2) The hosted run was started by a temporary
`push` trigger on the gate branch, not by `gh workflow run`, which GitHub refuses for a workflow not on the default
branch; the registration said so beforehand. (3) The existing `scripts/test_gate_test.py` puts its `GATE_TEST_E2E` skip
on the pure `Shard` class, so the cargo-building `TimeLimit` tests always run and `Shard` never does; not changed (an
existing test).

Not run: `docs_site` (a cargo test; the brief allows only cargo check, fmt, clippy and the work's own tests locally, and
no Rust file was touched, so no fmt or clippy either); a full gate (registered as not needed); the attribution step of
the weekly workflow; the normalisation of the split.

Size (actual): partial; 1; 0; 1; 230000.

Decision: **partial**, by the registered rule: an amendment (A3) and the clause "fix the cause" of the split not done.

## Open questions for the maintainer

1. Normalise the recorded times by each shard's machine speed before the split? It removes the up to 5 % that a record
   from machines of different speed adds to the next split (finding 4), not the up to 1.6x of the run's own machines.
   It needs a line in `gate.yml`'s test step (keep which shard each `times.tsv` came from and the shard's build time) or
   a new line in `times.tsv`, which four scripts read. Options: (a) a follow-up item that scales each shard's times by
   its build time, in `gate.yml` and `gate_test.py` (recommended: small, measured gain, no format change of `times.tsv`);
   (b) a follow-up for run-time balance (more shards than machines, or the long tests started first on each machine)
   instead; (c) leave the split as it is.

## For the lead: roadmap entries

> F-1189: partial.

> ADR 1138, 2026-12-16, partial: scripts/gate_schedule_only.tsv (header, no row) is read by gate_test.py, which leaves listed tests out of the daily and dispatched gate with a summary line and runs exactly them with --scheduled in the new weekly workflow gate-weekly.yml; the split already deals from the latest finished run, and its plan from run 49802544622 is 1.000 of the even share (bound 1.062); the 64.8 min shard of run 49646095945 came from machine speed (builds 23:46 to 38:25), not old times; one amendment (a test's set-up).

> Gap: Missing: the table of the 30 longest tests (the other part of F-1189) and the realised longest shard within a margin of the even share: the four machines of one run differ up to 1.6x in speed, which a split from recorded times cannot know; times recorded on them distort the next split by up to 5 % (ADR 1138 open question 1). This part ended partial by its rule (amendment 1).

> Follow-up (new item): "The gate's shard split from recorded times normalised by each shard's machine speed", deps F-1189; acceptance: Every limit not stated here is registered in the ADR before the run. Each shard's recorded test times are scaled by its job's build time (or another measure of the machine's speed the registration derives) before the next run's split; for the records of runs 49646095945 and 49802544622, the plan for equal machines has its longest shard within 1 % of the even share, against 4.9 % for the raw record of 49646095945; the files gate_test.py, gate.yml and the readers of times.tsv keep their tests passing unchanged.

The same entries are in `docs/roadmap/proposals/1138-F-1189.json`.
