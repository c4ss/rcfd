---
type: source
tags: [adr-thread, ci, gate, flaky-tests, tests, mcp]
sources: [adr-thread-daily-gate-and-edit-lock]
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: tests that fail at random, and red gates of December 2026 (F-736, F-764, F-968, F-1021, F-1143, F-1243)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (first hosted runs of the gate, diagnoses of red and random tests, tests that pin a list).
**How read:** all ten ADRs in full, with their amendments and addenda, and the roadmap records of the six items. The run logs and scratch folders that the ADRs cite were not opened. Statements about today's tree were checked at d9f1af34a.

This thread continues [[adr-thread-daily-gate-and-edit-lock]], which built the daily gate and its failure attribution. Here the gate runs on GitHub for the first time, stays red for more than two weeks, and shows which tests cannot be trusted. Most of the failures read here were faults of a test or its set-up: a shared folder, a sample taken too rarely, a clean-up that killed a stranger's process, a list typed by hand. None of the tests that ADR 1113 repaired showed a wrong numerical result.

## Current state

- **Daily gate on GitHub (F-736, partial).** The first scheduled run used the last green commit and formatted all 24 packages (ADR 1102). A dispatched run on a probe branch named the broken test, its ADR and five candidate commits, and the bisect found the right commit in 2 probes. Not yet seen: a scheduled run that is skipped because nothing was pushed since a green gate, and a dispatch with exactly one failing test that opens one issue.
- **Feature-gated edit-lock step (F-764, partial).** The step ran with 7 of 7 tests ok in the first real run, and a mutation was reported with ADR 0676 in bold (ADR 1103). One clause is missed for good: the workspace step of that same run timed out, so its test counts cannot be compared.
- **The red gate of 30 November to 16 December (no roadmap item).** Four tests failed every time and one failed on and off. ADR 1113 repaired all five on Windows, on the maintainer's word of 2026-12-16 for the test edits. On Linux the lint step passes again; the failed tests there remain and are listed as findings.
- **Three tests that failed at random (no roadmap item).** ADR 1234 found a cause for each and removed it: a check that sampled the process list too rarely, a test clean-up that killed another test's solver, and a project folder shared by parallel tests.
- **d1b and t3 (F-1243, partial).** Both failures are reproduced with their recorded messages and gone after the fix (ADR 1248). The item stays partial because the hosted job `scripts` first failed at another step. The lead later repeated it with success and let the miss stand.
- **A test that never ended (F-968, done).** A-N of `adopt_f288` could adopt a paused decoy run and wait for it for ever. It now cancels the decoys after 120 s without a new run and fails at its assertion (ADR 1069).
- **Tests that pin the MCP tool list (F-1021 and F-1143, both done).** A test compares the counts in `docs/mcp-tools.md` with the golden file (ADR 0934). Four older tests read the list, the access class and the counts from the golden file (ADR 0998, ADR 1004). A new tool needs a golden entry and new counts on the page, and no edit of these four tests.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0934](../../docs/adr/0934-f1021-registration-mcp-tool-counts-and-the-hdf5-claim-of-f118.md) | 2026-11-30 | registration | F-1021 | Do the tool counts of `docs/mcp-tools.md` stay equal to the golden file? | done: the page said 38 and 59, now 39 and 60, and a test compares it with the golden file; 7 of 7 mutations caught |  |
| [0998](../../docs/adr/0998-f1143-registration-tool-list-tests-read-the-golden.md) | 2026-12-05 | registration | F-1143 | Can the four tests that pin the tool list read it from the golden file? | partial, only because amendment 1 corrected a check command; 6 of 6 mutations caught, a new tool with only a golden entry passes all four | [1004](../../docs/adr/1004-f1143-registration-adr-0998-checks-run-again-unamended.md) |
| [1004](../../docs/adr/1004-f1143-registration-adr-0998-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1143 | The checks of 0998 again, unamended, on main | done: 26 passed, 0 failed; 6 of 6 mutations caught |  |
| [1038](../../docs/adr/1038-f968-registration-adopt-f288-a-n-ends-when-it-adopts-a-paused-decoy.md) | 2026-12-05 | registration | F-968 | Why does A-N of `adopt_f288` never end under some mutations? | partial: cause named, nothing changed; it needs an edit of an existing test | [1069](../../docs/adr/1069-f968-registration-adr-1038-on-the-current-base.md) |
| [1069](../../docs/adr/1069-f968-registration-adr-1038-on-the-current-base.md) | 2026-12-05 | registration | F-968 | The edit of A-N, on the current base | done: 20 of 20 pass; three key mutations now fail at the assertion after about 122 s |  |
| [1102](../../docs/adr/1102-f736-registration-first-github-runs-of-the-daily-gate.md) | 2026-12-16 | registration | F-736 | Does the daily gate of ADR 0653 work on GitHub? | partial: last green commit, fmt, attribution and bisect seen to work; no skipped run yet, and two issues opened where one was expected |  |
| [1103](../../docs/adr/1103-f764-registration-the-first-real-run-of-the-feature-gated-gate-step.md) | 2026-12-16 | registration | F-764 | Does the feature-gated step work in the first real run? | partial: 7 of 7 tests ok and the mutation attributed to ADR 0676; the workspace step of that run timed out at 290 min |  |
| [1113](../../docs/adr/1113-gate-red-registration-four-test-fixes.md) | 2026-12-16 | registration | none | Which tests keep the gate on main red since 2026-11-30? | done: five tests, none a wrong numerical result; the Windows gate is green with the fixes, Linux still has 122 failed tests |  |
| [1234](../../docs/adr/1234-flaky-tests-registration-three-tests-that-fail-at-random.md) | 2026-12-17 | registration | none | Why do three tests fail at random? | done: a cause found and removed for each; the hosted failure of the second is not proven to be that cause |  |
| [1248](../../docs/adr/1248-f1243-registration-intermittent-d1b-and-t3.md) | 2026-12-20 | registration | F-1243 | Why do d1b and t3 fail now and then? | partial: both reproduced and removed, 0 of 1000 each; the hosted job `scripts` missed its row |  |

## What failed, why, and what changed

### First hosted runs of the gate

- **Red from 30 November.** ADR 1102 counts 28 scheduled runs. They were green from 2026-11-22 to 2026-11-29 and red from 2026-11-30 to 2026-12-15. None was skipped, and none should have been, since none fell on a commit already green.
- **Two issues instead of one.** The probe branch of ADR 1102 also broke a documentation test, because the ADR it carried linked a brief that did not exist at its base. The gate therefore opened issues #50 and #51. A second run of the issues job opened no duplicate.
- **A limit of the attribution.** A commit that touches only `docs/` is never listed as a candidate, so the second failure of ADR 1102 had no candidate.
- **A run cut off by its time limit.** In run 44060003415 the workspace step stopped after 290 min at 5051 of 6181 tests, with an empty `test.log` (ADR 1103).

### Five tests of the red gate (ADR 1113)

- **`b_m_the_record_of_main`:** a new field, `shell_orientation`, changed the text that the test hashes. The results did not change. The Windows record was renewed; the Linux record was left, and it is still the old one in today's file (`crates/rcfd-fem/tests/sa_beam_opt_ins_default_f672_bits.rs:36`).
- **`u2_f1006_a_mesh_picture_is_drawn`:** the temporary folder on the runner has a short Windows name, and the test compared it with the full name.
- **`z3c_solid_files_accepted_and_no_violation`, in two test files:** a sweep over the example cases picked up three cases that are invalid on purpose. The sweep now leaves that folder out: 48 of 48 files are accepted.
- **`n3_negative_control_a_shared_plain_write_is_read_partially`:** the control relied on two threads meeting in time. The steps now run in a fixed order: 20 of 20.

### Three tests that failed at random (ADR 1234)

- **`s1_concurrency_never_exceeds_max_runs`:** the negative control starts three runs that must be seen at once, but they could end between two looks at the process list. It failed in 2 of 58 hosted shard runs and, with a process list slowed to 1.0 s, in 30 of 30. The runs are now long and are cancelled once seen: 0 of 100, 0 of 252 and 0 of 30 failed. A first form of this edit was defective and its runs were declared void.
- **`ls_cli_sv301`:** the clean-up of another test killed recorded process numbers by program name. Windows had given one of these numbers to this test's solver. When forced, it failed 20 of 20 before and 0 of 20 after. The clean-up now first asks whether its own solver may still be alive. Cause of the one hosted failure not shown: ADR 1234 says it is not proven that it was this kill.
- **`t3_a_mode_whose_case_is_absent_is_refused`:** every test process removed and rebuilt the same folder. It failed in 177 of 400 before; with the process number in the folder name, 0 of 800 and 0 of 300.

### d1b and t3 (ADR 1248)

- **d1b** of `scripts/test_gate_selection_f1186.py` records the commands of a workflow step with stand-in programs. The step pipes one into the other, and nothing fixed the order in which the two wrote their lines. With the first made 0.3 s late the recorded message came in 200 of 200 runs; after the fix in 0 of 1000. By chance alone it came in 0 of 500 local runs (ADR 1248).
- **A second fault of d1b:** it read an old commit that a shallow checkout does not hold. The old text is now a committed file, and 20 of 20 fresh checkouts pass (ADR 1248).
- **t3** was already repaired by ADR 1234. ADR 1248 shows that this was the hosted failure: 112 of 200 staggered starts failed with the recorded message before, 0 of 1000 after. The failure in the push log was a committed mutation that failed as it should.

### A test that never ended (ADR 1038 and ADR 1069)

- A-N of `adopt_f288` holds paused decoy runs, each different in one item from the run asked for. If a mutation makes the run key ignore that item, the server adopts the decoy and waits without a time limit. An earlier mutation run was stopped after 81 min (ADR 1038).
- The product's wait has no limit by decision (ADR 0201), so only the test could change. The maintainer allowed the edit on 2026-12-05 (ADR 1069).

## Key numbers and limits

- ADR 1102: the bisect took 56 s against a limit of 30 min, with 5 candidates and 2 probes.
- ADR 1103: test-hooks step 7 of 7 ok. The dispatched mutation failed exactly one test there: 6 passed, 1 failed.
- ADR 1113: Windows gate run 49811001639 is green. Linux run 49811006578 passes the lint and has 122 failed tests.
- ADR 1234: Windows gate run 50064372455 is green: 7 040 ok, 0 failed, 1 950 ignored. These two green runs were on branches, not on main.
- ADR 1069: 20 of 20 passes in 6.51 to 34.20 s; mutations of `solver_version`, `variant` and `case_snapshot_hash` fail after 121.8 to 121.9 s against a limit of 600 s. The other items of the key were not mutated, and Linux and macOS were not run.
- ADR 1248: 0 of 8000 for t3 with eight processes together, and 200 of 200 whole-binary runs in each of the two thread modes.
- ADR 0998: the golden file then held 80 entries, of which 43 are project tools. The frozen order records of ADR 0989 are kept. A new session tool is not covered by these checks.
- Today's tree: the project golden file holds 81 entries, and `docs/mcp-tools.md:204` says 44 tools added and 65 listed.
- ADR 0934: the rows of the tables in `docs/mcp-tools.md` are not counted, only the two totals.
- Two of the committed mutation patches no longer apply, `canvas-f1150.spec` and `overset_fingerprints_adr0748`: 311 of 313 apply in ADR 1234, 349 of 351 in ADR 1248.

## Open questions

- **For the maintainer, ADR 1234:** approval of the edits of existing tests in its commits, asked for at the merge. The ADR recommends approval and records no answer.
- **For the maintainer, ADR 1248:** the two edits of an existing test listed there. The ADR records no answer.
- **For the maintainer, ADR 1248, two further questions:** does a forced order count as a reproduction of d1b (recommended: yes), and does `ci.yml` keep its full checkout, which d1b no longer needs (recommended: leave it)? No answer is recorded.
- **For the maintainer, ADR 1102:** record the skipped run once the gate on main has been green (recommended), and whether the bisect needs a time bound of its own. No answer is recorded. The ADR also asks the lead to close the two issues and delete the probe branch; whether this was done is not stated.
- **For the maintainer, ADR 1103:** leave F-764 partial with no follow-up (recommended, not answered).
- **No owner yet, ADR 1234:** other tests still kill by a recorded process number. The ADR suggests ending solvers through the liveness file; no item was opened there.

> [!warning] Contradiction
> The gap of F-1243 in `docs/roadmap.json:13125` says ten successful hosted runs of the job `scripts` are still missing. ADR 1248 (addendum 2, line 315) records the lead's repeat with 10 of 10. Both keep the item partial.

> [!warning] Contradiction
> The gap of F-736 in `docs/roadmap.json:8180` says the gate on main is red since 2026-11-30. ADR 1113 (line 155) and ADR 1234 (line 457) record green Windows gates of 16 and 17 December, on branches. None of the ADRs read here says whether main itself has been green since.

> [!warning] Contradiction
> A comment in `.github/workflows/ci.yml:110` says the full checkout is there because `test_gate_selection_f1186.py` reads its base commit with `git show`. Since ADR 1248 the test reads a committed file (`scripts/test_gate_selection_f1186.py:28`).

> [!warning] Contradiction
> The roadmap note of F-1143 dates the merges of ADR 0998 and ADR 1004 to 2026-12-04. Both ADRs are dated 2026-12-05.

## Related

- [[adr-thread-daily-gate-and-edit-lock]]: the gate, its attribution and the edit lock that this thread continues.
- [[adr-thread-test-to-adr-attribution]] and [[test-to-adr-index]]: how a failed test is traced to its ADR.
- [[adr-thread-studio-reliability]]: the same kind of work for the Studio's own tests.
- [[adr-thread-example-projects-and-linux-values]]: values that differ between Linux and Windows.
- [[adr-thread-mcp-tools]] and [[rcfd-mcp]]: the tools whose list is pinned here.
- [[gate]], [[edit-lock]], [[push-main]], [[mutation-testing]], [[known-miss]], [[rcfd-runner]], [[doc-test-process]]
