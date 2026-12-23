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
