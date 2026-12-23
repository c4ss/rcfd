# ADR 1418: F-1343 registration: a full gate on Linux, weekly and before a release

Status: **REGISTERED 2026-12-23, written before any code of F-1343 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1343-linux-gate.md` ([the brief](briefs/f1343-linux-gate.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1343-linux-gate` on 3dd52149d ("the base", `lead-batch20-1223`), scratch folder `E:/projects/cfd/w49i-work/f1343-scratch`.

Size (agent): done; 0; 0; 0; 250000

Approval, as the lead passed it on: the maintainer's answer of 2026-12-23, items 35 (the skip list of 129 rows in force, read by an option of `scripts/gate_test.py`) and 36 (a full gate on Linux weekly and before each release).

## The acceptance, by clause

- **a.** One option of `gate_test.py` reads the list. A listed test is reported as skipped with its reason, never as passed. A row that names no existing test fails the gate. Without the option nothing changes. The option acts on Linux only and says so.
- **b.** Tests repaired or renamed since the list was made are taken off it. No row is added.
- **c.** A weekly run on `ubuntu-24.04` when no scheduled Windows gate runs, in shards, no job near its time limit; the same gate is a step a release waits for; a red one is reported as a red Windows gate is; the Windows gate keeps its behaviour.
- **d.** Three planted faults, each caught by a unit test.
- **e.** One hosted Linux gate: green, or every failure listed with its cause.
- **f.** The process docs say how to run it, what it costs and how a row leaves the list.

## What is there

- `gate.yml` takes `os=ubuntu-24.04`. Its scheduled run is daily at 02:00 UTC on Windows, `gate-weekly.yml` runs on Saturdays at 05:00 UTC. Unit tests pin its list of jobs, the number of steps and, for Windows, every command.
- Run 51252952823 (ADR 1380) took 100 minutes in four shards, 358 machine minutes, with no time limit reached; 130 tests failed, 129 of them listed.
- A release is a pushed tag `vX.Y.Z`: `release.yml` checks the versions and opens a draft, which the maintainer publishes by hand (`docs/releasing.md`). Nothing in it looks at a gate; step 5 of the procedure asks for a full gate on the commit before the tag.

**The 129 rows against the base, by reading.** Each row names a test that `scripts/adr_test_index.py` finds in the source of its crate, not ignored. None of the 108 test files has changed since 410e47451, the commit of the list, nor any file that one of them includes. The tests that F-1327 and F-1328 changed
(`s_a_solved_rotor_at_rest`, `tetmesh` p1) were never on the list. F-1202, F-1207 and F-1208, on which the 7 rows of part B wait, are not done. So reading takes no row off. The product has changed since (68 source files), and reading cannot show whether a row's test now passes on Linux; check L2 runs them.

## Design

**D1. The option.** `gate_test.py --linux-skip FILE`. The columns are those of the file today (crate, binary, test, reason, adr, approved), all six filled. On Linux, a listed test is taken out after the schedule-only list and before the shard split, so every shard deals from the same list. It is not started. Shard 1 writes `test NAME ... skipped on Linux: REASON` in the log and a row with the
outcome `skipped` in the times file; the test counts neither as passed nor as failed nor as ignored. A line `gate_test: linux-skip FILE: R rows, S tests skipped` gives the count. A row whose crate, binary and test name no test that this run would start ends the run before any test, naming every such row. The crate is part of the
comparison, so a test of the same name elsewhere is not skipped by accident.

On any other system the file is read for its form, the line says that the list acts on Linux only and was not applied, and every test runs.

Beside `--only-file` or `--scheduled` the option is an error: those run exactly the names they are given. That leaves a way to test a row: a selected Linux run of its binary runs the listed test.

**D2. The list stays where it is**, `docs/investigations/f1311-linux-gate/skip-list.tsv`, as approved; its head and the column `approved` are filled in.

**D3. `gate_shards_check.py`** does not count `skipped` rows as results, as it does not count `ignored` ones.

**D4. `gate.yml`.** Three changes. It can be called by another workflow (`workflow_call` with `os` and `shards`). The tests step passes the option when the system is not Windows and the run is not a list of names. The job `decide` looks for the last green gate and for the recorded times of a Linux run among the runs of the new workflow
instead of `gate.yml`'s; for Windows it asks what it asks today. Without the last change a scheduled Linux run would be skipped on nearly every Sunday, because the Windows gate of that morning had tested the same commit.

