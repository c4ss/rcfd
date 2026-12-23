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
