# ADR 1750: F-1668 registration: a memory limit for a solid run

Status: **REGISTERED 2026-12-31, written before any code of F-1668 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1668-memory-limit](briefs/f1668-memory-limit.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 0e10aec20, the branch of F-1632 with amendment 6 of ADR 1713. Scope: ADR 1738.

Size (agent): done; 0; 0; 0; 150000

Read: ADR 1713 and 1720; `sys.rs`, `records.rs`, `store.rs`, `client.rs` and `runner.rs` of `rcfd-runner`; `cmd_solid.rs`; `solid_run.rs` of `rcfd-workspace`; `runctl.rs`.

## The problem

Two solid runs side by side brought a computer critically low on memory. Nothing in rcfd stops a run that takes more than the user can spare. The estimate of ADR 1713 warns and goes on, and it can be too low: the levels of `amg` are not in it.

**What `mem_mb` of a project run does today:** it is a booking. The runner adds up the bookings of its active runs and starts the next one when the sum stays within `mem_budget_mb`. A run may take any amount above its booking, and nothing looks at that. So there is no limit yet.

## Design

- **D1, `rcfd solid <case> --max-memory <size>`.** A size is a number above 0 with `GB`, `MB`, `GiB` or `MiB`, with or without a space. A number alone is refused, since it does not say its unit. Decimal units are those of the estimate.
- **D2, before the solve.** If the estimate of ADR 1713 is above the limit, the run does not start: one message with both numbers and what needs less, exit code 9, no file written. The same with `--check`. An estimate that cannot be made, or that leaves a part out, refuses nothing by itself.
- **D3, during the run.** The process looks at its own memory every 50 ms on a thread of its own and ends itself before the limit is passed: when what it holds, plus three times what it grew since the last look, reaches the limit. The message names what it held, the limit and what needs less. Exit code 9. Nothing of the solve is kept, and the message says so. A file is only ever under its name when it is whole; a `.part` beside it can be left over.
- **D4, what is measured.** The memory in use by the process: `VmRSS` and `VmSwap` of `/proc/self/status` on Linux; the working set on Windows, the number that ADR 1713 was compared with. There the standard library cannot ask for it, and an unsafe call is not allowed in this crate, so one hidden PowerShell process is asked for the whole run. It takes about 0.1 GB of its own, which is not counted, and it ends with the run.
- **D5, no watch, no run.** If the first look gives no number within 20 s, or the system is neither Windows nor Linux, a run with a limit is refused with exit code 1. If the numbers stop later, the watch is started again; if that fails too, the run says that it is no longer watched, and goes on.
- **D6, exit code 9** joins the list in `runctl::exit` as `MEMORY_LIMIT`. 0 to 8 are taken.
- **D7, in a project.** `settings.max_mem_mb` of `run.json`, written only when it is set, in units of 2^20 bytes as `mem_mb`. `rcfd-runner start` and `rerun` take `--max-mem-mb <n>`; a rerun keeps the limit of its run unless it is given a new one. The runner hands it to the solid driver, both for the check before the launch and for the run. The run ends with state `failed`, exit code 9 and the message as its reason. A flow case with this setting fails before it is launched, with a message that names the setting.
- **D8, the tool `start_run`** would need one more property in its schema. That changes a stored list of the tools which only the maintainer may let change. It is left out and named as a question.
- **D9, without a limit** nothing changes: no thread, no process, no key.

`rcfd run` for flows is other code: its own options, its own loop, and no estimate of its own. It is not part of this item.

F-1661 will save the state of a run when it is stopped. When both are in, the end by D3 can ask for that first, if the room left allows it. Nothing here builds on it.

## Checks

New files `crates/rcfd-cli/tests/solid_max_memory_f1668.rs` and `crates/rcfd-runner/tests/max_mem_f1668.rs`; the reading of sizes beside its code.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A sizes: each unit with and without a space, a fraction; refused: no unit, 0, below 0, not finite, another unit | exact | D1 | exact | exact | code verification |
| B an estimate above the limit, `rcfd solid` with and without `--check` and `--json`: exit code, both numbers, no file | 9; both; none | D2 | met | exact | code verification |
| B2 the same case with a limit above the estimate: exit code and the bytes of the result files against a run without a limit | 0; equal | D9 | equal | exact | unchanged default output |
| C a case with `amg`, whose estimate is below the limit and whose need is above it, on Windows and on Linux: exit code, the message, no result file | 9; both numbers; none | D3 | met | exact | code verification |
| C2 the highest memory of that process as the system recorded it, over the limit | at most 1 | acceptance criterion | 0.9 | 1.1 | code verification |
| C3 the same case without a limit, its highest memory over the limit of C | above 1.2 | negative control | 1.5 | 1.25 | negative control |
| D a project run with the setting: the arguments of the check and the launch; an estimate above it; a rerun with and without a new limit; a flow case | the limit in both; failed with 9 and the reason; kept and replaced; failed with the name of the setting | D7 | met | exact | code verification |
| D2 `run.json` of a run without the setting | no key `max_mem_mb` | D9 | met | exact | unchanged default output |
| E every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) the refusal before the solve is left out: B must fail. (2) the watch only prints and does not end the run: C must fail.

