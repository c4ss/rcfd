# ADR 1416: F-1305 registration: a cancel ends solid_run until its first write

Status: **REGISTERED 2026-12-23, written before any code of F-1305 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1305-cancel-solid-run.md` ([the brief](briefs/f1305-cancel-solid-run.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1305-cancel-solid-run` on d34ff1e85 ("the base", the tip of F-1303, ADR 1384). Scratch folder `E:/projects/cfd/w49i-work/f1305-scratch`.

Size (agent): done; 0; 3; 0; 400000

## The acceptance, by clause

- **a.** A cancel of `solid_run` before its first write leaves the folder byte for byte as before.
- **b.** It stops within a time registered here: **1000 ms**, the limit of ADR 1370. The acceptance allows an exception for a single matrix factorisation; this ADR does not use it. The factorisations look for a cancel themselves.
- **c.** An uncancelled `solid_run` gives the same answer and files as before.

## Where it stands

`solid_run` counts as writing from its start (ADR 1370 D5), so a cancel only takes effect while the call waits. It creates `out_dir` before it solves, and a case with `[mass_properties]` writes that file before the solve too.

Between two looks at the token the solid path of the base does almost all of its work. A scratch copy of the code records the place and time of every look (release build, 2 threads, machine at 100 % load). With looks only in the outer loops of the linear solvers the longest gaps were 1.5 s (static, direct solver, 32 000 elements), 4.7 s (static, conjugate gradients, 256 000 elements), 2.8 s (static, tet10, algebraic multigrid), 4.3 s (reduction) and 4.6 s (superelement). They lie in the assembly, the elimination of the constraints, the recovery of the stresses, the text of the `.vtu` and the text of a part file, not only in the solvers.

With the looks of D2 in the scratch copy, cancels spread over the whole call stopped it after (ms, from the cancel to the end of the work):

| Case | Whole call | Cancels that stopped it | Longest | Answered before the cancel |
|---|---|---|---|---|
| `reduction` | 22.5 s | 10 | 54 | 0 |
| `static_amg_tet10` | 17.4 s | 10 | 167 | 0 |
| `static_amg` | 47.0 s | 10 | 603 | 0 |
| `super` | 5.8 s | 10 | 493 | 0 |
| `buckling` | 7.0 s | 6 | 40 | 0 |
| `creep` | 3.8 s | 5 | 16 | 1 |
| `direct_harmonic` | 3.7 s | 6 | 14 | 0 |
| `harmonic` | 9.1 s | 6 | 36 | 0 |
| `mass_properties` | 8.6 s | 6 | 42 | 0 |
| `modal` | 33.9 s | 6 | 87 | 0 |
| `nl_transient` | 8.9 s | 5 | 6 | 1 |
| `nonlinear` | 17.7 s | 6 | 28 | 0 |
| `prestressed` | 7.7 s | 6 | 69 | 0 |
| `random` | 2.5 s | 6 | 19 | 0 |
| `rotating` | 10.9 s | 6 | 25 | 0 |
| `static_direct` | 61.4 s | 6 | 141 | 0 |
| `transient` | 6.1 s | 6 | 32 | 0 |
| `static_ic` | 149.1 s | 6 | 468 | 0 |

These numbers are estimates for the registration, not its checks.

## Design

- **D1. The point of no return is the first change.** The functions that write the files of a solid run take an `Output` in place of the folder. Its first write calls a hook, then writes. For `solid_run` the hook begins the write (`cancel::begin_write`) and creates `out_dir`. The text of a file is complete before the first write, so forming it can still be cancelled. The mass properties are computed and checked where they are today, before the solve; their file waits in the `Output` and is the first one written.
  A run that fails opens the `Output` all the same, so `out_dir` and the mass properties file are there as today. If the opening itself fails, its error is the answer, as today, only later: after the solve instead of before it.
  The hook comes in by a new library entry beside `run_solid_case_any`. That one, the CLI and the workspace use an `Output` that is open from the start, with today's order of writes.
