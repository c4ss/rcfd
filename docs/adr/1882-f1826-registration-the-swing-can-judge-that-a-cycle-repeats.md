# ADR 1882: F-1826 registration: each pass tells how far the swing has settled, and the swing can judge

Status: **REGISTERED 2027-01-01, written before any code of F-1826 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1826-the-swing-can-judge-that-a-cycle-repeats.md` ([the brief](briefs/f1826-the-swing-can-judge-that-a-cycle-repeats.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: branch `f1816-repeat-judges-what-is-missing`.

Size (agent): done; 0; 0; 0; 150000

Read: [ADR 1872](1872-f1816-registration-a-cycle-repeats-only-when-little-is-missing.md) with its amendments and the note on the swing and the mean stress, [ADR 1873](1873-f1817-registration-a-cycle-goes-on-from-its-last-pass.md) (the file of a cycle), ADR 1709 (the pairs of fatigue), ADR 1726 (`sines`).

## The problem

With friction all states of a cycle can creep together. The change that a pass prints is that of the whole stress, so it mixes two things: how much the swing between the states still moves, which sets the amplitude of fatigue, and how much the mean does. In two small cases that were recorded pass by pass, the swing came within every tolerance tried earlier than the mean at all nodes but one, where both came in the same recorded pass. At the middle node the swing had 0.06 of the distance of the mean left after pass 3. A run whose swing has settled may still need hundreds of passes by the rule of today, and nothing says so.

**The swing can creep too.** In the press fit it changed by 1.4e-4 in pass 10 and had 3.4e-3 to come. So its last change alone is no better a judge than that of the whole stress.

## Design

- **D1, the swing of a node** is taken over every pair of states. For a pair it is the difference of the two stress tensors, component by component with its sign, so a swing that turns counts as a change. The change of the swing in a pass is the von Mises stress of the difference between this tensor now and one pass before, and the largest over the pairs is the one of the node.
- **Which pair the life uses** does not matter for it. `[fatigue.states]` judges every pair at every node. The life is that of the pair with the largest amplitude after the mean-stress correction, the safety factor the smallest over all pairs, and both can change from one pass to the next. The amplitude of a pair is half the von Mises stress of its swing. So half the change of D1 is never below the change of the amplitude of any pair, whichever is used. The change of the life by the mean is not covered by that.
- **D2, the mean of a pair** is half the sum of its tensors. Its change is told in two numbers: the von Mises stress of the difference, and the largest change of the sum of its three normal stresses. The first does not see a drift that pulls alike from all sides, and `equivalent = "sines"` uses the second. In the press fit 3.1e-2 was to come in the second after pass 3 and 1.7e-2 in the first.
- **D3, what is told.** All changes are shares of the largest swing, as today: of the whole model, and for a set of its own swing with `repeat_floor`. Each pass from the second on tells for the whole model and for each set of `repeat_at` and `change_at`: the change of the swing with its node and pair of states, the number and the share of the nodes above `repeat_tolerance` by the swing, both changes of the mean, and what is missing for each by ADR 1872 D2 and D3 from the fourth pass on. In the report this is the entry `swing` and the entry `mean` of `passes`, and of each set in `passes.at`. The line of the pass has the same in short.
- **D4, the key** `contact_solver.repeat_on = "states"` (default) or `"swing"`. It says what `repeat_judges` looks at: with `"change"` the last change of the swing, with `"change_and_missing"` the rule of ADR 1872 D13 on the changes of the swing. `repeat_at` says where, as today. It is refused without `state_path = "cycle"`.
- **D5, never silent.** A cycle that repeats by the swing always ends with a warning. It names the place of judging, says that the swing judged, by how much the mean still changed in the last pass, in both numbers and in Pa, and how much of it is estimated to be missing. It says that a life with a mean-stress correction reads that mean. With `"change"`, a swing whose missing part is above the tolerance has a warning as in ADR 1872.
- **D6, the default.** Without the key, or with its default, the displacements, the `.vtu`, the end of the cycle and all entries of the report that there are today keep their bits. The report and the lines get the additions of D3.
- **D7, going on.** The file of a cycle gets the changes of the swing and the mean, and the form 3. **A file of form 2 is still read:** the stress of its last pass is in it, so the next pass has its change of the swing, and only the row of changes starts anew. The first estimate then comes three passes later. A file of form 3 is refused by an older program.

Not chosen: the change of the von Mises stress of the swing in place of D1, since a swing that turns without growing would count as settled; the pair of the life alone, since it can change from pass to pass; a tolerance of its own for the mean, since the swing would then not be the judge.

## Checks

New file `crates/rcfd-api/tests/solid_case_repeat_on_f1826.rs` and unit tests beside the rule. The case is the creeping bar of ADR 1868.

**Known before:** both cases were recorded pass by pass by hand before this was written, from pass 2 on. By those records the changes of the swing in pass 3 are 6.56e-5 in the bar and 7.73e-4 in the press fit, those of the mean 9.70e-5 and 1.21e-3. R and S below repeat known numbers and do not prove a third case. The bits of A, the file of D7 and the texts were never run.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A the bar with `repeat_on = "states"` against the same case without the key: the states, the `.vtu`, the report | the same bits | D4, D6 | equal | exact | unchanged default output |
| A2 every existing test, unedited | 0 failed | D6, rule 3 | 0 | exact | unchanged default output |
| B the bar after passes 2 and 3: the change of the swing and both of the mean, of the model and of two sets, against those that the test works out from the stress of both runs | 1e-12 relative | D1, D2 | 1e-15 | 1000, for rounding | code verification |
| C three states made by hand, where the swing of one pair turns by 90 degrees and keeps its size, and where all states move by the same pressure: the change of the swing is that of the turn and 0; the von Mises change of the mean is 0 and its sum is three times the pressure | 1e-12 relative; 0 | D1, D2 | 1e-16 | 1000, for rounding | code verification |
| D in C and for 1000 states by a fixed row of numbers: half the change of D1 against the change of the amplitude of every pair | never below, but for 1e-12 relative | D1 | met | exact | code verification |
| E the bar with `repeat_tolerance = 2e-4` and `"change_and_missing"`: by the swing it ends before it does by the states, in pass 51; the swing still to come then, against pass 200, over the largest swing | earlier; at most 4e-4 | twice the tolerance, as C of ADR 1872 | pass 12; 8e-5 | 5, for what comes after pass 200 | solution verification |
| F the end of E has exactly one warning on the mean, with the numbers of `passes.mean`; the default has none | 1 and 0 | D5 | met | exact | code verification |
| G on from a file of form 3 after pass 3, against the run that went through | the same bits but for `continued` | D7 | equal | exact | code verification |
| H on from a file of form 2, which the test writes from one of form 3 without the new rows | goes on; the states and the `.vtu` have the same bits; the first `missing` of the swing three changes later | D7 | met | exact | code verification |
| I refused: the key without `"cycle"`, an unknown value; the message names the key | met | D4 | met | exact | code verification |
| R the swing that the program prints in pass 3, by hand with the built program: the bar 6.56e-5, the press fit 7.73e-4 | 1 % | the records of finished runs | 0.1 % | 10, for the digits of the record | code verification |
| S the swing still to come after pass 3 against pass 300 of the bar and pass 500 of the press fit, as the records have it: 1.23e-4 and 4.53e-3, by the states that the program writes | 1 % | the same | 0.1 % | 10 | solution verification |

**Planted faults,** a patch each: (1) the swing is taken by the size of its von Mises stress and not by its tensor: C must fail. (2) Only the first pair of states is looked at: D must fail. (3) The rule looks at the changes of the states when the key says `"swing"`: E must fail.

**Decision rule.** Done when A to S hold on every system the pull request runs on, R and S by hand on one, and the three faults are caught; partial otherwise. A missed limit is recorded and stays.

## Not covered

How much the mean changes the life: that needs the curve and the correction, and the program only warns. Whether the swing should be the default. Smaller cycles inside a pass. A third case: both were known when the rule was chosen.

For the lead: roadmap entries

> F-1826: each pass of a cycle of states with friction tells how much the swing between the states and how much their mean still change, with an estimate of what is missing; with `contact_solver.repeat_on = "swing"` the swing decides when the cycle repeats, and the end always says what the mean still does.

## Amendment 1, 2027-01-02: the names in the report; with the code written and nothing compiled

- **The entries of D3 are `swing_of_states` and `mean_of_states`**, in `passes` and in each set of `passes.at`. There `swing` was taken: it is the swing of the set in Pa since ADR 1872. At the end of the cycle each has its changes of all passes, `changes` and `changes_of_sum`, with `null` for a pass that a file of form 2 did not tell.
- **Which checks are beside the rule:** C, D and the part of H on the row that starts anew. The others are in the test file.
- **Check Q of ADR 1872** asked that the file has the form 2. It now asks for a form above 1. That test is not in `main` yet, and the line was changed on the branch of F-1816 itself.

## Amendment 2, 2027-01-02: a ratio that climbs a little; registered before any run of a check of this record

**The finding.** `"change_and_missing"` (ADR 1872 D13) does not end a cycle in a pass whose changes fall slower than in the pass before. A user's cycle went on for several passes though the estimate was well below the tolerance, since the ratio of neighbouring changes went up in its fourth digit. In the press fit of ADR 1872 the same makes a cycle with the tolerance 5e-3 end in pass 177, with 0.40 of the tolerance to come.

- **D8.** A cycle also ends when the three estimates in a row are within the tolerance, as before, and what is missing stays within it though the climb is counted. Let `r` be the last ratio and `u` how far it lies above the least of the three ratios before. The series counts about `1 / (1 - r)` passes, so the ratio is taken as `r + u / (1 - r)`. Where that is 1 or more, or one of the last four ratios is, this way is closed and the rule of ADR 1872 stands alone. There is no number in it to choose.
- It only adds an end. No cycle ends later than by ADR 1872, and the rule itself and its tests stay. The `missing` that is told stays the estimate of ADR 1872 D2. The default, `"change"`, is not touched.
- **Not chosen:** a fixed allowance of 0.01 for the ratio against the pass before. A ratio that climbs by 0.005 a pass from 0.875 to 0.99 passes it in every pass, and 5.3 times the tolerance is then to come. An allowance of 0.001 has 2.7 with a climb of 0.001.

**Known before:** the numbers of T, U and V were worked out with a script from the same rows of changes, before this was written. They show what the rule does and are no new proof. The Rust code was not compiled.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| T eight rows of changes, each at 100 tolerances from 1e-6 to 9e-2: what is still to come at the end. Ratios that go up and down between 0.85 and 0.8502; that climb from 0.85 to 0.99 by 0.0005, 0.001, 0.002, 0.005 and 0.01 a pass; that fall in steps; a slow part under a fast one | twice the tolerance | as C and R of ADR 1872 | 1.52, the slow part | 1.3 | solution verification |
| U the same rows: the pass of the end against ADR 1872 | never later; fewer passes in all but for the steps | D8 | met | exact | code verification |
| V the two recorded cycles at the eleven tolerances of check R of ADR 1872 | never later, at most twice the tolerance | as R | 1.46; the press fit at 5e-3 in pass 96 in place of 177 | 1.4 | solution verification |

**Known misses that stay.** Over 136 tolerances the press fit has up to 2.3 times the tolerance to come, at 6.3e-3 to 7.2e-3, as ADR 1872 records. And **no rule on the changes sees a node that starts to slide after the end**: in a row where that happens in pass 12 or 20 far more than the tolerance was to come, by this rule (10 and 179 times at the worst tolerance) as by the one before (8 and 127).

**A planted fault more:** (4) the climb is not counted: T must fail. The decision rule above holds with T, U, V and W in it.

- **D9, why it goes on.** The line of a pass ends with what holds the cycle up, for each place that judges: the change or the estimate above the limit, with both numbers; that the estimate is within it in fewer than three passes in a row; or that the changes fall slower than before, with the estimate that counts the climb. The object of the line in the stream has the same as `held_up`, a list of `at` and `why`. It is empty in the pass that ends the cycle. The report stays as it is.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| W each reason of D9 on rows by hand; over all passes of the two recorded cycles at four tolerances a reason is there exactly when the cycle does not end | met | D9 | met | exact | code verification |
| X the bar with `"change_and_missing"`: every line but the last has a reason, the last has none | met | D9 | met | exact | code verification |

## Note to amendment 2: a working margin for the mean of a cycle that was stopped early

Worked out by a script from the records of ADR 1872 (the bar to pass 300, the press fit to pass 500), with no new run. **It is an observation on two cases and no check, and nothing in the code uses it.**

- The mean of a node is half the sum of the two states between which its swing is largest. A distance is the von Mises stress of the difference of two tensors.
- **A** is how far the mean moved from pass 0.4 n to pass n, **B** how far it moved from pass n to the last. Both are in per cent of the node's own mean in the table.
- The estimate is that of the whole model in pass n (ADR 1872 D2) times the largest swing of the model.
- Looked at are the nodes with more than a quarter of the largest swing or mean: 92 of 112 in the bar, all 882 in the press fit. About 0.02 % was still to come after pass 500 of the press fit.

| Case, pass n | largest A | B, largest and 95 % | B over A of one node, largest and 95 % | largest B over largest A | largest B over the estimate |
| --- | --- | --- | --- | --- | --- |
| press fit, 8 | 1.41 | 7.75, 4.17 | 89, 21 | 5.5 | 2.2 |
| press fit, 10 | 1.52 | 7.31, 4.03 | 84, 18 | 4.8 | 2.1 |
| press fit, 15 | 1.81 | 6.44, 3.74 | 74, 13 | 3.6 | 2.5 |
| press fit, 20 | 2.00 | 5.75, 3.47 | 48, 11 | 2.9 | 1.05 |
| press fit, 30 | 2.27 | 4.65, 3.02 | 32, 7.3 | 2.2 | 1.5 |
| bar, 8 | 0.048 | 0.155, 0.145 | 3.2, 3.2 | 3.2 | 2.2 |
| bar, 15 | 0.054 | 0.117, 0.109 | 3.0, 3.0 | 2.2 | 1.8 |
| bar, 30 | 0.061 | 0.070, 0.066 | 1.2, 1.2 | 1.2 | 1.3 |

**The margin:** for a stop in pass 8 or later the larger of 6 times the largest A of any node and 4 times the estimate, in Pa, the same value for every node. Over passes 8 to 20, 25 and 30 of both cases the first half needed at most 5.5 (pass 8) and the second at most 3.8 (pass 13), so each half alone would have held.

**What it is not:**

- **It is from one case in practice.** The mean of the bar moves by less than 0.2 %, so the press fit sets both factors, and they were chosen with the table known.
- **The numbers of one node or one place do not carry it.** For a node and its neighbours in pass 15 up to 20 times their own A and 14 times their own estimate were still to come. In the press fit the largest B is at nodes away from the joint, twice that on it.
- **The von Mises stress does not see a change of the pressure part.** With all six components the first half held (5.4 at most). The second did not: 5.0 in pass 13 and 4.2 in pass 14.
- **A part that falls slowly enough escapes.** In pass 15 the first half covers one that falls by 0.983 a pass. The late passes of the press fit fall by about 0.99, and it held there only since quicker parts moved as well.
- A place that starts to slide after the stop is seen by neither half.

## Results, 2027-01-02: the hosted run on both systems

Hosted run 53291599258, commit bb1792441, Windows and Linux: every step passed on both. The commit has F-1827 in it as well. Clippy is clean on both. The numbers are the same on both systems to the digits given.

| Check | Result | Limit |
| --- | --- | --- |
| A, B, C, F, G, H, I, W, X | passed | |
| D the change of the amplitude over half the change of D1, the nearest pair | 0.8698 | at most 1 |
| E by the swing against by the states | pass 12 against pass 51 | earlier |
| E what of the swing was still to come, over the largest swing | 7.53e-5 | 4e-4 |
| R the swing in pass 3, the bar; the press fit | 6.555e-5 against 6.56e-5; 7.726e-4 against 7.73e-4 | 1 % |
| S the swing still to come after pass 3, the bar; the press fit | 1.2292e-4 against 1.23e-4; 4.5317e-3 against 4.53e-3 | 1 % |
| T the worst of the eight rows | 1.52 times the tolerance | 2 |
| V the worst of the eleven ends | 1.46 times, the press fit at 1e-2 | 2 |
| V the press fit at 5e-3, 4e-3, 3e-3, 2e-3: the pass of the end, and before | 96, 108, 124, 155; 177, 177, 177, 183 | never later |
| the four planted faults | caught on both systems | |

- **A2:** the near tests in that run, 282 on each system, and those of the linear algebra, the tool server and the workspace in run 53261031493. There one test failed on Windows and five on Linux: `s2_e1_built_file_equals_the_generator_mesh` on both, which is of F-1663 and of which this branch had an older state, and four that compare with numbers recorded on Windows (`docs/investigations/f1311-linux-gate/skip-list.tsv`). **All other tests of the repository run with the pull request,** and a failure there that comes from this item takes the decision back.
- R and S ran on both systems, where one was asked.

**Decision: done,** with the word on A2 above. The known misses of amendment 2 stay: R2 of ADR 1872, and a place that starts to slide after the end.

Size, actual: done; 0; 0; 0; about 950.
