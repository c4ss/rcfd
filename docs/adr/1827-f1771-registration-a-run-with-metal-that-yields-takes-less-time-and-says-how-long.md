# ADR 1827: F-1771 registration: a run with metal that yields takes less time, and its check says how long

- Status: measurement recorded 2027-01-01, before code. The rows for the repair come as amendments, each before its code
- Item: F-1771, from a user's wish: the check told a range of sixteen times for a case with `[yielding]`, and the run takes far longer than the same part without it
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1771-condense-with-yielding`, on solid trial 17

Size (agent): medium, in two steps: the estimate first, the solve second

Brief: [docs/adr/briefs/f1771-yielding-in-less-time.md](briefs/f1771-yielding-in-less-time.md)

## The idea that was asked for, and why it is dropped

The idea: cells that stay elastic are condensed once onto the contact nodes and the cells that yield, and only the rest is factored in each iteration. It was measured first, with timers that are not in the repository.

**Case.** The ring in a seat of F-1758: 4-node tetrahedra, two contacts, three stages of five load steps with heat and unloading, `sliding = "small"`, a small load that holds the ring in every stage. 2 threads; the machine did other work, so the times are rough and the counts are not.

| 51 700 unknowns | No `[yielding]` | 0.2 % of the cells yield | 8 % yield |
| --- | --- | --- | --- |
| whole run, s | 225 | 226 | 364 |
| numeric factorisation, share of the solve | 83 % | 83 % | 85 % |
| ordering of the unknowns | 8 % | 6 % | 6 % |
| force and tangent of the metal | 0 | 1.4 % | 1.3 % |
| iterations in 15 load steps | 79 | 81 | 94 |
| factorisations | not counted | 31 | 54 |

One factorisation takes 5.7 s, one solve with a finished factor 0.1 s.

**What would be kept** is a dense matrix. With the contact nodes and one layer of cells around the yielding ones it has 6 300 of 51 700 unknowns when 0.2 % yield, and 13 700 when 8 % do. A dense factor of 13 700 rows takes about 4e11 multiply-adds. The sparse factor of everything takes about 3e10 to 5e10; this number is an estimate and was not counted. So the dense one costs some ten times more, and about 2.3 GB for the three matrices. Where the count of kept rows grows in proportion to the mesh, a finer mesh makes it worse.

**Heat.** When the stiffness depends on the temperature, all cells of the material differ from the first stiffness in every load step with another temperature: 10 224 cells instead of 48 in one case. The condensation would have to be made again in each of them, to save about two factorisations per load step.

So it could pay below about 1 % of yielding cells only. Without yielding, `condense` does pay: 9.5 s against 33 s at 16 000 unknowns. **Dropped**; `condense = "on"` stays refused beside `[yielding]`.

## Step A, next: the estimate of the check

It counts 10 to 40 factorisations per load step, a rule that came from elastic contact solves with one load step (ADR 1713, amendment 3). It then halves and doubles the time. In the runs above its lower end was above what was needed.

## Step B, to be measured before it is registered

The last sparse factor stays and serves as the preconditioner of conjugate gradients for the changed matrix; a new factor is made when that takes too many steps. No cells have to be chosen, and the residual is that of the true matrix. It is dropped if it takes more than about 30 steps in a solve. It would come behind a setting, since an answer within the tolerance of the solver does not have the same bits.

## Amendment 1 (2027-01-01): the last factor as a preconditioner, measured on small models; one larger run is left

The same case, 2 threads, conjugate gradients to 1e-11 of the right-hand side, a new factor after 60 steps without success. The shares are yielded volume. The normal forces of the cases that were compared agree to 3e-13.

| Case | Factors before | With the old factor | Steps in a solve: middle, 90 %, most | Time in the solves, before and with, s |
| --- | --- | --- | --- | --- |
| 7 900 unknowns, 0.3 % yield | 22 | 5 | 35, 50, 50 | 9.5, 19.8 |
| 7 900 unknowns, 5 % | 38 | 6 | 19, 50, 50 | 14.8, 21.1 |
| 7 900 unknowns, 22 % | 49 | 9 | 25, 42, 50 | 17.5, 25.5 |
| 51 700 unknowns, 6 % | 54 | 11 | 20, 45, 57 | 355, 360 |
| 3 700 unknowns, friction 0.1 | 797 | 90 | 39, 51, 60 | 81.4, 84.5 (whole run) |
| the same, nothing yields | 782 | 53 | 38, 55, 60 | 83.5, 68.5 (whole run) |

The steps come from the contact points that open and close more than from the metal: without `[yielding]` it takes 43 in the middle. With friction the matrix of a case file is symmetric, since the bound is held during a solve, so conjugate gradients apply there too.

**No gain up to 51 700 unknowns.** A factor grows faster with the mesh than a step, so the lead asks for one larger run before the verdict: about 206 000 unknowns, one stage of heat and load in 4 steps, 5 to 6 % yielding, 4 threads; before, with the old factor, and with an inner tolerance of 0.03 of the outer residual (a hundredth of that once the residual is below 1e-6).

- **Prediction:** the tight one gains 1.8 (1.2 to 2.5), the loose one 3 (1.5 to 4).
- **Rule, set before the run:** a gain below 1.5 in the time of the solves for both drops it for good. Above, it is registered as a setting that is off by default.

**One ordering for the whole run** would save at most the 6 to 8 % that the orderings take, at the price of more fill. Dropped.

## Amendment 2 (2027-01-01, before its code): step A, the estimate for `[yielding]`

**What was counted,** in the ring in a seat, factorisations in the whole run:

| Cells | Friction | Stages on the way | Load steps | Counted | Rule below |
| --- | --- | --- | --- | --- | --- |
| 4 nodes | no | 3 | 3 | 24 | 21 |
| 4 nodes | no | 3 | 15 | 14 (nothing yields), 22, 36 to 38, 49, 31 and 54 on the finest mesh | 33 |
| 4 nodes | no | 3 | 60 | 68 | 78 |
| 4 nodes, 3 cycles, heat | no | 7 | 35 | 98 | 77 |
| 10 nodes | no | 3 | 3, 6, 15 | 59, 72, 104 | 60, 72, 108 |
| 4 nodes | 0.1 | 3 | 3, 15 | 186, 797 | 105, 525 |

- **D1, the count.** Without friction: 6 for each stage and 1 for each load step with 4- and 8-node cells, 16 and 4 with nodes on the edges. With friction: 35 for each load step; the lead saw about 20 iterations a step in a run of their own, here it was 53 and 62. The reply says half to double of it as `usual_times`. The run with 14 lies below that: a case in which nothing yields and little moves needs fewer.
- **D2, the time.** Until now the range of the count was multiplied with that of the speed, which gives sixteen times. Both are off at the same time and in the same direction only rarely. The range is now the product divided and multiplied by 2.7 (two independent factors of 2: `2^sqrt(2)`), together 7 times. That the two are independent is an assumption.
- **D3, the memory.** Five copies of the matrix are held beside the factor, not two: the stiffness, the one with the metal, the one with the contact, the reduced one, and the copy by which an unchanged matrix is known. The state at the integration points is added. Both come from reading the code.
- **D4, the range of the memory.** The factor is counted twice: with every contact point closed, as today, and with all open. In one general case with an open gap the factor had 42 to 46 MB and the estimate said 62; closed it was 88. The range goes from 0.8 of the sum with open contacts to 1.25 of that with closed ones. 0.8 and 1.25 are guesses, set after four runs were seen.
- **D5, the count is told.** `yielding.factorisations` in the report, and a line at the end of the solve in the detailed log for every contact solve.
- **D6.** Nothing changes for cases without `[yielding]`. Their memory can also come out too high when contacts stay open, which D4 would show; that is a question to the lead.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| E1 | a ring pressed into a ring that yields, 4-node cells, a case not counted above: counted factorisations in `usual_times` | inside | D1 | inside | 2 each way | validation (of the estimate) |
| E2 | the same with 10-node cells, and the 4-node one with friction 0.1 | inside | D1 | inside; friction open | 2 each way | validation (of the estimate) |
| E3 | `usual_seconds_range`, upper over lower end | 7.0 to 7.6 | D2 | 7.3 | 4 percent | code verification |
| E4 | peak memory of the larger run of amendment 1, without the old factor, in the range told | inside | D4 | inside | 1.25 | validation (of the estimate) |
| E5 | the lower end of the memory with the same mesh is the same whether the contact is pressed or has a gap | equal | D4, all open | equal | exact | code verification |
| E6 | `yielding.factorisations` equals the number in the log line, and is at most the number of iterations | the same | D5 | met | exact | code verification |
| E7 | every older test of the estimate, of contact and of yielding, unedited | 0 failed | D6 | 0 | exact | unchanged default output |

**Planted faults.** (1) The rule for cells with nodes on their edges is taken for all: E1 must fail. (2) The two ranges are multiplied again: E3 must fail.

**Decision rule.** Step A is done if E1 to E7 hold. If E1, E2 or E4 is missed, the number stays as it is, the miss is written down, and step A is partial.

## Amendment 3 (2027-01-01, before the larger run): its stages

On a coarse mesh one stage that warms and loads at once does not yield at all, since the warm seat grows away from the ring. The larger run therefore has two stages of two steps: pressed in, then warm. On meshes of 7 900 and about 16 000 unknowns 5.8 and 6.4 % yield, with 17 and 18 factors. Prediction and rule of amendment 1 stay.

## Amendment 4 (2027-01-01, before its code): the memory with `condense`, and a line in every run

A user's runs with condensed contacts took clearly less memory than they were told, and most runs told nothing. The code says why.

- **D7, what is counted with `condense`.** Until now: the factor of the whole stiffness with every contact closed, and three dense matrices of the contact unknowns. A run that condenses never makes that factor. It eliminates the unknowns away from the contacts from a stiffness without contact entries. Now that elimination is counted, by the symbolic phase of the run itself: the arrays of its factor and the most bytes of its fronts. Beside it stand the larger of one dense matrix with those fronts (while it is made) and of two dense matrices and 5/8 of one (in the iterations: the bodies seen from the contacts, the factor of that with the contact entries, and the columns of at most a quarter of its rows with their square, by which a factor is kept over small changes). Two copies of the matrix stay counted.
- **D8, which way.** With `condense = "auto"` the run chooses by its multiply-adds; the estimate calls the same function. A case that the run cannot condense (too many contact unknowns, coupled friction) is counted with the whole factor. With bodies that start open both ways are taken by the same run, so the larger counts. A body that its contact nodes do not hold is only found in the run; then the whole factor is made and the estimate is too low. The note of the estimate says so.
- **D9, the range stays:** 0.6 to 1.0 of the estimate, 0.5 to 1.0 with nodes on the edges. The estimate is meant as the upper end.
- **D10, a line in every run.** `rcfd solid` says before the solve, on the error stream, what it expects of memory and time, whatever the size, and at the end what it took beside that. The reply of `--json` has both in `cost`. The peak is that of the system. On Windows it is asked for only when the run took 10 s or more, since the question takes half a second; a shorter run says so. `--check` of a small case stays as it is. The report file gets nothing, since it would differ from run to run.
- **D11.** The line of D5 with the number of factorisations comes only with `[yielding]`: an existing check counts the lines of a contact solve.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| M1 | two boxes of 4-node cells, 200 000 to 280 000 unknowns, 10 000 to 16 000 of them at the contact, `condense = "on"`: peak over the estimate, Linux and Windows | 0.6 to 1.0 | D9 | 0.8 | 1.25 | validation (of the estimate) |
| M2 | two boxes of 10-node cells, 120 000 to 180 000 unknowns, the same | 0.5 to 1.0 | D9 | 0.75 | 1.3 | validation (of the estimate) |
| M3 | two boxes of 4-node cells, 80 000 to 120 000 unknowns, the same | 0.6 to 1.0 | D9 | 0.8 | 1.25 | validation (of the estimate) |
| M4 | bytes of the factor and most bytes of the fronts from the symbolic phase against those of the elimination made | equal | the same sizes | equal | exact | code verification |
| M5 | `condense = "auto"`, one case that the run condenses and one that it does not: the estimate takes the same way | the same | D8 | the same | exact | code verification |
| M6 | a small run says the line before the solve and the one at its end, and `cost` in the reply holds both; `--check` of it says neither | met | D10 | met | exact | code verification |
| M7 | every older test of the estimate, of contact and of the command line; of `solid_case_together_f1660` G1 pins the old sum and needs an edit by the maintainer | 0 failed but G1 | D7 | 0 | exact | unchanged default output |

**Planted faults.** (3) The whole stiffness is counted although the bodies are condensed: a check of a small case that compares the two ways (part of M5) must fail. (4) The fronts are left out of the peak: M4 must fail.

**Decision rule.** M1 to M3 judge, and no constant is changed after them. Smaller cases, below 1 GB, may be run while the code is written; they are listed with the results.

**The set-up of E1, E2, E3 and E5.** The first hosted run refused the case file, which named no hardening rule. Tried by hand, the ring with an interference of 0.06 mm did not yield at all, so it is not the case of those rows. It now has 0.12 mm, with which 21 percent of the outer ring yields, and the test asserts that something does. The counts with 0.06 mm were seen: 4 (4-node cells), 3 (10-node) and 399 with friction. Without friction they lie far below the range told, as D1 said of a case in which nothing yields. Those with 0.12 mm were not looked at before this was written.

### Addendum 1 to amendment 4 (2027-01-01, before the hosted run): what an iteration holds of the contacts

The first count after D7 was too low for 10-node cells: two small runs took 1.22 and 1.27 times it. The log beside the memory showed the peak inside the iterations. There a list holds every part of every contact entry, for each contactor point the square of all unknowns that it touches, which with 10-node cells is 1296.

- **D12.** With `condense` the estimate also counts, with all contacts closed, 56 bytes for each such part (its place in a list of 24 bytes with half of that again for the growth of the list, 8 for its second derivative, 12 for the rows by which the parts are added up) and 24 for each entry that comes of them (its lower half, now and for the last factor). These figures come from the code; the share of the growth is an average. They were set once and not fitted afterwards.

The development runs, on Windows, 2 threads, two boxes with one contact, `condense = "on"`:

| Cells | Unknowns | At the contact | Estimate, GB | Peak, GB | Ratio |
| --- | --- | --- | --- | --- | --- |
| 4 nodes | 15 928 | 1 841 | 0.164 | 0.112 | 0.68 |
| 4 nodes | 43 220 | 3 415 | 0.418 | 0.362 | 0.87 |
| 4 nodes | 50 472 | 5 829 | 0.698 | 0.596 | 0.85 |
| 8 nodes | 23 470 | 2 203 | 0.270 | 0.217 | 0.80 |
| 10 nodes | 20 732 | 1 946 | 0.487 | 0.376 | 0.77 |
| 10 nodes | 37 740 | 2 982 | 0.903 | 0.784 | 0.87 |

Without `condense` the same list explains at least a part of why such runs take 1.0 to 1.5 times their estimate. That count stays as it is.

## Amendment 5 (2027-01-01): the larger run of amendment 1, judged

Hosted run 53119098220, Linux, 4 threads, one job after the other on one machine; the run before the change was made twice.

| Run | Whole, s | Ordering, factors, back substitution, cg steps, s | Factors | Steps | Peak, GB |
| --- | --- | --- | --- | --- | --- |
| before | 1816.6 | 1781.5 | 28 | 0 | 4.36 |
| old factor, tight | 1461.5 | 1428.9 | 7 | 1243 | 4.31 |
| old factor, loose | 1149.0 | 1110.9 | 3 | 1511 | 4.31 |
| before, again | 1809.6 | 1774.9 | 28 | 0 | 4.36 |

- 5.45 percent of the volume yields. The two normal forces agree to 6e-11 (loose) and 1e-12 (tight) of their value.
- **Gain in the time of the solves: 1.25 tight and 1.60 loose.** The prediction was 1.8 and 3, so both gain less than expected. A step takes 0.6 to 0.8 s where a factor takes 61 s, and it runs on one thread.
- **By the rule of amendment 1** the tight one is dropped for good, and the loose one, above 1.5, is to be registered as a setting that is off by default. It is not part of this step; it has no code here.
- **E4 is met:** the peak of 4.36 GB lies in the told range of 2.1 to 5.4 GB; the estimate was 4.3 GB. It is one case, and the one of whose kind the rule was made.
- **A possible next step,** not begun: the back substitution of the step on several threads. Nothing was measured about it.
- The loose old factor comes after F-1780, in an amendment of its own, and is then measured together with it on a ring with friction.

## Amendment 6 (2027-01-01): the hosted rows

Hosted run 53144136167 of the branch with F-1780 on top. Linux and Windows, two boxes with one contact, `condense = "on"`, 4 threads.

| Row | Unknowns, at the contact | Linux: peak of estimate, GB, ratio | Windows: peak of estimate, GB, ratio | Limit | |
| --- | --- | --- | --- | --- | --- |
| M1, 4 nodes | 246 606, 13 215 | 3.95 of 5.02, 0.786 | 3.95 of 4.23, 0.934 | 0.6 to 1.0 | met |
| M2, 10 nodes | 131 780, 7 910 | 3.45 of 4.66, 0.740 | 3.51 of 3.89, 0.903 | 0.5 to 1.0 | met |
| M3, 4 nodes | 89 754, 6 123 | 1.09 of 1.26, 0.866 | 0.98 of 1.07, 0.916 | 0.6 to 1.0 | met |

The estimate on Linux is higher by 0.4 of the factor, as before this item. On Windows 7 to 10 percent are left up to the upper end.

| Row | Result | |
| --- | --- | --- |
| M4 | 12 pairs of sizes, each equal | met |
| M5 | the deep boxes are condensed and counted so, the flat ones are not | met |
| M6 | both lines and `cost` are there | met |
| E1 | 20 factorisations, told 18 to 72 | met, close to the lower end |
| E2, 4 nodes, friction 0.1 | 335, told 315 to 1260 | met, close to the lower end |
| **E2, 10 nodes** | **13, told 60 to 240** | **missed** |
| E4 | amendment 5 | met |
| E6 | report and log the same in the three runs that yield | met |
| E3, E5 | not reached: the test wrote the gap as a negative interference, which the case file refuses | open |
| planted faults 1, 3, 4 | found by E1, M5 and M4 | found |
| planted fault 2 | its test was red without the fault, so its failure says nothing | open |

- **E2 with 10-node cells is missed, so step A is partial.** The number stays, as the decision rule says: for such cells 16 for each stage and 4 for each load step are told, and this ring took about a fifth of the least. The user is told a longer time than it takes. The test is kept as an ignored known miss. All the counts of this record together say that the number of factorisations depends more on how much yields and moves than on the kind of cell.
- **E3 and E5, the test repaired.** The open contact now has `gap`, without `drawn_distance = "ignore"`, which does not go with it. Limits as they were. With the program, by hand, the same small mesh is told the same lower end of 55 427 609 bytes pressed and open.

### Addendum 1 to amendment 6 (2027-01-01): what was open

Hosted run 53162464576, with the repaired test.

| Row | Result | |
| --- | --- | --- |
| E3 | 7.29, limit 7.0 to 7.6 | met |
| E5 | both ranges 55 580 032 to 87 131 260 bytes | met |
| planted fault 2 | found by E3, which then has 16 | found |
| planted fault 1, again | found by E1 | found |
| E7, M7, older tests | in run 53144136167 on Linux, unedited: 16 files of the command line green; 50 of the solid case green and one red, G1, as registered in M7; 33 of the library green and five red, which hold bits recorded on Windows; the one of the factor red for the same reason. Those six are green on Windows in this run | met but G1 |

One more file of that run was red, a check of F-1780, whose code was on top there and is not part of this item. G1 was run with its edit on Windows alone and is green there. The edit is not part of this branch and waits for the maintainer.

**Step A is partial,** for E2 with 10-node cells alone. The loose old factor of amendment 5 is a step of its own, on another branch.

### Addendum 2 to amendment 6 (2027-01-02, before its run): the line of D10 made an older test a matter of chance

In run 53214110438 `b2_a_limit_above_the_need_changes_nothing` of F-1668 was red on Windows. It compares all that two runs of a small case say. Since D10 that includes the time to a tenth of a second, and on Linux the most memory. So the test is green when both runs round to the same number, as in the runs before. The log is cut before that line; the cause is read from the code. The older test is right.

- **D17.** A run of less than 10 s says at its end "less than 10 s in all" and what was expected, without a number of its own. `cost` in the reply of `--json` keeps the seconds and the memory. Longer runs say what they said.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| M8 | the line for 1.24 s and for 1.26 s, with two amounts of memory, and the one for 12.3 s | the first two the same; the third has both numbers | D17 | met | exact | code verification |
| M9 | the test of F-1668, unedited, 10 times on each system; M6 again | 0 failed | default output | 0 | exact | unchanged default output |

**Results of addendum 2** (run 53240602690, Linux and Windows, clippy clean): M8 and M9 are met on both systems. Two short runs say "less than 10 s in all; expected before: about 0.2 GB", the long one has its 12.3 s and its memory. The test of F-1668 is green 10 times of 10 on each system, and M6 is green again.

## Amendment 7 (2027-01-01, before its code): the last factor is used again, off by default

After amendment 5, for the loose form alone. F-1780, with which it was to be measured together, is parked (ADR 1836), so it is measured by itself, on a case with friction that nobody has run.

- **D13.** `[contact_solver] keep_factor = true`; the default is `false`, as today. In the library `ContactOptions::keep_factor(Some(KeepFactor { share: 0.03, most_steps: 60 }))`, which are the values of the case file. When the matrix of an iteration differs from the one that was factored last, the correction comes from conjugate gradients on the new matrix with the old factor as preconditioner. They end at 0.03 of the residual of the iteration, and at 0.0003 once that is below 1e-6 of its first value. The residual by which the contact solve is accepted is the true one, as today.
- **D14, the way back.** After 60 steps without that, or when a direction has no positive energy, the old factor is dropped and a new one is made, in the same iteration, from the same right-hand side. What the steps had found is thrown away.
- **D15, refused** beside `condense = "on"`, which keeps factors in its own way; beside `"auto"` it applies when the run does not condense. It changes nothing for a solve with the envelope factor.
- **D16, told.** The log says at the end of a contact solve how many solves used the old factor, their steps, and how many gave up.
- The estimate of time stays as it is and says nothing about the setting; it is then too high.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| B1 | a ring pressed into a ring with friction 0.1 and `[yielding]`, 4-node cells, 80 000 to 110 000 unknowns, two stages of two load steps; radii 25, 40 and 55 mm, height 20 mm, interference 0.15 mm; 4 threads, hosted. Time of the whole run without the setting over that with it; without it twice, and the shorter one counts | at least 1.5 | the lead's rule of amendment 1 | 1.6 | 1.07 | code verification (performance) |
| B2 | the same runs, the settled results: displacement, normal and friction force of each stage, largest pressure, largest von Mises stress, largest plastic strain, each over its own value | 1e-6 | the lead, as in F-1780 | 1e-9 | 1e3 | code verification |
| B3 | a block pressed on a plate and pushed until a part slides, friction 0.15, at most 3 steps allowed: at least one solve gives up and at least one does not, and after each load step displacement, normal and friction force as without the setting | both counts at least 1; 1e-6 of the largest value | D14 | met; 1e-9 | 1e3 | code verification (robustness) |
| B4 | the same block with the values of the case file: at least one solve uses the old factor, and fewer factors than without the setting | met; 1e-6 for the results | D13 | met | exact | code verification |
| B5 | the key not given, and given as `false`: the same bits; every older test of contact, friction and yielding, unedited | 0 failed | default output | 0 | exact | unchanged default output |
| B6 | the key beside `condense = "on"` | refused at the key | D15 | met | exact | code verification |
| B7 | B1: peak memory with and without | told, no limit | one factor at a time in both | equal | none | code verification (performance) |

- The slip is not compared. Where a point sticks it is rounding beside the displacement, as F-1780 showed; the displacements of both sides are compared instead.
- B1 is likely to be close. In the larger run without friction a solve took about 54 steps. With friction the middle was 39 on a small model with the tight limit; how many it takes here is not known.
- **Planted faults.** (5) A solve that gives up returns what it has, and no factor is made: B3 must fail. (6) The conjugate gradients take the old matrix instead of the new one: B4 must fail.
- **Before the hosted run** B3 and B4 are run by hand in a small form, so that it is known that the way back is taken. Only the limit of 3 steps may be lowered for that, and then it is said here.
- **Decision rule.** Kept, off by default, if B1 to B6 hold. If B1 is missed, the code is not merged, whatever the other rows say, and the idea is closed for friction too.

### Addendum 1 to amendment 7 (2027-01-01, before any run): B3 and B4 in a hosted run of their own

They were to be run by hand first. This machine is taken by a longer calculation, so a small hosted run with B3 to B6 and both planted faults takes the place of that, before the large one with B1 and B2. What was said of it holds: only the limit of 3 steps may be lowered after it, and then it is said here.

### Addendum 2 to amendment 7 (2027-01-02): the small rows in run 53213786327, on Linux

| Row | Result | Verdict |
| --- | --- | --- |
| B3 | 209 solves used the old factor and 44 gave up; the ten load steps differ from those without the setting by at most 4.1e-14 | met |
| B4 | 280 solves used the old factor, with 3264 steps, and none gave up; 1 factor for 237; at most 3.7e-14 | met |
| Faults 5 and 6 | each caught by its row | met |
| B5, the small case | the test was red and was wrong: it compared the paths of the files written too, which name the folder of each case | open |
| B6 | the test was red and was wrong: its case had a table of a material without a property, which is refused first | open |

Both tests are corrected: B5 compares the report without the paths, and B6 leaves the empty table out. The limit of 3 steps in B3 stays. By hand, with a program from before the setting, both case files pass the check without the key. Both tests are run again before the large run with B1, B2 and B7. The older tests of B5 are left to the checks of the request.

### Addendum 3 to amendment 7 (2027-01-02): the large row, and the decision

Run 53220485106 on Linux, 4 threads: first B5 and B6 with their corrected tests, then the large ring, 92 600 unknowns, without the setting, with it, and without it again.

| Row | Result | |
| --- | --- | --- |
| B1 | 4430 and 4667 s without, 914 s with: 4.85 times as fast, limit 1.5 | met |
| B2 | every settled result within 1.1e-12 of its own value, limit 1e-6 | met |
| B5, the small case | the same report without the key and with `false`; the older tests are left to the checks of the request | met, rest open |
| B6 | refused at the key, with its reason | met |
| B7 | 1.92 GB with the setting, 2.05 GB without | told |

- **Where the time goes.** Without the setting 97 factorisations in 98 iterations. With it 10 factorisations in 118 iterations: 108 used the old factor, with 953 steps, and 9 gave it up and made a new one. So the run has a fifth more iterations, and each is far cheaper.
- **The estimate of 1.6 was too low.** It came from a larger run without friction, where a solve took about 54 steps. Here it took about 9.
- **What this does not say.** It is one joint, one size, 4-node cells and one system. How the gain changes with the size and with 10-node cells was not measured. The time told before the run does not know the setting and is then much too high.
- **Decision:** B1 to B4 and B6 hold, so the setting stays, off by default, once the checks of the request hold the rest of B5.