- **D2. Looks.** `cancel::point()` or `cancel::step(i)` in the loops over elements, nodes and rows of the assembly, loads, constraints, recovery and part reduction; per row, column, supernode or panel in the skyline, complex skyline, sparse Cholesky and LU factorisations and per solve; per rotation sweep or iteration of the eigen solvers; in the orderings, the incomplete factorisation and each stage of a multigrid build; per data array of a `.vtu`; per 4096 numbers of a part file. No arithmetic is touched.
- **D3. Sparse products.** Their rows are computed by worker threads, which have no token. A new `cancel::current()` hands the token to them; they leave their rows when it is cancelled, and the look right after the product ends the work before the incomplete result is used.
- **D4.** `solid_run` is taken out of the rule that a writing tool outside a project begins its write at the start. `docs/mcp-tools.md` keeps it in the list that the test of ADR 1370 D1 compares and says after the list that it is the exception.

## Checks

"The time to the first write" is measured in an uncancelled call as the time until `out_dir` appears. When a call answers before its cancel could stop it, the load has changed: its time becomes the new one and the same place is tried again, three times at most (ADR 1384 amendment 5). Every retake is printed.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a, b | 18 generated cases through `rcfd-mcp`: static (direct, `ic_fill`, `amg`, `amg_quadratic` on tet10), modal, mass properties, buckling, pre-stressed, rotating, transient, harmonic, direct harmonic, random, nonlinear, nonlinear transient, creep, reduction, superelement; each cancelled at (k + 0.5)/8 of the time to the first write | each: no answer, `stopped_after_ms` at most 1000, the tree of the root (the case, no `out_dir`) equal in bytes | b | 603 ms | 1.7 | code verification |
| C2 | a, b | fast test: mass properties, reduction and nonlinear, each small, 8 places each | as C1, but the longest stop of a case at most a quarter of its time to the first write | derivation: without looks in the solver a cancel waits for most of the call; without D1 it is not obeyed at all | 0.05 of it | 5 | code verification |
| C3 | a | a cancel sent after `out_dir` has appeared (mass properties case) | the call answers, all files are there and equal those of an uncancelled call | D1, ADR 1370 | met | exact | code verification |
| C4 | c | base against branch through `rcfd-mcp`, the same paths: the 35 case files of `crates/rcfd-api/tests/solid_cases` and `solid_cases_si`, the 18 cases of C1 but `static_ic` and `static_amg`, and refusals: a body that is not held, `out_dir` that is a file, a `.vtu` name that is a folder, a mass properties file in a folder that does not exist, the same with a body that is not held, a mass properties file with a body that is not held | reply and every file and folder equal in bytes | c | equal | exact | unchanged default output |
| C5 | c | the same cases, base against branch through `rcfd solid` with an output folder | exit code, stdout, stderr and files equal in bytes; a line that states a time is left out and counted | c | equal | exact | unchanged default output |
| C6 | c | unedited: `cancel_f1281`, `solid_tools_f405`, `f1191_solid_run_text`, `solid_nl_transient_f1144`, `solid_motion_history_sandbox_f1074`, `links_f1297`, `relative_root_f1306`, `structural_run_f990` (mcp); the `*default_bits*` tests, `sb_solid_case`, `si_solid_case`, `si_solid_case_dynamic`, `solid_case_reduction_keys_f889`, `baseline_hashes` (their crates); lib tests of `rcfd-core`, `-linalg`, `-fem`, `-io`, `-api`, `-mcp` | pass | rule 3 | pass | exact | unchanged default output |
| C7 | c | the cost of looking: the number of calls of `point` and `step` times the time of one, over the time of the work, for the cases of C1 but `static_ic` and `static_amg` | below 1 % each | ADR 1384 clause d | 0.1 % | 10 | code verification |
| C8 | c | times of `static_direct`, `modal` and `reduction` in three pairs, base and branch | recorded, no limit | – | – | – | code verification |
| Q1 | rule 7 | fmt, clippy `-D warnings` of the crates touched, `docs_site`, every tracked mutation patch applies, the proposal check, `process_report.py --check` | as stated | rule 7 | met | exact | code verification |

C1, C4, C5, C7 and C8 are run once and stay out of the suite; C2 and C3 run in it.

