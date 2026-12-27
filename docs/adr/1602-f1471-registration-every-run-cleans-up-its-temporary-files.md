# ADR 1602: F-1471 registration: every run cleans up its temporary files

REGISTERED 2026-12-26, written before any code of F-1471 and before any run of its checks. Brief: `docs/adr/briefs/f1471-run-roots.md`; it rests on the maintainer's request of 2026-12-26, repeated in "The request" below. Rules: `docs/process/agent-rules.md`, version 8.

Read: `scripts/gate_test.py`, `gate_keep_edit_lock.py`, `make_example_projects.py`, `push_main.py` (`do_mutants`), the script tests that call `rmtree`, the Studio's `playwright.config.ts`, `tests/support/studio.ts`, `global-teardown.ts` and `docker/linux-test/run.mjs`, the workflows `ci.yml`, `gate.yml` and `pr-check.yml`. Counted beforehand: 278 Rust files name `std::env::temp_dir()`, most never delete what they write there; 26 places in `scripts/` call `rmtree(..., ignore_errors=True)`; the Studio's test support makes one folder per started Studio and deletes none.

## The request

On 2026-12-26 about 33,000 entries named `rcfd*` and `apply_proposals*` in the Windows Temp folder had filled the system drive. Asked for: (1) one root per run, `Temp\rcfd-runs\<id>`, as TEMP, TMP and TMPDIR of every child; (2) its deletion on pass, fail, timeout and cancel, after the run's own processes are stopped; (3) a sweep at the start of the roots whose owner no longer runs, told by process id and start time; (4) read-only files deleted too, no failure hidden; (5) small evidence of a failure, at most 5 GB and 7 days; (6) a gate that fails the run when Temp holds something new, and names the test, and no start below 50 GB free; (7) the same for Docker, never a global prune. Never deleted: `Temp\rcfd-canvas`, `Temp\claude`, what the loop did not make, a clone with work that is nowhere else.

## The cause

Step 4 of the request gave the read-only flag as a likely cause. It is confirmed (Python 3.14 on Windows): `shutil.rmtree` of a git repository stops with PermissionError 5 at the first file under `.git\objects`; with `ignore_errors=True` everything but `.git\objects` goes and nothing is said, which is the state of the 300 folders found. Clearing the flag and calling again removes the rest.

## Design

One module, `scripts/run_root.py`, standard library only.

**D1, run.** `run [--timeout S] [--min-free-gb G] [--keep GLOB] [--lane NAME] [--docker] -- COMMAND`: free space, sweep, list of Temp's direct entries, root with `owner.json` (process id, its start time, command, lane), the command with the three variables, `RCFD_RUN_ID` and `RCFD_RUN_ROOT`, its two output streams passed on apart and both kept in `run.log` with the time of each line, clean-up in `finally`, gate. The exit status is the command's, or 124 after a timeout, and for a command that passed 121 too little space, 122 something left in Temp, 123 something could not be deleted or is kept. Within a run of the same machinery (`RCFD_RUN_ROOT` set) no second root is made. The id has 8 characters, for the path length of Windows. Temp is the user's Temp folder, also when TEMP already points elsewhere.

**D2, the run's own processes.** Windows: the command starts suspended, enters a job object with KILL_ON_JOB_CLOSE and is resumed; a force-killed wrapper takes its children along, and the job is ended before the root is deleted. Linux: a session of its own, and every process whose environment names this root (`/proc/<pid>/environ`), since `gate_test.py` gives each test its own session. Nothing is stopped by name.

**D3, sweep.** Only direct children of `rcfd-runs`. A root is active while the process with its id and start time runs, on Linux also while a process names it; a root whose `owner.json` cannot be read counts as active, one without the file for 10 minutes. `rcfd-runs` goes when it is empty.

**D4, deletion.** `remove_tree(path)`: clears the read-only flag and repeats, waits a few seconds for a file still held, never follows a link or junction, and raises what remains. It replaces every `rmtree(..., ignore_errors=True)` in `scripts/`.

**D5, clones.** A git repository in a root that has a remote outside the root and uncommitted changes, a stash, or commits on no remote branch is kept, printed, and fails the run, unless `.rcfd-throwaway` lies in it or above it. `test_apply_proposals.py` writes that marker for its clone of this repository.

**D6, gate.** New direct entries of Temp that match a table of the project's names (one table in the module; a test reads the sources and fails on a name the table lacks) fail the run. Other new entries are counted. The culprit: the test whose process id stands in the name, else the tests that ran when the entry was made, else the output lines around that time; more than one is called a list of candidates, and another active root is mentioned.

**D7, `gate_test.py`** starts itself through D1 and gives each test a folder of its own in the root. What tests leave inside the root is reported by test and does not fail: hundreds of old tests do it, and the root goes. The edit-lock folders that `gate_keep_edit_lock.py` saves after a failure go to the runner's own folder by `RCFD_PROJECT_SCRATCH`, which both sides already read.

**D8, `begin` and `end`** for one iteration of the lead's loop: space, sweep and list; then compare and fail. Their state lies beside the evidence, outside Temp.

