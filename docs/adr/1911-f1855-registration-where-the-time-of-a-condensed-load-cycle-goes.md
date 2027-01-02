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
