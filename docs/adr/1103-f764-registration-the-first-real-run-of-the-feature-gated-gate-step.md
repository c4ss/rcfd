# ADR 1103: F-764 registration: the first real run of the feature-gated gate step

Status: **REGISTERED 2026-12-16, written before any code of F-764 and before any run of its checks.** No Rust file, hash
table or golden is changed by this work. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f764-feature-gated-gate-step.md` ([the brief](briefs/f764-feature-gated-gate-step.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f764-feature-gated-gate-step`
from f8e778cf3 (the brief's commit), worktree `E:/projects/cfd/rcfd/.claude/worktrees/f764-feature-gated-gate-step`,
scratch folder `E:/projects/cfd/w49i-work/f764-feature-gated-gate-step-scratch`.

Size (agent): partial; 0; 0; 1; 40000

(Expected partial: the mutation clause needs a push and a dispatch, which wait for the maintainer; no further
registration; no heavy run on this machine (one small rcfd-project test build); one question; about 40 000 bytes read.)

## What F-764 asks

F-764 (deps F-761), acceptance as in `docs/roadmap.json`, read with a script:

> Every limit not stated here is registered in the ADR before the run. In the first daily gate on main after ADR 0681 is
> merged, the steps feature isolation and tests with the test-hooks feature pass with 7 of 7 tests ok, the workspace
> step's results equal those of the previous green gate (same test counts), the uploaded `gate-out/` holds test_hooks.log
> and times_hooks.tsv, and a registered mutation (an edit_lock_f755 test made to fail on a scratch branch, run by the
> maintainer or a dispatched gate) produces an attribution.md row with ADR 0676 in bold.

## What was read before this registration

- AGENTS.md, the rules (version 6), the brief, and [ADR 0681](0681-f761-registration-the-daily-gate-runs-the-feature-gated-edit-lock-controls.md)
  in full (its design D1 to D5, amendment 1, addendum 1). F-761's work is commit cf8ab8349; it reached main in the merge
  edd01a1df (2026-11-17 01:39:45 UTC), the first commit on main's first-parent line that contains cf8ab8349.
- `.github/workflows/gate.yml` at d56933a88 (the commit of the run below): job `gate` named "full gate, windows-latest"
  (unsharded then), steps fmt, clippy, "feature isolation (test-hooks stays out of the workspace build, ADR 0681)",
  "tests (scripts/gate_test.py)" (id `tests`), "tests with the test-hooks feature (scripts/gate_test.py, ADR 0681)" (id
  `hooks`), summary, upload logs (artifact `gate-windows-latest-<sha>`, path `gate-out/`), failure attribution (if
  `failure() && (steps.tests.outcome == 'failure' || steps.hooks.outcome == 'failure')`), upload attribution (artifact
  `gate-attribution-windows-latest-<sha>`). The isolation step prints `no test-hooks in cargo tree --workspace -e features`
  when it passes. The diff of gate.yml from d56933a88 to f8e778cf3 adds the shards (ADR 0653 amendments 3 and 4); the
  hooks step then runs in shard 1 only.
- `scripts/gate_test.py` at d56933a88: test.log keeps libtest's lines; one `test result: <s>. P passed; F failed; I
  ignored` line per binary; `--tsv` writes binary, test, outcome, seconds, peak working set.
- The list of runs of the workflow `Full gate` (`gh run list --workflow gate.yml`): numbers, events, conclusions and SHAs
  only. **The first daily gate on main after the merge is run #24, id 44060003415** (event `schedule`, 2026-11-17 09:55
  UTC, head d56933a88, which contains edd01a1df; its overall conclusion is `failure`, seen in the list). Runs #23 and
  earlier are at commits without the merge. Nothing else of run #24 (jobs, steps, logs, artifacts) was read before this
  registration.
- The previous green gate, by the rule the gate's own `decide` job uses (the newest run on main with conclusion success
  whose job "full gate, windows-latest" succeeded), created before run #24: **run #17, id 42083180301** (eef6c0947,
  2026-11-05, `workflow_dispatch`; its Windows job succeeded, read from its job list only). Its gate.yml already ran
  `scripts/gate_test.py --tsv gate-out/times.tsv > gate-out/test.log`, so the two test.logs have the same form. Between
  eef6c0947 and d56933a88 lie 3393 commits, so the test counts of the two runs are not expected to be equal.
- The step outcomes of the newest run, #65 (id 49646095945, c7260ba40, four shards): fmt, clippy and feature isolation
  succeed, the tests step fails in shards 1, 3 and 4, the hooks step succeeds in shard 1 and the attribution runs. So a
  gate dispatched now reaches the hooks step; a mutation of edit_lock_f755 must keep fmt and clippy clean (an
  `assert!(false)` would be stopped by clippy's `assertions_on_constants` before any test).
- `crates/rcfd-project/tests/edit_lock_f755.rs`, test `d5_a_lock_already_gone_is_not_a_failure` (ends with
  `assert_eq!(locks, 0);`); `scripts/push_main.py` (`verify_patch`: a `*.mutation.patch` with first line
  `# expect-fail: <command>` is applied, the command must fail, the patch is removed); the sample
  `crates/rcfd-project/tests/edit_lock_f855.mutation.patch`; `scripts/process_report.py` (the checks of a registration).

No algorithm is involved; the sources are the repository's own files and the GitHub runs, no vendor document.

## Design

Nothing in the gate is changed. The work reads run #24 and run #17 with `gh` (read-only), into the scratch folder, and
commits one mutation patch: `crates/rcfd-project/tests/edit_lock_f755.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-project --features test-hooks --test edit_lock_f755`, whose diff changes the
last line of `d5_a_lock_already_gone_is_not_a_failure` from `assert_eq!(locks, 0);` to `assert_eq!(locks, 1);` (fmt and
clippy clean; d5 then fails on every platform, the other six tests unchanged). The same patch is the mutation the
acceptance asks for, run by a dispatched gate on a scratch branch, by the commands below, which wait for the maintainer.

Counting rule for test counts (fixed now): P, F, I are the sums of the fields of every line of test.log that starts with
`test result` (the summary step's awk: `$4`, `$6`, `$8`).

### The dispatch (not made by this agent; the lead runs it when the maintainer allows)

From this branch's head (H below, the commit that adds the patch and the results):

```
git switch -c f764-mutation H
git apply crates/rcfd-project/tests/edit_lock_f755.mutation.patch
git commit -am "F-764 mutation (ADR 1103): edit_lock_f755 d5 made to fail; scratch branch, never merged"
git push origin f764-mutation
gh workflow run gate.yml --ref f764-mutation -f os=windows-latest -f shards=4
gh run list --workflow gate.yml --branch f764-mutation --limit 1
```

What is read when it has ended (run id R, the scratch branch's head M): `gh run view R --json jobs` (step outcomes of
"full gate, windows-latest, shard 1/4", the shard that runs the hooks step), and
`gh run download R -n gate-attribution-windows-latest-M-shard-1 -D <scratch>/mut` (M the full SHA),
then `attribution.md` and `attribution.json`. Afterwards `git push origin --delete f764-mutation`.

## Checks (rule 14)

The deciding run of A1 to A5 is run #24 (id 44060003415), job "full gate, windows-latest", as the acceptance names the
first daily gate after the merge; no later run stands in for it. A step that did not run there misses its clause.

| id | check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|---|
| A1 | step "feature isolation ..." of run #24: `gh run view 44060003415 --json jobs` and its log (`gh run view --log --job`) | conclusion `success`; its log holds `no test-hooks in cargo tree --workspace -e features` and no `test-hooks` match line | acceptance of F-764 ("feature isolation ... pass") | met (ADR 0681 C4': 0 lines locally) | 1 | code verification |
| A2 | step "tests with the test-hooks feature ..." of run #24, and its files in the artifact `gate-windows-latest-<d56933a88 full sha>` | conclusion `success`; test_hooks.log sums P = 7, F = 0, I = 0; times_hooks.tsv has exactly 7 rows, all binary `edit_lock_f755`, outcome ok | acceptance of F-764 ("7 of 7 tests ok") | met (ADR 0681 C3: 7 of 7 locally) | 1 | code verification |
| A3 | workspace step's counts: P, F, I of `gate-out/test.log` of run #24 against those of run #17 (id 42083180301) | P, F and I equal | acceptance of F-764 ("same test counts") | missed (3393 commits between the two; tests were added) | 1 | unchanged default output |
| A4 | files of the artifact `gate-windows-latest-<d56933a88 full sha>` of run #24, downloaded | `test_hooks.log` and `times_hooks.tsv` present, each non-empty | acceptance of F-764 ("gate-out/ holds ...") | met | 1 | code verification |
| A5 | the dispatched mutation run R (section "The dispatch"): `attribution.md` of `gate-attribution-windows-latest-M-shard-1` | at least one row naming `d5_a_lock_already_gone_is_not_a_failure` whose ADR cell holds `**0676**`; in `attribution.json` that record has `primary_adr` "0676" | acceptance of F-764 ("a row with ADR 0676 in bold") | met, when run | 1 | code verification |
| L1 | local control, unmutated: on a scratch copy (`git archive` of the commit that adds the patch) `cargo test --release -p rcfd-project --features test-hooks --test edit_lock_f755`, own target folder, CARGO_BUILD_JOBS=2 | exit 0; 7 passed, 0 failed | acceptance of F-764 ("7 of 7"), ADR 0681 C3 | met | 1 | code verification |
| L2 | mutation M1 locally: the same command with the patch applied (`git apply`) to the scratch copy | exit non-zero; exactly 1 failed, `d5_a_lock_already_gone_is_not_a_failure`; 6 passed | acceptance of F-764 ("an edit_lock_f755 test made to fail") | met | 1 | code verification |
| N1 | negative control of A5: `attribution.md` of run #65 (id 49646095945), artifact `gate-attribution-windows-latest-c7260ba40857bd60d4c9efaee331f4a3ce207dfe-shard-1`, a run with the unmutated test and a passing hooks step | 0 rows naming `edit_lock_f755` | acceptance of F-764 (the row must come from the mutation) | met | 1 | code verification |
| B1 | the defaults: `git diff --name-only f8e778cf3 H` | only this ADR, `docs/roadmap/proposals/1103-F-764.json` and `crates/rcfd-project/tests/edit_lock_f755.mutation.patch`; no Rust file, `baseline_hashes.rs`, hash table or golden | rule 3 | met | 1 | unchanged default output |

Diagnosis, not deciding (no limit): for A3, the per-binary differences of the two test.logs (binary from each `Running`
line, P/F/I from the following `test result` line), to say where any difference comes from; for A1 to A2 and A4, if a
step of run #24 did not run or failed, its log lines that say why.

Rule 7 checks for the files touched: `cargo test -p rcfd-cli --release --test docs_site` (docs/ touched),
`python scripts/roadmap_proposals.py check --start 1184`, `python scripts/process_report.py --check`. No Rust file is
touched, so no fmt, clippy, `--lib` or `baseline_hashes` run; L1 and L2 cover the patch.

## Negative controls and planned mutations (rule 16)

- M1 = the committed patch: caught locally by L2 (the test `d5_a_lock_already_gone_is_not_a_failure`) and in CI by A5.
- N1 is the control of A5; L1 is the control of L2.
- The patch is the one committed mutation; the lead's push script applies it and requires its `expect-fail` command to fail.

## Decision rule

Done for F-764 if A1 to A5 hold in their registered checks with no amendment, and B1 holds (defaults bit-identical);
partial otherwise. A clause whose run was not made is not met: until the dispatch of A5 has run and been read, the
decision is partial.

## What is not covered

- The bisect over the gated binary (the dispatch keeps `bisect` false) and the issues job.
- The sharded gate's own hooks step is read only through run #65 (N1) and the dispatch (A5); A1 to A4 read the unsharded
  run #24.
- Whether the A3 counts differ only through tests added between the two commits is a diagnosis, not a check.

## Open question for the maintainer

Q1. A5 needs a branch pushed to GitHub and a gate dispatched on it (about five hours of Windows runner time with four
shards). Options: (a) the lead runs the commands of section "The dispatch" with the maintainer's word, and continues this
agent with the run's id; (b) leave A5 unrun and F-764 partial. Recommendation: (a). This is not taken on the standing
instruction: it needs a push and a dispatch, which only the lead may do.

## Addendum 1: results (2026-12-16)

Each check was run once, after the registration commit 0ec2d9e0a and the patch commit 23d9b3677, with no amendment. The
downloads and logs are in the scratch folder (`run24/`, `run24_job.log`, `run17/`, `run65a1/`, `L1.log`, `L2.log`).

| id | limit | measured | met |
|---|---|---|---|
| A1 | step success; log has `no test-hooks in cargo tree --workspace -e features`, no match line | run #24, job 133959194480, step 7 "feature isolation ..." `success`; its only output line (09:59:26.95 UTC) is `no test-hooks in cargo tree --workspace -e features`; no grep match line | yes |
| A2 | step success; test_hooks.log P = 7, F = 0, I = 0; times_hooks.tsv 7 rows, all `edit_lock_f755`, ok | step 9 `success` (it ran after the failed step 8, as ADR 0681 D1 meant); P = 7, F = 0, I = 0; times_hooks.tsv: a header and 7 rows, all `edit_lock_f755`, all `ok` (0.02 s to 22.21 s); gate_test wall 23.2 s | yes |
| A3 | P, F, I of run #24's test.log equal to run #17's | run #24: test.log is empty (0 bytes), P = F = I = 0 and no times.tsv; run #17: P = 2829, F = 0, I = 800 over 564 `test result` lines | **no** |
| A4 | test_hooks.log and times_hooks.tsv present, non-empty | artifact `gate-windows-latest-d56933a88f602a4402892432704145ae5c3cbc03` holds progress.log (525455 bytes), test.log (0), test_hooks.log (846), times_hooks.tsv (613) | yes |
| A5 | row naming d5 with `**0676**`; `primary_adr` "0676" | not run: the dispatch waits for the maintainer (Q1) | **not run** |
| L1 | exit 0; 7 passed | exit 0; 7 passed, 0 failed (23.26 s) | yes |
| L2 | exit non-zero; 1 failed, d5; 6 passed | exit 101; 6 passed, 1 failed: `d5_a_lock_already_gone_is_not_a_failure` | yes |
| N1 | 0 rows naming `edit_lock_f755` | 0 (the table has 1 data row, `rcfd-fem/sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`, ADR cell `**0799**, 0556, ...`, so the bold primary ADR is rendered in CI) | yes |
| B1 | only the three owned files | see below the table: this ADR, the proposal file, the patch | yes |

B1, `git diff --name-only f8e778cf3 HEAD` at the commit of this addendum: the three files named in B1 and no other.

Diagnosis of A3 (not deciding). The workspace step of run #24 ran out of its 290 minutes ("The action 'tests
(scripts/gate_test.py)' has timed out after 290 minutes", 14:49:34 UTC), at 5051 of 6181 tests, 3 failed (the last
heartbeat). `gate_test.py` writes test.log at its end, so the killed step left it empty, and the step's results cannot be
compared. Even complete they would not have matched: run #24 had 6181 tests to run and 1731 ignored in 1232 binaries
(progress.log), run #17 had 2829 passed and 800 ignored in 564 binaries; the 3393 commits between them added tests. The
per-binary comparison registered as diagnosis cannot be made from an empty test.log. The timeout of the one-job gate is
what ADR 0653 amendments 3 and 4 (shards, from 2026-11-18) answer; it is not caused by the hooks step, which starts after
the workspace step. A3 is fixed to run #24 by the acceptance, so no later run can meet it.

Mutations: M1 caught locally by `d5_a_lock_already_gone_is_not_a_failure` (L2); in CI not run (A5). N1 met.

Other checks (rule 7): `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check
--start 1184` and `python scripts/process_report.py --check`, run on this tree, their output in the agent's report. No
Rust file touched: no fmt, clippy, `--lib` or `baseline_hashes` run.

Actual size: partial; 0; 0; 2; 60000.

Decision by the registered rule: **partial**. A3 is missed (the workspace step timed out; diagnosed above) and A5 was not
run; A1, A2, A4, L1, L2, N1 and B1 are met.

## Open questions for the maintainer

Q1 (as registered). The dispatch of A5. Options: (a) the lead runs the commands of section "The dispatch" with the
maintainer's word and continues this agent with the run's id; (b) leave A5 unrun. Recommendation: (a).

Q2. A3 cannot be met by any run: the acceptance fixes it to run #24, whose workspace step timed out. Options: (a) F-764
stays partial with A3 recorded as a miss, and closes there once A5 has passed (no follow-up); (b) a follow-up item whose
acceptance compares the workspace test counts of two sharded green gates at one commit, with and without the hooks step;
(c) the maintainer rules the clause met by other evidence (A1, and ADR 0681's C6). Recommendation: (a); the hooks step
runs after the workspace step and in its own cargo invocation, which A1 and ADR 0681 C6 cover, and (b) costs two full
gates for little.

## For the lead: roadmap entries

> Proposed status of F-764: partial.

> ADR 1103, 2026-12-16, partial: the first daily gate after ADR 0681 (run #24, d56933a8, 2026-11-17) ran feature isolation (success, no test-hooks) and the test-hooks step (success, 7 of 7 ok, test_hooks.log and times_hooks.tsv uploaded); its workspace step timed out at 290 min with an empty test.log, so its counts do not equal those of the previous green gate (#17: 2829 passed, 800 ignored), and the dispatched mutation of d5 (patch committed, caught locally) waits for the maintainer.

> Gap: Missing: the dispatched gate with the edit_lock_f755 d5 mutation (ADR 1103, section "The dispatch") and its attribution.md row with **0676**; and the clause "workspace results equal those of the previous green gate", missed for good: run #24's workspace step timed out after 290 min with an empty test.log (Q2 of ADR 1103).

## Addendum 2: A5, the dispatched mutation (2026-12-16)

The lead ran the commands of section "The dispatch" with the maintainer's word (Q1, option (a)): scratch branch
`f764-mutation`, mutation commit e50908f6f2c157404a7e4970e238b854e3e96cd0, whose parent is 2e7e2bc05 (this branch's
head at addendum 1) and whose diff is the committed patch alone (`edit_lock_f755.rs`, 1 line); run 49801489059
(`workflow_dispatch`, four Windows shards, conclusion failure, job `complete` success). The lead deleted the branch
afterwards. Read once with `gh run view --json jobs` and `gh run download` (scratch `mut/`, `mut_logs/`, `mut_a2` to
`mut_a4`).

Step results per shard: fmt, clippy and feature isolation succeeded in all four. Shard 1/4: the workspace step succeeded,
the test-hooks step **failed** (test_hooks.log: 6 passed, 1 failed, `d5_a_lock_already_gone_is_not_a_failure`;
times_hooks.tsv 6 ok and 1 FAILED), the attribution ran. This is the registered outcome of the mutation. Shards 2/4, 3/4
and 4/4: the workspace step failed and the hooks step was skipped (it runs in shard 1 only); their attributions name
`rcfd-fem/sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` (shard 2, also failing in run #65 on main),
`rcfd-api/feature_registry_f1112::z3c_solid_files_accepted_and_no_violation` and
`rcfd-api/feature_registry_f1113::z3c_solid_files_accepted_and_no_violation` (shard 3), and
`rcfd-workspace/rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (shard 4). None of these is an
`edit_lock_f755` test, and none is touched by the mutation; they are failures of the base, not of this work.

| id | limit | measured | met |
|---|---|---|---|
| A5 | in `attribution.md` of `gate-attribution-windows-latest-e50908f6f2c157404a7e4970e238b854e3e96cd0-shard-1` a row naming `d5_a_lock_already_gone_is_not_a_failure` whose ADR cell holds `**0676**`; in `attribution.json` that record has `primary_adr` "0676" | the one row `rcfd-project/edit_lock_f755::d5_a_lock_already_gone_is_not_a_failure`, FAILED, re-run FAILED, ADR cell `**0676**, 0135, 0669, 0681, 0751, 0758, 1103`; `attribution.json`: 1 failure, binary `edit_lock_f755`, `primary_adr` "0676", flaky false, re-run FAILED | yes |

Mutations: M1 caught in CI by `d5_a_lock_already_gone_is_not_a_failure` in the test-hooks step of shard 1 (A5), as
locally (L2).

Decision by the registered rule, with every check now run: A1, A2, A4, A5, L1, L2, N1 and B1 met, A3 missed (addendum 1:
run #24's workspace step timed out at 290 minutes with an empty test.log). No amendment was made. **Partial.** Q1 is
answered by the dispatch; Q2 of addendum 1 stays open.

Actual size: partial; 0; 0; 2; 65000.

## For the lead: roadmap entries (replace those of addendum 1)

> Proposed status of F-764: partial.

> ADR 1103, 2026-12-16, partial: the first daily gate after ADR 0681 (run #24, d56933a8) ran feature isolation (no test-hooks) and the test-hooks step (7 of 7 ok, test_hooks.log and times_hooks.tsv uploaded), and the dispatched mutation of d5 (run 49801489059) failed only the test-hooks step of shard 1 with an attribution.md row **0676**; missed: run #24's workspace step timed out at 290 min with an empty test.log, so its counts cannot equal those of the previous green gate (#17).

> Gap: Missing only the clause "the workspace step's results equal those of the previous green gate": run #24, the run the acceptance names, timed out in its workspace step after 290 min with an empty test.log, so the clause cannot be met by any run (Q2 of ADR 1103: recommended to leave F-764 partial with no follow-up).
