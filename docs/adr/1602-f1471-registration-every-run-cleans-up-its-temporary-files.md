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