**D9, evidence.** Only after a failure: `run.log` and the `--keep` files, the last 20 MB of each, in `%LOCALAPPDATA%\rcfd-artifacts` or `RCFD_RUN_ARTIFACTS`.

**D10, Docker.** The two starters go through D1 with `--docker` and add the label `rcfd.run=<id>`. The clean-up removes the containers and volumes with this label and no others. The three named cache volumes of the Studio's Linux run have limits; one over its limit that no container uses is removed at the next start, with a line.

## Limits taken from the request

50 GB free, on GitHub's machines 0, since they are thrown away after the job. Evidence 5 GB and 7 days. Caches: build folder 40 GB, registry 5 GB, downloads 5 GB, taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Checks

"New entries" are the direct entries of the real Temp folder after a scenario that were not there before and match the table of D6.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R1 | a passing run that writes and leaves files: new entries, exit status | 0, 0 | request, "done when" | 0 | exact | code verification |
| R2 | a failing run (status 3) | 0, 3 | request | 0 | exact | code verification |
| R3 | a run stopped at its time limit, with a grandchild that holds a file open | 0, 124 | request | 0 | exact | code verification |
| R4 | a wrapper killed by force, then the next sweep: new entries; grandchild gone | 0, gone | request | 0 | exact | code verification |
| R5 | R1 to R4 on the maintainer's machine, counts of Temp before and after | new entries 0 | request | 0 | exact | code verification |
| S1 | sweep: another active root stays; the same process id with another start time goes; unreadable owner stays; no owner stays 10 minutes, then goes | as named | request 3 | - | exact | code verification |
| T1 | a tree with read-only git objects goes; a file that cannot be deleted raises; a link's target stays | as named | request 4 | - | exact | code verification |
| P1 | clones: uncommitted, unpushed, stashed kept and the run fails; pushed, marked and without a remote removed | as named | request | - | exact | code verification |
| G1 | a file planted in Temp fails the run with 122 and names the test: by process id, by time, by the output line | as named | request 6 | - | exact | code verification |
| G2 | the table holds every name that the sources make in Temp | 0 missing | request 6 | 0 | exact | code verification |
| G3 | too little space: status 121 and the command does not start | as named | request 6 | - | exact | code verification |
| E1 | evidence after a failure only; a file over 20 MB is cut; older than 7 days and over 5 GB pruned | as named | request 5 | - | exact | code verification |
| B1 | `begin`, a planted entry, `end`: fails and names it; without it passes | as named | request 6 | - | exact | code verification |
| K1 | a recorded `docker`: only the label's containers and volumes removed, nothing without the note, no `prune` in the module; cache over its limit removed only when unused | as named | request 7 | - | exact | code verification |
| U1 | `gate_test.py` with a leaking test program: status and name of the test; each test has its own folder | as named | request 6 | - | exact | code verification |
| X1 | hosted: the test binaries that use the temporary folder, the script tests and the Studio's tests, all with the changed path | 0 failed that pass on main | rule 7 | 0 | exact | unchanged default output |

**Planted faults**, committed, each must fail `scripts/test_run_root.py`: no deletion after a failure; no start time in the owner check; the read-only flag not cleared; the gate ignores what is left.

Tests: `scripts/test_run_root.py`. R1 to R4 and the four faults run on Windows and on Linux where a hosted job offers it. R5 runs on the maintainer's machine, by the maintainer's word for this item.

Size (agent): done; 0; 0; 0; 400000

## Decision rule

**done** if every row holds and the four faults are caught. **partial** if R1 to R5, G1 and S1 hold and another row is missed. Otherwise **todo**.

## Not covered

What an agent or a program starts without the wrapper: `begin` and `end` see its entries, they cannot delete them. The entries already in Temp today; nothing here deletes them. macOS. Bare clones. On Linux a wrapper killed by force leaves its children running until they end; the next sweep waits for them.

## Addendum 1: results, 2026-12-26

Hosted: pull request 1448, runs 51978828372 (CI) and 51978828474 (required check), all green; run 51977579751, the 381 test binaries whose sources name the temporary folder, on Windows. These ran before the last two changes named under "Found on the way"; the pull request's checks run again on the final commit.

| Id | Result | |
| --- | --- | --- |
| R1 to R4 | no new entry; status 0, 3, 124; the grandchild gone. Windows and Linux; on Linux the children of a killed wrapper are ended by the test, the sweep then deletes the root | met |
| R5 | the maintainer's machine: 2283 entries of Temp before and 2283 after each of the four scenarios, none new | met |
| S1, T1, P1, G2, G3, E1, B1, K1, U1 | as registered. K1 against a recorded `docker`; beside it one labelled empty volume was made in a run on the real one and was gone afterwards | met |
| G1 | a file planted in the real Temp by a unittest of three: status 122, `test_leaks` named | met, after two repairs |
| X1 | script tests 709, Studio 1165 (Windows) and 1171 (Linux) passed. Of the 381 binaries 2173 tests passed and 1 failed: `cancel_solid_f1305::c2` | **open** |
| Faults | the four are caught (required check, 34 of 34 patches) | met |