**Decision rule.** Done when A to E hold on every system the pull request runs on and both faults are caught; partial otherwise.

## Not covered

- A jump of more than the room left within 50 ms: the limit can then be passed for a moment.
- Memory that the system has set aside for the process and that it has not used yet; on Windows it is higher than the working set. A computer that moves parts of the process to the disk makes the working set smaller than what the run needs.
- The PowerShell process of the watch, and the runner.
- Flow runs, and the tool `start_run` (D8).
- Stopping with the state saved (F-1661).

## Open question for the maintainer

`start_run` gets `max_mem_mb`, "the run ends itself before it takes more", and the stored list of the tools (`tools_list_project_f270.json`) this one entry. Recommendation: yes; without it a design session can only set the limit through `rcfd solid` or `rcfd-runner`.

## Amendment 1 (2026-12-31, while the code was written, before any run of a check)

- **A refusal before the launch in a project** has no exit code in the status, as every refusal there: the reason holds the message and "exit 9". The exit code is in the status when the run itself refuses (a run with `mem_mb` has no check before it) or ends itself. Check D asks for that.
- **The watch starts before the case is read,** since counting a large case takes memory too.
- **The list `EXIT CODES` of `rcfd --help` stays as it is.** An existing test holds it to 0 to 8. The new code is in the text of `solid`, in the catalogue of errors and in `run-control.md`. For the maintainer: add `9 over the memory limit of a solid run` there and let `errors_catalogue_adr0730.rs` say `0..=9`.
- Check D is in `crates/rcfd-mcp/tests/solid_max_mem_f1668.rs`, where the tests with the runner and the solid driver are.

## Amendment 2 (2026-12-31, after trials of the built program, before any run of a check)

**The pause and the reserve of D3.** A look every 50 ms with a reserve of three times the growth ended a general case of 39 thousand nodes, whose peak is 0.79 GB, under a limit of 1.2 GB. A process can fill 0.14 GB between two looks and then stop. Now:

- 50 ms while more than 1 GB is left, 10 ms from there on (about 16 ms on Windows, whose timer is coarser);
- the reserve is twice the growth since the last look, and at least 0.2 GB or a tenth of the limit, whichever is smaller. The second part is for a growth that begins between two looks.

The PowerShell process then takes about a fifth of one processor core close to the limit, and about a twentieth before.

**What follows:** a run whose need is within about 0.4 GB below its limit can be ended although it would have fitted. The text for users says so. B2 uses a limit well above the need. No limit of a check changed.

For the lead: roadmap entries

- F-1668: the proposal is `docs/roadmap/proposals/1750-F-1668.json`, written with the code.

## Results 1 (2026-12-31, Windows, hosted run 52878239891, 27 names)

89 tests passed, 2 are ignored in the source, 4 failed. Check D holds, with D2.

- **B, B2 and C did not run.** The case that the new test writes had `conductivity` as a number where the file wants a list, so it was refused before anything of this item. The two planted faults "failed as expected" for the same reason, which proves nothing. The case is corrected, no limit changed; all of it runs again.
- **`no_window_scan`, an existing test, failed rightly:** the process that reads the memory was started without the helper for console programs. The code uses the helper now.

A run on Linux with the same test (52879478527) was stopped before its end.

## Amendment 3 (2026-12-31, after trials of the built program, before B, B2 and C have run)

**The limit was passed in trials.** A general case with `amg` under 0.8 GB reached 0.87 GB, and one under 1.2 GB reached 1.25 GB. Three causes, all in how fast the end comes:

- The watch stopped its PowerShell process and waited for that before it ended the run, which grew on. Now the end comes first; the other process ends by itself.
- On Windows a look comes every 16 ms at best and up to 50 ms on a busy computer, and a run can fill 0.3 GB in that time. The PowerShell process now has a high priority, and close to the limit it looks again without a pause while the run grows. On Linux the pause close to the limit is 2 ms.
- The reserve is at least 0.4 GB, or a third of the limit if that is smaller. It was 0.2 GB or a tenth.

**What follows:** the text for users says to give a run 0.6 GB more than it needs. A limit held by looking stays a limit with a small gap: a jump larger than the reserve between two looks passes it.

**Cases.** B takes a direct solve and C a larger block with a limit of 1.4 GB, so that both stay above their limits when `cg` needs less memory (F-1671). No limit of a check changed.

## Results 2 (2026-12-31, commit 73d5f01d5, hosted runs 52885252513 on Windows and 52885255551 on Linux)

The three planted faults were caught on both systems. This time each one failed at the assertion it was made for.

| Test files | Windows | Linux |
| --- | --- | --- |
| `solid_max_memory_f1668`: B, B2 | hold | hold |
| the same file: C, C2, C3 | **failed**, see below | hold |
| `solid_max_mem_f1668`: D | holds | holds |
| `no_window_scan` | **failed**, see below | **failed**, see below |
| the other existing files that were named | passed | passed |

- **C on Windows failed in the measurement of the test, not in the program.** The PowerShell line that records the highest memory counted in 32 bits and stopped at 2.1 GB, in the free run of C3. It counts in 64 bits now; no limit changed. The larger block of amendment 3 brought this out.
- **`no_window_scan`** found the question for the free memory of F-1632, which this branch stands on. It goes through the helper now, by amendment 7 of ADR 1713.

Both files run again. **Decision:** partial until then.

**Correction of results 2 (the same day):** on Windows the fault of the watch was not caught at its own assertion. It stopped at the same 32-bit line of the measurement as C, so it proves nothing there. On Linux it failed as it should (exit code 0 where 9 is asked), and the other two did on both systems. The run that repeats C on Windows repeats the three faults too.

## Results 3 (2026-12-31, commit 3f9face7e, hosted run 52889937469 on Windows)

- **B, B2, C, C2 and C3 hold on Windows**, with the memory counted in 64 bits. No limit was changed.
- **`no_window_scan` passes on Windows.** On Linux it runs with the branch of F-1671, which has these commits in it.
- **The three planted faults were caught, each at the assertion it was made for**, the one of the watch now too.

**Decision:** partial until `no_window_scan` has passed on Linux and the whole test list has run in the pull request.

## Results 4 (2026-12-31, Linux: hosted run 52893241282 of the branch of F-1671, commit a5124cc12, which has these commits in it)

`no_window_scan` and B, B2, C, C2 and C3 pass. Every check has now held on both systems. **Decision:** partial until the whole test list has run in the pull request.

## Amendment 4 (2026-12-31, after the first run of pull request 1562, before any run of the changed code): the watch leaves the crate of the run service

The first form put the watch into `rcfd-runner/src/memory.rs`, with PowerShell as its source of numbers on Windows. [ADR 0143](0143-job48i-native-runner-start-unix-zombies-linux-known-misses.md) keeps every shell out of that crate, so the place broke it. **An existing test found it,** `native_start_w48i::n4_no_shell_in_the_start_path`, which stays as it is. None of the runs of this item had named it.

- `size` and `watch` move unchanged to `rcfd_api::solid_case::memory`, with their unit tests (check A). They still start PowerShell through `rcfd_runner::sys::console`, which opens no window.
- **The watch itself was never on the way of a start.** The service only hands `--max-memory` to the solver process, and that process watches itself. The question for the free memory was on that way; amendment 8 of ADR 1713 takes it off.
- No check, limit or behaviour of this item changes. A, B, B2, C, C2, C3 and D run again in the pull request.

## Amendment 5, 2027-01-01, after a run joined with F-1694, before the next one: the words of check C

Since amendment 1 of ADR 1779 a program that comes near its limit while it still reads and counts says that the run does not start. Before, it said in every case that it has ended itself. The block of check C takes 1.0 GB for reading and counting, and with the reserve of 0.4 GB that is its limit of 1.4 GB. In run 53114428025 on Windows it ended there, with the newer words, and the test wanted the older ones.

The test takes both. Exit code 9, no file written and the highest memory below the limit stay as they are, and so do the limit and the block.