**D5. `gate-linux.yml`**, new: Sundays 10:00 UTC and by hand; it calls `gate.yml` with `ubuntu-24.04` and 4 shards. The hour: the daily gate of 02:00 can last at most 90 + 340 + 10 minutes by its own limits, so until 09:20; the next begins on Monday. Landing gates started by hand can still fall into it. As a called workflow the gate reports as
the Windows one does: a red run, the failed tests in the job summary, the logs and the attribution as artifacts. The call must grant `issues: write`, because the job `issues` of `gate.yml` asks for it even where it does not run; it opens no issue.

**D6. `release.yml`** gets a job that calls the same gate, and the draft waits for it (`needs`). A tag without a green Linux gate gives no draft. Not taken: a script that looks for an earlier green run of the commit. It saves one gate per release and adds a rule for what counts as green; it can come when releases are frequent.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a | the existing `scripts/test_*.py`, unedited | pass | rule 3 | pass | exact | unchanged default output |
| C2 | a | a listed test on Linux: not started, `skipped` with its reason in the log and the times, in no count of `test result`; an unlisted one runs | as stated | clause a | met | exact | code verification |
| C3 | a, d | planted: a row with a test, a binary or a crate that does not exist, or with an ignored test | the run ends with an error that names it, no test started | clause d | met | exact | code verification |
| C4 | a, d | planted: a listed test on Windows | it runs and its failure fails the run; the line says "Linux only" | clause d | met | exact | code verification |
| C5 | d | planted: an unlisted failing test beside a listed one | exit status not 0, the test in the log as FAILED | clause d | met | exact | code verification |
| C6 | a, b | the committed list: every row names a test of the source, not ignored; every row approved; rows that are not in the list of 129 | 0 faults; 0 | clauses a, b | 0 | exact | code verification |
| C7 | c | shards with a list: `gate_shards_check.py` accepts them, each skipped test is reported once and run by none | as stated | ADR 0653 amendment 3 | met | exact | code verification |
| C8 | c | the workflows as text and rendered: the Windows commands are those of the base; a full Linux run passes the option, a selected one does not; the cron is weekly and outside 02:00 to 09:20; the draft needs the gate | as stated | clause c | met | exact | code verification |
| L1 | c, e | hosted Linux gate, `gate.yml`, `ubuntu-24.04`, 4 shards, on a gate branch | green with S = the rows of the list, or every failure with its cause; `complete` succeeds | clause e | green | exact | code verification |
| L2 | b | hosted selected Linux run of the binaries of the list, without the option | every listed test fails; one that passes is taken off the list | clause b | 129 fail | exact | code verification |
| L3 | c | the longest job of L1 | at most half of its 340 minutes | the rule of `gate_limit_check.py` (a test takes at most half its limit) | 100 min | 1.7 | code verification |
| L4 | c | the call: a workflow with the call of D5, started by a push on the gate branch, gets its shard jobs with the name of the Linux gate | as stated; then cancelled | clause c | met | exact | code verification |
| Q1 | rule 7 | `actionlint` on the changed workflows against the base; `process_report.py --check`; every mutation patch applies | no new finding; 0; all | rule 7 | met | exact | code verification |

L1 and L2 start after 18:00 local time. L4 exists because a scheduled or called workflow cannot be started from a branch before it is on `main`, and a fault in its permissions would show only on the first Sunday. Its trigger is a commit on the gate branch alone.

**Mutations.** V1: rows that name no test are accepted (C3 must fail). V2: the option acts on every system (C4 must fail). V3: a listed test is written as `ok` (C2 must fail). V4: the tests step passes the option in a selected run as well (C8 must fail). V1 is committed as `scripts/test_gate_linux_f1343.mutation.patch`.

**Decision rule.** Done if C1 to C8, L2 to L4 and Q1 hold, the mutations are caught, and L1 is green or every failure has its cause. A failure of L1 is not put on the list; it is reported. Else partial.

**Not covered.** macOS. The ignored tests and the schedule-only tier on Linux. The size of the differences behind the listed hashes. A listed test that starts to pass is noticed only when somebody runs it without the list.