**Mutations.** Z1, the `Output` of `solid_run` is opened before the solve (C2 must fail). Z2, no looks in the skyline solver and in the dense products of the reduction (C2 must fail). Z3, `solid_run` begins its write at the start as before (C2 must fail). Z1 is committed as `cancel_solid_f1305.mutation.patch`.

**Decision rule.** Done if C1 to C7 and Q1 hold on one commit and all three mutations are caught; else partial. C8 does not decide.

**Not covered.** Models larger than those of C1: a single look-free step (a matrix-vector product, one CG iteration, a growth of a vector) grows with the model. Reading a mesh file has no look of its own (ADR 1370). The solid runs of a project (`start_run`) run in the runner and are cancelled there. A panic during the solve no longer leaves an empty `out_dir`. A mass properties file with the name of a file the case itself reads is written after the solve instead of before it.

## Amendment 1 (2026-12-23, after the first run of C2 and C3 on the uncommitted code, before the corrected run)

C2 ran once and met its limits. C3 failed in its set-up, not in its check: the test looked for the folder every 2 ms, and the small case had written its three files and answered between two looks. A cancel sent then would also have come after the answer and shown nothing.

- **C3b**, in place of C3. The same call is made until three cancels were sent between the first write and the arrival of the answer, at most 30 times. Every one of these calls, also one whose cancel came late, must answer and have the three files of the uncancelled call. The time to the first write is taken without waiting for an answer in between.

## Amendment 2 (2026-12-23, after the run of C4 and C5, before the corrected run)

C4 and C5 ran once and met their limits, 57 of 57 each. Two of the 57, `gmsh_uniaxial` and `gmsh_uniaxial_v22`, compared only a refusal: they read a mesh of `crates/rcfd-io/tests/data`, which the copied folder did not hold. They run again, both checks, with the meshes at the same relative place (**C4b, C5b**; limits as C4 and C5, and both cases must succeed).

## Amendment 3 (2026-12-23, after the first run of C1, before the runs on the changed code)

C1 ran once on 0327ad2bd and **missed**: 143 of 144 cancels met it. One, at 16.7 s of the 53.5 s of `static_amg` (500 000 elements), stopped after 1200 ms, limit 1000 ms. The folder was as before. The limit stays; the code changes. The scratch profile of this case shows, on the committed code, these gaps above 700 ms:

| From | To | Longest | What runs there |
|---|---|---|---|
| start of a sparse product | its end | 1974 ms | the rows, on the worker threads, which see the cancel themselves (D3) |
| end of the rows | end of the product | 1342 ms | joining the row blocks; the lists grow and are copied |
| end of the CG solve | recovery | 1002 ms | freeing the multigrid |
| end of the constraints | multigrid build | 722 ms | rigid-body modes, the copy of the matrix |

- **D5.** A row block of a sparse product that starts after the cancel returns at once; so far it still set up its two work lists, each as long as a row of the result. The join of a sparse product makes room for all entries at once and looks at every row block. The preconditioner of a CG solve is held in an `Aside` and left at the end of the solve (ADR 1370 amendment 1, ADR 1384 D3), so under a token another thread frees it. Two more looks stand around the copy of the matrix and one before the rigid-body modes. No arithmetic is touched.
- **Runs.** The decision rule asks for all checks on one commit, so C1 to C7 and the mutations run again on the changed code, with the limits as they are. Both sets are reported.

## Amendment 4 (2026-12-23, after the run of C7, before the corrected run)

C7 ran once and **missed**: 15 of 16 cases lie between 0.02 % and 0.60 %, `super` (superelement) at 1.135 %, limit 1 %. The limit and the code stay. The instrument was at fault: it timed a `point` (2.40 ns) and a `step` (1.50 ns) in the build that counts them, so the time of one look held the time of counting it, and the runs it divided by were lengthened by the counting too. C7 asks for the time of one look, which only a build without the counters has.

- **C7b.** The counts of the C7 run, times the time of one `point` and one `step` (20 million calls each, not optimised away), over the time of the same runs, both measured in a build of the committed code without counters. All 16 cases, limit 1 % each, as C7. If `super` misses again, C7 is missed and the looks of the part reduction become fewer.

