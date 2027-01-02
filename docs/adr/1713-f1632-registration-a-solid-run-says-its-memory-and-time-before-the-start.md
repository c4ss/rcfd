# ADR 1713: F-1632 registration: a solid run says its memory and time before the start

Status: **REGISTERED 2026-12-28, written before any code of F-1632 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1632-solid-run-estimate](briefs/f1632-solid-run-estimate.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 30110e43e (main).

Size (agent): done; 0; 0; 1; 250000

Read: the files of the brief's reading list, `harmonic_direct.rs`, `solve.rs`, the symbolic parts of `sparse_chol.rs`, `solid_case.rs` (`solve_part2`, `[solver]`), `rcfd-workspace` (`solid_run.rs`, `admit.rs`, the starts in `runs.rs`), the memory rule in `rcfd-runner/src/runner.rs`, `solid_check` and `rcfd solid --check`.

## Why the fatigue case took so long

**What it computes.** `[fatigue]` with `mean_loads` and `alternating_loads` makes two factorisations one after the other: a real one of `K` for the mean case and a complex one of `K - w^2 M` for the alternating case. Both use the envelope after reverse Cuthill-McKee, on one thread. The case has no damping, so the imaginary part of the second matrix is zero everywhere and is stored and multiplied all the same.

**What the static case computes.** The static cases on this mesh say `[solver] method = "cg"`. They have no factor at all; that is why they are quick. `[fatigue]` does not read `[solver]`, and does not say so: the key is neither used nor refused.

**The sizes.** Computed from the two meshes by a small program (node graph, reverse Cuthill-McKee, three equations a node, constraints left out). A row of envelope width `w` costs about `w^2/2` multiply-adds. The rates are those of the inner loop of `skyline.rs` and `cskyline.rs`, copied into a program of its own and timed on the same machine at the mean width, while other work was running.

**Correction of 2026-12-31.** This record was started by a user's own case. Its mesh sizes and run times were taken out here, in "What exists today" and in amendment 3, and replaced by ratios and words, since such numbers do not belong in a public repository. No limit, and no value or conclusion about the cases made for these checks, changed. Check L1 of amendment 1 still names two sizes of the larger mesh, because its limit rests on them.

| | The larger mesh over the smaller |
| --- | --- |
| nodes and equations | 6 |
| entries of the envelope, and the memory of a factor | 25 |
| mean width of a row | 4 |
| multiply-adds of one factorisation | 100 |

The complex factor takes twice the memory of the real one. The inner loop ran at 5.3e9 to 5.9e9 multiply-adds a second for the real factor and at 1.0e9 to 2.4e9 for the complex one, slower at the larger width. So the complex factorisation takes about three to six times as long as the real one.

So the larger case needs far longer than the time after which it was stopped, and several GB. This is a calculation, not a measured run; it agrees with what was seen. Six times the nodes cost a hundred times the work.

**A static solve in its place.** Let `w1` be the lowest natural frequency of the held part and `r = (w/w1)^2 < 1`. In the modes, the undamped response is `sum f_i / (w_i^2 - w^2)` and the static one `sum f_i / w_i^2`. Each part differs by the factor `1/(1 - (w/w_i)^2)`, so in the energy norm the error of the static solve is at most `r/(1 - r)` of the static displacement. At 1 rad/s with a first mode of 1000 rad/s this is 1e-6. The bound holds for the whole field in this norm, not for the stress at one point. It needs a lower bound of `w1`, which a static solve does not give.

**The better way** needs no approximation. Without damping `K - w^2 M` is real, and ADR 0448 D1 states that the complex factor of a real matrix has the real parts of the real factor bit for bit. A real factor gives the same numbers with half the memory and, by the table, about a fifth of the time. That is a follow-up, not this item.

**The named states of F-1628** avoid the complex solve but not the envelope: as built, each state is a static solve with a real factor of its own. The states share one matrix, so one factor would do for all.

## What exists today

- The project tools have an estimate (ADR 1596: `rcfd project estimate`, and `estimate` in the replies of a project with a budget). A solid case gets a time only from an earlier run of the same case, else "time not known (it is not a flow case)". It has no memory.
- The runner books memory for every run by the rule "64 MB + 4 KB per cell". For the case above it booked a small part of what the factor takes. `mem_budget_mb` therefore does not protect the machine from a solid run with a factor.
- `rcfd solid --check` and `solid_check` give nodes and elements only.
- Nothing in the crates asks the system for its free memory.
- The parts are there: `assemble::pattern`, `rcm_order`, `envelope_size`, `factor_count` and `SupernodalAnalysis` need no values.

## Design

- **D1, the plan.** A new module `rcfd_api::solid_case::cost` takes a built case and lists its factorisations: matrix, unknowns, real or complex, kind of factor, and how many are made and held at once. It covers static, modal, buckling, prestressed modal, rotating, cyclic, harmonic, transient, nonlinear, contact, direct harmonic, fatigue, random vibration, time stepping, superelements and reduction. The list follows the solver options that the case really gets.
- **D2, the memory.** The pattern of the free equations in the order of the solver gives the entries exactly: `envelope_size` for the envelope, `factor_count` for the sparse factor, the analysis for the supernodal factor with its largest front. Times 8 or 16 bytes, plus the matrices held beside it (16 bytes per real and 24 per complex entry) and the 64 MB of the runner's rule. On the transformation path (linear constraints, rigid sets, supports) the pattern of the mesh is used and the reply says that it is approximate. With `cg` there is no factor: the matrix alone counts, and the reply says so.
- **D3, the time.** First an earlier run, as today. Else multiply-adds over a rate. The rate comes from a trial of the solver's own row loop at the mean width of the case, for at most 0.3 s and on the memory that width needs, because the rate falls with the size. For modes, load steps and time steps the number of factorisations is not known before; the reply then gives the time of one and says what repeats it. For `cg` the time is not known. The range is half to twice the value, as for flows.
- **D4, the free memory.** Linux: `MemAvailable` in `/proc/meminfo`. Windows: one call of PowerShell for `FreePhysicalMemory`, without a window, ended after 5 s; it took 0.5 s here. macOS and every failure: "not known", and no warning. No crate and no unsafe code is added. It is asked only when the estimate is at least 1 GB.
- **D5, where it is shown.** `rcfd project estimate` always gives it for a solid case, as `memory_bytes`, `free_memory_bytes`, `seconds`, `factorisations` and `warning`. `rcfd solid --check`, `solid_check` and `start_run` of a solid case add one entry `estimate` when the memory is at least 1 GB or the upper end of the time at least 60 s. Below both the replies keep their bytes. `rcfd solid` prints the warning to stderr before it solves, and a project run writes it into its log.
- **D6, the warning.** When the estimate is above the free memory, one sentence with both numbers, the largest factorisation and what helps for this case: `cg` for a static case, the supernodal factor where the study has that key, a coarser mesh. Nothing is refused.
- **D7, the runner.** The check before the launch gives the runner the estimate as `mem_mb` when it is at least 1 GB. The runner books the smaller of this and its whole budget, so such a run waits until it is alone and is never refused for it. The event `estimate` holds the full number and the rule. Flow runs and small solid runs are booked as today.
- **D8, a budget.** With an estimate from D3 a solid run in a project with a budget can be let through by its upper end (ADR 1596 D4). Where the time is only that of one factorisation, it counts as not known, as today.
- **D9, the docs.** `docs/solid-case-file.md` gets a section on memory and time and says at `alternating_loads` that the case makes a complex factorisation of its own, and that `[solver]` is not read there. The texts in the schema stay, so no digest moves.

## Existing tests

None has to change. These hold the replies exactly and keep them because of the limits in D5 and D7: `solid_run_f990.rs` (D4), `solid_tools_f405.rs` (T1, J1), `solid_cli_f405.rs` (C1), `f1191_solid_run_text.rs`, `solid_nl_transient_f1144.rs` (C3). No tool description changes, so the tools lists stay.

## Checks

New files `crates/rcfd-api/tests/solid_cost_f1632.rs`, `crates/rcfd-cli/tests/solid_cost_f1632.rs` and `crates/rcfd-mcp/tests/solid_cost_f1632.rs`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A entries of the plan against the factor really made, a block of Hex8 and one of Tet10: real envelope, complex envelope, sparse, supernodal | equal | D2, the same order and pattern | equal | exact | code verification |
| B the list of factorisations for one small case of every study of D1 against the kind the solver reports or the code path names | equal | D1 | equal | exact | code verification |
| C memory: the peak of `rcfd solid` on Linux (`VmHWM`) over the estimate, static and fatigue, factor of at least 1 GB | 0.5 to 1.5 | tolerance table, memory as a budget | 1.0 to 1.2 | 1.25 | validation |
| D time: the run over the estimate from the trial, static and fatigue, runs of 20 s to 120 s | 0.5 to 2 | ADR 1596, acceptance and T1 | 0.8 to 1.4 | 1.4 | validation |
| E the estimate itself for 100 000 equations | at most 10 s | tolerance table, time as a budget | 3 s | 3 | code verification |
| F the warning: free memory given as less, equal, more and not known | sentence with both numbers; none; none; none, with "not known" | D4, D6 | met | exact | code verification |
| G the free memory of this system | on Linux and Windows a number above 0 and at most the installed memory; elsewhere "not known" | D4 | met | exact | code verification |
| H the replies of a small case, and of one above the limits, from the command line and the tools | without and with `estimate`; the names of D5 | D5 | met | exact | code verification |
| I the runner: an estimate above the whole budget, beside a small run | starts, but only alone; the event holds the full number | D7 | met | exact | code verification |
| J `cg`, linear constraints, a modal and a nonlinear case | the words of D2 and D3 for "not known", "approximate" and "one of several" | D2, D3 | met | exact | code verification |
| K every existing test, unedited | 0 failed | D5, D7 | 0 | exact | unchanged default output |

C and D are heavy: they are ignored tests, run once by name on a hosted machine.

Mutation: the complex factor is counted with 8 bytes. B must fail. Committed as a patch.

## Decision rule

**done** when A to K hold and the mutation is caught; **partial** otherwise.

## Not covered

The time of iterative solves, and of studies whose number of factorisations is not known before. The memory of the results of long transient runs. Other programs that take memory after the start.

## Open questions for the maintainer

1. D7 changes when a large solid run starts: today two of them can start side by side, afterwards the second waits. (a) Book the estimate, capped at the budget. (b) Only show the number and keep booking 4 KB per cell. Recommendation: (a), since the present number is wrong by a factor of 40 for the case above.

For the lead: roadmap entries

- F-1632: the proposal is written with the results.
- Proposed follow-ups, no numbers taken: (1) the alternating case without damping with a real factor, the same numbers with half the memory; (2) `[fatigue]` reads `[solver]`, or refuses it, and the named states share one factor.

## Amendment 1 (2026-12-28, before any code and before any run of a check)

**The lead's decision on the open question:** (a). The runner books the estimate, at most its whole budget, and never refuses a run for it. What this changes: two large solid runs that start side by side today run one after the other from now on. A run whose record declares `mem_mb` is booked with that, as today. No existing test pins the booking of a solid run.

**The base has moved.** F-1628, by ADR 1709, and F-1633, by ADR 1714, go in before this item, so its branch now stands on theirs, and D1 follows them:

- `[fatigue]` with `mean_loads` and `alternating_loads` makes two real factorisations, one after the other. The second is complex when a material is viscoelastic, and also above the first natural frequency, which is not known before. The reply says so.
- `[fatigue.states]` makes one for all states with `direct` and none with `cg`. A state whose loads change the matrix is not looked for; loads do not do that in a case file.
- Of D9 only the section on memory and time is left; what `alternating_loads` and `[solver]` do is described by ADR 1714.

**Details of the design settled while reading for the code:**

- D1: a case file can reach two kinds of factor, the envelope (real and complex) and, in the nonlinear studies, the supernodal one. The other sparse factor is not reachable, so check A leaves it out.
- D2: linear constraints, rigid sets, supports and the harmonic index 0 of a sector go through the transformation of the solver itself, with a matrix of ones on the pattern of the mesh. The count is then exact there too. "Approximate" stays for a sector at the other indices (two coupled copies: four times the entries), and for superelements (the parts are not in the pattern of the host).
- D2: an eigenvalue solve holds two factors at once, that of the shifted matrix and that of the Sturm count. A linear transient run holds that of the effective matrix and, at the start, that of the mass matrix.
- D3: the trial of the row loop stops after 0.3 s or after the work of the case itself, whichever comes first, and uses at most 256 MB. The supernodal rate comes from the factor of one dense block. When the memory is below 1 GB and the work below 2e9 multiply-adds, no trial is made outside `rcfd project estimate`.
- D4: the question to the system lives in `rcfd_runner::sys`.
- D8: the estimate replaces "time not known" for small solid cases too, so in a project with a budget a small static case can start without a question.

Checks changed or added; the others stay.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A entries and bytes of the plan against the factor really made: real envelope, complex envelope, supernodal with its largest front; the envelope also with a rigid set on springs | equal | D2 | equal | exact | code verification |
| I the runner: an estimate above the whole budget beside a small run; two of them; one with `mem_mb` declared | starts, but only alone; one after the other; booked as declared; the event holds the full number and the booked one | the decision above | met | exact | code verification |
| L1 the sizes of the table above, put into the arithmetic of the estimate (148 107 equations, 436 997 892 entries) | 3.5 GB real and 7.0 GB complex, within 2 % | the table, rounded to two digits | 0.3 % | 6 | code verification |
| L2 a generated part of that size, a bar of Tet10 with 93 x 23 x 23 nodes: the entries against a count written in the test on the graph of the nodes, three equations a node | within 10 % | two reverse Cuthill-McKee orders of the same graph; no source for the difference, the limit is a choice | 2 % | 5 | code verification |
| M a budget of one minute: a small static case starts without a question; a nonlinear case still asks | met | D8 | met | exact | code verification |

The part that the table was computed from is not in the repository; L2 takes a generated one in its place.

Mutation, as registered (the complex factor counted with 8 bytes): **A** must fail, not B; B lists the factorisations and does not look at bytes.

The decision rule becomes A to M.

## Results 1 (2026-12-28, Windows, hosted run 52203365466, only the new test files)

| Check | Measured | Limit | Holds |
| --- | --- | --- | --- |
| A | entries and bytes equal for the real envelope (Hex8, Tet10, a rigid set on springs, a skew roller), the complex envelope and the supernodal factor | equal | yes |
| B | the listed factorisations of the 15 cases, and of four more only their kind and that the modes are among them | equal | yes |
| E | 1.73 s for 104 544 equations, beside other tests | 10 s | yes |
| F, G, H | met; 13.8 GB free | met | yes |
| I | 3166 MB needed, 1000 MB booked, the whole budget; the other two runs waited; a declared 10 MB booked as it is | met | yes |
| J, M | met | met | yes |
| L1 | 3.5007 GB and 6.9979 GB | 3.5 GB and 7.0 GB within 2 % | yes |
| L2 | 221 678 595 entries of the plan, 221 574 105 of the nodes: 0.05 % | 10 % | yes |

C, D, K and the mutation have not run.

What the numbers say beside the limits:

- **The time from the trial scatters.** Two estimates of the same case of 86 490 equations, seconds apart, gave 916 s and 652 s, a factor of 1.4, while other tests ran. The range of half to double holds both. The rates behind them are about 0.9 to 1.3 thousand million multiply-adds a second, a fifth of those that the table of this record rests on. Whether the solver is as slow there is what D decides.
- **The cases of C and D may run longer than the 20 s to 120 s of the table** on such a machine, since they were sized with the faster rate. That range describes the runs and is no limit.

## Results 2 (2026-12-28, Windows, hosted run 52230854189, 88 test files by name)

The run took 72 older test files, those that a solid case can touch, and the 16 new ones of this and the neighbouring items, on a branch that holds all of them (F-1575, F-1628, F-1633, F-1632 and F-1640). Of the older files 332 tests passed, 54 are ignored in the source and 6 failed. All six are tests of the digests of the schemas, in the files named under "Existing tests that move" of ADR 1709. They give the values that were computed for them before the run: 0x97a7a9f41773c9c4 in four files, 0x64f24c118316fc6e in `solid_keys_in_schema_f1074.rs` and 0x579a57de96076cc6 in `solid_case_random_fatigue_f605.rs`. No other test failed.

| Check | Measured | Limit | Holds |
| --- | --- | --- | --- |
| K | 0 failed beside the six constants of ADR 1709, which this item does not move, in 72 files | 0 failed, every existing test | for these files; the others have not run |
| Mutation (`solid_cost_f1632.mutation.patch`) | `a_the_plan_has_the_size_of_the_factor` fails | must fail | yes |

C and D, memory and time of real runs, have not run.

## Amendment 2 (2026-12-28, before any run of the new check): contacts, preloads and ties

Contacts and preloads (F-1576, F-1614, F-1639) are on a branch of their own, which knows no estimate, and this branch knows no contact. Where both meet, the estimate would take the factor of `[solver]`, the envelope, for a case that is solved with the supernodal factor: too much memory, and other runs would wait for it without need. So this change belongs to neither branch alone. **It comes with the merge that brings both together**; it is in the trial merge 0724d8aa2 of the branch `solid-trial-4`, in `Cost::of` of `solid_case/cost.rs`:

- With `[contacts]`: one supernodal factor of the stiffness, how often is not known before, marked `approximate`, because the entries of the contact are not in the pattern.
- With `[preloads]` and no contact: one supernodal factor, made twice (tightening and service), marked `approximate`, because the cut sections add nodes.
- With `[ties]` alone nothing is added: the case already asks for the supernodal factor, and the ties go through the transformation, so the count is exact.

The help "cg makes no factor" is not said for a contact or a preload.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| N1 kind, number and `approximate` for two blocks in contact, a bar with a preload, and two tied blocks; the kind is that of the factor which the run reports | equal | the solves of ADR 1677 and ADR 1697 | equal | exact | code verification |
| N2 tied blocks: entries and bytes against the factor of the matrix that the solve makes | equal | D2 | equal | exact | code verification |
| N3 contact and preload: entries of the estimate over those of the factor with the rows of the contact, and of the model with its cut section | between 0.5 and 2 | the range of D3; the estimate has no better claim | 0.8 | 1.6 | code verification |

The test is `solid_cost_contact_f1632.rs`, on the trial branch, and comes with the same merge. The rule for F-1632 stays A to M; N is a condition of that merge.

## Results 3 (2026-12-28, Windows, hosted run 52237312476): the check N of amendment 2

The run took `solid_cost_contact_f1632.rs` and `solid_cost_f1632.rs` on the trial branch, which holds contacts, preloads, ties and this estimate. All 3 and all 8 tests passed.

| Check | Measured | Limit | Holds |
| --- | --- | --- | --- |
| N1 | kind, number and `approximate` as named in amendment 2 for the contact, the preload and the ties; the run reports the supernodal factor | equal | yes |
| N2 | entries and bytes of the tied blocks equal to those of the factor that the solve makes | equal | yes |
| N3 | inside the range for the contact and for the preload; the ratios themselves are not in the log, since the gate keeps no printed line of a test that passes | between 0.5 and 2 | yes |

One more change comes with that merge and belongs to neither branch alone: in `solid_case/bodies.rs`, `[contacts]` or `[preloads]` beside `[fatigue.states]` are refused with the reason that each of its states is a linear solve (F-1628 with F-1576 and F-1614).

## Results 4 (2026-12-28, Windows, hosted run 52244283171): the merge with all solid cases

The trial merge of amendment 2, now also with F-1645 (466ed6257), ran 67 test files by name, all 57 files `solid*` of `rcfd-api` among them. 323 tests passed, 35 are ignored in the source and 6 failed. The six are the digests of the schemas, as in Results 2, here with the values that ADR 1726 computed. The check N, the tests of this estimate and those of several bodies, preloads and contacts that go round in a circle (F-1576, F-1614, F-1639) passed side by side. C, D and the rest of K stay open.

## Amendment 3 (2026-12-28, after a look at real runs and before the changed estimate has given any number): the speed of the supernodal factor

**What was seen.** For two bodies in contact the check told a time for one factorisation that was many times what runs of such models took for a whole iteration.

**What was measured,** with the solver itself on the patterns of two such models, on a machine with 16 threads that did other work at the same time:

| | Smaller model | Larger model |
| --- | --- | --- |
| speed of the numeric factorisation, multiply-adds a second | 6.6e9 to 7.8e9 | 8.5e9 to 1.04e10 |
| the estimate until now over the middle one of three measured times | 19 to 32 | 22 to 32 |

Order and symbolic phase took a small part of the time of the numbers. The largest fronts have several thousand rows.

**The count is right, the assumed speed was 15 to 35 times too small.** The trial of D3 timed the whole factor of a dense matrix of order 600: check, order, symbolic phase and numbers. For a dense matrix the first three take most of the time (0.073 s of 0.088 s), while for a real case they are a tenth. And a front of order 600 hardly gains from several threads, where the fronts of a large case do. No check could see it: C and D use the envelope, and have not run.

The larger model has 1.27 times the equations and 2.8 times the work. So the usual growth with the size is no safe guide, and the count is needed.

**The change.**

- The analysis names three fronts, those in which 1/6, 1/2 and 5/6 of the work are reached when the fronts are sorted by size. The trial runs the solver's own kernel on panels of empty fronts of these orders, for 0.3 s in all, with the threads of the solver. A front is cut at order 8000 (256 MB).
- Not in it: order, symbolic phase, assembly of the matrix and of the fronts. They make a real iteration slower than the estimate. The range has to hold them.
- A factorisation can carry the number of times that a run makes it as a rule. The reply then adds `usual_times`, `usual_seconds_range` and the same words in `why`. `seconds` stays `null`, so a budget still asks (D8).
- For contact that number is **10 to 40 for each load step**, and twice that with a preload, which is tightened first and then loaded. In 34 finished contact solves seen in design work (one load step) it was 14 to 32, and 15 to 24 while tightening. The range of the run is the least number times half the time of one, to the largest times double. Simple contacts that close at once can need fewer.
- As by amendment 2, the lines for `[contacts]` come with the merge that brings contact and estimate together. They stand in one function there, so that a contact solve that factors its bodies only once (F-1643) has one place to change. The multiply-adds are counted in one function, `SupernodalAnalysis::operations`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| P1 the time of the numeric factorisation (middle of three) over the estimate of one, blocks of Hex8 and Tet10 and two blocks in contact, 20 to 100 thousand equations, on the machine of the project | 0.5 to 2 | the range of D3 | 1.2 | 1.7 | performance |
| P2 a whole contact run over its number of iterations, over the estimate of one, same machine, two blocks of which a part opens, three sizes from 5 to 30 thousand nodes | 0.5 to 2 for work above 1e10 multiply-adds; smaller ones reported | as P1; below that size the parts that are left out weigh more | 1.4 | 1.4 | performance |
| P3 the iterations of the runs of P2, and their time against `usual_seconds_range` | reported | - | 10 to 25, inside | none (reported) | performance |
| P4 as P1 in the test suite, one block of about 20 thousand equations | 0.25 to 4 | wider than P1, because the machines of the suite do other tests at the same time; the old trial misses it | 1.2 | 3 | performance |
| P5 the words and entries of `usual`: the reply of a contact case, and none for `[nonlinear]` | as named | above | met | exact | code verification |

**Planted fault:** the trial counts a tenth of its work. P4 must fail. A patch of its own.

P1, P2 and P4 join the rule for **done**; P5 is a condition of the merge, as N is.

## Amendment 4 (2026-12-28, after the first ladder of P1 and before the second): the fronts have to be set up too

**The first ladder of P1, as designed in amendment 3: missed.** Windows, 8 cores with 16 threads, the machine fully busy with other work. The ratio is the middle of three factors over the middle of three estimates.

| Case | Equations | Multiply-adds | Factor, s | Estimate, s | Ratio | 0.5 to 2 |
| --- | --- | --- | --- | --- | --- | --- |
| Hex8, 40 x 24 x 24 | 75 000 | 6.9e10 | 10.9 | 6.4 | 1.69 | yes |
| Hex8, 120 x 14 x 14 | 81 000 | 2.9e10 | 6.2 | 6.0 | 1.04 | yes |
| Tet10, 16 x 14 x 14 | 80 736 | 2.8e11 | 49.1 | 12.9 | 3.80 | **no** |
| Tet10, 40 x 8 x 8 | 69 360 | 1.1e11 | 31.4 | 8.3 | 3.76 | **no** |
| two blocks in contact | 12 741 | 1.8e9 | 1.3 | 0.3 | 4.18 | **no** |
| two blocks in contact | 35 697 | 1.7e10 | 7.9 | 4.4 | 1.81 | yes |
| two blocks in contact | 57 993 | 5.1e10 | 17.2 | 7.8 | 2.19 | **no** |
| two blocks in contact | 98 729 | 1.9e11 | 40.5 | 11.7 | 3.46 | **no** |

**Why.** The phases of the factor were timed one by one on four blocks of Tet10. Setting up the fronts and handing them over, on one thread, takes a third to nearly a half of the whole time: about 7 to 8 ns for each entry of a front. Supernodes are often a few columns wide in fronts of thousands of rows, so the same entries are copied many times. Multiply-adds alone do not see that. Panels of few columns are also dearer for each multiply-add than full ones.

**The change.** The time is now the sum of three parts, each counted from the analysis: the entries of all fronts, the entries that all panels change, and those times the columns of their panel. The trial gives the price of each: one front of the middle order is set up and handed over, and panels of two and of 32 columns are taken in fronts of the three orders of amendment 3. Each price is the middle one of at least three tries. The trial is 0.9 s long in place of 0.3 s. While it was built, the four blocks gave ratios from 0.4 to 2.3 with a middle near 1.4; the outliers came with changes of the other load.

**The limits of P1, P2 and P4 stay.** The ladder is made anew with the same cases.

**The planted fault** becomes: the estimate is a tenth of its sum. P4 must fail.

## Results 5 (2026-12-30): P1 holds, P2 misses

Same machine and cases as in the first ladder, less other load. The ratios are the middle of three over the middle of three. A run of this ladder was stopped after two cases on 2026-12-28 (1.54 and 1.16, not used here).

| P1 case | Factor, s | Estimate, s | Ratio | 0.5 to 2 |
| --- | --- | --- | --- | --- |
| Hex8, 40 x 24 x 24 | 6.68 | 4.65 | 1.44 | yes |
| Hex8, 120 x 14 x 14 | 3.08 | 2.01 | 1.53 | yes |
| Tet10, 16 x 14 x 14 | 27.98 | 23.82 | 1.17 | yes |
| Tet10, 40 x 8 x 8 | 12.83 | 10.12 | 1.27 | yes |
| two blocks, 12 741 equations | 0.49 | 0.38 | 1.28 | yes |
| two blocks, 35 697 | 2.89 | 1.97 | 1.47 | yes |
| two blocks, 57 993 | 6.46 | 4.92 | 1.31 | yes |
| two blocks, 98 729 | 24.23 | 20.95 | 1.16 | yes |

| P2 case | Run, s | Iterations | One, s | Estimate, s | Ratio | 0.5 to 2 | Range told for the run (P3) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 12 741 equations | 11.8 | 7 | 1.68 | 0.43 | 3.89 | reported | 2.2 s to 34.5 s |
| 35 697 | 73.2 | 9 | 8.13 | 2.03 | 4.00 | **no** | 10 s to 163 s |
| 57 993 | 114.7 | 6 | 19.12 | 4.90 | 3.91 | **no** | 25 s to 392 s |
| 98 729 | 255.2 | 6 | 42.53 | 10.99 | 3.87 | **no** | 55 s to 879 s |

The range told for the whole run held all four, but only because two errors cancel: too little time for one iteration, and 10 iterations as the least where these simple contacts took 6 to 9.

## Amendment 5 (2026-12-30, after the miss of P2 and before the changed estimate has run): the contact joins the bodies in the matrix

**Why P2 missed.** P1 factors the pattern that the estimate counts, and in that pattern the two bodies are apart. The matrix of the solve has the entries of the contact too, which tie the unknowns of both surfaces together. The first form of the estimate left them out and said "approximately". They were taken to be few, which they are; the fill they bring is not:

| Equations | Multiply-adds, apart | with the contact | Bytes of the factor, apart | with the contact |
| --- | --- | --- | --- | --- |
| 35 697 | 1.7e10 | 7.2e10 | 0.29 GB | 0.71 GB |
| 57 993 | 5.1e10 | 2.2e11 | 0.61 GB | 1.46 GB |
| 98 729 | 1.9e11 | 6.4e11 | 1.43 GB | 3.07 GB |

So the memory was told too small as well, by a factor of more than two, and the warning of D6 could stay out. N3 did not see it: its blocks have 4 by 4 faces in contact, and its limit is a factor of 2.

**The change.** The pattern gets the entries of the contacts, with every point closed that has a face opposite within the search distance. This is the most that the solve can get; with a gap that stays open the estimate is too high. The word "approximately" stays.

**Seen before this was written,** one try each: the estimate with these entries is 3.7 s, 10.7 s and 30.3 s for the three larger cases. An iteration took 6.6 s, 17 s and 42.5 s, so P2 should come to 1.4 to 1.8. The margin of P2 is thinner than registered. Its limits stay.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| P1, the four contact cases | as before, now on the pattern with the contact | as before | 1.3 | 1.5 | performance |
| P2 anew, the same four cases | as before | as before | 1.4 to 1.8 | 1.1 | performance |
| P6 two blocks with matching faces, all closed at the start: unknowns, entries and bytes of the estimate against those of a factor of stiffness plus contact tangent | equal | the same pattern | equal | exact | code verification |
| P7 the same blocks with a gap: the entries of P6 | equal | the rule above | equal | exact | code verification |

**Planted fault:** the entries of the contact are left out. P6 must fail. A patch of its own.

P6 and P7 are conditions of the merge. Contacts are only on the branch of the trial merge, so code and checks stand there, in one function.

## Results 6 (2026-12-30): with the contact in the pattern P1 and P2 hold

Same machine and cases, the changed estimate, one ladder.

| Equations | Multiply-adds | P1: factor, s | Estimate, s | Ratio | P2: run, s | Iterations | One, s | Over the estimate | Range told for the run |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 12 741 | 8.2e9 | 1.00 | 0.64 | 1.55 | 11.4 | 7 | 1.63 | 1.76 (reported) | 4.6 s to 74 s |
| 35 697 | 7.2e10 | 8.26 | 6.63 | 1.25 | 74.5 | 9 | 8.28 | **1.61** | 26 s to 413 s |
| 57 993 | 2.2e11 | 18.89 | 15.94 | 1.19 | 111.8 | 6 | 18.63 | **1.71** | 54 s to 870 s |
| 98 729 | 6.4e11 | 48.80 | 47.37 | 1.03 | 281.0 | 6 | 46.83 | **1.36** | 173 s to 2764 s |

- P1 holds on the eight cases: the four without contact from results 5, which the change does not touch, and the four here.
- P2 holds on the three counted sizes. The estimate is on the low side in every case; it leaves out the assembly, the search and the set-up of the matrix.
- P3: the range told for the whole run held all four. These contacts took 6 to 9 iterations, fewer than the 10 that the range starts from, so the lower end is the thin one for a simple contact.
- The memory told for these cases is now that of the matrix with the contact.

**Still open:** P4 with its planted fault, P5, P6 and P7 with theirs, and C and D have not run. They need a hosted run. All times are from one machine.

## Amendment 6 (2026-12-31, before the code): the peak of a whole run with `cg`, and with a heat conduction before it

**Correction of 2026-12-31.** The size, memory and time of the large case that led to this work were taken out of this record and replaced by words, since numbers of a user's own case do not belong in a public repository. No limit, and no value or conclusion about the cases made for these checks, changed.

**The complaint.** A large static case of Tet10 with a conduction solve and `cg` took more than four times the memory it had been told at its peak, and more than twice as much for most of its time. Two such runs side by side nearly used up the memory of the computer. The log said nothing between the start and the end.

**What the memory record of that run shows.** K, its free part and the fields come to the memory that was told, which is all that D2 counted.

| Part of the run | Working set | What is held |
| --- | --- | --- |
| each step of the conduction | a little above the memory told, almost nothing after it | the list of element entries, then the supernodal factor |
| assembly and elimination | up to the memory told | K and its free part |
| pattern of the preconditioner | from there up to the peak | the two matrices, the column list, and a second list with a level per entry |
| its numbers | between the plateau and the peak | the two matrices, columns, the values before and after |
| iterations | the plateau | the two matrices, columns, values |

With `ic_fill` at level 1 the factor has several times the entries of the matrix. The plateau agrees with that.

**D2 is extended.** The memory of a static solve is the largest of these, plus the 64 MB of the base, the mesh and twelve vectors of the unknowns. With nz the entries of the free matrix, both matrices together are 32 nz bytes, and L are the entries of the factor.

- `ic_fill`: while the pattern is made, 32 nz + 8 L + 16 C, where C is L with the entries of each column rounded up to the power of two that its list grows to (4 at least). With `ordering = "node_rcm"` the permuted matrix is a third one of 16 nz, and its making takes 32 nz + 40 nz.
- `ic0`: 32 nz + 24 times the entries below the diagonal.
- `block_jacobi`: 32 nz + 24 bytes per unknown.
- `amg` in its three forms: the levels are not counted, and the reply says so by name. This is the one case that stays too low.

**How L is counted.** All unknowns of a node have the same neighbours, so the count goes over the graph of the nodes with the unknowns of each as a weight. At levels 0 and 1 it needs one mark per node and no list. Above that the pattern is made on the graph, a ninth of its real size. The count takes the order that the solver takes.

**The conduction.** Its matrix has one unknown per node without a given temperature. The estimate makes its pattern, with the contacts and films, and the symbolic phase of its factor in the order of the solve. Its memory is the larger of the list of entries with the room to sort it (36 bytes per element entry) and matrix, factor and largest fronts. It stands in the reply as an entry `conduction` of its own. Its time is that of one factorisation and is added to a known time; with a conductivity over temperature it is made several times, which the range of a factor of two has to hold, since a scalar factor is small beside the one of the stiffness.

**D6, the warning.** For `cg` it names the preconditioner with its entries and says that `fill_level = 0` or `preconditioner = "block_jacobi"` needs less memory and more iterations.

**D10, new: lines while it runs.** The conduction says each step with its largest change. A solve with `cg` says its unknowns before the preconditioner is made, then the preconditioner with its entries and shift, then the iteration and the relative residual at the first one, whenever 10 s have passed since the last line, and at the end. They go where the lines of a contact solve go: to stderr with `rcfd solid`, to the log and the status stream with a project run.

Checks, new file `crates/rcfd-api/tests/solid_cost_cg_f1632.rs`; the cases are blocks of Tet10 of its own.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| Q1 entries L, for levels 0, 1 and 2, natural order and `node_rcm`, against `fill_entries` of the factor really made; the mesh has nodes with one, two and all components held | equal | the count above | equal | exact | code verification |
| Q2 C against the lists' room counted from the real pattern | equal | the count above | equal | exact | code verification |
| Q3 the pattern of the conduction with a film, a given temperature and a contact, and its factor: unknowns, entries and bytes | equal | the solve itself | equal | exact | code verification |
| Q4 C anew: peak working set of `rcfd solid` over the estimate, conduction with a table and `cg` with its defaults, two blocks of about 40 000 and 120 000 nodes | 0.5 to 1.5 | check C | 0.85 to 1.05 | 1.4 | validation |
| Q5 the same two blocks with `block_jacobi` | 0.5 to 1.5 | check C | 0.8 to 1.2 | 1.25 | validation |
| Q6 the estimate for the larger block | at most 10 s | check E | 5 s | 2 | code verification |
| Q7 the lines of D10 for a small case: every step of the conduction, the preconditioner once, the first and the last iteration; the iterations told at the end are those of the report | met | D10 | met | exact | code verification |
| Q8 displacement and temperature with and without a listener | bit for bit equal | D10 only reads | equal | exact | unchanged default output |

Q4 and Q5 are run with the built program on the development machine, Windows, one at a time. The case of the complaint is only checked, not run: its estimate over the recorded peak is reported, without a limit.

**Planted faults**, each a patch: the factor is counted at level 0 whatever the case says (Q1 must fail); the conduction is left out of the memory (Q3 must fail).

Q1 to Q8 are conditions of the merge. The branch stands on F-1656, whose contacts share the function that counts.

**What could make the solver itself smaller,** seen while reading, not part of this: the indices of the matrices and the factor are 8 bytes wide, where 4 are enough below 4e9 unknowns; that is 4 of 16 bytes per entry. The list with the levels, 16 bytes per entry plus the room it grows into, could hold 4 bytes at level 1, or none with the count of this amendment made twice; the peak would then be that of the numbers. The values before the factorisation are held beside those after it, 8 bytes per entry. K itself is needed again only for the reactions. For the lead: a follow-up without a number.

## Results 7 (2026-12-31, development machine, Windows): the memory of whole runs with `cg`, Q4 and Q5

Built program, one run at a time, conduction with a table (14 steps) before the solve. Peak working set of the process over the memory that `--check` told.

| Block of Tet10 | Preconditioner | Told, GB | Peak, GB | Ratio | 0.5 to 1.5 | Run, s |
| --- | --- | --- | --- | --- | --- | --- |
| 37 845 nodes | `ic_fill` | 1.297 | 1.316 | 1.015 | yes | 40 |
| 123 525 nodes | `ic_fill` | 4.348 | 4.555 | 1.048 | yes | 211 |
| 37 845 nodes | `block_jacobi` | 0.362 | 0.399 | 1.103 | yes | 17 |
| 123 525 nodes | `block_jacobi` | 1.065 | 1.123 | 1.055 | yes | 87 |

- **The case of the complaint** is now told a little more than its recorded peak, before less than a quarter of it. It was checked and not run. The check of it takes about twice as long as before; a run makes the same count once more before it starts.
- In three of the four the peak is above the number told, by 10 % at most. Whoever sets a limit from it should leave that room.
- The memory that Windows has set aside for the process (commit) is higher than its working set, by 13 % to 49 % here, since lists reserve room before they fill it.
- The ten-second lines of D10 came as designed in both long runs.

Q1 to Q3 and Q6 to Q8 with the two planted faults need the hosted run.

## Results 8 (2026-12-31, Windows, hosted run 52873734494, 44 names, 42 test files with tests)

194 tests passed, 28 are ignored in the source, none failed.

| Check | Result |
| --- | --- |
| Q1, Q2, Q3, Q6, Q7, Q8 | hold; the test of Q6 took 3.8 s in all |
| P4 to P7, whose tests the run holds too | hold |
| Planted faults: the contact left out of the pattern, the rate, the level of the factor, the conduction | 4 of 4 caught |

Q1 to Q8 hold, so the condition of the merge in amendment 6 is met. Linux and the whole test list have not run; both run in the pull request.

## Amendment 7 (2026-12-31, after hosted run 52885255551 of F-1668 on Linux)

`rcfd-runner/no_window_scan` failed: `free_memory` started PowerShell with `Command::new` and the no-window flag set afterwards. The scan accepts only `sys::console`, which sets the same flag. The start now goes through it; nothing else changed. The runs of this item had not named that test file.

The planted fault of the level (`solid_cost_cg_f1632.level.mutation.patch`) is written with less text around it, so that it still applies when the formula of the memory below it changes. The fault is the same: the levels of the factor are counted as 0. It runs again with F-1671.

## Amendment 8 (2026-12-31, after the first run of pull request 1562, before any run of the changed code): no question to PowerShell on the way of a start

**What was wrong.** [ADR 0143](0143-job48i-native-runner-start-unix-zombies-linux-known-misses.md) decided that no PowerShell and no other shell stands on the way of a start of the run service, and names the tool `start_run` among those that start it. The first form of D4 and D5 broke that: `start_run` of a solid case of 1 GB or more asked PowerShell for the free memory before it started the service, which took about 0.5 s and up to 5 s. With a budget the estimate before the admission did the same. PowerShell did not start the service and had ended before it was started, but it stood before it. Amendment 1 had put the question into `rcfd_runner::sys` and nobody had held that against ADR 0143. **An existing test of ADR 0143 found it:** `native_start_w48i::n4_no_shell_in_the_start_path` forbids the name of a shell in the sources of `rcfd-runner`. It stays as it is.

**What changes:**

- `free_memory` moves to `rcfd_api::solid_case::memory`. The run service does not depend on that crate, so it can not reach it.
- **`start_run` without a budget** asks after the service is up. The run is submitted by then. The answer has no error: without one, also when PowerShell gives none in 5 s, the reply has `free_memory_bytes` null as D4 says, and the run stands. Memory and time are still worked out before the start, since the trial of the time would else run beside the check that the service makes of the same case.
- **`start_run` with a budget** does not ask, neither when the run is let through nor when the person is asked. For a case of 1 GB or more the estimate then has `free_memory_why`: "not asked before a start; solid_check or rcfd project estimate tells it". It has no warning. The solver itself still warns at its start (D6).
- `rcfd project estimate`, `solid_check` and `rcfd solid --check` start no service and ask as before.

**What it costs.** Asked after the start, the free memory can already be lower by what the service's check of the case holds at that moment. It is then told too low, never too high.

**New check, limits before any run.** New file `crates/rcfd-mcp/tests/solid_start_asks_later_f1632.rs`. A stand-in answers in the place of the system, gives no number, and notes at each question whether the service holds its lock.

| Check | Limit | Limit from | Kind |
| --- | --- | --- | --- |
| R1 `start_run` of a case of 2 GB without a budget | asked once, with the service up; the reply has the run, and an estimate without a number for the free memory | ADR 0143; D4 | code verification |
| R2 the same with a budget that is too small | not asked | ADR 0143 | code verification |
| R3 the same with a budget that lets it through | not asked; the run is there; `free_memory_why` names the tool | ADR 0143 | code verification |
| R4 `solid_check` of the case | asked once | D5 | code verification |
| G and H, and `n4_no_shell_in_the_start_path` unedited | as registered | | |

**Planted fault:** the reply asks before the service is started. R1 must fail.
