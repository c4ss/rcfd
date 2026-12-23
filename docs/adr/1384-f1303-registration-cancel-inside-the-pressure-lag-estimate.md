# ADR 1384: F-1303 registration: a check of 1.5 million cells stops within 1 s of a cancel

Status: **REGISTERED 2026-12-23, written before any code of F-1303 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1303-cancel-in-lag-estimate.md` ([the brief](briefs/f1303-cancel-in-lag-estimate.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1303-cancel-in-lag-estimate` on 2ebcb16e6 ("the base", the tip of F-1281, ADR 1370). Scratch folder `E:/projects/cfd/w49i-work/f1303-scratch`.

Size (agent): done; 0; 3; 0; 400000

## The acceptance, by clause

- **a.** A cancelled `run.check` of a transient case of 1.5 million cells stops within 1 s, wherever the cancel comes.
- **b.** A steady `run.check` of 1.5 million cells stops within 1 s wherever the cancel comes.
- **c.** `baseline_hashes` passes unedited; replies and results of an uncancelled check keep their bits (the lead's message).
- **d.** The cost of looking at the token is below 1 %, measured (the lead's message).

## Where the time goes: the profile

The stop has two parts: the time from the cancel to the next look at the token (the gap), and the time the unwinding takes to free what the work held. Both were measured on a scratch copy in which every look records its place and the time since the last one (`instrument.py`, `gaps_f1303.rs`), in the release build, 1225 x 1225 cells of `cavity_2d`, while other work loaded the machine to 46 to 96 %.

**Gaps of the base above 50 ms**

| From | To | Longest | Times | What runs there |
|---|---|---|---|---|
| `sim.rs` before the estimate | `sim.rs`, the next mesh build | 171 099 ms | 1 | the whole pressure-lag estimate (transient only) |
| `mesh.rs::validate`, cells | `sim.rs::build_mesh`, end | 3 527 ms | 2 | the end of `validate`, then the freeing of the cell, face and boundary lists of the mesh build |
| `mesh.rs::from_cell_faces`, loop over cells | the same loop | 773 ms | 732 gaps above 1 ms | one growth of the table of faces |
| `mesh.rs::from_cell_faces`, loop over faces | the same loop | 394 ms | 2932 gaps above 1 ms | one growth of the table of boundary faces |
| `mesh.rs`, boundary faces | `mesh.rs`, face lists | 374 ms | 2 | the patches from the table |
| `sim.rs::from_geometry` | the estimate or the next mesh | 158 ms | 1 | the solver's fields |
| `mesh.rs`, after the sort | boundary faces | 78 ms | 2 | owner and neighbour lists |
| `runctl.rs`, end | the end of the work | 58 ms | 1 | the report |

**Unwinding.** Nine cancels spread over the steady check (45.8 s) took 0.05 to 1.63 s, of it the unwinding 54 to 1600 ms: 366, 691, 1600, 66, 242, 345, 367, 1338 and 54 ms. The lists of the boundary faces (`specs`, `boundary_faces`, `boundary_order`: about 9 million small vectors for a mesh one cell thick) are not held in an `Aside`, so the request's own thread frees them.

**Inside the estimate** (looks added in the scratch copy at the places of D1)

The longest gap of the transient check is then 431 ms and no stop of nine is longer than 278 ms (81 986 looks, 207.8 s; load 21 to 96 %):

| From | To | Longest | Times | What runs there |
|---|---|---|---|---|
| AMG build, after the prolongator's transpose | after the product of matrix and prolongator | 431 ms | 4 | one sparse product on the finest level |
| `from_cell_faces`, loop over faces | the same loop | 411 ms | 2932 above 1 ms | one growth of the table of boundary faces |
| `from_cell_faces`, boundary faces | face lists | 382 ms | 2 | the patches from the table |
| the step's start | its first component | 235 ms | 1 | boundary values, gradient, copies |
| last power iteration | the next mesh build | 187 ms | 1 | the result, freeing the copy of the solver |
| pressure system assembled | first AMG cycle | 160 ms | 121 | the matrix form for the AMG, comparing it with the kept one, the first residual |
| a component | its Laplacian | 156 ms | 2 | one convection matrix |
| everything else | | at most 137 ms | | |

In sum over the estimate the largest parts are the AMG cycles (46.2 s in the gaps above 1 ms), the start of the 121 pressure solves (12.7 s), the 120 momentum solves (9.7 s) and the lag map between them (9.0 s).

With D3 to D5 in the same copy the steady check has a longest gap of 382 ms, and nine cancels stop after 3 to 32 ms, of it at most 21 ms unwinding (34.9 s for the whole check, against 45.8 s before at another load).

## Is the estimate itself needlessly slow?

Yes, for what it is used for. SV301 only asks whether the amplification reaches 1.3. The estimate always makes 60 power iterations with pressure solves to a relative 1e-7. In this case, printed per iteration in the scratch copy:

| Cells a side | Tolerance of the map's pressure solves | Time | Estimate | After 12 iterations |
|---|---|---|---|---|
| 160 | as today | 2.34 s | 0.09944 | 0.0959 |
| 160 | 1e-2 | 1.67 s | 0.09914 | 0.0957 |
| 640 | as today | 42.24 s | 0.29919 | 0.2890 |
| 640 | 1e-2 | 28.31 s | 0.29898 | 0.2889 |

A tolerance of 1e-2 takes a third off and changes the value by at most 0.3 %. After 12 of 60 iterations the value is within 4 % of the last one, and far from 1.3. Stopping when the answer to the question is settled would save about four fifths. Both change the number in the reply, so neither belongs here. I propose an item for it in the addendum.

## Design

- **D1. Looks inside the estimate and what it calls.** `cancel::point()` at: each iteration of `cg`, `bicgstab` and `gmres`; each level of an AMG build and the stages within a level; each visit of a level in an AMG cycle; before and after the assembly of a pressure system; in `PimpleSolver::step` each outer iteration, each velocity component (before the matrix, before the Laplacian, before its solve), each corrector and before the estimate; in the lag map each component, each corrector and after each pressure solve; each power iteration. No arithmetic is touched. A step of a real run passes the same places without a token, where a look is one read of a thread-local.
- **D2. What a stop inside a solver leaves.** The estimate works on a copy of the solver, which the unwinding drops with the simulation. The kept AMG hierarchy of the thread (ADR 1098) is replaced only after a build has finished, so an interrupted build leaves the old one, which is used again only for a matrix equal to its own bit for bit. Work that changes a session or files has begun its write (ADR 1370 D5), so a look never stops it.
- **D3. Freeing.** `Aside::leave(self)`: at the normal end of its use a collection is freed on a thread of its own if the request can be cancelled at all (a token is present), else here as before. The mesh build uses it for its lists of cells, faces and boundary faces, and the boundary lists become `Aside`s too, for the unwinding. The behaviour of a dropped `Aside` (ADR 1370 U2) does not change. The cost is that the freeing overlaps the next phase; the peak memory is recorded.
- **D4. One growth fewer.** The table of faces starts with room for two thirds of the listed faces, which is the number of distinct ones in a mesh one cell thick and more than a mesh with many layers has (one half). The table is only asked by key, never walked, so its size cannot change a result.
- **D5.** A look between the two loops at the end of `validate`.

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | b | steady, 1225 x 1225, through `rcfd-mcp`: 20 cancels of `check_case_headless` at (k + 0.5)/20 of its uncancelled time | each: no answer, `stopped_after_ms` at most 1000 | the acceptance | 0.4 s (longest gap) | 2.5 | code verification |
| A2 | a | the same for the transient case (`piso`, two correctors) | as A1 | the acceptance | 0.43 s (longest gap) | 2.3 | code verification |
| A3 | a, b | "wherever the cancel comes": the scratch instrument on the branch's code, both cases: the longest gap anywhere, and nine cancels spread over the check | the longest gap plus the longest unwinding of nine cancels at most 1000 ms, both | the acceptance | 0.70 s | 1.4 | code verification |
| A4 | a | fast test on the same path: transient, 160 x 160 cells, 20 cancels in the test's process | the longest stop at most a quarter of the time of the estimate alone | derivation: without looks inside it a cancel at its start waits for all of it; 20 cancels hit its first tenth | 0.02 of it | 12 | code verification |
| A5 | b | unit: a collection left under a token is freed on another thread, and on this one without a token | as stated | D3 | met | exact | code verification |
| A6 | c | replies of `check_case_headless` and `check_case_mesh`, base against branch: the 24 case files of `cases/` and `example-projects/`, and a cavity with `piso`, `pimple` with bdf2, consistent correctors, and one that is refused | equal bytes | the lead's message | equal | exact | unchanged default output |
| A7 | c | unedited: `baseline_hashes`, `case_hashes_w48u`, `mesh_transform_w48u`, `f885_kept_gradient_lag`, `lag_follow_f1273`, `sliding_lag_f1269`, `w35b_lag_check`, `w36b_lag_known`, `cancel_f1281`, `cancel_lag_f1281`; lib tests of `rcfd-core`, `-linalg`, `-mesh`, `-fv`, `-api` | pass | rule 3 | pass | exact | unchanged default output |
| A8 | d | the cost of looking: the number of looks times the time of one look (10 million looks timed, with and without a token), over the time of the work: both checks at 1225, and a run of 200 steps of `piso` on 32 x 32 cells without a token | below 1 %, all three | the lead's message | 0.1 % | 10 | code verification |
| A9 | c | peak memory of the uncancelled steady check at 1225, base and branch; time of both checks in pairs | recorded, no limit | D3 | – | – | code verification |
| Q1 | rule 7 | fmt, clippy `-D warnings` of the crates touched, `docs_site`, every tracked mutation patch applies but the F-1034 one, the proposal check, `process_report.py --check` | as stated | rule 7 | met | exact | code verification |

A1, A2, A3, A6, A8 and A9 are ignored records, run once; A4 and A5 run in the suite.

**Mutations.** Y1, no look in the solver iterations and AMG cycles, in the power iterations and the lag map (A4 must fail). Y2, `leave` drops here (A5). Y1 is committed as `cancel_inside_lag_f1303.mutation.patch`.

**Decision rule.** Done if A1 to A8 and Q1 hold on one commit and both mutations are caught; else partial. A9 does not decide.

**Not covered.** Meshes from files and the solid build (ADR 1370), device solves, meshes above 1.5 million cells, checks with sliding, overset or adaptive meshes, writes. A single AMG level, a single matrix assembly or a single sort is not interrupted.

## Amendment 1 (2026-12-23, before any registered run but A4 and A5)

- **Y1 as registered is too narrow.** The lag map solves its pressure systems with `solve_pressure_src`, which looks before and after the assembly of each system (D1). With those two looks left in, a cancel waits for one of about 120 pressure solves, not for the estimate, so A4 would pass on the mutant. Y1 therefore also takes out the two looks in `pressure.rs`. A4 and its limit do not change.
- **A6 in projects.** `check_case_mesh` needs a project. The files of `cases/` and the five cavities are copied into a new project, and the three example projects are used as they are. Each file is asked for both checks: 58 replies.
- **A4 and A5** ran once on the uncommitted code, which is the committed one: A4 longest stop 10 ms (limit 612 ms), A5 met. They run again on the final commit with A7.

## Amendment 2 (2026-12-23, after A1, A2, A4 to A7, before the other runs)

A6 ran once and met its limit (58 of 58 replies equal), but none of its replies carries SV301. The number of the estimate appears in a reply only at 1.3 or above, so A6 says nothing about that number. An additional check closes this:

- **A10** (clause c, code verification, limit: equal bytes, source: the lead's message). Base against branch, a cavity with PIMPLE and one corrector (the unstable set-up of ADR 0077 C2) at 32, 64 and 96 cells a side and Courant numbers 4, 6 and 8: the reply of `check_case_headless`, and the `pressure_lag` event of a run of two steps, which holds the estimate at full precision. At least 6 of the 9 replies must carry SV301 and at least 6 of the 9 runs an event, or the check says nothing. Script `a10.py` in the scratch folder.

A10 decides like A6.

## Amendment 3 (2026-12-23, after the run of A10, before the corrected run)

A10 ran once. All 9 run events are equal and hold the estimate (2.25 to 32.57), but none of the 9 equal replies carries SV301, where at least 6 were registered: that rule is made only for two correctors or more, and the set-up has one. The reply half of A10 is defective. The corrected set-up:

- **A10b.** Base against branch, `check_case_headless` of `example-projects/wind-tunnel/cases/cylinder-re100.toml` with `nx = 64`, `ny` 192, 256 and 320, and `dt` 1/128, 1/64 and 1/32. ADR 0160 P2 finds SV301 on the one with 256 and 1/64. Limit: all 9 replies equal in bytes, and at least 3 of them with SV301. Script `a10b.py`. A10b decides in place of the reply half of A10.

## Amendment 4 (2026-12-23, before the repeated runs)

All registered checks have run on 9f672a774 and its instrumented copy and met their limits; the numbers go into the addendum. Q1 then found that `crates/rcfd-api/tests/f885_check_h_outer_record.mutation.patch` no longer applies: the look at the start of an outer iteration (D1) stands in the lines it is anchored to. The patch is not edited. The look moves past the hook's block, a few lines down in the same iteration. The decision rule asks for all checks on one commit, so A1 to A8, A10 (its event half), A10b, Y1 and Y2 run once more on the commit with the moved look, with the limits as they are. Both sets of numbers are reported and both must meet the limits. A9 decides nothing and is not repeated.

## Amendment 5 (2026-12-23, after the repeated A2, before the corrected run)

The repeated A2 missed. At its start a check took 423 s, under full load, and the places of the 20 cancels are fractions of that one time. Then the load fell, the check became shorter than the later places, and it had answered before the cancel was sent. Those rows say nothing about a stop. The 14 cancels that met a running check all stopped it, after 792 ms at the longest. The set-up is defective: it takes the length of the check for constant on a shared machine. The run stays recorded as missed and its test stays as it is.

- **A2b** (in place of the repeated A2; same case, same 20 places, same limit). When a check has answered before its cancel was sent, its duration becomes the new uncancelled time and the same place is tried again, three times at most. An answer after the cancel was sent counts as missed, and so does a place without a stop after three more tries. Every retake is printed. Test `a2b_a_transient_check_stops_anywhere_at_a_changing_load`; A1 and A2 take no retakes.

## Addendum 1: results (2026-12-23)

All numbers are measured in the release build on the shared machine, which was 64 to 100 % loaded. "First" is 9f672a774, "final" is the library code of 62d2a07a1 (amendment 4: one look moved). cf76d7314 adds only the test of A2b.

| Check | Limit | First | Final | Met |
|---|---|---|---|---|
| A1 steady, 20 cancels | each at most 1000 ms, no answer | 20 of 20, longest 25 ms (check 37.1 s) | 20 of 20, longest 357.9 ms (55.5 s) | yes |
| A2 transient, 20 cancels | the same | 20 of 20, longest 394.6 ms (218.4 s) | **14 of 20**: the other 6 came after the answer; longest 791.8 ms (423.1 s) | first yes, **final no** (set-up, amendment 5) |
| A2b, in place of the final A2 | the same | – | 20 of 20, longest 584.4 ms (331.6 s, 1 retake) | yes |
| A3 steady, longest gap + longest unwinding | 1000 ms | 393 + 5 = 398 ms | 370 + 34 = 404 ms | yes |
| A3 transient | 1000 ms | 433 + 178 = 611 ms | 411 + 278 = 689 ms | yes |
| A4 fast test | a quarter of the estimate | 18 ms (limit 706) | 62 ms (limit 2741) | yes |
| A5 unit | freed aside only under a token | yes | yes | yes |
| A6 replies against the base | equal bytes | 58 of 58 | 58 of 58 | yes |
| A7 unedited tests | pass | all | all; 448 lib tests, `baseline_hashes` 3 of 3, `cancel_f1281` 9 of 9 | yes |
| A8 cost, run of 200 steps on 32 x 32 | 1 % | 0.006 % (26 245 looks, 1.20 ns, 0.49 s) | 0.004 % (26 245 looks, 0.64 ns, 0.43 s) | yes |
| A8 cost, checks at 1225 | 1 % | below 0.0001 % (26 826 and 81 986 looks) | the same | yes |
| A10 run events | equal, at least 6 not empty | 9 of 9, all with the estimate | 9 of 9 | yes |
| A10 replies | at least 6 with SV301 | 9 of 9 equal, **none with SV301** | the same | **no** (set-up, amendment 3) |
| A10b replies | equal, at least 3 with SV301 | 9 of 9, 9 with SV301 | 9 of 9, 9 with SV301 | yes |

**A9** (recorded, first commit, load 97 to 100 %, base against branch in pairs). Steady check: 46.3, 44.7 and 47.5 s against 36.6, 38.1 and 37.1 s; peak working set 3.69 against 3.33 GB. Transient check: 229.8 and 240.7 s against 222.3 and 218.6 s; 4.02 against 3.67 GB. Freeing aside does not raise the peak.

**The machine during the repeated A2.** It ran from 08:03 to 09:22. The Studio phase of a push run went on beside it from about 08:42 to 09:11, so the two disturbed each other's times. The load fell in that time, which is what made its later cancels come too late.

**Mutations.** Y1 (committed, as amendment 1 widened it) is caught by A4: longest stop 5506 ms (limit 768) and 1899 ms (limit 684). Y2 is caught by A5, both times.

**Q1.** fmt and clippy of the six crates are clean. Every tracked mutation patch applies but `case_revisions_f1034.mutation.patch`, which waits for the maintainer (ADR 1370). `docs_site` passes. `roadmap_proposals.py check` answers `unknown-item`, because F-1303 is not in the roadmap of this base. `process_report.py --check` names only `docs/adr/index.md` as not current, which is the lead's.

**Deviations:** amendments 1 to 5. A8's times of the work come from the instrumented copy, where the instrument lengthens them; the margin is above 100.

**Not run:** the ignored records of the existing test files; Y1 as first registered; stops of `mesh.check` alone at 1.5 million cells (its work is part of both checks).

**Decision by the rule: done.** On the final library code A1, A2b, A3 to A8, A10's events, A10b and Q1 hold, and both mutations are caught. The final A2 itself missed; A2b, registered before its run, decides in its place.

**Size, actual:** done; 0; 8 heavy runs, where 3 were registered (A1 twice, A2 with A2b three times, A3 twice, A9); 0; bytes read not counted.

## Open questions for the maintainer

None from this ADR. The question on the F-1034 patch stands in ADR 1370.

## For the lead: roadmap entries

> F-1303: done.

> Note: ADR 1384, 2026-12-23, done: a cancelled check of 1.5 million cells (1225 x 1225) stops within 1 s wherever the cancel comes. Steady, 20 cancels spread over the check: the longest stop 0.36 s; transient: 0.79 s over three runs (F-1281 measured up to 2.2 s and 117 s). The longest time between two looks at the cancel plus the longest unwinding is 0.40 s steady and 0.69 s transient. The pressure-lag estimate, the pressure solves and the AMG build now look for a cancel, and large lists of the mesh build are freed on another thread. Replies of uncancelled checks have the bytes of the base (58 of 58, and 9 of 9 that carry SV301), baseline_hashes passes unedited, and looking costs below 0.01 % of the time.

> Follow-up: Stop the pre-run pressure-lag estimate when its question is settled. Deps F-1303. Acceptance: In a check of a transient case of 1.5 million cells the pressure-lag estimate takes at most a third of the time it takes today, measured in pairs on the same machine. SV301 is given for the same cases as before on the set-ups of ADR 0154, ADR 0160 and ADR 1384 A10b, and where it is given its number differs by at most 5 %. The adaptive corrector control and the in-step check keep their bits; baseline_hashes passes unedited.

## Amendment 6 (2026-12-23, at the merge of lead-batch20-1223, before the runs on the merged tree)

F-1335 (ADR 1408) is on that branch: a check now ends its pressure-lag estimate early when SV301 is out of the question, after 5 instead of 60 iterations for the case of A4. A quarter of the full estimate, the limit of A4 so far, is then longer than the estimate a check makes, and Y1 would no longer be caught.

- **A4** takes its limit from the estimate a check makes: a quarter of the time of `pressure_lag_settled()`. The rest of the test stays. Estimate: about 0.3 s for that estimate, so a limit of about 70 ms, against stops of 10 to 18 ms.
- **Y1** is the same mutation. Its patch is made again, because ADR 1408 changed lines beside one of its hunks. A4 must fail with it.
- Run again on the merged tree: A4 with and without Y1, A5, A7 and `cancel_f1281`. The 1 s at 1.5 million cells is not measured again: no look and no freeing changed, and a check makes less of the same work.

## Amendment 7 (2026-12-23, after the run of A4 by amendment 6, before the corrected run)

A4 by amendment 6 ran once on the merged tree (e68f380a1) and met its limit, but closely: longest stop 248 ms, limit 362 ms, estimate 1.45 s, on a machine at 100 % load. A stop on a loaded machine takes about as long as a tenth of so short an estimate, so the test could fail later without a fault in the code.

- **A4b.** The same test with `dt = 0.2` instead of 0.002. SV301 is given for this case (amplification 1.78, found with `rcfd run --check-only`), so the check makes all 60 iterations and a cancel has more to wait for; the check takes about five times as long. The limit stays a quarter of the estimate a check makes, and at least 10 of 20 cancels must stop it. A4b takes the place of A4 in the test file and in the decision; it was never on main. Y1 must fail it.

## Amendment 8 (2026-12-23, after the runs of A4b, before the corrected run)

A4b ran once with and once without the looks, at 100 % load. It met its limit (longest stop 110 ms, limit 3475 ms) and Y1 failed it (16 529 ms, limit 3274 ms), but it took 169 s, and rule 7 asks for at most about two minutes in a test of the suite.

- **A4c.** The same test on 80 x 80 cells with `dt = 0.8`. SV301 gives the same amplification, 1.78, so all 60 iterations are made on a quarter of the cells. Limit and count stay. A4c takes the place of A4b. Y1 must fail it.

## Addendum 2: results on the merged tree (2026-12-23)

`lead-batch20-1223` (3dd52149d) and the merged F-1281 branch are in. The code checked is e68f380a1; after it only the test file of A4 and the records changed. The machine was at 100 % load.

| Check | Limit | Measured | Met |
|---|---|---|---|
| A4 by amendment 6 | a quarter of the estimate a check makes | longest stop 248 ms (limit 362), 16 of 20 stopped | yes |
| the same with Y1 | must miss | 1395 ms (limit 411) | caught |
| A4b (amendment 7) | the same | 110 ms (limit 3475), 19 of 20; took 169 s | yes |
| the same with Y1 | must miss | 16 529 ms (limit 3274) | caught |
| A4c (amendment 8), the test in the suite | the same | 20 ms (limit 309), 19 of 20; took 16 s | yes |
| the same with Y1 | must miss | 1118 ms (limit 370) | caught |
| A5 and the lib tests of `rcfd-core`, `-linalg`, `-mesh`, `-fv`, `-api` | pass | 57, 23, 82, 119 and 178 pass | yes |
| A7, its named test files, and `lag_stop_f1335`, `tet_limit_key_f1328` | pass | all pass; `cancel_f1281` 9 of 9 | yes |
| Q1 | as registered | fmt and clippy of eight crates clean, `docs_site` passes, every tracked mutation patch applies, the F-1034 one now too (ADR 1370 addendum 3) | yes |

Not run again: A1 to A3, A6 and A8 to A10b at 1.5 million cells (amendment 6 gives the reason), and Y2, whose code did not change.

The follow-up in addendum 1 is F-1335, done under ADR 1408, and is taken out of the proposal file. The decision stays done.

## Amendment 9 (2026-12-23, after a failure of M1 of ADR 1370 at full load, before the runs of the corrected test)

A4 has the weakness of ADR 1370 amendment 7 in a mild form: its 20 cancels are spread over a time measured once, and at least 10 must meet a running check. If the load falls by more than half in between, fewer do. A check that ended before its cancel now gives the new time, and the same place is tried again, three times at most. The limit on the stop, a quarter of the estimate, and the count of 10 do not move. A1 and A2 are records with one take by registration and stay; A2b has the retakes. A4 is run 5 times under a load that is switched on and off; Y1 (the committed patch) must be caught again.

## Addendum 3 (2026-12-23): results of amendment 9

A4 passed 5 of 5 runs under the switched load, without a retake. With the measured time multiplied by 4 on purpose (a temporary edit, not committed) it took the late places again and passed: 20 of 20 cancels stopped the check, the longest after 12 ms (limit 319 ms). Y1 (committed) is caught: longest stop 1680 ms, limit 348 ms.