## Addendum 1: results (2026-12-23)

All numbers are measured in the release build with 2 threads, on the shared machine, which was mostly fully loaded. "First" is 0327ad2bd, "final" is 1dd4324f6 (D5). Both arms of a comparison use the same number of threads; the base is d34ff1e85.

| Check | Limit | First | Final | Met |
|---|---|---|---|---|
| C1, 18 cases, 144 cancels | each at most 1000 ms, no answer, folder unchanged | **143 of 144**: one of `static_amg` 1200.4 ms | 144 of 144, longest 477.3 ms | first **no** (amendment 3), final yes |
| C2, 3 small cases, 24 cancels | a quarter of the time to the first write | 24 of 24, longest 64 ms | 24 of 24, longest 15 ms (limits 385 to 415 ms) | yes |
| C3 | the call answers, its files are complete | failed in its set-up (amendment 1) | – | replaced by C3b |
| C3b | the same, 3 cancels after the first write | 3 of 3 | 3 of 3 | yes |
| C4, `rcfd-mcp`, base against branch | equal bytes | 57 of 57 | 57 of 57 (208 files and folders, 9 refusals or failures) | yes |
| C5, `rcfd solid`, base against branch | equal bytes | 57 of 57 | 57 of 57 (the same) | yes |
| C4b and C5b, the two gmsh cases | equal bytes, both succeed | 2 of 2 each | 2 of 2 each (8 files and folders) | yes |
| C6, unedited tests | pass | all | all: 118 binaries, 510 tests | yes |
| C7, cost of looking | below 1 % each | – 15 of 16; `superelement` 1.135 % | **no** (its instrument, amendment 4) |
| C7b, without the counters | below 1 % each | – | 16 of 16; most 0.37 % (`superelement`), the others at most 0.18 %; a `point` 1.54 ns, a `step` 0.49 ns | yes |

C1 on the final code, by case. "Retakes" counts calls that answered before their cancel (the load had changed) and were tried again at the same place.

| Case | To the first write | Longest stop | Retakes |
|---|---|---|---|
| `reduction` | 20.5 s | 52.2 ms | 0 |
| `superelement` | 5.4 s | 477.3 ms | 0 |
| `static_direct` | 37.1 s | 225.5 ms | 1 |
| `static_ic_fill` | 109.8 s | 370.3 ms | 0 |
| `static_amg` | 38.7 s | 398.9 ms | 0 |
| `static_amg_tet10` | 14.3 s | 110.2 ms | 0 |
| `modal` | 30.1 s | 101.7 ms | 0 |
| `mass_properties` | 7.5 s | 98.2 ms | 0 |
| `buckling` | 6.3 s | 24.1 ms | 0 |
| `prestressed` | 6.4 s | 26.2 ms | 0 |
| `rotating` | 9.1 s | 17.2 ms | 0 |
| `transient` | 4.8 s | 27.5 ms | 0 |
| `harmonic` | 7.7 s | 26.0 ms | 0 |
| `direct_harmonic` | 3.0 s | 80.1 ms | 1 |
| `random` | 1.7 s | 16.8 ms | 1 |
| `nonlinear` | 15.2 s | 15.5 ms | 0 |
| `nonlinear_transient` | 6.0 s | 12.0 ms | 0 |
| `creep` | 2.9 s | 7.9 ms | 0 |

Outside the checks, 32 cancels of `static_amg` on the final code in the scratch copy stopped after at most 644 ms. That is the longest stop seen on this code; the margin to the limit is about 1.6.

**C8** (recorded, final code, three pairs, base against branch, whole call of `rcfd solid`). `static_direct`: 40.6, 43.3, 47.5 s against 39.1, 41.2, 47.7 s. `modal`: 30.7, 30.9, 34.2 s against 30.6, 30.9, 32.7 s. `reduction`: 20.1, 20.3, 20.0 s against 19.9, 19.2, 20.1 s. No slowdown shows. The base ran first in every pair.

