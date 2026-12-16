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
