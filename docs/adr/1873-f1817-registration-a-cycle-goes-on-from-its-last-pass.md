# ADR 1873: F-1817 registration: the change at named places, and a cycle that goes on from its last pass

Status: **REGISTERED 2027-01-01, written before any code of F-1817 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1817-a-cycle-goes-on-from-its-last-pass.md` ([the brief](briefs/f1817-a-cycle-goes-on-from-its-last-pass.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: 4806d8563, the branch of F-1812 on the solid stack.

Size (agent): done; 0; 0; 0; 260000

Read: [ADR 1868](1868-f1812-registration-the-last-pass-of-a-cycle-that-does-not-repeat.md), [ADR 1743](1743-f1661-registration-a-solid-run-can-be-stopped-and-continued.md) (D1 to D9), 1737 (D4), 1751 and 1754; `contact/keep.rs`, `contact/condense.rs`, `solid_case/states_contact.rs`, `last_pass.rs`, `checkpoint.rs`, `cmd_solid.rs`, `solid_run.rs`, `runner.rs`.

## The problem

With `state_path = "cycle"` each pass tells where its change is largest (ADR 1868). Often the place that matters is another one, and nothing says how much still changes there. And a cycle that was stopped or ran out of passes has to begin again: `--continue-from` is refused for load states.

## Design, part A

- **A1, the key** `contact_solver.change_at`, a list of names of node sets, for `state_path = "cycle"` alone. A name is one of `[node_sets]` with any of its selectors, or a node set of the mesh. A point is a small box. An unknown name is refused with the names there are, a name that comes twice too.
- **A2, what is told.** For each set the largest change of a stress in it, by the same measure as the change of the pass: the same difference, over the same largest difference between two states of the whole model. With it the state, the node, its position, and how many of its nodes are above the tolerance. It stands at the end of the line of the pass, in the object `pass` of the stream, and in `passes` of the report as `at.<name>`, there with `changes`, one value a pass.
- **A3, the verdict does not look at it.** The cycle repeats by the whole model, as before.

## Design, part B

- **B1, the options** are those of a static case: `--checkpoint FILE` writes the state after every pass, and `--continue-from FILE` goes on from it. The run service gives both already, so a project run of a cycle writes `output/restart.rcfd` and `start_run` with `continue_from` goes on. `--checkpoint-every` counts iterations and is refused for a cycle.
- **B2, without `--checkpoint`** a cycle that ends as "not repeated" writes `restart.rcfd` beside its other files. So a run that was not prepared for it can go on. A cycle that repeats writes no further file.
- **B3, what the file holds.** What the next pass reads, and no more:
  - the end of the last state of the pass: displacement, loads, the normal and the tangential force of each contact point, the faces held. That is the whole memory of the friction (`ContactState`);
  - the stress of each state of the pass, against which the next one is judged. The displacements of the other states are read by no later pass, so they are not in it;
  - the number of the pass and the changes so far, also those of A;
  - with condensed bodies, what the last dense factor was made of (B5).
- **B4, the tightening is solved again.** Its solve decides under which constraints the bodies are condensed, and with that the last bits of all that follows. The bodies have to be condensed again in any case. So the price of going on is one condensation and the tightening.
- **B5, the same bits with condensed bodies.** ADR 1743 D2 gave them up, because conjugate gradients start from the dense factor of an earlier iteration, and that is too large to save. But the factor is fixed by the condensed bodies and the contact entries it was made with, and its further columns by the order in which they came. Both lists are small. They are saved, and the factor is made again. It costs one dense factor.
- **B6, `max_passes` counts all passes**, those of the file too. So 3 passes and 3 more with `max_passes = 6` are the run of 6. A file with as many passes as `max_passes` is refused, and the message says so. A cycle that had repeated goes on with one pass at least, for instance to a smaller `repeat_tolerance`.
- **B7, what may differ:** `max_passes`, `repeat_tolerance`, `repeat_judges` (F-1816, once it is there), `change_at`, `condense`, the number of threads, the limits of iterations, and everything that is worked out after the states (strengths, factors, output). What the states depend on may not: the mesh, the materials, the constraints and ties, the contacts with their friction, `penalty` and `sliding` and the tolerances of their solver, the preloads, the states with their loads, their order and `steps`. The refusal names which of these it is, before anything is solved. For a set that the file does not have, the earlier changes are null.
- **B8, the form.** The file has a first line of its own, `rcfd solid cycle checkpoint 1`, with the length and the checksum of ADR 1743 D7. It is written under another name beside its place, flushed and then renamed, so a stop or a kill while it is written leaves the last good pass. The form of a static case stays, so its files stay readable both ways. Each of the two kinds is refused for the other with a message that says what it is.
- **B9, the report** has `continued` with `from` and `passes_before`. A run that ends at `max_passes` is the usual case for going on, so its warning and the end of `rcfd solid` name the command, `--continue-from` with the file, and that `max_passes` has to be larger.
- **The size of the file** is about 48 bytes for each node times the number of states plus one, and the contact entries of the dense factor where the bodies are condensed (24 bytes each, the factor itself is not in it). The docs give this rule with measured sizes, with and without condensed bodies.
- **B10,** a case without these options and without the new key has the bytes of before, but for the file of B2.

Not chosen: to save the finished solves one after the other, as for a static case. The file would grow with each pass, and the bodies would be condensed under other constraints than in a run without a stop.

## Checks

New files `crates/rcfd-api/tests/solid_case_cycle_goes_on_f1817.rs`, `crates/rcfd-cli/tests/solid_cycle_goes_on_f1817.rs`. The cases: the bar on a floor of ADR 1868 with few cells, and a small block bolted to another with friction and a preload. "The same bits" is for one machine and one number of threads.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 two sets, one of them the whole mesh, over 3 passes: the values of `at` against those worked out in the test from the states of the same case ended after 2 and 3 passes | change 1e-12 relative; node, state and number equal | A2, one quantity by two routes | 1e-15 | 1000, for rounding of the sums | code verification |
| A2 the set of the whole mesh has the largest change of the pass | equal | A2 | equal | exact | code verification |
| A3 an unknown set, a set named twice, the key without a cycle: refused at the key | met | A1 | met | exact | code verification |
| A4 the case with and without `change_at`: stress and displacement of each state, and the report without `at` | the same bits | A3 | equal | exact | unchanged default output |
| B1 the bar: 3 passes, then 3 more, against 6 in one go: displacement, reactions and stress of each state, the report but `continued` and times, the `.vtu` | the same bits | B3 | equal | exact | code verification |
| B2 the same with `condense = "on"` | the same bits | B5 | equal | exact | code verification |
| B3 the same for the bolted blocks, with `condense = "off"` and `"on"` | the same bits | B4, B5 | equal | exact | code verification |
| B4 a stop in pass 3 in place of `max_passes = 3`, by `rcfd solid` with `--stop-file`, without `--checkpoint`: `restart.rcfd` is there, and the run from it has the files of the 6 passes | the same bytes of the `.vtu` | B2, B6 | equal | exact | code verification |
| B5 a file of another mesh, material, constraint, contact (one more, another friction), preload, load of a state, order of the cycle, `steps`: refused, each by its name and before a solve | met | B7 | met | exact | code verification |
| B6 a cut file, one with a changed byte, one of a static case, one of a cycle for a static case, one with as many passes as `max_passes`, `--checkpoint-every`: refused with the reason | met | B6, B8 | met | exact | code verification |
| B7 a cycle that repeats, without the options: no `restart.rcfd`; the saved form of a static case begins as before | met | B8, B10 | met | exact | unchanged default output |
| B9 a save that is cut short, as a half file `restart.rcfd.part` beside the whole one: the whole one is read; the rule for the size against the files of B1 to B3; the message at `max_passes` names the command | met; 20 % | B8, B9 | met; 5 % | 4, for the lists of the contacts | code verification |
| B8 every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) the tangential forces of the file are not put back: B1 must fail. (2) The dense factor is not made again: B2 or B3 must fail. (3) The change of a set is that of the whole model: A1 must fail.

**Decision rule.** A is done when A1 to A4 hold, B when B1 to B9 hold, on every system the pull request runs on and with the faults caught. If B2 or the condensed half of B3 misses its bits, the difference is stated, B is partial, and the docs say that a condensed case goes on to the accuracy of its solver.

## Not covered

A stop within a pass loses that pass. A file from another machine or another number of threads goes on, with the last bits of that machine. `state_path = "separate"` stays refused: its states do not follow one another. Loads between two saves as in a static case. A run on a site of the run service sends its parent's file as it does today; that is not tested here.

For the lead: roadmap entries

> F-1817: a cycle with friction tells the change of each pass at named node sets, and goes on from its last written pass with the bits of a run without a stop.

## Amendment 1, 2027-01-01: the saved state of a static case and `symmetric_points`; before its code was compiled and before any run

The lead asked for it. The state of a static case (ADR 1743 D4) tells its contacts by a number of the pairs and of the options that change their answer. `contact_solver.symmetric_points` is not among them, so a file made with the other choice is taken, and the result belongs to neither case.

**The other keys of `[contact_solver]` and `[contacts]`, looked through for the same.** `penalty`, `friction`, `gap`, `interference`, the tables and `drawn_distance` are in the pairs. `tolerance`, `search_distance` and `sliding` are in the options compared. `steps` and `stages` are in the loads, and so are the springs of `open_start`. `condense` and `max_iterations` change no answer and may differ. So `symmetric_points` is the only one that was missing.

**C1.** The number tells `symmetric_points` when it is on, and the file begins with `rcfd solid checkpoint 5`. Its content is otherwise that of form 4. A file of form 3 or 4 goes on, with a warning in the report that this choice could not be compared. So B8 of the design no longer holds to the letter: a program before this one refuses the new files as those of a newer one.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| C1 a static case saved with and without `symmetric_points`: it goes on with the same choice without a warning, is refused by name with the other one, and a file of form 4 goes on with the warning | met | C1 | met | exact | code verification |

B7 reads the first line of form 5. The decision rule for B names C1 too. In B4 the stop is asked for in pass 3 but may take effect in pass 4 or 5 where a pass is short; the check holds for any of these.

## Addendum 1, 2027-01-02: results

Hosted run 53211400187, on Windows and Linux. **It ran the branch of F-1816 (ADR 1872), commit 47115d097, which holds this branch up to 4a8be5a44 and its own work on top.** There the file of a cycle has a second form, whose lists of changes hold two numbers for each pass and set. The solve, the saved state and the tests of this record are those of this branch.

| Check | Result on both systems | |
| --- | --- | --- |
| A1, A2 | change, node, state and number as worked out in the test; the whole mesh has the change of the pass | met |
| A3, A4 | refused at the key; the same bits with and without it | met |
| B1, B2, B3 | 3 passes and 3 more have the bits of 6 in one go, for the bar and for the bolted blocks, with and without condensed bodies | met |
| B4 | stopped by the stop file, and on from `restart.rcfd`: the same bytes of the `.vtu` | met |
| B5 | 11 changes of the case, each refused by its name | met |
| B6, B7, B9, C1 | refused with the reason; no file when the cycle repeats; the size by the rule | met |
| the three planted faults | caught by A1, B1 and B2 | found |
| B8 | all tests of the library of solids, and those of the solid case, the command line and the run service that are near: 1857 green on Windows, none red; on Linux 1795 green and 62 red, which hold bits recorded on Windows | met for these |

- **Sizes.** The file of the bolted blocks has 132 830 bytes, and 357 598 with condensed bodies; the rule without the contact entries says 128 160. Without condensed bodies the bar with few cells has 18 533 for 16 128.
- **Before the run** the same was found by hand on Windows with this branch alone: 3 and 3 passes give the bytes of 6, for the bar and the blocks, condensed and not. One of the 11 refusals, one more contact, was then named as another mesh. It was repaired, and B5 above shows it.
- **Open of B8:** the remaining tests, among them those of the factors (`rcfd-linalg`) and of the tool server, have not run with this item. The checks of the pull request run them.
- One test near this, `g_a_cycle_that_does_not_repeat_is_no_result`, expects the error of before F-1812 (ADR 1868). It ran with its new wording, which waits for the maintainer and is not on this branch.

**F-1817 is done** if the checks of the pull request hold the rest of B8.

**Correction to addendum 1:** the new wording of `g_a_cycle_that_does_not_repeat_is_no_result` does not wait any more. The maintainer approved it on 2027-01-01, and it goes in with F-1812.