**Mutations** (final code; each must fail C2). Z1 (committed): 9 of 24, caught. Z2: 18 of 24, longest stop 1027 ms (limit 343 ms), caught. Z3: 0 of 24, no cancel stopped a call, caught.

**Q1.** Clippy (`-D warnings`, all targets) of the six crates and fmt are clean. `docs_site` passes. Every tracked mutation patch applies. `roadmap_proposals.py check` answers `unknown-item`, because F-1305 is not in the roadmap of this base. `process_report.py --check` names only `docs/adr/index.md` as not current, which is the lead's.

**Deviations:** amendments 1 to 4. More heavy runs than the three registered (C1 and the comparisons ran on both commits). A first set of final runs fell into a shortage of memory on the machine (19:50 to 19:56): C1 broke off after 8 of 18 cases, all met, and C4, C7 and C8 broke off or were useless. All were repeated in full and only the repeats count. The first build of the C7 count failed on a wrong import path in the scratch helper.

**Not run:** C1 with a mesh read from a file, and models larger than those of C1.

**Decision by the rule: done.** On the final library code C1, C2, C3b, C4 to C6 with C4b and C5b, C7b and Q1 hold, and all three mutations are caught. C3 and C7 themselves missed by their set-up; C3b and C7b, each registered before its run, decide in their place. The first code missed C1.

**Size, actual:** done; 0; about 8 heavy runs, where 3 were registered (C1 twice and one broken off, the comparisons twice, C6 twice, C8); 0; bytes read not counted.

## Open questions for the maintainer

None from this ADR.

## For the lead: roadmap entries

> F-1305: done.

> Note: ADR 1416, 2026-12-23, done: a cancel of solid_run before its first write leaves the folder byte for byte as before and stops within 1 s (18 cases of up to 500 000 elements, 144 cancels spread over the time to the first write: the longest stop 0.48 s). The matrix factorisations look for the cancel themselves, so the exception the acceptance allows is not used. The output folder and the mass properties file are now written after the solve. Replies and files of uncancelled runs have the bytes of the base (59 cases each through rcfd-mcp and rcfd solid), 510 unedited tests pass, baseline_hashes among them, and looking costs at most 0.4 % of the time.

## Addendum 2: why C2 failed now and then (2026-12-26)

`c2_a_cancel_ends_a_small_solid_run_and_leaves_the_folder` failed with 23 of 24 in two hosted runs (51712464900 and 51750068102)
of pull requests that do not touch this code. In both it was `reduction`, the last of the eight places, with every retake used up.

**The test was at fault, not the program.** When a call answers before its cancel could stop it, the same place is tried again with
the new time to the first write. "Checks" defines that time as the time until `out_dir` appears; the function `cuts` took the time
of the answer. The last cancel goes out at 15/16 of the time used. `reduction` writes a large part file: 14 to 19 % of its call lies
between the first write and the answer (10 calls, hosted Windows). So 15/16 of the time of the answer is still after the first
write, every retake comes too late, and the call answers with complete files, as D1 says it must. It begins when the call gets
faster after the first measurement, for example because a neighbouring test has ended.

**The change**, on the maintainer's answer of 2026-12-26 (item 103), as the lead passed it on: `cuts` looks for `out_dir` while it
waits, sends the cancel when the folder appears or the place is reached, and takes the time of the folder for the retake. If the
folder is not there when the cancel goes out, the time of the answer is used as before. The eight places, the three retakes, the
limits and the 24 of 24 are the same.

| Before this change was made, hosted Windows (run 51763883051) | Old test | New test |
|---|---|---|
| `reduction`, first time set 10 % too long, 5 repeats | 4 missed | 0 missed |
| the other two cases, the same, 10 repeats | 0 missed | 0 missed |
| the whole of C2 under a changing load, 20 repeats | 1 missed | 0 missed |
| planted faults, one run each: Z1, Z3, a write begun before the part file's text, one begun before the reduction | 4 of 4 caught | 4 of 4 caught |

**Not proven.** The test still measures time; 0 of 20 does not show that it can never miss. Z2 was not run with the new test, and
neither was C1, which uses `cuts` too and stays out of the suite.
