# ADR 1773: F-1689 registration: a slow engine is not a failed one

Status: **REGISTERED 2026-12-31, written before any code of F-1689 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1689-a-slow-engine-is-not-a-failed-one.md` ([the brief](briefs/f1689-a-slow-engine-is-not-a-failed-one.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 98324

The complaint: `rcfd-studio --screens <project>` gave up with "The engine could not read <project>: tools/call: no reply within 30000 ms" at the first start on a user's large project. A second start minutes later was quick.

## What the first call does (read from the code, not measured)

The call that ran out of time is `read_feed` without arguments, the first one after the handshake (`ProjectSession.open`). No window is brought back before it has answered, so a window with a large field store is not the cause. It does this:

| Part | Grows with | Needed |
|---|---|---|
| `Watcher::new`: lists the whole project folder and **reads every file of up to 1 MiB from end to end** for its hash (`watch.rs`, `scan`) | the number of files, and their bytes: case snapshots, statuses, metrics, residuals, logs and pictures of every run | the names, lengths and times are; the hashes of old files are not, see D1 |
| `Feed::open`: the length of each run's `events.jsonl` | the number of runs, one look each | yes |
| `Feed::poll` straight after: the same scan a second time, without reading unchanged files | the number of files | no, nothing can be new |

Field stores above 1 MiB are not read, only looked at. With cold files, or a scanner that looks at each file that is opened, reading all small files of all runs is the slow part, and it is quick once they are in memory. That fits what was seen; whether it was the disk or a scanner cannot be told from the code.

After it come `project_info` (reads each run's `run.json`, `status.json`, `case.snapshot` and the whole `events.jsonl`, to check the folder), `list_runs` (each run's record and status again), `list_meshes` (every case) and `list_trash`. They grow with the runs too. A time limit there does not fail the open, but the list then says that it could not be read.

## Design

**D1. The first scan reads no old file.** The hash is there to see a file rewritten at the same length inside one tick of its time. A file whose time is already `REUSE_AGE` (2 s) older than the scan cannot be rewritten later without its time moving, which is the rule by which the watcher keeps a hash today. So a file that is that old when it is first seen, or seen changed, gets no hash at all. One that was hashed while it was young is hashed until it is old, as today. What is reported as changed stays the same.

**D2. One scan, not two.** The `read_feed` call that opens the feed does not poll it again. A change after the scan is in the next call.

**D3. No limit while the project is being opened.** From the start of the reading server until the first view is out, a call has no time limit, and neither has the handshake. The end of the engine's process ends the wait at once, as does an error it answers. Afterwards the limits are as today. This holds for the Studio with pages too, where Cancel is there as before.

**D4. The windows belong to the opening.** With screens only, the first reading of the windows is waited for without a limit as well. Today a tool's Studio leaves after 10 s without a window, also when the engine is still reading them.

**D5. Try again.** An engine that ends without an answer while the project is opened is started once more by itself. The second time is a failure. An engine that says why (not a project, a folder that cannot be read, another Studio) is not tried again.

**D6. It shows that it reads.** With screens only, after 5 s of opening, a small window says that the project is being read. It goes when the project is open. Its close ends the program.

**D7. The box holds nothing.** After a final failure the project is closed first, so that this Studio counts as none, and only then the reason is shown, with "Try again" and "End". After 60 s without an answer it ends, as today.

**D8. What a tool says.** The registration of a Studio's server in the registry of the canvases (ADR 0805 D3) also says that it is reading: from the first `read_feed` without a number until the first with one, which the Studio asks only after the project is open. Then

- `open_window`, the other window tools and `list_windows` add `studio_note` to their answer when every Studio with the project is still reading: "a Studio is up but still reading the project; its windows come when it has read it". The window is written as always;
- a registration left by an engine that ended while it read, or whose reading was answered with an error, is kept for 10 minutes and not counted. While no Studio has the project, the refusal adds "the last Studio could not read the project: <why>". The next Studio that registers takes it away;
- a Studio program that still runs after the 30 s is called just that: still running, perhaps slow at its first start.

No tool description and no argument changes.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | `Watcher::new` and a poll over 200 aged files: bytes read for hashes | 0 | D1 | 0 | exact | code verification |
| R2 | a file rewritten, one removed, one made after that first scan; a young file rewritten at the same length and time; a young file that only grows old | the first four are reported and nothing else; the last is not | D1, ADR 0128 finding 9 | as stated | exact | code verification |
| R3 | `read_feed` first without a number, then a change, then with its cursor | the change is told once | D2 | 1 entry | exact | code verification |
| R4 | a canvas that has asked `read_feed` once: `window-open` by another client; then the canvas asks with a number | `studio_note` says "still reading" and the window is written; then no `studio_note` | D8 | as stated | exact | code verification |
| R5 | that canvas killed while it reads; no Studio can be started | error 1002 with "no Studio has this project open" and "could not read the project"; a new canvas, ended in good order, takes it away | D8 | as stated | exact | code verification |
| R6 | a stand-in engine, a process whose handshake and first reading take six times the limit of a call (not on Windows, where a script is no program) | the project opens; a later call over the limit still fails with `timeout` | D3 | as stated | exact | code verification |
| R7 | a request without a limit on a connection that answers late | answered; no warning of a timer | D3 | as stated | exact | code verification |
| R8 | the session with a fake server: patient until the first view is out, with screens until the windows are read; one end without an answer; two; an error | open with the windows; open after 2 starts; failure after 2 starts; failure after 1 | D3 to D5 | as stated | exact | code verification |
| R9 | the rule of the screens with fakes: a quick opening, a slow one, one that fails, a close by hand | no reading window; shown once and gone; gone and the reason said; the end, no reason | D6 | as stated | exact | code verification |
| R10 | after a failure: the order, with "Try again", "End" and a box that breaks | closed, said, then again; or ended | D7 | as stated | exact | code verification |
| R11 | the existing tests; clippy, fmt, type checks, `process_report.py --check`; the size of the tool list | pass, none edited | rules | pass | exact | unchanged default output |

**Planted faults,** committed: M1, an aged file is hashed at first sight (R1 must fail); M2, the opening keeps the limit of a call (R8 must fail).

## Decision rule

**Done** if R1 to R11 are met and both faults are caught. **Partial** if only R6 is open. **Todo** if R1 or R2 fails: then the first scan stays as it is.

## Not covered

- The times on a cold disk or with a scanner: nothing here measures them. The user's project is not used.
- An engine that is alive and never answers: the small window (or Cancel) is the way out, since a hung engine cannot be told from a slow one.
- `project_info` still reads every run's events, and the lists still come before the windows. With screens only nobody sees the lists, so they could come afterwards; that changes the order for every reader of the view and is left as a follow-up.
- A person who closes the Studio while it reads: the engine is then ended after 2 s, and for 10 minutes a tool may hear that the last Studio could not read the project because its engine ended.

## Addendum 1 (2026-12-31): the registry lost a Studio, and row R12

The first hosted run of ten test binaries on Linux (52977925091, commit 0d91db25e) passed R1 to R5 and failed one existing test, `k8_four_callers_at_once_start_one_studio` of `screens_f1521`: the started Studio was not counted for 30 s.

Cause, read from the code and not reproduced: a Studio's entry in the registry was created empty and then filled, and whoever looks takes away an entry without a process id. Four callers that look during the start can hit the moment between. The Studio then runs and never counts. That is older than F-1689, but D8 relies on this registry. An entry is now made beside the folder and moved into it whole.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R12 | 40 Studios register one after the other while four threads look without a pause | 40 of 40 are counted | each Studio counts (ADR 0805 D3) | 40 | exact | code verification |

R12 and the correction were written before R12 has run. **Done** now needs R12 too.

## Addendum 2 (2026-12-31): the first hosted results

| Run | Commit | Where | Result |
|---|---|---|---|
| 52977925091 | 0d91db25e | Linux | R1 to R5 met; `k8` of `screens_f1521` failed (addendum 1) |
| 52977929001 | 0d91db25e | Windows | the ten binaries passed, R1 to R5 among them |
| 52980428058 | 4364e1f1e | Linux | R1 to R5 and R12 met (40 of 40); `screens_f1521`, `canvas_view_f976` and `watch_wfix` passed, `k8` included |
| 52980494421 | gate branch with two faults | Linux | M1 caught: R1 read 819 316 bytes. The entry written as before F-1689: R12 lost 20 of 40 Studios |

The last line shows the cause that addendum 1 only inferred. That fault is committed too, as M3 beside the test of R12. Open: R6 to R11, M2, and R12 on Windows; they run in the pull request.
