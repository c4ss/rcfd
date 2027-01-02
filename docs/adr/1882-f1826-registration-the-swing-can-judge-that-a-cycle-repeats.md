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
