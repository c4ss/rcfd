# ADR 1869: F-1813 registration: a step in time on a mesh with fine wall layers is not affordable

Status: **REGISTERED 2027-01-01, before any code and any run of this item.** What had been seen by then is under "Seen before".

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1813-step-in-time-with-wall-layers.md` ([the brief](briefs/f1813-step-in-time-with-wall-layers.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 0; 0; 1; 132853

## Seen before

F-1789 (ADR 1845): a square bend in bricks with 22 fine wall layers, first cell at y+ about 1, aspect ratio of cells above 1000, `k_omega_sst`. With `pimple`, `bdf2`, 2 outer passes and 2 correctors one step took 429 s on 4 threads. With up to 10 passes, or with consistent correctors, no step ended in 900 s, also with the relative tolerance of momentum and pressure at 1e-3. On the same kind of mesh with 48,598 cells no step ended within 40 s, while a steady iteration takes about 0.2 s. Nothing was printed about the linear solves.

Read in the code: in time the pressure is solved by conjugate gradients with an algebraic multigrid preconditioner (above 2000 cells) to 1e-7 of its start, at most 3000 iterations, and momentum to 1e-8, at most 500. The steady solver asks for much less.

**Suspicion:** the pressure solve, or the momentum solve, runs into its cap without converging.

## Part A: what a step spends its time on

A trial build, not for main, prints for every linear solve: the place in the code that asked for it (pressure, momentum, k, omega), solver and preconditioner, iterations, first and last residual, converged or not, seconds. Linux, 4 threads, one run at a time.

Two meshes of the bend with about the same number of cells:

- **L**: 4 cells over the height and 22 layers at every wall, 48,598 cells.
- **N**: equal cells without layers, as near to that number as the mesh allows.

| Run | Meshes | What |
|---|---|---|
| A0 | L, N | steady, `simplec`, 300 iterations; it gives the start of the others |
| A1 | L, N | 3 steps in time, setting a of ADR 1845 (`bdf2`, 2 passes, default solves), step 0.1 |
| A2 | L, N | as A1, relative tolerances of momentum and pressure 1e-3 |
| A3 | L | as A1, step 0.01 |
| A4 | L | as A1, laminar |

A run that has not ended after 20 minutes is stopped; what it printed by then counts.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A-1 | of every run: seconds a step or iteration, cells a second, share of each kind of solve and of the rest | reported | no limit | pressure above 80 percent on L | none | solution verification |
| A-2 | solves that end at their cap without converging, and the residual they reach | reported | no limit | most pressure solves of A1 on L | none | solution verification |
| A-3 | seconds printed for the solves and the rest against the time of the run | at least 90 percent of the time of the step is named, the rest as "not in a solve" | a diagnosis that misses more names nothing | 98 percent | none | code verification |

**Reading, fixed now.** The cause is the kind of solve that takes more than half of the time of A1 on L, if its time per cell there is at least 5 times that on N. If it ends at the cap, the question is the solver or its preconditioner on thin cells. If it converges, the question is the tolerance, and A2 shows what looser ones gain. If no kind takes half, the time outside the solves is looked at next. If L and N cost about the same, the layers are not the reason.

Nothing is repaired in part A. A repair is registered here as an amendment before it is written, off by default if it changes a result.

**Not covered.** Moving meshes, tetrahedra, the graphics card, other turbulence models.

## Amendment 1, 2027-01-01, before the run of part A

- **A4** starts from a laminar steady run of its own, 300 iterations: a laminar case may not start from a turbulent state.
- **N** has 21 by 21 cells over the section, 51,597 cells.
- **Seen while the script was tried** with an ordinary program (2 threads, starts after only 3 steady iterations, whole runs of one step with reading and writing): on N, A1 took 4 s and A2 3 s. On L no step of A1, A2 or A4 ended within 12 s, while A3 (step 0.01) ended after 12 s. So the turbulence model is not needed for it, and a looser tolerance does not obviously cure it. The estimates above stay as written.

## Results of part A, 2027-01-01

[Run 53184724779](https://github.com/c4ss/rcfd/actions/runs/53184724779) (Linux, 4 threads, branch `gate/f1813-a`). All runs ended.

**The suspicion is wrong: no solve of any run ended at its cap, all converged.** In time the pressure needs 8 to 14 iterations of 3000 allowed (4 to 7 with tolerance 1e-3), momentum at most 10 of 500.

| | L, with layers, 48,598 cells | N, without, 51,597 cells |
|---|---|---|
| A0, steady iteration | 0.113 s | 0.151 s |
| A1, the three steps themselves, without the estimates below | 2.2 s each | 0.44 s each |
| A1, pressure: median of iterations in a solve | 12 | 9 |
| A1, pressure: time of an iteration for each cell | 582 ns | 82 ns |
| A1, share of the pressure in the time of the run | 93 percent | 59 percent |
| A1, whole run | 58 s | 8 s |
| A2, tolerances 1e-3, whole run | 27 s | 5 s |
| A3, step 0.01, whole run | 14.5 s | |
| A4, laminar, whole run | 49 s | |

**By the reading fixed above:** the pressure takes more than half of A1 on L, and its time for each cell there is 11.6 times that on N. So it is the cause. It converges, so the question would be the tolerance, and A2 gains a factor of 2. But that reading did not foresee what the numbers show: two other things cost more.

**1. An estimate at the start, not the steps, takes most of these short runs.** The setup rule SV301 (`solver.pressure_lag_check`, on by default) tests the stability of the pressure coupling by up to 60 repetitions of the pressure part of a step before the run, and looks again in a later step. Of the 148 pressure solves of A1 on L, 12 belong to the three steps and 136 to the estimates. Without them the three steps take about 6.6 of the 58 seconds. The estimates come once at the start and then rarely (at most five looks and one more for each 500 steps), so a long run hardly feels them. A short one is judged wrongly.

**That corrects ADR 1845:** its 429 s a step were measured over two steps and hold these estimates. The true price there is lower, by a factor that was not measured.

**2. One iteration of the pressure costs seven times as much on thin layers.** In time the preconditioner is a multigrid. Its first coarse level has 29 percent of the cells on L and 12 percent on N. The cycle visits each coarser level twice as often as the one above it, so levels that do not shrink fast are paid for many times. That this is the reason is an inference from the code and the level sizes. The steady solver uses an incomplete factorisation instead: 55 iterations to 1e-3 at 11 ns for each cell, that is 0.03 s a solve, where the multigrid takes 0.15 s on L for the same tolerance. On N it is the other way round: 0.06 s against 0.02 s.

**A-3 is missed in part.** Of the time, 95 to 97 percent is named in the runs in time on L, but 75 and 84 percent on N, and 47 to 55 percent in the steady runs. The rest lies outside the linear solves. For the runs on L that decide, the limit is held.

## Amendment 2, 2027-01-01, before its runs: part B, where the time of a multigrid iteration goes

A second trial build, not for main. It prints for every level its size, its entries and the time spent on it. Meshes, starts and step 0.1 as in A1, tolerances as they are, 5 steps, `pressure_lag_check = "off"`, so that only steps are timed.

| Run | Meshes | Changed |
|---|---|---|
| B0 | L, N | nothing |
| B1 | L, N | incomplete factorisation in place of the multigrid |
| B2 | L, N | each coarser level visited once (V-cycle) |
| B3 | L | one thread |
| B4 | L | connections counted as strong from 0.25 on in place of 0.08 |

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B-1 | of every run: seconds a step, iterations and seconds of a pressure solve, time and entries of each level | reported | no limit | B2 three times faster than B0 on L | none | solution verification |
| B-2 | every pressure solve converges to the tolerance asked for | all | otherwise the times do not compare | all | none | code verification |
| B-3 | pressure at the inlet after 5 steps against B0 | 1e-5 relative | a hundred times the tolerance of the solve | 1e-7 | 100 | solution verification |

**Reading, fixed now.** A change is a candidate for a repair if a step on L takes at most half the time of B0 and a step on N at most 1.2 times. If only B1 does it on L, the candidate is a choice by mesh. If none does, the time of the levels says where to look next. A repair is registered before it is written.

## Amendment 3, 2027-01-01, before the result of part B, before any code of part C and of the line in the log

**Part B, one more reading.** The visits alone do not explain a factor of seven. Part B prints the entries of every level. So two numbers are given for L and N: entries for each row on every level, and the **operator complexity**, the entries of all levels over those of the finest. With the visits counted, the work of a cycle is the sum of visits times entries over the entries of the finest. If that weighted sum on L is at least three times that on N **and** a cycle without the repeated visits still costs at least three times as much on L, the dense levels are the cause and not the visits. If the weighted sum explains less than half of the measured factor, the work is not the cause, and how the sweeps are spread over the threads is looked at next (B3, one thread).

**Part C, a cheaper estimate of stability: what it would be.** No code yet. In A1 on L the estimate made 56 of its 136 pressure solves before the first step and 80 in the third one. Each solve went to the tolerance of the run, 1e-7. Three ways, tried alone and together in a trial build:

| Way | What | Acts on |
|---|---|---|
| C1 | the solves inside the estimate to 1e-3 in place of the tolerance of the run | every estimate |
| C2 | at most 30, and at most 20, power iterations in place of 60; the early stop of ADR 1408 stays | every estimate |
| C3 | a repeated estimate starts from the shape that the last one ended with | the later looks only |

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C-1 | SV301 from the cheap and from the present estimate, on all set-ups of ADR 1408 A2 (32, of which 14 warn) and on L | the same verdict everywhere | the purpose of the rule | equal | none | code verification |
| C-2 | nearest distance of the cheap growth factor to the level 1.3 on a set-up where the two factors differ by more than half that distance | none such | a verdict that holds by luck is no verdict | none | none | code verification |
| C-3 | seconds of the estimate on L, cheap over present | at most 0.5 | below that a change is not worth a new rule | 0.4 | 1.2 | solution verification |
| C-4 | a run of 200 steps: share of the time in estimates, present and cheap | reported | no limit | 10 and 4 percent | none | solution verification |

**The form in which it would be built:** the cheap estimate decides only where it is clear, at a growth factor below half the level. Everywhere else the present estimate follows. So every warning keeps its text and its numbers, and no existing test has to change. That costs a little more where a warning comes, which is where a user should wait.

**A line in the log, written now.** Before the first step nothing is printed while the estimate runs, 20 s in A1 on L. `rcfd run` says so when the setup checks have taken longer than 2 s: what runs, how the key is called, and that it happens once at the start. Shorter checks print nothing, so the output of small cases does not change. `--quiet` silences it. The estimate of a later step still runs without a line; that needs a new event and is not done here.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L-1 | work that outlasts the wait: one line; work that ends before it: none | as stated | the rule above | met | none | code verification |
| L-2 | existing tests, unedited | pass | rule 3 | pass | none | unchanged default output |

**Planted fault.** The notice comes without waiting: L-1 must fail.

## Results of part B, 2027-01-01

[Run 53190783307](https://github.com/c4ss/rcfd/actions/runs/53190783307) (Linux, 4 threads, branch `gate/f1813-b`), 5 steps, without the estimate of stability.

| Run | Changed | L: seconds a step | against B0 | N: seconds a step | against B0 | iterations of the pressure, L / N |
|---|---|---|---|---|---|---|
| B0 | nothing (again at the end: 2.32 and 0.456) | 2.34 | 1 | 0.453 | 1 | 14 / 9 |
| B1 | incomplete factorisation | **0.594** | **0.25** | 0.599 | **1.32** | 177 / 118 |
| B2 | each level visited once | 1.81 | 0.77 | 0.489 | 1.08 | 17 / 10 |
| B3 | one thread | 3.50 | 1.50 | | | 14 |
| B4 | strong from 0.25 on | 4.43 | 1.89 | | | 9 |

**A fault of the trial build in B2 and B4.** The changed setting was put in behind the store that keeps a hierarchy for the second corrector. So every hierarchy was built twice. Without the second building a step of B2 would take about 1.34 s on L (0.57 of B0) and 0.43 s on N, one of B4 about 3.6 s (1.5). These four are worked out from the printed times of building, not measured. They change no verdict.

**The levels of B0** (own time is without the levels below):

| Level | L: cells | entries a row | visits | own seconds | N: cells | entries a row | visits | own seconds |
|---|---|---|---|---|---|---|---|---|
| 0 | 48,598 | 7 | 1 | 0.35 | 51,597 | 7 | 1 | 0.32 |
| 1 | 14,190 | 45 | 2 | 0.97 | 6,140 | 29 | 2 | 0.27 |
| 2 | 3,681 | 283 | 4 | 2.90 | about 360 | 64 | 4 | 0.05 |
| 3 | 835 | **824** | 8 | 3.12 | 18 | 14 | 4 | 0.00 |
| 4 | 87 | 87 | 8 | 0.03 | | | | |
| operator complexity | | **8.2** | | | | 1.6 | | |
| work of a cycle, visits counted | | **34** | | | | 2.3 | | |

**Reading, by amendment 3: the dense levels are the cause.** The weighted work on L is 15 times that on N (3 were asked for), and with every level visited once an iteration still costs 3.2 times as much for each cell (200 against 63 ns; 3 were asked for). That is close to the limit. Level 3 is a nearly full matrix: each of its 835 rows has 824 entries. The levels 2 and 3 take 81 percent of the time of the cycle.

**Threads:** four of them make a step only 1.5 times faster on L. The levels 2 and 3 are not swept in parallel, and level 3 gains 1.1.

**Checks.** B-1 reported. B-2 held: every pressure solve converged. B-3 held: the pressure at the inlet agrees with B0 to at least eight digits in all runs.

**Candidates by the rule (at most 0.5 on L and at most 1.2 on N): none of the three passes both.** B1 passes on L and misses on N, so by the rule its form would be a choice by mesh. B2 misses on L, also without the fault of the trial build. B4 makes it worse.

**Where the dense levels may come from.** Read in `build_level` (`amg.rs`) after the run: the prolongator gets a place for the group of every neighbour, also of weakly connected ones, whose value is then exactly zero. These zeros are stored, and the product for the next level gives places to their partners as well. On thin layers most connections are weak. So many entries of the coarse levels may be zeros that cost time and do nothing. Not measured yet.

## Amendment 4, 2027-01-01, before its run: part D, are the dense levels full of zeros?

Decided by the lead before this: part C takes the two-stage form, in which today's estimate follows wherever the cheap one is not clear.

A third trial build, not for main, otherwise as part B. The change of the visits is now put in before the store.

| Run | Meshes | Changed |
|---|---|---|
| D0 | L, N | nothing; the zeros among the entries of every level are counted |
| D1 | L, N | the prolongator stores no entry that is exactly zero |
| D2 | L, N | as D1, each level visited once |
| D3 | L, N | each level visited once, B2 without its fault |

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D-1 | share of exact zeros among the entries of the levels from 1 on, L and N | reported | no limit | half on L | none | solution verification |
| D-2 | D1 against D0: iterations of every pressure solve, and the written velocity and pressure after 5 steps | equal | a term of zero changes no sum | equal | none | code verification |
| D-3 | seconds a step against D0 | 0.5 on L and 1.2 on N | the rule of amendment 2 | 0.5 and 0.95 | 1 | solution verification |

**Reading, fixed now.** If D-2 holds, D1 is a repair that changes no result, and it is proposed whatever its gain, as long as N does not get slower. If D1 or D2 meets D-3, it is the candidate in place of B1. If neither does, B1 as a choice by mesh stays. If D-2 is missed, D1 is treated like every other change of results: behind a key.

## Amendment 5, 2027-01-01, before its runs: every bit, every caller, steady runs

Asked for by the lead. Part D (amendment 4) is queued and unread; nothing in it changes. No repair is written before part D has been looked at.

**Who uses this multigrid** (read in the code). `build_level` serves `Amg::new` only, and these call it:

| Caller | When | By default |
|---|---|---|
| pressure of the runs in time (`pressure.rs`, also on moving meshes and for a body in the mesh) | above 2000 cells | yes |
| the same in the two-phase solver | above 2000 cells, `solver` key for it on, off or automatic | yes |
| pressure with coupled rows (`pressure.rs`), steady runs as well | whenever the matrix has such rows | yes |
| the non-symmetric pressure solve beside it (`gmres`) | where that branch is taken | yes |
| steady pressure, SIMPLE and SIMPLEC | only by a call of the library; no key of a case does it | **no**, incomplete factorisation |
| the coupled solver, its Schur matrix | always | yes |
| the variable-density solver: start from a potential flow, and the symmetric pressure equation | above 2000 cells | yes |
| start from a potential flow; the flux correction after a change of mesh | above 2000 cells | yes |
| overset meshes | always | yes |

The solids have their own routine (`amg_elastic.rs`). Its prolongator takes the product with the whole matrix and has no weak neighbours set to zero, so this finding does not apply there.

**What could move a bit** (read, to be tested by E-1 and E-2):

- Choice of the groups: the first pass asks for strong neighbours, the second for a value above zero, so a stored zero has no say. One exception: on a row whose own diagonal is zero the strength limit is zero as well, and a stored zero then counts as strong.
- Sums over a row (filtered diagonal, matrix times vector, products) begin at +0. A term of either zero leaves them as they are.
- The sweep begins with the right-hand side, not with +0. If that is -0, a term of -0 taken from it makes +0. A stored zero can therefore change the sign of a zero.
- A stored zero times a value that is not finite is not a number. A run that fails can fail in another way.
- A diagonal must be stored. Were an entry of the prolongator the only source of a coarse diagonal and exactly zero, the building would stop with a panic.
- The product chooses between two ways by the number of terms, which falls. Both are meant to give the same bits.

**Runs.** Trial builds, not for main.

- *Twin.* Every hierarchy is built twice, without and with the stored zeros. The solver uses the one without. After the building the two are compared level by level; then every cycle is done with both and the results are compared, each bit, the sign of zero included. Differences go to a file, with the sizes and the share of zeros. This is run on the existing tests that compare bits or hashes and reach this multigrid: those of `rcfd-linalg`, `rcfd-fv` and `rcfd-api` that name it or use it by size, `baseline_hashes`, and those of the coupled solver. So every caller that a test reaches is covered, also where a test compares only within a tolerance.
- *Steady.* On L and N, from rest, 100 iterations, 4 threads: SIMPLEC as today; SIMPLEC with the multigrid, with and without the zeros; the coupled solver, with and without them.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| E-1 | entries of every level that are not zero, with and without the stored zeros, in all tests of the list | equal in every bit | a term of zero changes no sum | equal | none | unchanged default output |
| E-2 | result of every cycle, the two hierarchies | equal in every bit | as E-1 | equal, perhaps but for the sign of a zero | none | unchanged default output |
| E-3 | the tests of the list, unedited, with the hierarchy without zeros | pass, but for tests that fail on main as well or that measure time | rule 3 | pass | none | unchanged default output |
| E-4 | callers of the table that at least one comparison of E-2 reached | named, with those not reached | a gap is to be known | all but one or two | none | code verification |
| E-5 | share of zeros from level 1 on, in all cases above 2000 cells of the tests, none of which is this duct | reported | no limit | small without layers | none | solution verification |
| E-6 | steady runs: seconds an iteration, without against with the zeros, and equal written velocity and pressure | reported; equal | no limit for the time; as E-2 | coupled on L 0.5 | none | solution verification |
| E-7 | planted fault: entries below 1e-3 are dropped as well | E-1 and E-2 report differences | a comparison that cannot fail proves nothing | reported | none | code verification |

**Reading, fixed now.** One differing bit in E-1 or E-2, the sign of a zero included, and the change goes behind a key that is off by default. A steady SIMPLEC run does not use the multigrid, so it gains nothing from this change unless the multigrid also became its default, which would change results and is not proposed here; E-6 only says what it would bring.

## Results of part D, 2027-01-01

[Run 53195205857](https://github.com/c4ss/rcfd/actions/runs/53195205857) (Linux, 4 threads, branch `gate/f1813-d`), 5 steps, without the estimate of stability. One run each; D0 was run a second time at the end: 2.876 and 0.512 s.

| Run | Changed | L: seconds a step | against D0 | N: seconds a step | against D0 | iterations of the pressure, L / N |
|---|---|---|---|---|---|---|
| D0 | nothing | 2.870 | 1 | 0.510 | 1 | 14 / 9 |
| D1 | no stored zeros | **0.773** | **0.27** | **0.501** | **0.98** | 14 / 9 |
| D2 | no stored zeros, each level visited once | 0.556 | 0.19 | 0.481 | 0.94 | 17 / 10 |
| D3 | each level visited once | 1.527 | 0.53 | 0.486 | 0.95 | 17 / 10 |

**Share of exact zeros and entries a row, L:**

| Level | cells | entries a row, D0 | of them zeros | entries a row, D1 | own seconds, D0 and D1 |
|---|---|---|---|---|---|
| 1 | 14,190 | 45 | 63 % | 17 | 0.95, 0.41 |
| 2 | 3,681 | 283 | 90 % | 29 | 3.88, 0.42 |
| 3 | 835 | 824 | 84 % | 131 | 3.69, 0.71 |
| 4 | 87 | 87 | 31 % | 60 | 0.05, 0.04 |
| all from 1 on | | | **81 %** | | |

On N the share is 3.5 percent, none of it on level 1. The operator complexity on L falls from 8.2 to 2.4. Building the hierarchies of the 5 steps takes 0.4 s in place of 3.1 s.

| Id | Measured | Limit | Verdict |
|---|---|---|---|
| D-1 | 81 percent on L, 3.5 percent on N | reported | above the estimate of half |
| D-2 | D1 and D0 need the same iterations in every pressure solve, and the written velocity and pressure are equal, L and N | equal | **passed**, in these two cases; amendment 5 tests it on the existing tests |
| D-3 | D1: 0.27 and 0.98. D2: 0.19 and 0.94. D3: 0.53 and 0.95 | 0.5 on L, 1.2 on N | D1 and D2 **passed**, D3 missed on L |

**Reading, by amendment 4.** D1 is proposed as a repair that changes no result, if amendment 5 finds no bit that differs. It is also faster than the incomplete factorisation B1 was on N, and close to it on L (0.27 against 0.25 of today's step), so the choice by mesh is not needed. D2 gains another 28 percent on L and changes the results within the tolerance of the solve; it would be a key, and is not proposed now.

With D1 a step on L still takes 1.5 times as long as on N, which has 6 percent more cells. It was 5.6 times.

## Amendment 6, 2027-01-01, before the code: the repair

Ordered by the lead after part D, as a pull request of its own so that it is small. The parts of this record that speak of a line in the log are in the other branch of this item.

**Rule.** The prolongator stores no entry that is exactly zero. Nothing else changes: the choice of groups, the weights and the cycle stay as they are.

**Where it does not apply.** A stored zero counts as strongly connected wherever the strength limit itself is zero. That is so with a zero or missing diagonal, with diagonals so small that their product underflows, and with `theta = 0`. If the smallest diagonal of any level gives no limit above zero, the whole hierarchy is built again with the zeros, as today. The same happens where dropping a zero would leave a coarse row without a stored diagonal.

**What it cannot keep.** Where the right-hand side of a sweep is -0, a term of zero could turn the result into +0. The result is then a zero of the other sign. No sum with a value other than zero can tell them apart. Amendment 5 looks for such a case on the existing tests. Should it find one, the repair becomes a key that is off by default.

**Code:** `crates/rcfd-linalg/src/amg.rs` only. New tests in that file's test module. No existing test, golden or hash is edited.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G-1 | box of 16 x 16 x 12 cells, from 1e-3 of the edge at two walls on, growth 1.5: entries of all levels over those of the first, a count | at most 3 | without layers this hierarchy gives 1.6; with the zeros it is about 8.9 | 2.0 | 1.5 | code verification |
| G-2 | the same box: entries that are not zero on every level, and a cycle on a fixed right-hand side, against the hierarchy built with the zeros | equal in every bit | a term of zero changes no sum | equal | none | unchanged default output |
| G-3 | a matrix with a row whose own diagonal is zero: every level, stored zeros included, and a cycle, against the hierarchy built with the zeros | equal in every bit | the rule above | equal | none | unchanged default output |
| G-4 | a coarse diagonal that only an exact zero would store: no panic, and the hierarchy of today | equal in every bit | the rule above | equal | none | unchanged default output |
| G-5 | existing tests of the touched crate and those its request selects, unedited, `baseline_hashes` among them | pass | rule 3 | pass | none | unchanged default output |
| G-6 | stability estimate on L and N with the repair and without, as A1 of part A: seconds before the first step, number of looks, and the share of a run of 200 steps that goes into them | reported | no limit | a quarter on L | none | solution verification |

**Planted fault.** The zeros are stored again: G-1 must fail.

Not covered by the comparison of amendment 5: 18 long test files with bit comparisons, the files of solids, and the callers that no test of its list reaches. They are named in the pull request.

## Amendment 7, 2027-01-01, before the runs: how G-6 is measured, and the price of F-1789 again

Two programs are built from the branch of the repair: as it is, and with the `amg.rs` of `main`.

- **G-6:** L and N from their steady state, 4 threads, `dt` 0.1, once with `solver.pressure_lag_check` at its default and once `off`, for 1 step and for 200 steps. The estimates cost the difference between default and off. The one-step runs give the wait before a user sees the first step.
- **G-7:** the bend of ADR 1845, amendment 4, with 20 cells across, from the same stored steady state, with the repaired program: settings a to d, 50 steps, estimate off, at most 20 minutes each. Then a with the estimate at its default.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G-7 | seconds a step of settings a to d, and the hours for B and C of ADR 1845 that follow | reported; 6 hours is what ADR 1845 allows | ADR 1845, amendment 3 | 7 to 15 s a step, 25 to 55 hours | none | solution verification |

The stored state was written by another build. Should it not be readable, the steady run is made again first.

## Results of E-6, steady runs, 2027-01-01

[Run 53203657378](https://github.com/c4ss/rcfd/actions/runs/53203657378) (Linux, 4 threads, branch `gate/f1813-f`). SIMPLEC: 100 iterations with k-omega SST. Coupled solver: 20 iterations, laminar with `nu` 1e-3. Seconds an iteration; the value in brackets is the same run again at the end.

| Solver | Pressure | L | N |
|---|---|---|---|
| SIMPLEC | incomplete factorisation, as today | 0.142 (0.138) | 0.199 (0.200) |
| SIMPLEC | multigrid with the zeros | 0.641 | 0.182 |
| SIMPLEC | multigrid without the zeros | 0.201 | 0.180 |
| coupled | with the zeros, as today | 5.19 (5.18) | 2.11 (2.13) |
| coupled | without the zeros | **1.99** | 2.01 |

**E-6 passed:** written velocity and pressure are equal with and without the zeros in all four pairs, and so are the iterations of the pressure in the two SIMPLEC pairs. The coupled solver's own iterations were not printed, so for it only the written fields were compared.

- **Coupled solver:** 2.6 times faster on L, 5 percent on N. Here every user with layers gains.
- **SIMPLEC:** nothing changes, as it does not use the multigrid. With layers the incomplete factorisation stays the faster one also against the repaired multigrid (0.14 against 0.20 s). Without layers the multigrid would be 10 percent faster. That is no reason to change the default.
- **Seen on the way:** the matrix the coupled solver hands to the multigrid is itself 53 percent exact zeros, on both meshes. They stay, because the repair touches only the prolongator. Leaving them out as well is a question of its own.

## Amendment 8, 2027-01-01, before the code: the coupled solver in the tests of the repair

Ordered by the lead: the coupled solver gains most in steady runs, and E-6 compared only its written fields.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G-8 | coupled solver, lid-driven cavity of 24 x 20 cells with thin layers at two walls, 10 iterations, without and with the stored zeros: number of linear iterations, velocity and pressure residual, continuity and largest change after every iteration; velocity and pressure at the end; the hierarchy with the zeros has the larger operator complexity | equal in every bit; at least 1.2 times as large | a term of zero changes no sum; otherwise the case would compare nothing | equal; 2 | none | unchanged default output |

For this the library gets one function that builds a hierarchy with the zeros. It is hidden from the documentation and only tests call it.

**The range in which the gain of the coupled solver is measured:** one duct with layers, one run each, laminar, 20 iterations: 5.19 to 1.99 s an iteration. SIMPLEC keeps its default.

## Results of amendment 5, the twin hierarchies, 2027-01-02

[Run 53195816647](https://github.com/c4ss/rcfd/actions/runs/53195816647) (Windows, branch `gate/f1813-e`), 518 test files, 2974 tests passed, 1 failed.

| Id | Measured | Limit | Verdict |
|---|---|---|---|
| E-1 | 1,704,659 hierarchies from 226 test files: none differs in an entry that is not zero | equal | passed, but see E-7 |
| E-2 | 9,990,300 cycles: none differs in a bit, the sign of a zero included | equal | passed, but see E-7 |
| E-3 | one test fails: `hierarchy_bits_f1376`, `l2_the_hierarchy_has_the_bits_of_the_set_up_of_before` | pass | **missed** |
| E-4 | reached: pressure in time with and without coupled rows, coupled solver, overset, flux correction after a change of mesh, start from a potential flow. Not reached: both places of the variable-density solver, the non-symmetric pressure solve (`gmres`) | named | reported |
| E-7 | the planted fault reported no difference in the one test it ran on | reported | **missed** |

**E-7.** The fault dropped entries below 1e-3, and the small matrices of `amg_cache_adr1098` most likely have none below that. So it has not been shown yet that the comparison can fail. Until it has, E-1 and E-2 count as open.

**E-3.** The failed test compares the whole set-up with a copy of the loops of before F-1376, the pattern included. It stops at "cube, prolongator 1: pattern": the stored zeros are missing, which is what the repair does. It is an existing test, so it is not edited here; that takes the maintainer's word.

## Amendment 9, 2027-01-02, before the run: the planted fault again

The same trial build and the same fault on tests whose coarse levels have small entries: `amg_contrast`, `amg_dominant_rows_f1386`, `parallel_kernels_f1185` of `rcfd-linalg`, and `small_fan_in_time_f1431` or, should that take too long, whatever of it ends within 30 minutes.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| E-8 | planted fault, entries below 1e-3 dropped: hierarchies and cycles that differ | at least one each | a comparison that cannot fail proves nothing | thousands | none | code verification |

## Amendment 10, 2027-01-02, before the code and the runs: the existing test of E-3, the callers no test reached, a run in time

**The test of E-3.** `l2_the_hierarchy_has_the_bits_of_the_set_up_of_before` needs one line changed: `Amg::with_stored_zeros(a, s)` instead of `Amg::new(a, s)`. Then it compares what it was written for, the set-up with the loops of before F-1376, zeros included. The line is not in this branch. It is tried on a run-only branch, and the maintainer decides.

**Other existing tests that look at the levels**, searched in all crates for the names of the library's functions that give levels, entries, pivots and operator complexity:

- No other test compares the stored pattern or a number of entries with a recorded value. Two hold an upper limit, 3 times the entries of the first level (`amg_dominant_rows_f1386` U1, `cavitation_dominant_rows_f1386` V2); fewer entries can only help them. `amg_cache_adr1098`, `parallel_kernels_f1185` and the other tests of `amg_dominant_rows_f1386` compare two hierarchies of the same build. All of these passed in run 53195816647.
- The ignored records `cavitation_cost_f1227` H4/H5 and `amg_definiteness_f474` H print numbers of entries or of rows. H4/H5 would print smaller numbers than ADR 1482 records.
- The multigrid of the solid solver (`rcfd-fem`) is a code of its own and is not touched.

**The callers not reached in E-4.** All places of the fluid solvers that build a hierarchy outside the overset solver go through one function, which a unit test can switch to the hierarchy with the zeros, as G-8 does today for the coupled solver alone.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G-9 | variable density, low-Mach heated cavity of 52 x 44 cells with thin layers, gravity: hydrostatic start and 3 iterations, without and with the stored zeros: pressure iterations, velocity, pressure and temperature; the hierarchy with the zeros has the larger operator complexity | equal in every bit; at least 1.2 times as large | as G-8 | equal; 2 | none | unchanged default output |
| G-10 | non-symmetric pressure solve (`gmres`) on a sheared mesh of 24 x 20 cells with thin layers, without and with the stored zeros: number of iterations, residual, pressure; operator complexity | equal in every bit; at least 1.2 times as large | as G-8 | equal; 2 | none | unchanged default output |
| H-1 | `hierarchy_bits_f1376`, the whole file with the one line changed, on Windows and on Linux | every test passes | the maintainer's question must have a known answer | passes | none | unchanged default output |
| H-2 | with the one line changed, the fault planted for this test on main (`hierarchy_bits_f1376.mutation.patch`), on both systems | `l2` fails in its comparison of bits | the test must keep its power | fails | none | code verification |
| H-3 | `small_fan_in_time_f1431` `p1`, wall time without and with the stored zeros, three runs each in turn on one machine | reported | the matrices of this test hold 78 percent zeros without any layers | 5 to 30 percent shorter | none | code verification |

## Results of amendment 10, 2027-01-02

[Run 53223137061](https://github.com/c4ss/rcfd/actions/runs/53223137061), Windows and Linux, the same on both unless said.

| Id | Measured | Limit | Verdict |
|---|---|---|---|
| G-1 | operator complexity 1.92, with the zeros 11.71 | 3 | passed; G-2 to G-4 passed too |
| – | the planted fault of the repair makes G-1 fail | fails | passed |
| G-8 | same path and fields, 120 linear iterations; complexity 1.33, with the zeros 1.61 | equal; 1.2 times | passed |
| G-9 | same path and fields; complexity 1.67, with the zeros 2.15 | equal; 1.2 times | passed |
| G-10 | complexity 1.54, with the zeros 1.78, which is 1.16 times | 1.2 times | **missed**; the test stops there and compares nothing |
| H-1 | `hierarchy_bits_f1376` with the one line: 2 passed | passes | passed |
| H-2 | with the one line, main's planted fault: `l2` fails | fails | passed |
| H-3 | Linux, 16,448 cells: 45.7, 45.9, 46.1 s without and 77.6, 77.8, 77.5 s with the zeros; the same printed values | reported | 1.69 times faster, for the whole test |

Without the one line `l2` fails, as E-3 found. On Linux `sa_supernodal_f624_bits` fails as well: a hash recorded on Windows, in the list of ADR 1143, not touched here.

**G-10.** The guard compares the two operator complexities, the entries of all levels over those of the first, and asks for 1.2. The case was too small for it: 480 cells in two dimensions give a hierarchy of few levels. Nothing has been shown about the repair in this solve. Amendment 11 takes a stronger case.

**H-3, a correction.** The row called the small fan a case "without any layers". That is wrong: it has thin layers on the blade, first cell 65 micrometres, growth 1.2. So there is no evidence here of a gain on a mesh without thin cells.

## Results of G-6 and G-7, 2027-01-02

[Run 53215867360](https://github.com/c4ss/rcfd/actions/runs/53215867360), 4 threads, one run each.

| Case | | today | repaired |
|---|---|---|---|
| L, 48,598 cells, thin layers | wait before the first step ends, with the stability estimate | 25.5 s | 8.0 s |
| | the same without the estimate | 3.1 s | 1.5 s |
| | with the estimate, **30 steps until the run ran away** | 203.0 s | 62.3 s |
| | without the estimate, the same 30 steps | 64.9 s | 20.4 s |
| N, 51,597 cells, no thin layers | first step, with and without the estimate | 3.5 and 1.4 s | 3.5 and 1.4 s |
| | 200 steps, with the estimate | 108.7 s | 109.0 s |
| | 200 steps, without it | 82.7 s | 82.0 s |

**G-6.** L did not hold: in all four forms `omega` ran away at step 30 of 200, with the same last pressure to all printed digits. So no run of 200 steps exists for L, its shares of the estimate (two thirds, where a quarter was expected) are those of a run that fails, and its factor of 3.26 is not an example of the gain. On N the estimate takes a quarter of the run, with and without the repair: 26 and 27 s.

**Which cases gain.** Those with cells much thinner than they are long, such as wall layers, where the pressure is solved with the multigrid: runs in time and the coupled solver. Cases that held: the small fan in time 78 to 46 s (H-3), the coupled solver on L in a steady run 5.19 to 1.99 s an iteration (E-6). A mesh without thin cells gains nothing (N), and neither does the default steady solver, which does not use the multigrid.

**G-7, the bend of ADR 1845 with 20 cells across:**

| Setting | Seconds a step | Hours for B and C | |
|---|---|---|---|
| a | 6.28 | 21.9 | 50 steps |
| b | 6.23 | 21.7 | 50 steps |
| c | 17.5 | 60.9 | ended with an error after 8 steps |
| d | 18.0 | 62.8 | ended with an error after 9 steps |
| a, estimate at its default | 16.2 | 56.4 | 50 steps |

Below the 7 to 15 s expected for a and b, but 22 hours is still far above the 6 that ADR 1845 allows: **its run stays too dear.** With the estimate on, a step costs 2.6 times as much.

## Amendment 11, 2027-01-02, before the run: a stronger case for G-10

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G-10 | as in amendment 10, on a sheared box of 16 x 20 x 16 cells, thin at two walls (largest over smallest height 50) | equal in every bit; at least 1.2 times as large, as before | as G-8 | equal; 3, as G-1 has 6 on a like mesh | 2.5 | unchanged default output |

The run is this test alone.

## Result of E-8 (2027-01-02, [run 53222403459](https://github.com/c4ss/rcfd/actions/runs/53222403459), Windows)

With the planted fault (entries below 1e-3 dropped) the comparison reports differences, so it can fail:

| Test file | Hierarchies compared, differing | Cycles compared, differing |
|---|---|---|
| `amg_contrast` | 8, **1** | 169, **25** |
| `amg_dominant_rows_f1386` | 15, 0 | 41, 0 |

**E-8 is met.** In the differing hierarchy the number of entries that are not zero is the same as without the fault (7490 on the second level); their values differ, since the fault drops parts of a sum. Only two test files were run with the fault; that the second shows nothing means that the fault does not reach its matrices.

## Result of G-10 (2027-01-02, [run 53230648551](https://github.com/c4ss/rcfd/actions/runs/53230648551))

| Row | Result | Limit | |
|---|---|---|---|
| G-10 | operator complexity 2.34, with the zeros 3.62, which is 1.55 times; 15 iterations both ways; number of iterations, residual and pressure equal in every bit | 1.2 times; equal | **passed** |

The estimate was 3 times, so the case holds fewer zeros than expected. The result is from the branch before `main` was merged into it on 2027-01-02.
