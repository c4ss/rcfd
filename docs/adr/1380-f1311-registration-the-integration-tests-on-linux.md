# ADR 1380: F-1311 registration: the integration tests on Linux

Status: **REGISTERED 2026-12-23, written before the run of F-1311 and before any of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1311-linux-integration-tests.md` ([the brief](briefs/f1311-linux-integration-tests.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1311-linux-integration-tests`, base 410e47451, scratch folder `E:/projects/cfd/w49i-work/f1311-linux-integration-tests-scratch`.

Size (agent): done; 0; 0; 1; 250000

## The acceptance, by clause

(a) Every integration test binary of the full gate has been run on ubuntu-24.04 at one commit. (b) Every failure is listed with its cause in one of four classes: recorded bits that hold on Windows only, a real defect of the product on Linux, a
defect of the test, a time limit. (c) Each real defect becomes a proposed item with a reproduction. (d) A repeatable way to run it (inputs, duration, machine minutes) is in the process docs, with a recommendation whether and how often. (e) No recorded
value, limit or existing test is edited. Added by the lead: (f) whether the six results beyond tolerance and the one "other" of F-1191 are real defects open today; (g) the skip list at this commit, row by row with its reason, not in force, with the cost and
the use of a Linux gate that has it.

## What exists

Read: ADRs 1141 and 1143, the results of ADR 1142, `scripts/f1191_linux_classes.py`, `gate.yml`, `gate_test.py` (its head), `gate_limits.tsv`, `gate_schedule_only.tsv`, section 7 of `docs/test-process.md`, and the items F-325, F-857, F-1191, F-1202, F-1207, F-1208.

- F-1191 ran the full gate on Linux on 2026-12-16 (run 49811006578, commit 0c0f3f895, four shards): 6841 tests, 1372 binaries, 122 failed. Its script classes them from the logs: 104 hash, 10 output bytes, 1 regenerated file, 6 beyond tolerance, 1 other. The
  script was run again on the saved logs before this text was written and gave the same counts.
- The maintainer said yes to a list of tests that a Linux gate does not run (ADR 1141). ADR 1143 proposes 115 rows; none is approved.
- F-325 and F-857 want Linux values beside Windows ones (ADR 0137) and are not started.

**Clause (f), from what is recorded.** None of the seven is a defect that only a Linux user has.

| Test | What is recorded | Reading |
|---|---|---|
| `naca0012_17_degrees_steady_f884` FT-G, FT-T | ADR 1142: the lift moves further on Windows under one last bit of the initial velocity than between the systems; no arm is steady at 2400 iterations | defect of the test: it records one sample of a run that does not converge, on either system. F-1202 |
| `f885_kept_gradient_lag` SR | ADR 1142: the same, 3.8e-4 on Windows against 2.5e-4 between the systems | defect of the test. F-1202 |
| `f726_cgrid_staggered` NC1 | ADR 1143: refused on both systems; the line named in the message flips under one last bit on both | defect of the test. F-1207 |
| `si_eas_local_update_f844` RB0, `si_eas_hg7` NCB | ADR 1143: a solve expected to fail converges on Linux; it flips under one last bit on both | defect of the test. F-1207 |
| `f735_gp_zero_mean` Z5 | compares four digests with recorded ones | recorded bits |

What stays true for a user on every system: the steady run at 17 degrees does not converge (ADR 0770), and the backtracking solve of that block may fail or not. The run below shows whether the seven still fail, and with the same values.

## The run

`gh workflow run gate.yml -f os=ubuntu-24.04 -f shards=4` on a gate branch at commit 410e47451, the commit that gate 51231422858 tests on Windows, so the two runs can be compared test by test. Every other input keeps its default. It starts when gates
51219077974, 51220926131 and 51231422858 and the selected run 51231426525 are finished. It is made once. If a shard is lost to its machine, only that job is run again, and the addendum says so. The gate itself runs each failed test a second time.

## How a failure gets its class

In this order. The first step uses the script of F-1191; every failure that is not among the 122, or whose class has changed, is then read by hand: its message, its assertion and what the test does.

1. **A time limit:** outcome TIMEOUT.
2. **A defect of the test:** the product does what it is meant to do, and the test fails because of something it assumes: a record shown to flip under a last bit on both systems, a path separator or line ending in a text, a tool or file the test expects of the
   machine. The evidence is named.
3. **Recorded bits:** the failing assertion compares a hash, digest, output bytes or a regenerated file with a record made on Windows, and the second run fails in the same way.
4. **A real defect:** everything else, such as a panic or a refusal in the product, a result beyond a physical tolerance, or a test that fails now and then without a cause shown. A failure whose cause is not clear is counted here, not in 3.

A hash says that bits differ and not by how much. So class 3 does not prove that the difference is small; the addendum says for how many rows its size is known.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | a | the shards together ran every test once (job `complete`) | success | ADR 0653, amendment 3 | success | 1 | code verification |
| R2 | a | integration test targets of `cargo metadata` without a `Running` line in the logs | 0 | acceptance | 0 | 1 | code verification |
| R3 | a | tests with a result in only one of the two gates of this commit | each named, with the reason | acceptance | under 60 | 1 | code verification |
| R4 | b | failed and timed-out tests without exactly one class | 0 | acceptance | 0 | 1 | code verification |
| R5 | b | failures against the 122: new, gone, changed class | each named | acceptance | about 20 new | 1 | code verification |
| R6 | c | real defects without a proposed item and a reproduction | 0 | acceptance | 0 | 1 | code verification |
| R7 | g | failures left when the list is taken away; rows of the list that name no failed test | the first set is named, the second is empty | acceptance | about 6 left; 0 | 1 | code verification |
| R8 | e | files changed outside `docs/` | 0 | rule 3 | 0 | 1 | unchanged default output |

Measured without a limit: the duration of the run, the machine minutes of its jobs, and the minutes the listed tests take.

Negative controls: for R7, the same comparison with one row taken out of the list must leave exactly that test over; for R2, with one binary's lines taken out of a copy of the logs it must name that binary. No code is added, so there is no mutation patch
(rule 16 has no test to name).

## Decision rule

Done when R1, R2, R4, R6, R7 and R8 are met, R3 and R5 are listed in full, and the process docs hold the procedure and the recommendation. Partial when a clause is missed or a shard gives no result.

## Not covered

- The ignored tests, and the four tests that only the weekly run makes; the Windows gate leaves them out too.
- macOS, and other Linux systems than the hosted `ubuntu-24.04`.
- How large the difference behind a hash is, where the test does not print it.
- What a failing test would have checked after its first failed assertion.
