# ADR 1421: F-1346 registration: the pressure mode near the steep faces, and a notice during the run

REGISTERED 2026-12-23, written before any code of F-1346 and before any run of its checks. Brief: `docs/adr/briefs/f1346-pressure-mode-notice.md` ([the brief](briefs/f1346-pressure-mode-notice.md)). Rules: `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Deps: F-1332, F-1315, F-1316.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `f1346-pressure-mode-notice` on 3cf34367b (`lead-batch20-1223`). Scratch folder `E:/projects/cfd/w49i-work/f1346-pressure-mode-notice-scratch`.

Size (agent): done; 1; 4; 0; 300000

The item has two parts. **Part 2, the notice during the run, comes first and is registered here in full.** Part 1, the estimate at `rcfd check`, is registered by an amendment before its code; its new held-out set is fixed here, so that nothing learned in part 2 can choose it.

## Part 2: the notice

**What the run has anyway:** the pressure of every cell after each iteration. With `d(n) = p(n) - p(n-1)`, as in ADR 1377:

- the *product* `r(n)` of `d(n)` and `d(n-1)`, divided by their norms: -1 for a change that flips its sign every iteration;
- the *swing* `A(n)`, the root mean square over the cells of `(d(n) - d(n-1)) / 2`, unweighted.

An iteration *swings* if `r <= -0.9`. A *streak* is an unbroken row of swinging iterations. The first two iterations are left out: they hold the start. The notice is given at the first iteration at which one of these holds:

- **slow**: the streak has 100 iterations or more, and `A` is 10 times its smallest value within the streak;
- **steep**: the streak has 10 iterations or more, `A` has at least doubled in the last 10, and `A` is 10000 times its smallest value in the run.

A swing that dies out can meet neither: both ask for growth inside the streak.

**Two forms, why.** The fan passages grow by 2 % an iteration and end at a ceiling 44 to 300 times above their lowest swing. The ramps grow by 20 % and more, with breaks in the streak, and the guard stops them soon.

**When it is watched.** Steady incompressible `simplec` or `simple` with `solver.velocity_correction = "gradient"`. When the condition is met, and only then, the largest non-orthogonality of the mesh is computed once; below 45 degrees nothing is said, because the advice would be wrong. ADR 0084 and ADR 1414 find the mode stable at 45 degrees. On an orthogonal mesh a swing has another cause, and `face_flux` is no cure for it.

**What it says**, once in a run: a `warning` event with `kind = "pressure_mode"`, through the list of run-time warnings that `rcfd run` and the runner read already, and one line in the log of a session with its `warning` event, as F-1315 does. Fields: `iteration`, `since` (start of the streak), `growth`, `cell`, `position`, `patch`, `message`, and `fix` in the form of the rules. The cell is that of the largest `|d(n) - d(n-1)|`; the patch is the one whose face centre lies nearest to that cell's centre. The sentence:

> the pressure swings with a period of two iterations and grows: 225 times since iteration 5, noticed at iteration 105, largest in cell 4711 at (x, y, z), nearest patch "hub"; this is the mode of the gradient correction on steep faces, not the flow (ADR 0084): set solver.velocity_correction = "face_flux", which cures it and has the same converged solution

**Bits.** The watch reads the pressure and writes nothing that a solver, a monitor, a report, a result file or a hash reads. It keeps two arrays of the length of the mesh. The outcome, the exit code, the reason and the `finish` event stay as they are. The only thing that differs is one more event in the status stream of a run that is noticed, and the sequence numbers after it.

**Restart.** The watch begins anew with the first iteration of a continued run, as that of F-1315 does.

### What was known when these numbers were fixed

The two forms were tried with a script on the 95 records of ADR 1377 and ADR 1414 before this text was written. One set of numbers was tried. Results:

| Records | Noticed |
|---|---|
| the ramps of 58 and 60 degrees at 0.1 | at 61 and 37; the guard stops them at 125 and 77 |
| the other 13 runs of ADR 1414 that grow | all, 9 of them at 45 or before |
| the default passage and its variants that grow: G, C, G1, T, K3, K4, K6 to K10, R0, W | all; G at 105, C at 1222, G1 at 125, T at 135, W at 296 |
| C1, which grows by 0.04 % | **no**: 3.4 times in 595 iterations |
| every run that settles, and every run with `face_flux` | none |

The nearest to a false notice: the ramp of 60 degrees at 0.2, which settles after 916 iterations, has a swing 326 times its lowest (limit 10000), its longest streak is 61 (limit 100). The example fan swings for 1266 iterations and grows by 1.01 in them (limit 10). The numbers are thus set on known cases; the shipped cases other than the fans, the labelled ramps and the new held-out set were not looked at and are the test.

## The new held-out set H2, for both parts

Sixteen cases, none of them run before as far as the records show. Built like those of ADR 1414.

| Group | Cases |
|---|---|
| Ramps under a fixed wall, 40 x 20 | 53 degrees at 0.25 and 0.6; 58 degrees at 0.15 and 0.35 |
| Ramps under a symmetry plane, `corrected` | 54 and 60 degrees, each at 0.08 and 0.12 |
| Ramp of 60 degrees, 20 x 10 | 0.1 and 0.4 |
| Channel sheared by 55 and 60 degrees | 55 at 0.02; 60 at 0.02 and 0.05 |
| Passages | M1 of ADR 1377 (36960 cells), M1 with `span_grading = "capped"`, M2 with `alpha_u = 0.7` |

*Settles* and *grows* as in ADR 1414: run with the shipped settings and with `face_flux`, cap 3000. A case whose `face_flux` run does not settle does not count and is named.

**Order:** the flows of H2 are run only after the predictions of part 1 are committed. Everything else of part 2 is done before.

## Checks of part 2

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | the ramps of 58 and 60 degrees at 0.1, by the product | noticed once, before the guard (125 and 77), with iteration, cell, patch and `face_flux` | the acceptance | 61, 37 | 2 | code verification |
| T2 | the 95 records through the product's own judge | the table above, iteration for iteration | the script above | equal | exact | code verification |
| T3 | every shipped steady case, run to its own end | no notice | the acceptance | none | 10 | code verification |
| T4 | the settling cases of ADR 1414, sets N and H, by the product, cap 3000 | no notice | the acceptance | none | 30 | code verification |
| T5 | H2, by the product | no settling case noticed; growing ones that are missed are named | the acceptance | none | - | code verification |
| T6 | made-up histories: falling, standing, a dying swing after a jump, a swing of 99 iterations, a swing that stands still for 1000, a growing one of each form | only the last two forms are noticed, each at the iteration that the rule gives | negative controls | as said | exact | code verification |
| T7 | the condition met on a mesh below 45 degrees; `face_flux`; `coupled`; a transient run | no notice | this design | none | exact | code verification |
| U1 | T3's runs, base against branch: monitors, solution, report, exit code, status stream without wall times | equal bytes | the acceptance | equal | exact | unchanged default output |
| U2 | the ramp of 60 degrees at 0.1, base against branch | one more event; all else equal | this design | as said | exact | unchanged default output |
| U3 | `baseline_hashes`, `case_hashes_w48u`, `residual_growth_f1315` (three crates), `steep_faces_f1316`, `w35b_steady_guard`, `run_control`, `w19c_run_control`, unit tests of `rcfd-api` | 0 failed, none edited | rule 3 | 0 | exact | unchanged default output |
| C1 | cost of the watch on the default passage, 138192 cells, over the time of an iteration | at most 1 % | threshold of this protocol | 0.1 % | 10 | code verification |
| Q | clippy `-D warnings` and format of the crates touched, `docs_site`, every mutation patch applies, `process_report.py --check`, the proposal | as stated | rule 7 | met | exact | code verification |

**Mutations:** MU1, the growth inside the streak is not asked for (T6, the dying swing; committed). MU2, the gate of 45 degrees is left out (T7). MU3, the notice is given again after the first one (T1).

**Not covered:** the inner loop of `[mesh.adapt]`; `coupled`; a growth like C1's. A passage that is already at its ceiling when a run is continued: nothing grows there any more.

**Decision rule of part 2:** met if T1 to T6 and U1 to U3 hold. A settling case that is noticed is a miss, and the numbers above are not moved after it. The status of the item is judged when both parts are in.

## Amendment 1 (2026-12-23, before the registered runs of T2 to T5, U1, U2 and C1)

The first build ran T1, T6, T7 and an existing test. Two things came up.

**The steep form was written wrongly.** T6's dying swing after a jump was noticed: with a streak of exactly 10 the value "10 iterations ago" lies before the streak, so the jump itself counted as growth. The text above says that both forms ask for growth *inside* the streak; the formula did not. Corrected: the swing 10 iterations ago must belong to the streak, so the streak has at least 11 iterations. No number changes. T2's expected iterations are formed anew with the script corrected in the same way; those of T1 are looked at in that step.

**With `solver.steady_divergence_guard = "residual_growth"` no notice is given.** ADR 1387 decided that a run with this opt-in stop has no separate warning, since the reason of its end says everything, `face_flux` included, and `residual_growth_f1315` a5 checks that its stream has no `warning` event. That test is not edited. The price: a run with this value that swings but is stopped by another trip first is not told. T7 gets this as a further case.

## Amendment 2 (2026-12-23, before any code of part 1): the estimate near the steep faces

**The estimate** is E1 of ADR 1414 (one iteration of the run, then 28 vectors, solves to a relative 1e-9, warned if `g >= 1`), made on a part of the mesh cut out of it. Nothing of E1 is changed or fitted.

**The part.**

1. Seeds: the cells with an internal face of 45 degrees or more. Without a seed nothing is estimated and nothing is said. 45, not 55 as today, because ADR 1414 saw a ramp of 50 degrees grow.
2. The seeds are ranked by a score of their worst face and taken in that order. Each brings two rings of face neighbours, and across a periodic seam the partner cells, until the part holds `N` cells. If all seeds with their rings are fewer, the part is smaller.
3. The cells are cut out with `rcfd_mesh::subset::remove_cells`. Every remaining patch keeps its conditions, face for face. On the cut the change of the pressure is zero and the velocity has no gradient; the convecting flux, the face viscosity and the sinks are those of the full solver after its first iteration.

A zero pressure on the cut can only hold the mode down. The part therefore errs towards silence.

**Three scores**, with `Re = U d / nu` of the face as in SV306: S1 the angle; S2 the smallest `Re`; S3 the largest `tan^2(angle) / (1 + Re)`. **Three sizes**: `N` = 10000, 20000, 40000.

**Diagnosis first**, on G, C, G1 and S5 only: where the pressure part of the full mode lies, and how many of the first cells of each score hold 90 % of its square. It is printed for the record. It chooses nothing.

**Choice of score and size**, on the labelled sets P, N and R of ADR 1414. The channel of 60 degrees at 0.001 is labelled *settles* here, since its flow was run and converges. For meshes of at most `N` cells with all seeds in, the size makes no difference, so only the large cases decide. The sizes are gone through from the smallest, within a size S1, S2, S3; the first pair that is wrong on at most as many cases as the full E1 (3 of 55: two symmetry ramps, the ramp of 60 at 0.2) and warns on no shipped case is taken. If no pair is, the one with the fewest wrong verdicts is taken, the smaller first. After the choice nothing is changed.

**Then**, with that pair: the verdicts on H, whose flows are known since ADR 1414, and the predictions for H2, which are committed as an addendum before any flow of H2.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| E1a | the part is the whole: with every cell in the part, `g` against the full estimate, on a ramp and the sheared channel | within 1e-6 | solves to 1e-9, condition of the eigenvalue 1e2 | 1e-8 | 100 | code verification |
| E2 | labelled cases (P, N, R): wrong verdicts | fewer than today's rule on the same cases | the acceptance | 5 against 10 | 5 | code verification |
| E3 | held-out cases of ADR 1414 that count (23) | fewer than today's 6 | the acceptance | 3 | 3 | code verification |
| E4 | H2, the cases that count | fewer than today's rule, on at least 10 that count | the acceptance | 2 against 4 | 2 | code verification |
| E5 | the 20 shipped cases | none warned | the acceptance | 0 | none | code verification |
| E6 | time of all that `rcfd check` would do besides what it does today, on a passage of at least 1000000 cells, two threads | at most 60 s | threshold of this protocol: a check is waited for | 40 s | 1.5 | code verification |
| E7 | linearity defect, every case | at most 1e-5 | ADR 1414 V2 | 1e-6 | 10 | code verification |

"Today's rule" is SV306 without its restriction to `simplec` where a case is `simple` (K6): there it is silent, and that counts as wrong, as ADR 1414 counts it not; both numbers are given and the smaller one is the limit.

**Decision of part 1.** If E1a to E7 all hold, the estimate replaces today's rule. The code, its tests, its mutation and the stop request get their checks in a further amendment. Any existing test that pins today's rule is not edited; the change is then held with old and new text for the maintainer. If one of E2 to E6 fails, today's rule stays, no product code of part 1 is written, and the addendum says why.

**Harness.** A new test file `crates/rcfd-api/tests/pressure_mode_near_faces_f1346.rs`, with E1a in the suite and the measurement ignored, steered by the environment.

**Mutation MU4**, on E1a: the flux of a cut face whose kept cell was the neighbour is not turned round. E1a then needs a part that is not the whole; it gets a second half: a part that leaves out cells at the far end, where the mode is weak, has a flux sum in each of its cells equal to that of the full mesh to round-off.

## Addendum 1 (2026-12-23): the predictions for H2, written before any of its flows

Committed before the first flow of these cases. "Part" is the estimate near the steep faces with the pair that was chosen (`N` = 10000, S1), the one that E4 judges. "Full" is E1 of ADR 1414 on the whole mesh, for the record. "Today" is SV306 as it is.

| Case | Cells in the part | Part, `g` | says | Full, `g` | says | Today |
|---|---|---|---|---|---|---|
| ramp53-0.25 | part 151 of 800 | 0.6228 | settles | 0.9844 | settles | silent |
| ramp53-0.6 | part 151 of 800 | 0.6456 | settles | 1.0903 | grows | silent |
| ramp58-0.15 | part 217 of 800 | 0.3834 | settles | 0.9112 | settles | warned |
| ramp58-0.35 | part 217 of 800 | 0.7971 | settles | 1.1312 | grows | warned |
| sym54-0.08 | part 293 of 800 | 0.0415 | settles | 0.4415 | settles | silent |
| sym54-0.12 | part 293 of 800 | 0.1778 | settles | 0.5142 | settles | silent |
| sym60-0.08 | part 404 of 800 | 0.3333 | settles | 0.4187 | settles | silent |
| sym60-0.12 | part 404 of 800 | 0.0000 | settles | 0.4577 | settles | warned |
| coarse60-0.1 | part 81 of 200 | 0.2220 | settles | 0.4641 | settles | silent |
| coarse60-0.4 | part 81 of 200 | 0.5682 | settles | 0.7902 | settles | warned |
| chan55-0.02 | part 400 of 400 | 1.0042 | grows | 1.0042 | grows | warned |
| chan60-0.02 | part 400 of 400 | 1.1898 | grows | 1.1898 | grows | warned |
| chan60-0.05 | part 400 of 400 | 1.5341 | grows | 1.5341 | grows | warned |
| M1 | part 5412 of 36960 | 1.0406 | grows | 0.6906 | settles | warned |
| M1-capped | part 4736 of 36960 | 0.6239 | settles | 0.7750 | settles | warned |
| M2-au0.7 | part 5890 of 21288 | 0.9108 | settles | 0.8800 | settles | warned |

**The choice of the pair.** In every labelled case all seeds with their rings are fewer than 10000 cells, at most 6829 of 138192. So the nine pairs give the same part. None is wrong on at most three cases; the first with the fewest wrong ones is `N` = 10000 with S1.

**A fault of the harness, corrected before these numbers.** With the diagnosis switched on, the part was cut out of a solver whose flux the full estimate had changed. The estimate now gives the flux back, and E1a makes the full estimate first. The runs without the diagnosis, which are those of the labelled sets, were not touched by it. A first printing of the table above came from the faulty order; no flow had been run.

## Amendment 3 (2026-12-23, before the four runs it is about)

T4 names the settling cases of H by the product. `rcfd run` refuses the passage M3: its steepest face has more than 85 degrees, the mesh check fails and the command ends with code 4 before the flow starts. This holds without F-1346 too. M3 and the three passages that come after it in the list (M2, M3 with `alpha_u = 0.7`, the coarse sector with `alpha_u = 0.7`) are therefore run through `runctl::drive`, the loop that `rcfd run` uses, by an ignored test. No limit changes.

## Addendum 2 (2026-12-23): results

**Part 2, the notice, is met. Part 1, the estimate near the steep faces, is not: today's SV306 stays, and no product code of part 1 was written.** The reason is a finding: on the fan passages the mode does not sit on the steep faces.

### Part 2

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | noticed once, before the guard | iterations 61 and 37; the guard stops at 125 and 77; cell, patch `xmin`, `face_flux` named | yes |
| T2 | the table, iteration for iteration | 88 records equal the script | yes |
| T3 | no notice in a shipped steady case | none in 20 | yes |
| T4 | no notice in a settling case | N: 14 of 14 silent; H: 10 of 10 that settle silent. The 13 of H that grow are noticed, all | yes |
| T5 | H2 by the product | 7 grow, 7 noticed; 8 settle, 8 silent; one does not count | yes |
| T6 | only growing swings | as registered, after amendment 1 | yes |
| T7 | nothing below 45 degrees, with `face_flux`, `coupled`, transient, or beside the opt-in stop | nothing; transient by reading only | yes |
| U1 | base and branch equal | 20 cases: every file, the exit code and the stream without wall times | yes |
| U2 | one more event, else equal | so | yes |
| U3 | 0 failed, none edited | 0 failed in the listed suites, `rules_w19c` besides | yes |
| C1 | at most 1 % of an iteration | 0.009 % (1.9e-4 s of 2.0 s, 138192 cells) | yes |

Over H and H2 the notice is right on all 38 cases that count, today's SV306 on 26. The two do not compete: SV306 speaks before the run, the notice after 18 to 2305 iterations. Where a mode grows fast the notice precedes the guard by 10 to 85 iterations. Where the run stands still at a high residual and no guard trips, it is the only word that names the cause: seven cases of H and H2.

### Part 1

| Id | Limit | Measured | Met |
|---|---|---|---|
| E1a | within 1e-6; flux sums to round-off | equal to every printed digit; within 1e-12 | yes |
| **E2** | fewer wrong than today on P, N, R: 10, or 11 with K6 | **17 of 55** | **no** |
| **E3** | fewer than today's 6 | **8 of 23** | **no** |
| E4 | fewer than today's on H2, at least 10 count | 5 of 15 against 6 | yes |
| E5 | no shipped case | none; largest `g` 0.52 | yes |
| E6 | at most 60 s for 1000000 cells | 32.7 s for 1075008 cells: 31.5 s for the seeds and the first iteration, 1.2 s for the estimate on 10001 cells | yes |
| E7 | at most 1e-5 | 5.9e-8 | yes |

It is quick and silent, and silent is what is wrong with it: of the 18 labelled cases that grow it warns on one. All eight growing passages get a `g` of 0.59 to 0.82, where the full estimate gives 1.003 to 1.16.

**Why.** Share of the square of the mode's pressure, by the steepest internal face of the cell (the full estimate):

| Case | below 30 degrees | 30 to 40 | 40 to 45 | 45 and more | cells of 45 and more |
|---|---|---|---|---|---|
| G, default passage | 0.189 | 0.324 | 0.486 | 0.000 | 3502 of 138192 |
| C, capped | 0.143 | 0.320 | 0.535 | 0.000 | 3268 |
| G1, `n_mid = 1` | 0.035 | 0.664 | 0.302 | 0.000 | 3144 of 133104 |
| S5 | 0.054 | 0.316 | 0.630 | 0.000 | 3502 |

- On the passages the mode is largest in cells of 40 to 44 degrees with a face Reynolds number of 0.14 (1.12 in S5), the place that ADR 1377 found (A3). The 73 degree faces, which SV306 names, are elsewhere and take no part. SV306 warns on these passages for the wrong faces.
- On the ramps under a fixed wall the mode fills the height of the channel; 63 to 72 % of it lies in cells below 10 degrees and 4 to 17 % in cells of 45 or more. Cut to the steep cells it loses what lets it grow.
- Where every cell is steep, in the sheared channels, the part is the whole and the estimate is right as often as the full one.

The boxes of ADR 0084, with square cells, are stable up to 57.5 degrees. Here cells of 40 degrees suffice. Which property sets the limit there (flat cells, viscous flow) was not measured.

**The full estimate** of ADR 1414 on H2, for the record: 2 of 15 wrong, the two symmetry ramps of 60 degrees, whose mode turns unstable only in the run. The notice catches both.

### Corrections and deviations

- The registration speaks of 95 records. The list holds 88.
- `since` was registered as the start of the streak. The product gives the iteration of the smallest swing from which `growth` counts; with the start of the streak the two fields would not belong together.
- Amendment 2 says that a zero pressure on the cut can only hold the mode down. That is wrong: M1 settles, its full `g` is 0.691, and its part gives 1.041, a false warning. The cut makes a mode of its own.
- The gate of 45 degrees looks at the steepest face of the mesh, not at the place of the swing, so the finding above does not touch it. A mesh whose steepest face has 40 to 45 degrees, and on which the mode could grow by that finding, gets no notice; no such case is on record.
- The sentence of the notice says "the gradient correction on steep faces". For the passages "on non-orthogonal faces" would be exact. The text is as registered.
- `residual_growth_f1315` in the command line crate is called `residual_growth_cli_f1315`.
- T7's transient run was not made. It holds by the code: the watch returns unless the engine is the steady one.
- H2: M2 with `alpha_u = 0.7` does not settle with `face_flux` in 3000 iterations either and does not count.

### Mutations

MU1 (committed) fails T6; MU2 fails T7; MU3 fails T1, T7 and the session test; MU4 fails the second half of E1a.

Size (actual): done; 0; 3; 0; 300000

### For the lead: what could follow

An estimate before the run must see the whole mesh, or be cut by another rule than the angle. Neither is proposed: the notice catches what the estimate was for, some tens of iterations later, at no cost. If a check before the run is wanted all the same, the full estimate on meshes of up to about 20000 cells is the honest form; it takes seconds there and says nothing for larger ones.

### For the lead: roadmap entries

> F-1346: done. ADR 1421, 2026-12-23: a steady simple or simplec run says once, with a warning event and a log line, that its pressure swings with a period of two iterations and grows: the iteration, the cell, the nearest patch and the cure, solver.velocity_correction = "face_flux". Right on all 38 held-out cases that count; the ramps of 58 and 60 degrees at 0.1 are noticed at 61 and 37, before the guard; no shipped or settling case; results, exit codes and hashes unchanged. The estimate of ADR 1414 on the cells around the steep faces was measured and refused: wrong on 17 of 55 labelled cases against 11 for today's SV306, because on the fan passages the mode sits in cells of 30 to 45 degrees and not on the steep faces. SV306 stays as it is.

## Addendum 3 (2026-12-23): on the batch of today

The branch holds a merge of `lead-batch20-1223` (98db5b713); F-1340's watch stands beside this one. T3 and U1 above ran with the shipped C-grid fan of 3cf34367b. Since b1bbf6018 (F-1267) that case has another mesh; on the merged tree it converges after 352 iterations without a notice. The base was not run again for it.

`steep_faces_f1316` s1 fails on the merged tree: it asks for at least 7 shipped cases with steep faces and finds 6, because the new C-grid mesh has none of 55 degrees. The cause is that change of the case, not F-1346; the test is not edited.
