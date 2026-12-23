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
