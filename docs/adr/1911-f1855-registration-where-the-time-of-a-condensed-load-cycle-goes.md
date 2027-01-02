# ADR 1911: F-1855 registration: where the time of a condensed load cycle goes

- Status: registered 2027-01-02, before its code and before any run of it
- Item: F-1855, from a user's case: a load cycle with friction takes many passes, and it needs much memory
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1855-where-the-time-of-a-cycle-goes`, on `f1810-factor-in-a-file` and `f1827-how-the-sides-move`

Size (agent): small

Brief: [docs/adr/briefs/f1855-where-the-time-of-a-condensed-load-cycle-goes.md](briefs/f1855-where-the-time-of-a-condensed-load-cycle-goes.md)

## What the code does today

With `condense = "on"` the bodies are condensed once (ADR 1724, ADR 1754). Each iteration then has two sparse passes through the factor of the bodies and a dense solve at the contact unknowns. The dense solve uses an earlier factor with conjugate gradients, which always go on to 1e-12 of the right-hand side. A contact solve ends when its residual and its energy are below their limits. The energy is compared with that of the first correction of the same solve, so a solve that begins close to its answer makes corrections although the residual is below its limit.

## Part 1, the count

- **D1, counted in the library,** in `condense::Work`: seconds of the dense part, of the sparse passes and of the contact search; how many linear solves began with the residual at or below its limit and no contact point changed, and the seconds of these iterations; and, for idea A, the step and the time at which the residual of the dense system passed the share that would do.
- **The share that would do** is that of ADR 1827 D13: 0.03 of the right-hand side, and 0.0003 once the residual of the contact solve is below 1e-6 of its first value.
- **D2, told.** After each pass of a cycle one line in the log: linear solves, dense steps and factors, and, for a pass of 10 s or more, the seconds of each part. A shorter pass has no seconds in its line, so that two short runs say the same (ADR 1827 D17). `rcfd solid --json` has the numbers of every pass under `cost.took.passes`. They are not in the report: it is compared bit by bit between runs, and a clock would spoil that.
- **No result changes.** Nothing that is counted is read by the solver.

## The two ideas, and when one is built

- **A:** the dense steps end at the share that would do. The correction is then less exact and more iterations can be needed; the residual by which a contact solve is accepted stays the true one.
- **B:** an iteration that begins with the residual at or below its limit, and with no contact point changed, makes no correction; the solve ends there.

From the passes after the first, `T` being their seconds together:

- **Saving of A** = `(P - 0.2 (T - P)) / T`. `P` is the time between the moment at which the share that would do was reached and the end of the dense part. 0.2 is the number of further iterations that the loose end cost in ADR 1827, addendum 3 to amendment 7.
- **Saving of B** = the seconds of the iterations that it leaves out, over `T`. It is the most that B can save.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | the ring below: saving of A | at least 0.15, else A is not built | the lead | 0.15, a guess | none | code verification (performance) |
| A2 | the ring below: saving of B | at least 0.15, else B is not built | the lead | 0.2, a guess from logs of other runs | 1.3 | code verification (performance) |
| C1 | a small cycle: linear solves, and those that began below the limit, against a count made from the lines of the log alone | equal | D1 | equal | exact | code verification |
| C2 | the same: dense steps and factors, all passes together, against those that the library counts today | equal | D1 | equal | exact | code verification |
| C3 | the same: seconds of the parts together, against those of the pass | at most the pass | the parts do not overlap | 0.9 of it | none | code verification |
| C4 | the report and the `.vtu` of the same, by this program and by that of the base | every byte but times | no result changes | equal | exact | unchanged default output |
| C5 | the older tests of contact, of cycles and of the cost, unedited | 0 failed | default output | 0 | exact | unchanged default output |
| M1 | the ring: most memory after the tightening or the first condensation, after the first pass and at the end, with the factor in memory and in a file, beside the sizes counted from the arrays | told, no limit | none | the peak is at the condensation; the file takes about a third off the whole run | none | code verification (performance) |
| M2 | the ring: seconds of a pass with the factor in a file over those in memory | told, no limit | none | 1.3 | none | code verification (performance) |

**The ring.** A ring pressed into a ring, radii 25, 40 and 55 mm, height 20 mm, interference 0.15 mm, friction 0.1, 4-node cells, 14 by 36 by 22 cells in each quarter ring, about 77 000 unknowns of which about 5100 at the contact. Two states as a cycle: a pressure of 30 MPa on the top of the inner ring, and none. `repeat_tolerance` 1e-3, 4 threads, with `--checkpoint`. Hosted. The Linux machine decides A1 and A2, as in ADR 1827; the Windows machine is told.

- **If the cycle repeats after two passes,** there is one pass to judge by, and that is said. If the two systems fall on different sides of a limit, that is said too, and the lead decides.
- **Planted fault.** The solves that began below the limit are counted from ten times the limit on: C1 must fail.
- **If an idea is built,** it gets an amendment with its rows before its code: results within 1e-6, a key that is off by default, and the saving measured against the count.
- **What this cannot say.** One ring is one case. Other shares of contact unknowns give other shares of time. The count goes into every cycle's log so that each user sees their own.

## Addendum 1 (2027-01-02, with its code, before any run)

- **C2** compares the last pass alone, since the report has the dense steps and factors of each state of the last pass and not of all passes.
- **The first pass** counts the condensation when nothing was condensed before it, so the seconds of condensing are a part of their own.
- **The large ring is run three times:** in memory, with the file, and in memory again. A1 and A2 are judged by the run with the smaller saving of the two in memory; M2 takes the faster of them.

## Amendment 1 (2027-01-02): the count, run 53266831914

**The large ring,** 74 100 free unknowns, 4940 of them at the contact. The cycle repeats after 3 passes. Seconds, 4 threads; the Linux and Windows machines are different computers, so only the shares compare.

| Linux, in memory | Pass 1 | Pass 2 | Pass 3 |
| --- | --- | --- | --- |
| all | 36.2 | 58.8 | 57.6 |
| dense part | 24.1 | 50.4 | 49.7 |
| factor of the bodies | 1.3 | 2.1 | 1.9 |
| contact search | 2.7 | 3.7 | 3.5 |
| condensing | 6.1 | 0 | 0 |
| writing | 0.07 | 0.06 | 0.05 |
| linear solves, and those begun below the limit | 43, 12 | 67, 7 | 62, 9 |
| dense steps, dense factors | 339, 8 | 502, 19 | 575, 18 |

| Row | Linux | Windows | |
| --- | --- | --- | --- |
| **A1, saving of A** | 0.324 and 0.324 | 0.333 and 0.339 | limit 0.15: **A is built** |
| **A2, saving of B** | 0.025 and 0.026 | 0.028 and 0.028 | limit 0.15: **B is not built** |
| C1, C3 | equal in 6 passes; the parts are 73 to 76 % of a pass of 0.2 s | the same; 76 to 78 % | met |
| C4 | report and `.vtu` byte for byte | the same | met |
| C2 | not run: the test asked the report for a key that is called otherwise | the same | open |
| M2, a pass with the file over one in memory | 1.014 | 1.074 | told |
| planted fault | caught by C1 | caught by C1 | |

- **The dense part is 86 % of a pass after the first,** 85 % on Windows. In the large ring the parts that are counted make 96 %. I had expected B to be the larger of the two; it is not, since a solve that begins below the limit is one of the cheap ones.
- **How the dense part goes with the threads** is not known: every run had 4.
- **M1, the peak is not at the condensation, as I had estimated, but in the first solve after it** and grows a little in each pass. Most memory in GB, Linux:

| | before condensing | bodies condensed | after state 1 | end | Windows, end |
| --- | --- | --- | --- | --- | --- |
| in memory | 0.46 | 0.82 | 1.06 | 1.09 | 0.92 |
| factor in a file | 0.41 | 0.41 | 0.72 | 0.75 | 0.59 |

- **What holds it.** Counted from the arrays: the factor of the bodies 0.34 GB, the matrix seen from the contacts 0.10 GB, its dense factor 0.10 GB. The model and the program held 0.32 GB before the condensing. The rest of the rise in the first solve, about 0.15 GB, was not taken apart; the columns for changes of a dense factor (ADR 1866 D6) are of that size.
- **The file** takes 0.34 GB off the peak, which is the factor whole: 31 % on Linux, 36 % on Windows.
- **Older tests** of cycles, condensed bodies and the told cost: green, but for seven that do not fail by this code. Four have hashes that are known to differ on Linux. `solid_case_together_f1660` G1 waits for an edit that is with the maintainer (ADR 1866). `solid_case_sides_f1827` check I failed by its own test, which is repaired since (ADR 1883 amendment 5). `solid_continue_f1661` of `rcfd-workspace` did not find the runner, which the workflow had not built.

## Amendment 2 (2027-01-02, before its code): idea A, the dense steps end when they have done enough

- **D3, the key.** `[contact_solver] dense_steps = "exact"` (default) or `"enough"`, left out of hashes and written files at its default; in the library `ContactOptions::dense_steps`. With `"enough"` the conjugate gradients at the contact unknowns end at the share of part 1: 0.03 of the right-hand side, 0.0003 once the residual of the contact solve is below 1e-6 of its first value. A try that gives up early (ADR 1751, amendment 2) is judged by that share too.
- **D4, what stays exact.** A new dense factor is used as it is. The residual that accepts a contact solve is the true one, with its limit as before.
- **D5,** refused beside `condense = "off"`, where there are no such steps. With `"auto"` it does nothing where the run does not condense.
- **D6.** The result is not the same in every bit as with `"exact"`. A run that goes on from a file of a cycle has the bits of one without a break, as before, if both have the same key.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| E1 | the large ring: seconds of the passes after the first, with the key over without; without it twice, the faster counts; Linux decides | at most 0.85 | the lead's 15 % | 0.68, from A1 | 1.25 | code verification (performance) |
| E2 | the same runs: the number of passes; of each state the largest displacement and von Mises stress, the normal and the friction force and the largest pressure of the contact, each over its own value | equal; 1e-6 | the lead | equal; 1e-9 | 1e3 | code verification |
| E3 | a small ring, no key and `"exact"` | the same report | D3 | equal | exact | unchanged default output |
| E4 | the same with `"enough"`: fewer dense steps than without, and the results of E2 | met; 1e-6 | D3 | half the steps; 1e-9 | 2 | code verification |
| E5, **the counter-case** | the same ring with friction 1 and a pressure of 0.1 MPa, so that hardly anything slides and the old factor fits well: dense steps, and linear solves, of the passes after the first, with the key over without | at most 1.1 each | nothing may get worse where there is little to gain | 1.0 | 1.1 | code verification (robustness) |
| E6 | the small ring with the key, factor in memory and in a file; and stopped after pass 2 and gone on with | the same `.vtu` | D6 | equal | exact | code verification |
| E7 | the key beside `condense = "off"` | refused at the key | D5 | met | exact | code verification |
| E8 | C2 of part 1 with its key put right; the older tests as in C5 | as there | as there | as there | as there | code verification |

- **Planted faults.** (2) The key is read and not handed on: E4 must fail. (3) The steps end early without the key too: E3 must fail, by a check that without the key some time is spent beyond the share that would do.
- **Decision rule.** E1 at most 0.85 and E2 to E7 met: the key stays, off by default. E1 above 0.85 on Linux: the code is not merged, and the count of part 1 stays. If E5 is missed alone, the key stays and its guide says when it does harm.

### Addendum 1 to amendment 2 (2027-01-02, with its code, before any run)

- **E2 compares whole fields** and not the largest values of the displacement and of the stress alone: of every point array in the `.vtu` the largest difference over the largest value. Left out are the life and the damage, which are powers of the stress, and the status of the contact points, which is a number of a kind. The normal and the friction force and the largest pressure come from the report. Same limit, 1e-6.
