# ADR 1872: F-1816 registration: a cycle repeats only when little is still missing

Status: **REGISTERED 2027-01-01, written before any code of F-1816 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1816-a-cycle-repeats-when-little-is-missing.md` ([the brief](briefs/f1816-a-cycle-repeats-when-little-is-missing.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: branch `f1812-last-pass`, which is on the solid stack.

Size (agent): done; 0; 0; 0; 120000

Read: [ADR 1868](1868-f1812-registration-the-last-pass-of-a-cycle-that-does-not-repeat.md) (D9, D11, D12 and its results by hand), ADR 1737 (D4).

## The problem

`repeat_tolerance` judges the change from one pass to the next. Friction can let a part creep, and then many small changes add up. The bar of ADR 1868 repeats by the default in pass 2 with a change of 2.1e-4, and the changes of the 118 passes after it add up to 1.2e-3.

## Design

- **D1, the key** `contact_solver.repeat_judges = "change"` (default) or `"change_and_missing"`. Without it, or with the default, the run and its files have the bits of before. It is refused without `state_path = "cycle"`, and the second value also with `max_passes` below 4.
- **D2, the rule of the second value.** A cycle counts as repeated after pass `n >= 4` when its last change `c` is within `repeat_tolerance` and what is missing is too. With the last two ratios of neighbours both below 1, the missing part is `c r / (1 - r)` with the larger of the two as `r`. So it is never below the estimate of ADR 1868 D9, and it asks for no closeness of the ratios.
- **D3, when the changes do not fall.** A cycle that truly repeats has changes of the size of the solver's tolerance, which go up and down. So without two ratios below 1 the missing part is the largest of the last three changes times `max_passes`: what would come if it went on like that for as many passes as the run may make. Three changes of zero give zero.
- **D4, what is told.** `passes` of the report gets `judged` with the value of the key, and `missing` with the value of D2 or D3, only with the second value of the key. The line of each pass from the fourth on names it. At `max_passes` the verdict of ADR 1868 D3 holds, and its warning names the missing part when this is what failed. The warning and the note of ADR 1868 D11 and D12 are for the default only.

**What it is not.** It is an estimate and no bound: in the bar the ratio still rises, and at pass 6 the estimate was three times too low.

Not chosen: another default, which would change results of today and is the maintainer's decision; a tolerance of its own for the missing part, since one number says what the user wants.

## Checks

New file `crates/rcfd-api/tests/solid_case_repeat_judges_f1816.rs` and unit tests beside the rule. The case is the creeping bar of ADR 1868.

**Known before:** the changes of the bar by pass are in ADR 1868, so the passes of B follow from them by hand: at pass 4 (ratios 0.54 and 0.70) 1.9e-4, which is within 1e-3. C, D and E were never run.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A the bar with `repeat_judges = "change"` against the same case without the key: displacement and stress of each state, and the `.vtu` | the same bits | D1 | equal | exact | unchanged default output |
| B the bar with the default tolerance: without the key it repeats in pass 2, with the second value in pass 4, with `missing` as worked out in the test from `changes` | equal; 1e-12 relative | D2, known beforehand | equal; 1e-15 | 1000, for rounding | code verification |
| C the bar with `repeat_tolerance = 2e-4`: the largest distance of the stress of a state from the one after 200 passes, over the largest difference between two states. With the second value | at most 4e-4 | twice the tolerance: the table of ADR 1868 has the estimate within 12 % of the sum from pass 21 to 61 | 1.8e-4 | 2, for what comes after pass 200 and a ratio that still rises | solution verification |
| D the same distance with the rule of today, which ends in pass 3 | above 4e-4 | what the key is for; the sum after pass 3 is 1.1e-3 | 8e-4 | 2, since the sum is an upper bound for a node | solution verification |
| E the bar with a friction that holds it everywhere: with the second value it repeats in pass 4, by D2 or D3 | met | D3 | met | exact | code verification |
| F the rule for `a r^k`, against the sum of the rest; for changes of 1e-13 that go up and down with 20 passes; for three zeros; none before pass 4 | 1e-12 relative; `max_passes` times the largest; 0; none | D2, D3 | 1e-15 | 1000, for rounding | code verification |
| G refused: the key without `"cycle"`, an unknown value, the second value with `max_passes = 3`; the message names the key | met | D1 | met | exact | code verification |
| H every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) the missing part is not looked at: B must fail. (2) The smaller ratio is taken: B must fail on `missing`.

**Decision rule.** Done when A to H hold on every system the pull request runs on and both faults are caught; partial otherwise. A missed C or D is recorded and its limit stays.

## Not covered

A proof that a cycle has an end. A part that slips by the same amount in each pass has no ratio below 1, so it ends at `max_passes` by D3, which is right, but the run does not say that it will never repeat. Whether the second value should become the default.

For the lead: roadmap entries

> F-1816: with `contact_solver.repeat_judges = "change_and_missing"` a cycle of states with friction counts as repeated only when its last change and the estimate of what is still missing are within `repeat_tolerance`.

## Amendment 1, 2027-01-01: what the docs of the key say; before any code

The lead asked for it. The docs of `repeat_judges` say beside the key: the second value does not make the default tolerance safe. Where a small swing counts, `repeat_tolerance` must be smaller as well. The bar shows why: it repeats in pass 4 by D2, and the changes after that pass add up to 1.05e-3 by the numbers of ADR 1868, which is above the default tolerance of 1e-3. That sum is an upper bound for one node.

## Amendment 2, 2027-01-01: the cost before the start; with the code written, before any run

`--check` tells how often the matrix is factored as a rule, with 2 to 4 passes for a cycle (ADR 1737 D15). With the second value that is too few.

- **D5** with the second value the count is made with 4 to 8 passes. 4 is the least by D2; 8 is a guess, twice the usual most, and no measurement.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| I the usual count of the factorisations of the bar with the second value, against that without the key | twice, least and most | D5; the bar has no preload | twice | exact | code verification |

## Amendment 3, 2027-01-01: named regions judge; before its code and before any run of this item

The lead asked for it, from a user's large case. The change of a pass is held against the largest difference between two states anywhere in the model. That can be a peak at an edge that nobody reads. A change that is small beside the peak can then be a good part of the swing at the place the user does read, and the place with the largest change can be one that does not matter. From here on this item builds on F-1817 (ADR 1873), whose `change_at` tells the change at named node sets as a share of the whole model.

- **D6, the regions.** `contact_solver.repeat_at` is a list of names like `change_at`. A name in either is a node set, else an element set, else a surface set; a box is a node set of `[node_sets]`. The region is the nodes of the set. A name that is in both lists, or a set without nodes, is refused.
- **D7, the swing of its own.** For each region of either list the change is also given as a share of the largest difference between two states within that region. The share of the whole model stays as it was.
- **D8, the floor.** That difference counts as at least `contact_solver.repeat_floor`, a stress, by default 1e6 Pa. Without it a region without a swing would divide by nothing. 1 MPa is chosen by judgement: a swing below it is small for the fatigue of a metal. The report says where the floor was used.
- **D9, who judges.** Without `repeat_at` the whole model judges, as before. With it only its regions do: the cycle repeats when each of them has its own change within `repeat_tolerance`, and with `"change_and_missing"` its own missing part too. The whole model and the regions of `change_at` are watched.
- **D10, what is told.** Each pass tells both shares for each region, and from pass 4 what is still missing by D2 and D3 from the changes of its own. This holds for watched regions too. In the report `at.<name>` gets `own_change`, `own_changes`, `swing`, `missing`, `judges`, and `of`, the kind of the set. With `repeat_at` or `"change_and_missing"` the entry `judged` names the measure (`by`), who judged (`at`) and who was watched (`watched`); this takes the place of the `judged` of D4. When the regions repeat while the whole model is above the tolerance, a warning gives both and the node.
- **D11, why there was no estimate** in a case whose changes fell by 6 and then by 1.7: the estimate of ADR 1868 D9 asks for two ratios within 0.1 of each other, and these are 0.16 and 0.6. D2 does not ask for it and takes the larger one. ADR 1868 D9 stays for the whole model when it judges alone by its change.
- **D12, the saved cycle** of ADR 1873 holds both shares for each region, so its first line becomes `rcfd solid cycle checkpoint 2`. A file of form 1 is refused as one of an older program. No program that was released has written one.

The checks use the bar of ADR 1868 with two regions: `tip`, the nodes of its free end, and `bar`, all its nodes.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| J both shares, the swing and the missing part of two regions after 4 passes, against those worked out in the test from the states of the same case ended after 3 and 4 passes and from `own_changes` | 1e-12 relative | D7, D10, one quantity by two routes | 1e-15 | 1000, for rounding | code verification |
| K the regions judge: with `repeat_at` the run ends in the first pass in which the region's own change is within the tolerance, by `own_changes`, while the whole model is above it; the report names who judged and who watched, and the warning is there | met | D9, D10 | met | exact | code verification |
| L a region with a swing far below the floor: the own change is the change in Pa over the floor, a finite number, and the report says that the floor was used | 1e-12 relative | D8 | 1e-15 | 1000, for rounding | code verification |
| M an element set and a surface set as regions against the node set with the same nodes | the same bits | D6 | equal | exact | code verification |
| N refused, each at its key: an unknown name, one in both lists, a floor of 0, `repeat_at` without a cycle | met | D6, D8 | met | exact | code verification |
| O the changes 0.1, 0.02, 0.012 have the missing part 0.018 | 1e-12 relative | D2, D11, by hand | 1e-15 | 1000, for rounding | code verification |
| P with only `change_at` in the case: nothing new outside of `at` | equal | D9 | equal | exact | unchanged default output |
| Q a cycle saved after 3 passes with `repeat_at` goes on to the bits and the report of one without a stop; a file of form 1 is refused as older | the same bits; met | D12, ADR 1873 B3 | equal; met | exact | code verification |

**A third planted fault:** the region is held against the swing of the whole model: J must fail. The decision rule names J to Q too.

## Amendment 4, 2027-01-01: C is missed; after runs by hand, before the hosted run

The bar was run by hand on a desktop. The distance to the state after 300 passes was taken from the displacements along one edge of the bar, over the largest swing; the stress of the test itself is not in the files.

| `repeat_tolerance` | by the change alone: pass, distance | with the missing part: pass, distance |
| --- | --- | --- |
| 2e-4 | 3, 1.15e-3 | 4, 1.07e-3 |
| 1.5e-4 | 3, 1.15e-3 | 58, 1.63e-4 |
| 1e-4 | 4, 1.07e-3 | 71, 1.12e-4 |
| 5e-5 | 7, 9.1e-4 | 99, 5.1e-5 |
| 2e-5 | 20, 5.4e-4 | 136, 1.9e-5 |

**C can not hold:** its tolerance of 2e-4 is just above the estimate of pass 4, 1.9e-4, and that estimate is five times too low. So the run ends there, 1.07e-3 from the end against a limit of 4e-4. My source for the limit was the estimate from pass 21 on, and the run never gets there. The limit stays, and C is kept as an ignored test.

**What the table shows:** once the run gets past the first passes, the distance is the tolerance, where the change alone is up to 27 times off. The weak place is the first estimate. Asking for more passes before the first judgement would move it and not remove it, so it is not done here.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| C2, beside C: the same with a tolerance of 1e-4 | 2e-4 | twice the tolerance, as C | 1.1e-4, known by hand | 1.8 | solution verification |

C2 was chosen after its value was known, so it shows what the key does and does not stand for C. **By the decision rule F-1816 is partial.**

Two more changes from these runs. A case without `repeat_floor` was refused, since the default is not written into the case; it has its default now. In J, K and M the region `bar` is replaced by `middle`, the nodes of the bar from x = 40 to 60, because the largest swing of the whole model lies in `bar` itself and both shares were then equal.

## Amendment 5, 2027-01-01: when the estimate may be believed; before its code was compiled

The lead asked for it after amendment 4. The estimate of pass 4 comes from ratios of the time when the large changes die away. What creeps slowly afterwards has a ratio near 1 and does not show yet. Three rules were put onto the changes of long runs that were there already:

- a: the last change and the missing part are within the tolerance in three passes one after another;
- b: the same in one pass, but not while the ratio of the changes still rises;
- c: a and b together.

**Written down before they were tried:** a and c hold in the bar, b fails. Before the ring: c holds, b lets an early end through. In the bar all three held at the four tolerances that the lead named, so I was wrong on b there. At 4e-4 a failed.

**Two cases of different kinds:** the bar on a rough floor with 300 passes, and a round press fit of ten-node tetrahedra, a ring on a shaft in three states, with 200 passes. Each rule was tried at 136 tolerances from 2e-5 to 1e-2. The table has the most that was still to come, over the tolerance:

| Rule | bar | ring |
| --- | --- | --- |
| by the change alone, the default | 27 | 112 |
| D2 and D3, as registered | 5.7 | 14 |
| a | 2.9 | 5.3 |
| b | 1.8 | 14 |
| **c** | **1.7** | **2.3** |

What is still to come is the sum of the later changes, with the last ratio for those after the last pass. That sum is an upper bound for one node.

- **D13, the rule of the second value is c.** The passes in a row are three, the number that was proposed before any trial; no number was fitted. The earliest end is pass 6, so `max_passes` below 6 is refused. Where the changes do not fall, D3 holds as before, and the ratio is not asked for. D5 becomes 6 to 12 passes.

**What it costs.** The bar ends in pass 51 at 2e-4, 63 at 1.5e-4, 101 at 5e-5 and 138 at 2e-5. **The ring does not end at any of these within 200 passes, and that is right:** after all of them about 1.6e-3 was still to come. By the change alone it ends in pass 26 at 2e-4, with 49 times that to come.

**Checks that change with the rule.** C keeps its registered limit of 4e-4 and is no longer ignored. B ends in pass 10 in place of 4, E in pass 6 to 10, G refuses `max_passes = 5`, I is three times in place of twice.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R what is still to come when the recorded changes of the bar end at 1e-3, 4e-4, 2e-4, 1.5e-4, 5e-5, 2e-5, and of the ring at 1e-2, 5e-3, 4e-3, 3e-3, 2e-3; the ring does not end at 1e-3, 2e-4, 2e-5 | 2 times the tolerance | the limit of C | 1.6, known by hand | 1.2 | solution verification |
| R2 the same at every tolerance from 2e-5 to 1e-2 | 2 times | as R | **2.3 in the ring from 6.3e-3 to 7.2e-3, known: missed** | none | solution verification |

**Planted faults four and five:** one pass in place of three, and the ratio not looked at. R must fail with each. Fault 1 is now caught by C and not by B, which ends in pass 10 with and without it.

**This is a rule from two cases.** Both were known when it was chosen, so C and R show that it does what it was chosen for and do not prove it for a third case. R2 stays as an ignored test. **F-1816 stays partial.**

## Note to amendment 5: the swing and the mean stress, measured by hand

The same two cases were recorded pass by pass, the bar to pass 300 and the ring to pass 500. The swing is the difference of two states and the mean is half their sum, both as tensors. The table has the von Mises stress of what was still to come until the last pass, over the largest swing of the model.

| | after pass 3: mean | swing | after pass 50: mean | swing | at most 2e-4 from pass: mean | swing |
| --- | --- | --- | --- | --- | --- | --- |
| bar, worst node | 1.1e-3 | 1.2e-4 | 2.1e-4 | 2.6e-5 | 55 | 2 |
| bar, node of the largest swing | below 1e-9 | below 1e-9 | below 1e-9 | below 1e-9 | 2 | 2 |
| ring, worst node | 1.7e-2 | 4.5e-3 | 6.7e-3 | 1.9e-3 | 400 | 300 |
| ring, node of the largest swing | 7.3e-3 | 1.9e-4 | 3.9e-3 | 5.9e-5 | 300 | 3 |

After pass 20 only every fifth, later every tenth and fiftieth pass was recorded, so the large pass numbers are rounded up. It is an observation on two cases and no check. Nothing in the code uses it.

## Results, 2027-01-02: the hosted run on both systems

Hosted run 53211400187, commit 47115d097, Windows and Linux. Clippy is clean (on Linux). The commit has F-1817 in it, and its tests passed as well.

| Check | Result | Limit |
| --- | --- | --- |
| C the largest distance from pass 200, `repeat_tolerance = 2e-4` | 2.0036e-4 | 4e-4 |
| C2 the same with 1e-4 | 1.0314e-4 | 2e-4 |
| D the same by the change alone | 1.1595e-3 | above 4e-4 |
| H the rule against the sum of the rest | 2.2e-16 | 1e-12 |
| R what was still to come, over the tolerance: the bar at 1e-3, 4e-4, 2e-4, 1.5e-4, 5e-5, 2e-5 | 0.80, 1.01, 1.02, 0.98, 0.98, 0.93 | 2 |
| R the press fit at 1e-2, 5e-3, 4e-3, 3e-3, 2e-3 | 1.46, 0.40, 0.50, 0.67, 0.95 | 2 |
| **R2 the same at every tolerance, bar and press fit** | **1.67 and 2.32: missed by the press fit** | 2 |
| the other checks of this record | passed | |
| older tests near this | Windows 0 failed of 1857; Linux 62 failed of 1857 | 0 |
| the five planted faults | caught on both systems | |

- **R2 is a known miss,** as amendment 5 says: for tolerances from 6.3e-3 to 7.2e-3 the press fit ends with up to 2.3 times the tolerance to come. Its test is ignored and stays.
- **The 62 that fail on Linux** compare with bits recorded on Windows. Each is on the list of tests that hold on Windows only (`docs/investigations/f1311-linux-gate/skip-list.tsv`), which my run did not take out.

**Decision: partial,** since R2 is missed.

Size, actual: partial; 0; 0; 0; about 900.
