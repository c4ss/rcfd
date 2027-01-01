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
