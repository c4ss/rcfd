# ADR 1370: F-1281 registration: cancel entry points in the engine (`rcfd-mcp` and `rcfd serve`)

Status: **REGISTERED 2026-12-22, written before any code of F-1281 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1281-engine-cancel.md` ([the brief](briefs/f1281-engine-cancel.md)) and the lead's decisions of 2026-12-22 on my proposal, and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1281-engine-cancel` on 727bc508a ("the base"). Scratch folder `E:/projects/cfd/w49i-work/f1281-scratch`, one target folder per source tree.

Size (agent): done; 0; 0; 0; 900000

## The acceptance, by clause

The item was split on 2026-12-22 (the lead's yes): this is the engine part. The Studio part is F-1301, ADR 1372, deps F-1281.

- **a.** `rcfd-mcp` accepts `notifications/cancelled` for a running or waiting request and answers nothing further for it, unless its write has already begun.
- **b.** `rcfd serve` has the same for `mesh.check` and `run.check`.
- **c.** `read_residuals` and `check_case_headless` stop too.
- **d.** The work stops within a registered time, shown by the engine's own record.
- **e.** A cancelled write leaves the project folder byte for byte as before.
- **f.** A client that never cancels sees unchanged answers.

The lead adds: **g.** order and bytes of f are shown by a recorded session of mixed requests, base against branch; **h.** `$/cancelRequest` for `rcfd serve`, `service.info` keeps its bytes, documented in `docs/service-protocol.md`; **i.** `start_run` writes nothing before the point of no return, by reordering, with an undo only where that is
impossible, and an undo that fails is reported; an uncancelled `start_run` leaves the same files and journal; **j.** a cancel after the answer, twice, for an unknown id, for a waiting request, and at the instant of the point of no return; **k.** closing stdin still ends the server after the work that was sent, and a
client that dies leaves no worker running; a cancelled read never cancels a run.

## What was read

Model Context Protocol, revision 2025-11-25 (fetched 2026-12-22 from the specification's repository): "Cancellation", sections "Cancellation Flow", "Behavior Requirements" (a cancel names a request believed to be in progress; `initialize` MUST NOT be cancelled; the receiver SHOULD stop, free resources and not send a response; it MAY ignore a cancel
for a request that is unknown, completed or cannot be cancelled), "Timing Considerations" and "Error Handling" (unknown, completed and malformed ones SHOULD be ignored); "Transports", section "stdio" (the server MAY write log text to stderr; the client closes stdin to end it). ADR 0801 Addendum 9 (the gaps, the name `$/cancelRequest`, and the 1 s limit
from Nielsen), ADR 1250, ADR 1244. Code: `rcfd-mcp/src/lib.rs`, `project.rs`, `main.rs`; `rcfd-api/src/service.rs`, `runctl.rs`, `validate_case.rs`; `rcfd-workspace` `runs.rs`, `revisions.rs`, `write.rs`, `create.rs`, `cases.rs`, `queries.rs`; `rcfd-project/src/atomic.rs`, `journal.rs`; `rcfd-mesh` `mesh.rs`, `gen.rs`, `quality.rs`, `measures.rs`; `rcfd-fv/src/geometry.rs`. Nothing was built or run.

## Design

**D1. How a cancel reaches a running request.** A reader thread reads the lines. It parses each, gives a request with an id (other than `initialize`) a token, and puts it in a queue. A notification `notifications/cancelled` (`rcfd serve`: `$/cancelRequest`) it handles itself: it looks the id up and marks the token. One worker takes the queue in order, as today's loop does, so requests are
handled and answered one after another in the order they came. A read error or a line that is not UTF-8 goes through the queue too and ends the server where it would have ended it. The existing `serve` and `serve_stream` stay: a test gives them a borrowed text, which a thread cannot hold. New functions `serve_cancellable` and `serve_stream_cancellable` are what the two programs use. The queue has no
bound: today the pipe holds what is not read yet, now the server's memory does. A bounded queue would hide a cancel behind the requests before it.

**D2. The token** (`rcfd_core::cancel`) has one atomic state: *open*, *cancelled* or *begun*. `cancel::point()` in long work: if the token of this thread is cancelled, the work ends. `cancel::begin_write()`, the **point of no return**: open becomes begun, once; if the token is cancelled the work ends there and nothing is written; after it a cancel has no effect and the request is
answered as usual. Both changes are one compare-and-exchange, so exactly one of "cancelled" and "begun" wins. Without a token (every other program, and `rcfd run`) both do nothing.

**D3. How the work ends.** By unwinding (`std::panic::resume_unwind` with a private type, which prints no panic message), caught where the worker set the token. Mesh building and checking return meshes and reports through many functions with no error of this kind; passing one through all of them would change their signatures and every caller. The code already treats a panic there as an outcome (13 `catch_unwind`
in `rcfd-api`'s checks). Such a catch in between swallows the unwinding, but the token stays cancelled: the next point ends the work again, `begin_write` never lets it write, and what comes out in the end is dropped, because the worker looks at the token and not at how the work ended. Locks are released and files closed by their destructors.

**D4. Where the points are.** In loops over cells, faces and points at every 4096th step, and between phases: the generators' common builder and `Mesh::from_cell_faces`, `Mesh::derive` and `validate`, `compute_metrics`, `compute_measures`, the poor-cell list, `build_mesh`, the set-up of a simulation between its phases, `runctl::check_only`, `validate_case`; `read_residuals` per line; `wait_run` per look (50 ms). They read one flag and change no
number.

**D5. Which requests.** `rcfd-mcp`: every tool of class `read` stops at the next point. Of the tools that write, those of the project workspace run until their point of no return, which is in the shared write functions of `rcfd-project` (temp file, new case file, edit lock, journal lock, trash, run folder) and before each directory made for a file. Every other tool that changes something (the session tools, `run`, `run_headless`,
`solid_run`, the `design_` tools that write) writes or changes the session as it goes: its write counts as begun when it starts. `rcfd serve`: `mesh.check` and `run.check` stop; every other method counts as begun when it starts. A request still waiting is dropped in all cases. A cancelled `wait_run` ends the wait; the run is not touched.

**D6. `start_run`.** Today it keeps the case revision, checks the case (long: it builds the mesh), stores the check, makes the plan, then submits. New order: check, plan, then keep, store, submit. With `new_case`: prepare, check, plan, then write the case, keep, store, submit. The replies, the refusals and their order are kept: a refused start still leaves the files it leaves today, because the writes are made before the refusal is
returned. **One place cannot be reordered:** a `new_case` from a shipped example with data files. Its check reads those files, so they and the case are written first and the point of no return is there; the check after it is not cancellable. No undo is needed anywhere, so none can fail.

**D7. The engine's record.** For every cancel that took effect the worker writes one line of JSON to stderr after the work has ended: `{"event":"request_cancelled","id":..,"method":..,"tool":..,"state":"waiting"|"running","ran_ms":..,"stopped_after_ms":..}`. `stopped_after_ms` is from the reader's mark to the end of the work. Nothing is written for a cancel without effect, so a client that never cancels sees no new line.

**D8. The end.** At the end of stdin the reader closes the queue; the worker finishes what is in it and the server ends, as today. A client that died has closed both pipes: the request that is running ends (a pipe's end does not tell a closed stdin from a dead client), the write of its answer fails and the server ends; nothing that waited is started. That is today's behaviour too. Over TCP the socket is shut when the worker ends, so the reader
thread ends as well.

**D9. Documentation:** `docs/service-protocol.md`, `docs/mcp-tools.md`.

D3 (unwinding), D5 (what counts as begun) and D7 (stderr) are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Checks

U: unit tests in `crates/rcfd-core/src/cancel.rs`. M: `crates/rcfd-mcp/tests/cancel_f1281.rs`, through the `rcfd-mcp` program. S: `crates/rcfd-cli/tests/serve_cancel_f1281.rs`, through `rcfd serve --stdio` and over TCP. B: `crates/rcfd-mcp/tests/cancel_base_f1281.rs`, ignored, with the base's programs from `F1281_BASE_BIN`. "Big" is a box of 1.5 million cells, below the server's 2 million. For a cancel part way the uncancelled time T is measured first and the cancel is
sent at 0.3 T; T must be at least 1.5 s, else the case is made bigger (that is set-up, not a limit). The folder comparison is every path with its bytes, before the request and after the next request's answer.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| U1 | a, j | 10 000 races of a cancel and a `begin_write` on two threads | exactly one wins, all; each wins at least once | the acceptance | met | exact | code verification |
| M1 | a, c, d | big case, cancelled part way: `check_mesh`, `check_case_headless`, `check_case_mesh`, `validate_case`; and `read_residuals` of a file of 200 MB | no answer; one record with `state` running; `stopped_after_ms` at most 1000, all five; a `ping` sent after the cancel answered within 1000 ms | 1 s, ADR 0801 Addendum 9 (Nielsen) | 300 ms | 3 | code verification |
| M2 | e, i | big case, cancelled part way: `edit_case`, `start_run {case}`, `start_run {new_case}`, `build_mesh`, `refine_case_mesh` | no answer; the folder byte for byte as before; stopped within 1000 ms, all five | the acceptance; as M1 | 300 ms | 3 | code verification |
| M3 | k | `wait_run` of a running run, cancelled | no answer, stopped within 1000 ms; the run's folder has no `cancel` file, the journal no new line, and the run ends finished | the lead's message | 50 ms | 20 | code verification |
| M4 | j | a cancel after the answer; twice; for an unknown id; without an id; for `initialize`; for a request that waits (a write and a read) | the session goes on and answers as without it; the two waiting ones get no answer, a record with `state` waiting, and the folder is as before | the lead's message | met | exact | code verification |
| M5 | j, e | 200 small `edit_case` calls, each cancelled after a delay swept over 0 to 2 T | each: no answer and file, journal and revisions as before; or an answer and all three written; both at least 10 times | the lead's message; the acceptance | met | exact | code verification |
| M6 | k | stdin closed after five requests, one of them long | five answers, exit code 0 | the lead's message | met | exact | code verification |
| M7 | k | the client's two pipes closed while a `wait_run` of 3 s runs and a `write_note` waits | the process ends within 3 s plus 1 s; the note is not written | the lead's message; as M1 | 3.1 s | 1.3 | code verification |
| M8 | i | `start_run {new_case}` from an example with data files: cancelled at once and after its case is written | nothing written and no answer; or all written and an answer | D6 | met | exact | code verification |
| S1 | b, d, h | `rcfd serve` over stdio and over TCP: `mesh.check` and `run.check` of a big case, cancelled part way; a waiting `mesh.check`; a cancel after the answer and for an unknown id | as M1 and M4 | as M1 | 300 ms | 3 | code verification |
| S2 | h | a cancel for `settings.set` while it waits, and for a running `run.headless` | the first never done; the second finishes and answers | D5 | met | exact | code verification |
| N1 | d | negative control of M1, M2, S1: the same calls without a cancel | an answer, after T | M1 | met | exact | code verification (negative control) |
| B1 | f, g | one recorded session of at least 40 mixed requests (reads, refusals, malformed lines, notifications, a duplicated id, unknown methods), sent at once, to `rcfd-mcp` without and with a project, and to `rcfd serve`: base against branch on the same folder path | stdout byte for byte equal, order included; nothing more on stderr | the lead's message | equal | exact | unchanged default output |
| B2 | f, i | uncancelled `start_run`: a case, a new case by settings and by example with data files, a solid case, and four refused ones (check fails, plan fails, exists, not valid); base against branch | replies, folder tree and journal equal after run ids, times, process ids and sequence of run folders are masked | the lead's message | equal | exact | unchanged default output |
| B3 | h | `service.info` and `initialize` and `tools/list` | equal bytes | the lead's message | equal | exact | unchanged default output |
| G1 | f | unedited: `baseline_hashes`, `case_hashes_w48u`, `mesh_transform_w48u`, `default_f1`, `case_revisions_f1034`, `start_run_golden_f1002`, `start_run_default_plan_adr0741`, `new_simulations_f271`, `project_runs_w48f`, `project_w48f`, `validate_case_f1032`, `build_mesh_f1088`, `structural_run_f990`, `golden_every_tool_f1001`, `project_list_f270`, `feed_f273`, `mesh_quality`; the lib tests of `rcfd-core`, `rcfd-mesh`, `rcfd-fv`, `rcfd-project`, `rcfd-workspace`, `rcfd-api`, `rcfd-mcp` | pass | rule 3 | pass | exact | unchanged default output |
| P1 | f | the cost of the points: `check_case_headless` of the big case, median of 5, branch over base | at most 1.05 | [tolerance table](../process/tolerances.md) has none; ADR 0801 has none; own estimate, to be judged by the lead | 1.00 | 1.05 | code verification |
| Q1 | rule 7 | fmt, clippy `-D warnings` of the crates touched, `docs_site`, every `*.mutation.patch` applies, the proposal check, `process_report.py --check` | as stated | rule 7 | met | exact | code verification |

**Mutations:** X1, `point()` does nothing (M1); X2, `begin_write` does not look at the cancel (U1, M5); X3, a waiting request that was cancelled is still handled (M4); X4, the answer of a cancelled request is sent (M1); X5, the revision is kept before the check, as in the base (M2); X6, no point of no return in the edit lock (M5); X7, the queue is dropped at the end of stdin (M6); X8, a cancelled
`wait_run` cancels the run (M3). X5 is committed as `cancel_f1281.mutation.patch`.

## Decision rule

**Done** if every row holds on one commit and the eight mutations are caught. **Partial** otherwise. P1 has no source for its limit but my estimate: a miss of P1 alone is reported and left to the lead's judgement, and does not decide.

## Not covered

F-1301: the Studio sending cancels, aborting a server's start, creating and duplicating a case and run control on the one mechanism, and the list of all operations over the threshold. Stopping the tools whose write counts as begun (D5). Work inside other processes (`rcfd post derive`). Readers of mesh files are cancellable only between their phases. A dead client while a long request runs (D8).

## Amendment 1, 2026-12-22 (before any code, any build and any run): the memory a cancelled mesh build leaves

The estimate of 300 ms for M1, M2 and S1 left one cost out. A structured mesh of 1.5 million cells is built from 9 million face lists, and the matching of the faces holds about 18 million more small vectors. Unwinding frees them one by one: 27 million frees at an assumed 40 ns are 1.1 s, above the limit of 1 s, with the worker busy all the time. The limit and the size of the case stay.
The design gains `cancel::Aside<T>`, a holder for such a collection: when it is dropped while the token is cancelled, it gives its content to a thread of its own that frees it, and the worker goes on. In every other case it drops as today. It is used for the collections of `build_masked` and `Mesh::from_cell_faces`. The `stopped_after_ms` of the record is the end of the
work, not of the freeing. New estimate: 300 ms, margin 3, as registered. One unit check is added, **U2**: an `Aside` dropped under a cancelled token frees its content on another thread, and on the same thread without a cancel.

## Amendment 2, 2026-12-22 (after the code was written, before any build and any run): mutations X4 and X6

Reading the written code showed that two planned mutations do not test what they were planned for. **X4**: the work of a cancelled request ends by unwinding, so there is no answer that could be sent by mistake; X4 becomes "a cancelled request is answered with an error" (M1). **X6**: without the point of no return at the edit lock the next one, at the temp file, comes before
the file is replaced, so a cancel between them leaves the folder whole and M5 is expected to pass; X6 is run as registered and may survive. Added: **X9**, no point of no return at the lock and none at the temp file, so that the first is at the journal, after the file was replaced (M5). The decision rule asks for X1 to X5, X7, X8 and X9 to be caught.

One guard is added to the design: a point or a point of no return that is reached inside a destructor while the thread already unwinds does nothing, because a second unwinding there would end the process.

## Amendment 3, 2026-12-22 (before any build and any run): the transient check, the pairs of P1, the size of M1 and M2, and two lists in the documentation

The lead accepted the branch as written at 82b8232b4 and asked for these additions before the run.

**The transient path.** `rcfd check` of an incompressible transient case with `time_advance = "iterative"`, at least two fixed correctors and `pressure_lag_check` not `off` makes the pressure-lag estimate (SV301): a trial of one or two steps and 60 power iterations on a copy of the solver. The code has points before and after the estimate and none inside it, so a cancel that comes during it
takes effect at its end. Three rows are added; M9 and G2 call `runctl::check_only`, the function behind `run.check` and `check_case_headless`, in the test's own process.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| M9 | c, d | `piso`, lid-driven cavity of 160 x 160 cells, two correctors. S is the time to build the simulation, E that of the estimate, T that of the whole check. One cancel at 0.3 S, between the phases before the estimate | no answer, and the work ends before S + E/2 after its start | derivation: a check that made the estimate ends after S + E at the earliest, so an end before S + E/2 shows it was not made | S | by E/2 | code verification |
| G2 | d | the longest gap between two points on that path: 20 cancels at k/20 of T, k = 0 to 19, and the longest `since_cancel` at the end of the work. The true gap is at most T/20 longer than the longest one seen, because some cancel falls within T/20 of its start | recorded, no limit | the lead's message | E, 1 to 3 s | none | code verification |
| D1 | rule 7 | the list "Cancelled only while they wait" in `docs/mcp-tools.md` against `tools/list` of a server without a project: the tools whose class is not `read` | the same names | the lead's message | equal | exact | code verification |

G2 does not decide, but its meaning is fixed now. E grows with the number of cells and the 1 s of M1 is not claimed for the estimate. The addendum gives the number, says whether it is above 1000 ms, and in that case names clause d as not shown for transient checks; whether the item is then done or partial is put to the lead with that sentence. M9 and D1 join the rows of the decision rule, and X1 must fail M9 too.

**P1.** The 1.05 is a value I chose, not one with a source. P1 is information and decides nothing. It is run as five pairs, base and branch in turn, the order within a pair changing from pair to pair; it reports the five ratios branch over base and their median, and the test asserts only that every call answered. `baseline_hashes` decides about the bits.

**The size of M1 and M2.** Before the registered run the uncancelled calls of M1 and M2 are timed once each, with the programs of the branch, by a script in the scratch folder. The predicted time of a test is the sum over its calls of 1.3 times the uncancelled time plus 1 s. If it is above 120 s, the case is made smaller for the whole file `cancel_f1281.rs`: the first of 1000, 800, 640 cells a side
(instead of 1225) for which the prediction, with the times scaled by the number of cells, is at most 120 s and every call still takes at least 1.5 s uncancelled. If none does, 1225 stays and the test is ignored as a heavy record, with M4 as the fast test on the same path. The size is committed, with the timings in a further amendment, before the registered run. The same rule holds for S1.

**The F-1034 mutation.** The patch `case_revisions_f1034.mutation.patch` no longer applies, because the code it changes moved into `revisions.rs::pass`. It stays unedited. The same mutation at its new place is run on a scratch copy; `r4_start_run_refuses_a_revision_with_an_error` must fail there. The maintainer is asked with that result, and the item does not land before the answer.

**Documentation.** `docs/mcp-tools.md` and `docs/service-protocol.md` name the readers of mesh files, which have no points, and what a user sees; `docs/mcp-tools.md` lists the tools that can be cancelled only while they wait.

## Amendment 4, 2026-12-23 (after the first build, before any registered run): the size of the big case, and the rule for clause d

**Timings.** The programs of the branch, one uncancelled call each at 1225 cells a side, on a machine that other work loaded to 70 to 100 % (4 to 5 cargo processes): `check_mesh` 24.13 s, `check_case_headless` 44.24 s, `check_case_mesh` 23.73 s, `validate_case` 51.40 s, `read_residuals` of 200 MB 2.72 s; `edit_case` 25.79 s, `start_run` 52.83 s and 51.92 s, `build_mesh` 24.43 s,
`refine_case_mesh` 28.40 s. By the rule of amendment 3 (1.3 times each plus 1 s; the mesh calls scaled by the number of cells):

| Cells a side | M1 | M2 | S1 (`mesh.check` and `run.check` over two connections) |
|---|---|---|---|
| 1225 | 195 s | 243 s | 182 s |
| 1000 | 133 s | 164 s | 122 s |
| 800 | 88 s | 107 s | 80 s |

So the case is 800 cells a side, 640 000 cells, in `cancel_f1281.rs` and `serve_cancel_f1281.rs`. The shortest call then takes about 2.7 s. No limit changes. P1 keeps 1225.

**Clause d on a large transient check** (the lead's rule of 2026-12-22, which replaces the last sentence on G2 in amendment 3). The case of M9 at 1225 cells a side, with the time step scaled with the cell size, decides, not the small mesh of G2. A script of the scratch folder (`lag.py`) sends `check_case_headless` to `rcfd-mcp` with `pressure_lag_check` `off` and `warn`; the difference of the times is the estimate E.
A third call is cancelled inside the estimate, and its record gives the stop. If E or the stop is above 1000 ms, clause d is not met, the item is **partial**, and its gap names F-1303; else it holds. The limit does not move after the measurement. The same script is run first at 160, 320 and 640 cells a side. If these predict more than 60 minutes for the large case, E there is scaled from them, and the
addendum says so; else it is measured.

The follow-ups have numbers: F-1303 cancel inside the pressure-lag estimate, F-1304 cancel a running `run_headless`, F-1305 cancel `solid_run` until its first write; deps F-1281 each.

## Amendment 5, 2026-12-23 (after the first run of B2, before the corrected one): B2 had a defective set-up

B2 failed: 6 of 10 replies equal, 6 refusals instead of 5, and the paths under `runs/` different. Both causes are in the test.
The mask looked for run ids of the form `r-00000000-000000-xxxx`; the true form is `r-00000000T000000-xxxx`, so no id was masked, and the four replies that differ do so in the run id. The `new_case` by settings had no boundaries, so the base and the branch both refused it by the check, which also made the later start with an existing case test nothing.
`b2_corrected_...` has the true form of the id and a case with its two boundaries. Everything else, the comparison and the limit (all equal, 5 refusals) stay as registered. The first B2 stays in the file as an ignored record.

## Amendment 6, 2026-12-23 (after the mutation runs, before the run of X10): X9 left a point of no return standing

X9 survived M5. It removes the points of no return at the edit lock and at the temp file, but the lock makes its folder through `atomic::mkdirs`, which has one of its own and is called first. So under X9 the first point of no return still comes before any change. X9 stays recorded as survived. **X10** is X9 without the one in `mkdirs` too, so that the first is at the journal, after the file was replaced; M5 must fail.
X10 shows whether M5 can see a torn write; it does not take the place of X9 in the decision rule.

## Addendum 1, 2026-12-23: results

Run on 32ec3a453 and, for B2 corrected, M7 again and clippy, on the later commits, which change tests and this file only. Release profile, 2 build jobs, 2 test threads. Other work ran on the machine all the time (4 to 6 cargo processes, load 34 to 100 %).

| Row | Measured | Limit | Met |
|---|---|---|---|
| U1 | exactly one won in 10 000 of 10 000; cancel 4645, write 5355 | all; 1 each | yes |
| U2 | freed aside under a cancel, here without | as stated | yes |
| M1 | 5 of 5; stops 201, 438, 150, 346 and 10 ms | 1000 ms | yes |
| M2 | 5 of 5; stops 182, 314, 450, 176 and 159 ms; no path changed | 1000 ms; none | yes |
| M3 | stop 2.2 ms; no cancel file, no journal line; the run finished | 1000 ms | yes |
| M4 | all parts | as stated | yes |
| M5 | 31 absent, 169 written, 0 torn | 10, 10, 0 | yes |
| M6 | five answers in order, exit code 0 | as stated | yes |
| M7 | the server ended after 2.71 s; run again after a clippy correction (`child.wait()`): 2.72 s; note not written | 4 s | yes |
| M8 | 2 of 2 | 2 | yes |
| S1 | 2 of 2 connections; stops 181, 308, 155 and 365 ms | 1000 ms | yes |
| S2 | both | as stated | yes |
| N1 | every uncancelled call answered, 2.8 to 20.4 s | an answer | yes |
| D1 | 21 tools, 21 listed | equal | yes |
| M9 | build 0.233 s, estimate 2.334 s; ended at 0.087 s | 1.400 s | yes |
| G2 | longest stop 3030 ms at 25 600 cells, the true gap at most 141 ms more; load 94 % before, 51 % after | recorded | above 1000 ms |
| B1, B3 | 3 of 3 sessions equal: 34, 50 and 36 answers | equal | yes |
| B2 | first run failed on its set-up (amendment 5); corrected: 10 of 10 replies, 5 refusals, 74 paths, none different | equal | yes, corrected |
| G1 | the 17 named test files and the lib tests of the 7 crates pass, unedited | pass | yes |
| P1 | pairs 0.957, 1.034, 0.992, 1.062, 0.977; median 0.992; load 34 % before, 63 % after | information (chosen value 1.05) | decides nothing |
| Q1 | fmt no diffs; clippy clean after one correction in the test of M7; `docs_site` passes; every tracked mutation patch applies but the F-1034 one; the proposal check says only `unknown-item`, because F-1281 is not in the roadmap of this base; `process_report.py --check`: only `docs/adr/index.md` is not current | as stated | but the F-1034 patch and the proposal check |

**Clause d at 1.5 million cells** (amendment 4). Everything here is measured, nothing scaled.

| Cells a side | Check without the estimate | Estimate E | Stop of one cancel inside it |
|---|---|---|---|
| 160 | 0.59 s | 2.36 s | 1.19 s |
| 320 | 2.55 s | 9.96 s | 5.60 s |
| 640 | 11.66 s | 45.07 s | 28.1 s |
| 1225 | 43.86 s | 172.41 s | 117.1 s |

E and the stop at 1225 cells a side are far above 1000 ms: **clause d is not met for transient checks**.

**Found beside the registered rows: the steady check at 1225 cells a side does not keep 1 s either.** One cancel at 0.3 of the call stopped after 2078 ms. Nine more, spread over the call, stopped after 1031, 873, 2176, 1699, 1121, 380, 1640, 908 and 44 ms; at 800 cells a side the same nine gave 163 to 691 ms. The machine was 48 to 80 % loaded. So 7 of 10 are above 1 s at the size this ADR first registered for M1.
M1, M2 and S1 pass at 800 cells a side, the size amendment 4 chose for the length of the tests; they say nothing about 1.5 million cells. I have not looked for the places.

**Mutations.**

| Mutation | Test | Caught |
|---|---|---|
| X1 | M1, M9 | yes, both |
| X2 | U1, M5 | yes, both |
| X3 | M4 | yes |
| X4 | M1 | yes |
| X5 (committed) | M2 | yes |
| X6 | M5 | survived, as amendment 2 expected |
| X7 | M6 | yes |
| X8 | M3 | yes |
| X9 | M5 | **survived** (amendment 6: a point of no return in `mkdirs` stood) |
| X10 (amendment 6) | M5 | yes, 84 of 200 torn |
| F-1034's at its new place | `r4_start_run_refuses_a_revision_with_an_error` | yes; the test fails because the server ends on an `expect` in `start_run` ("the check refuses"), not on its own comparison |

**Decision by the rule: partial.** Clause d is not met on large checks, and X9, which the rule asks to be caught, survived.

**Not run:** the ignored records of the existing test files; stops of writes at 1.5 million cells. **Deviations:** the size of the big case (amendment 4), B2 corrected (amendment 5), X10 (amendment 6).

**Size, actual:** partial; 0 further registrations; 2 heavy runs (P1, the 1.5 million cell measurements); 1 question for the maintainer; bytes read not counted.

## Open questions for the maintainer

1. `crates/rcfd-mcp/tests/case_revisions_f1034.mutation.patch` no longer applies, because the code it changes moved into `revisions.rs::pass`. (a) Replace it with the same mutation at the new place, which the same test catches (recommended); (b) take it out. Until the answer the item does not land.

## For the lead: roadmap entries

> F-1281: partial.

> Note: ADR 1370, 2026-12-23, partial: rcfd-mcp accepts notifications/cancelled and rcfd serve $/cancelRequest for a waiting request, for a running read and for a write until its first change; a cancelled request gets no answer, a cancelled write leaves the project folder byte for byte as before (5 of 5 tools), and the engine records each stop. At 640 000 cells every steady check and write stopped within 0.45 s (limit 1 s), over MCP, stdio and TCP. A client that never cancels gets the bytes of the base (3 recorded sessions, 10 starts), and baseline_hashes passes unedited. The 1 s is not kept at 1.5 million cells: a transient check stopped after 117 s, because its pressure-lag estimate (172 s, measured) has no place that looks for a cancel, and a steady check after up to 2.2 s.

> Gap: At 1.5 million cells the work does not stop within 1 s. Transient check: a cancel inside the pressure-lag estimate waits for its end (estimate 172 s, one stop 117 s, both measured); F-1303 closes this. Steady check: stops of 0.04 to 2.2 s, 7 of 10 above 1 s; no item covers this yet. Mutation X9 survived; X10, its corrected form, is caught. case_revisions_f1034.mutation.patch no longer applies and waits for the maintainer's answer.

> Follow-up F-1301, ADR 1372: Every cancel in the Studio reaches the engine. Deps F-1281. Acceptance: Every cancel in the Studio reaches the engine. The start of a project server can be aborted at any point and leaves no process and no lock. Creating and duplicating a case and the run-control actions use the one progress and cancel mechanism. For every operation over the threshold of F-832, listed in the ADR, a test cancels it part way and finds the project folder byte for byte as before.

> Follow-up F-1303: Cancel inside the pressure-lag estimate. Deps F-1281. Acceptance: A cancelled run.check of a transient case of 1.5 million cells stops within 1 s, wherever the cancel comes; baseline_hashes passes unedited.

> Follow-up F-1304: Cancel a running run_headless. Deps F-1281. Acceptance: A cancel of a running run_headless ends the run at the next step as stop_file does: the files already written stay and no answer is sent. An uncancelled run_headless gives the same answer and files as before, byte for byte.

> Follow-up F-1305: Cancel solid_run until its first write. Deps F-1281. Acceptance: A cancel of solid_run before its first write leaves the folder byte for byte as before and stops within a time registered in the ADR before the run, a single matrix factorisation excepted and named. An uncancelled solid_run gives the same answer and files as before.

## Addendum 2, 2026-12-23: `start_run` no longer panics when its two judgements disagree

The run of the F-1034 mutation in addendum 1 showed that `start_run` ended the server on an `expect` when the check refuses a case and its summary counts no error. It now returns error -32000 (internal) by name: "start_run: the check refuses the case, but its summary counts no error; no run was started". Nothing else changes, and without the mutation this branch is not reached.
Run again: `case_revisions_f1034` 7 of 7; `cancel_f1281` 9 of 9 (M1 with a longest stop of 370.5 ms, M2 5 of 5, M5 39 absent, 161 written, 0 torn). With the F-1034 mutation at its new place `r4_start_run_refuses_a_revision_with_an_error` now fails on its own comparison: 2 of 14 cases refused, 12 runs queued. The decision stays partial.

## Addendum 3, 2026-12-23: the merge with batch 20 and the F-1034 patch

**The open question is answered.** The lead relays the maintainer's answer of 2026-12-23, item 31: option (a). `crates/rcfd-mcp/tests/case_revisions_f1034.mutation.patch` now holds the same mutation at its new place, `revisions.rs::pass`. Nothing holds the item back any more.

**The mutation is caught.** On a scratch copy of the merged tree with F-1303 (e68f380a1) and this patch, `r4_start_run_refuses_a_revision_with_an_error` fails on its own comparison: 2 of 14 cases refused, 12 runs queued, as in addendum 2. A first run failed only because `rcfd` was not built beside the test; it says nothing and was made again with the binary.

**The merge.** `lead-batch20-1223` (3dd52149d) is merged. Where both sides had changed a place, both changes stand: the looks at the token (D2) and the changes of F-1223, F-1328 and F-1335 in `lib.rs`, `service.rs`, `sim.rs`, `validate_case.rs` and `runctl.rs`. On e68f380a1, which adds F-1303 to this branch's code, `cancel_f1281` passes 9 of 9, `case_revisions_f1034` 7 of 7, `cancel_lag_f1281`, `baseline_hashes`, `case_hashes_w48u`, `mesh_transform_w48u`, `docs_site` and the lib tests of `rcfd-core`, `-linalg`, `-mesh`, `-fv` and `-api` pass, and clippy of eight crates is clean. This branch alone was not built after the merge. Every tracked mutation patch applies on it.

The decision stays partial: the 1 s at 1.5 million cells comes with F-1303 (ADR 1384).

> Gap: At 1.5 million cells the work does not stop within 1 s by this item alone: a transient check waits for the end of its pressure-lag estimate (one stop 117 s, measured), and a steady check stopped after 0.04 to 2.2 s, 7 of 10 above 1 s. F-1303 (ADR 1384) closes both. Mutation X9 survived; X10, its corrected form, is caught.

## Amendment 7, 2026-12-23 (after a failure of M1 at full load, before the runs of the corrected tests): a sample that says nothing is taken again

M1 failed once in the batch gate, reported by the lead: at full load the uncancelled `read_residuals` took 14.8 s, against 3.6 to 4.5 s otherwise. The cancel goes out at 0.3 of that time, and the read had answered by then. Such a sample says nothing about a stop; the set-up takes the length of a call for constant on a shared machine (ADR 1384 amendment 5 found the same in its A2).

- **M1, M2, S1.** When a request had answered before its cancel was sent, its own duration is the new uncancelled time and the cancel is tried again, three times at most; after that the sample counts as missed. An answer after the cancel was sent is a miss at once, as before. In M2 the answered write has changed its project, so the next try gets a new project with the same files.
- **M5** has the same weakness with other signs: the 200 delays reach to twice the time of an edit, so a changed load can put nearly all of them before or behind the write. When fewer than 10 came to either side, the 200 are done again with a new time, three times at most. A torn edit counts in every round.
- No limit moves: 1000 ms, no answer, one record, no changed path, 0 torn, 10 and 10.
- **Not changed.** M4, M6, M7 and M8 wait for an event or have a request far longer than their fixed delay. M9 cancels at 0.3 of the build, about a tenth of the whole check, and its limit is made of the times it measured. G2 has no limit.
- **Runs.** M1 20 times under a load that is switched on and off, all must pass. M2, M5 and S1 5 times each under the same load. X5 (the committed patch) and X4 must be caught again.

## Addendum 4, 2026-12-23: results of amendment 7

All runs on ded9ffc9e, release build, 16 extra processes switched on and off every 20 s, other builds beside them.

| Test | Runs | Passed | Retakes needed |
|---|---|---|---|
| M1 | 20 | 20; `read_residuals` took 3.2 to 11.8 s; longest stop 232 ms (limit 1000) | 0 |
| M2, M5, S1 | 5 each | 5 each | 0 |

No run needed a retake, so these runs do not show that it works. A temporary edit of the tests, not committed, made the first cancel come late on purpose: the measured time times 5 in M1 and M2, times 0.02 in M5. All five samples of M1 and all five of M2 were then answered before their cancel, were taken again once and met their limits (M1: longest stop 28 ms). M5 had 199 cancels before the write and 1 after it, and in the second round 18 and 182, none torn. S1 uses the same function as M1 and was not forced.

The mutations are caught with the retakes in place: X5 (committed) by M2, 2 of 5; X4 by M1, 0 of 5, all answered; X1 by M1, 0 of 5, stops of 2.5 to 27 s.