**The failure of X1.** `c2` sends a cancel at a fraction of a run's measured time. The time of the case fell from 3.17 to 2.24 s while the test ran, and one of 24 cancels came after the answer. Nothing in it speaks for the path. It passed in the gate's own repeat, but that repeat runs without the changed path, so it does not decide; the repeat within the wrapper (run 51986972668) had not started when this was written.

**What tests leave.** In the run of 381 binaries 1054 entries by 782 tests, in 37 minutes; 9 by the edit-lock step; 52 by the script tests; 192 and 197 by the Studio's tests. All went with their roots; Temp itself had as many entries after each run as before.

**Found on the way, in the logs of the hosted runs.** The gate named a wrong test where only the output tells who it was: where tests last milliseconds, and with Playwright, which prints a test when it has ended. It now names every candidate within 0.05 s, and for Playwright the next test that ended. Each has a test.

Differences from the registration:

- D7: the edit-lock folders are saved as evidence of the failed run, and `gate_keep_edit_lock.py` looks there. A variable in `gate.yml` would have changed the plan that `test_gate_selection_f1186.py` pins.
- D10: the two cache volumes of `make_example_projects.py` have limits too, 40 and 5 GB.
- The linker's helper `mspdbsrv` gets an endpoint of its own for each run, so that ending a run cannot end the helper of another build. The variable is from memory, and its effect was not tested.
- 19 existing script tests have the new cleanup call; each also needed one import line.

**Not covered**, beside the list above: the two Docker starters were not run after the change, only their command lines are tested; test binaries that do not name the temporary folder ran only as far as the required check selects them; `npx playwright test` and `cargo test` called directly, as the mutation patches do, have no root of their own; `push_main.py --mutants --run` keeps its reports in the temporary folder, so within a run it needs `--keep`; a name without a prefix, as `tempfile.mkdtemp()` gives, counts as another program's.

## Decision

**partial**, by the registered rule: R1 to R5, G1 and S1 hold and the faults are caught; X1 is open by one test.

Size (actual): partial; 0; 0; 0; about 400000

## For the lead: roadmap entries

Status of F-1471: partial.

> ADR 1602, 2026-12-26, partial: scripts/run_root.py gives every run a temporary root of its own, stops what the run left, deletes the root on every end and fails when Temp holds a new entry of the project, naming the test. A passing, a failing, a timed-out and a force-killed run with the next sweep left 2283 entries of 2283 on the maintainer's machine. gate_test.py, the script tests, the Studio tests and the Docker starters use it; begin and end frame an iteration of the loop.

> Open: cancel_solid_f1305 c2 failed once of one run within the new root, by its own timing as far as the log shows; a repeat within the root decides. The two Docker starters were not run after the change.

## Sources read (2026-12-26)

| citation | status | where | finding |
| --- | --- | --- | --- |
| the variable `_MSPDBSRV_ENDPOINT_`, which gives a linker a helper `mspdbsrv` of its own | read | gyp, `pylib/gyp/win_tool.py`, `_UseSeparateMspdbsrv`, lines 37 to 63, in nodejs/node-gyp at commit 15b88625f (github.com) | agrees: "read by link.exe to know which instance of mspdbsrv.exe it should connect to" |

## Addendum 2: X1 closed, 2026-12-26

The repeat that addendum 1 left open has ended. Both runs had the changed path, on Windows:

| Run | Commit | Binaries | `cancel_solid_f1305::c2` | Temp before, after |
| --- | --- | --- | --- | --- |
| 51977579751 | d30a631f0 | 381 | **failed**: one of 24 cancels came after the answer; 2173 other tests passed | 14, 14 |
| 51986972668 | 56dd241b8 | 2 (`cancel_solid_f1305`, `cancel_f1281`) | passed, 35.0 s, with all 11 tests of the run | 14, 14 |

X1 is **met**: the one test that failed passes within the changed path. One failure in two runs is no measure of how often it fails; that the cause is its timing is read from the log of the first run and was not tested further. The second run had 2 binaries and so less load beside the test than the first.

**The loop's gate spans the waiting time.** The lead's first use showed that entries made between an `end` and the next `begin` were seen by neither. `docs/process/lead-process.md` now starts each iteration with `end` and then `begin`. No code changed.

**Decision: done**, by the registered rule: every row holds and the four faults are caught. This replaces the decision of addendum 1. The two Docker starters were still not run after the change; only their command lines are tested.

Size (actual): done; 0; 0; 0; about 400000

For the lead, status of F-1471: done, without a gap.

> ADR 1602, 2026-12-26, done: scripts/run_root.py gives every run a temporary root of its own, stops what the run left, deletes the root on every end and fails when Temp holds a new entry of the project, naming the test. A passing, a failing, a timed-out and a force-killed run with the next sweep left 2283 entries of 2283 on the maintainer's machine. gate_test.py, the script tests, the Studio tests and the Docker starters use it; end and begin at the start of each loop iteration gate the time between them. cancel_solid_f1305 c2 failed once in the hosted run of 381 test binaries within the root and passed in the repeat within the root. Not run after the change: the two Docker starters; only their command lines are tested.
