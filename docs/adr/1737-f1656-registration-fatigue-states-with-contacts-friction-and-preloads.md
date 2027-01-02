# ADR 1737: F-1656 registration: fatigue states with contacts, friction and preloads

Status: **REGISTERED 2026-12-28, written before any code of F-1656 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1656-states-contact](briefs/f1656-states-contact.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: f73b85aa7, a merge of the branches of F-1628, F-1632, F-1633, F-1640 and F-1645 with those of F-1576, F-1614, F-1615 and F-1639.

Size (agent): done; 0; 0; 0; 400000

Read: ADR 1709, 1721, 1697, 1698, 1720 and 1724; `solid_case/fatigue_states.rs`, `strength.rs`, `bodies.rs`, `stages.rs`, `preloads.rs`, `progress.rs`, `cost.rs`; `preload.rs`, `contact.rs` (`drive`) and `contact/friction.rs` of `rcfd-fem`.

## The problem

`[contacts]`, `[preloads]`, `[ties]` and `[bodies]` beside `[fatigue.states]` are refused today, because each state is a linear solve. By hand a user makes one static run for each state and puts the result files together. Adding up single loads is wrong here: with contact the stress is no linear function of the loads.

## What a state is

- **D1, without friction.** The solution of a state depends on its loads only, not on what went before. A state is the solution of the static case of the same file with the loads of the state and without `[fatigue]`: the sections of `[preloads]` tightened without other loads, then locked, then the loads of the state. The tightening is solved once for all states.
- **D2, with friction** the way counts, and two meanings are both sensible:
  - `state_path = "separate"`: each state is reached from the tightened state, or from the bodies without load, on a way of its own. This is a part that is loaded once to each state.
  - `state_path = "cycle"`: the states follow one another in the order of `cycle`, again and again, until they repeat. The first pass starts from the tightened state. This is what a part in service sees, and it can differ much from the first meaning: see check D.

  With friction and without the key the case is refused, with both meanings in the message. No default is given, since a wrong guess gives a wrong life without a sign.
- **D3, the order.** `cycle` is a list of the names of all states, each once. The order of the tables in the file is not used. A state that comes twice in a pass, such as "unloaded" between two others, gets two names; for this alone two states may have the same loads with `"cycle"`.
- **D4, when it repeats.** After each pass from the second on, the stress of every state is held against that of the pass before. The largest von Mises stress of the difference, over all nodes and states, must be at most `repeat_tolerance` (default 1e-3) of the largest von Mises stress of the difference between two states of the pass. The states of the last pass count. After `max_passes` (default 20) passes without that, the run ends with an error that gives the last change. It is not a result: friction can also carry a part a little further in every pass.
- **D5, no friction with the key.** `state_path`, `cycle`, `max_passes` and `repeat_tolerance` are refused in a case without friction, since they would do nothing; and `cycle`, `max_passes` and `repeat_tolerance` with `"separate"`.
- **D6, `stages`** beside the states is refused: the states are the stages. `steps` holds for the way to each state.

## The rest of the design

- **D7, where the keys are.** In `[contact_solver]`, beside `stages`, because they say how the contact is loaded. So the schema of `[fatigue]` stays, and the six digests of ADR 1709 do not move again.
- **D8, mean and amplitude** come from the solved states as in ADR 1709 D3 to D5. A preload is in every state, so it is in the mean and not in the amplitude, without any rule for it.
- **D9, temperature.** `"temperature"` is a load of a state as in ADR 1721, and the strengths at a node are taken at the temperatures of the states. The tightening is at the reference temperature. A state takes the stiffness of its own temperature on its whole way.
- **D10, the mesh.** A section doubles its nodes, so the report and the `.vtu` are those of the cut mesh, as in a static case with a preload. The strengths and the temperature of a doubled node are those of its node.
- **D11, the report.** Each entry of `states` gets, where the tables are there, `contacts` (per contact what the static report says), and `preloads` (the force in each section). With friction the slip and the work are those of the way to this state. With `"cycle"` there is `passes`, with the number and the last change.
- **D12, the `.vtu`.** `contact_pressure_<state>` and `contact_status_<state>` beside `displacement_<state>`.
- **D13, progress and failure.** The lines of the contact solve name the tightening or the state, and the pass. A state that does not converge is named in the error, and its last state is written as for a static case.
- **D14, preloads or ties without contact** are linear: the states share one factor, as ADR 1709 D13.
- **D15, the estimate** of ADR 1713 counts the tightening and each state as a load of its own, through the one function for contact; for `"cycle"` it takes 2 to 4 passes.
- **D16, what the second state takes from the first.** All states are solved through the same calls and the same contact options, with the same mesh, materials and held unknowns. The condensed bodies of F-1643 are kept by a handle in those options, compared by the bits of the matrix (ADR 1724 D6). So a second state finds them there, and nothing in this item has to know of it. Where the matrix differs, by a temperature that changes the stiffness, they are made anew.
- **D17, not in this item.** `[nonlinear]` beside the states stays refused. No plasticity, no large displacements. The smaller cycles inside a pass and the stress on the way between two states are not looked at (ADR 1709 D6).

## Checks

New files `crates/rcfd-api/tests/solid_case_states_contact_f1656.rs` and one for the time-consuming check D. Closed forms with Poisson's ratio 0, so that the stress is uniform over a section.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A contact without friction, with a preload, two states: displacement of each state against the static case with the loads of this state | the same bits | D1 | equal | exact | code verification |
| B two bars in a row, held at the outer ends, with a gap `d` between them; the first one is pulled at its free end by a stress `s`: below `E d/L1` it does not touch and has `s`; above it the second one bears `p = (s - E d/L1)/(1 + L2/L1)` and the first has `s - p`. Two states, one on each side: amplitude, mean, life and safety factor at the nodes of the first bar | 1e-6 relative; life 1e-5 | [tolerances.md](../process/tolerances.md), closed form exact for the discrete problem; the life goes with the power 11 | 1e-9; 1e-8 | 1000 | closed form |
| B2 the same amplitude from the two loads solved without contact and added up | must miss B by more than 10 % | negative control | 30 % | 3 | negative control |
| C a bar held at both ends with a preload `P`, an axial force `Q` at its middle in one state and none in the other: the half before `Q` has `P/A + Q/(2A)` and `P/A`; amplitude and mean in both halves, the forces in the section | 1e-6 relative | as B | 1e-9 | 1000 | closed form |
| D the bar on a floor of ADR 1698 (check R1), pressed in both states and pulled by `F` in one. With `m` the friction for each length and `x` from the pulled end: with `"separate"` the state without `F` has no axial stress; with `"cycle"` it has `m x` up to `F/(2 m)` and `F - m x` beyond. So at a quarter of the slip length `F/m` the amplitude is `3F/(8A)` and `F/(4A)`, and at three quarters `F/(8A)` and 0. Mean over the section, each over `F/A` | 5e-3 | R1 has 1e-3 for the displacement of the end; the stress is one order of the mesh worse; the limit is a choice | 1e-3 | 5 | closed form |
| E `"cycle"` of D against the static case with the same loads as `stages`, as many passes: displacement at the end | 1e-8 relative | tolerances.md, one problem by two routes | 1e-10 | 100 | code verification |
| F case B with a temperature in place of the pull: the bar closes the gap by its expansion, `p = E (a dT L1 - d)/(L1 + L2)`; strengths over temperature: the safety against yield and fatigue at its nodes | 1e-6 relative | as B | 1e-9 | 1000 | closed form |
| G the refusals of D2 to D6 at their keys; a cycle that does not repeat within `max_passes`, with the change in the message | all | D2 to D6 | all | exact | input refusal |
| H the names in the report and in the `.vtu`, with doubled nodes; the lines of the progress name the states | as D10 to D13 | D10 to D13 | met | exact | code verification |
| I the estimate of a case with states and contact: number of solves | as D15 | D15 | met | exact | code verification |
| J every existing test, unedited; the digests of the schemas | 0 failed; the values of the base | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) every state of `"cycle"` starts from the tightened state: D must fail. (2) the states are solved without the locked sections: C must fail.

**Decision rule.** Done when A to J hold on every system the pull request runs on, B2 misses as stated and both faults are caught; partial otherwise.

## Not covered

What D17 names; a coefficient of friction that changes; wear; states whose way between them is not straight in the loads (a state in between tells such a way).

For the lead: roadmap entries

- F-1656: the proposal is `docs/roadmap/proposals/1737-F-1656.json`, written with the code.

## Amendment 1 (2026-12-30, before the code of the item compiled and before any run of its checks)

ADR 1738 adds two demands: all bodies of a case are judged in one run, each with the strengths of its material, with contact, gap, preload, heat stress and strengths over temperature together; and the mean stress by von Mises and by Sines comes from the same run, with the lower safety as a field.

- **D18, one run for all bodies.** Nothing is refused because two of these meet in a case. The places of ADR 1747 are those of the cut mesh, so a node of a cut section, or one shared by two materials, is judged as there.
- **D19, both measures of the mean.** `equivalent = "sines"` with `[fatigue.states]` and `design_life` also gives the safety by the signed von Mises mean, at every place over all pairs of states, with the same strengths, and the lower of both. The amplitude is the same for both. No key is added, so the digests of the schemas stay. What the report and the `.vtu` said before stays by Sines.
- **D20, where it stands.** With `fields = true` the `.vtu` gets `safety_factor_von_mises` and `safety_factor_lower`. The report gets `smallest_safety_factor_of_both`: node, position, factor, the pair of states, `mean_measure` (`"sum of the normal stresses"` or `"signed von Mises"`), the strengths and the material as in `smallest_safety_factor`. With equal factors Sines is named. Without `design_life` there is no safety factor and nothing is added.
- **D21, a von Mises mean at or above the strength** is no error here, since the run asked for Sines: the factor on all stresses is then below 1 and is given. It follows from the factor of a part of the stress: a stress `k` times as large has a factor `k` times as small.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K three bodies of two materials with a section tightened by a preload, a contact that closes a gap, a temperature field with another expansion in each body, and strengths over temperature; three states. Each state against the static case with its loads: displacement. Then, from the displacements of the static cases, by formulas written out in the test: stress of each material at its nodes, amplitude, both means, strengths by straight lines between the rows, safety by Goodman, the lower one, and the material of the worst node | same bits; safety 1e-9 relative at every node | D1; one problem by two routes, the second one of floats alone | equal; 1e-13 | exact; 10000 | code verification |
| L a block under two stresses, two states, with mixed signs, with two pulls and with more push than pull: the safety by both measures and the lower one, by hand; the von Mises one against the case with `equivalent = "von_mises"`; a mean of von Mises above the ultimate strength with a sum below it | 1e-8 relative | tolerances.md, a uniform stress is exact for the elements | 1e-11 | 1000 | closed form |

**Planted fault (3):** the lower safety takes the larger one: L must fail. The decision rule now names A to L and three faults.

## Amendment 2 (2026-12-30, before any run of the test files)

While the cases of the tests were tried with the built program, B, C, D and the displacements of K gave what the table says. No limit changes. Two texts do:

- **K has five bodies**, not three: a bolt with the section, two sleeves of light metal, a cap and a stop over it. With one sleeve beside the bolt the cap tips, and the contact solve of the tightening ends with the error of ADR 1720; a static case does the same. So this is the shape of the case and not the item.
- **E is held** at the end of the bar over the four nodes of its end face, as many passes as the cycle took.

## Results 1 (2026-12-31, Windows, hosted run 52863155818, 31 test files by name)

144 tests passed, 3 are ignored in the source and 1 failed: check F. The three planted faults were caught.

| Check | Result |
| --- | --- |
| A, H | hold: the same bits as the static cases |
| B | holds: 3.0e-10; life 3.3e-9; B2 misses by 100 % |
| C | holds: 4.6e-15; life 1.3e-13 |
| D | holds: at most 5.0e-5 (limit 5e-3); the cycle repeats after 2 passes |
| E | holds: the same bits (4.998516832434029e-4 m both ways) |
| F | **failed**: 6.5e-4 against 1e-6, by the hand value: see amendment 3 |
| G, I | hold |
| J | the other 29 files of the run passed; the whole list runs in the pull request |
| K | holds: 0 of 1197 displacements differ in each state; safety 2.8e-16; 60 of 399 nodes have the lower safety by von Mises |
| L | holds: 1.6e-15 |

## Amendment 3 (2026-12-31, after results 1)

**The hand value of F was wrong for the case of the test.** There only the first bar grew with the heat. It then also grows by 1e-3 in width, and the other bar does not, so their ends no longer cover each other and the pressure is not even over the section. The formula of the table takes it as even. The force over the whole section agreed with the formula to 5e-8.

Two runs of the built program show that this is the cause: the case of the test gives the same 6.520342e-4, and with the same expansion in both bars the difference is 3.0e-10. So in F both bars now have the expansion, and `p = E (a dT (L1 + L2) - d)/(L1 + L2)`. The limit stays at 1e-6, and no code of the program changed. The new F has not run as a test yet.

## Results 2 (2026-12-31, Windows, hosted run 52871302202, the test file of check F)

All tests of `solid_case_states_contact_f1656.rs` passed, F with the corrected hand value and the unchanged limit of 1e-6. With results 1, A to I, K and L hold and the three planted faults were caught. J holds for the 31 test files that ran by name; the whole list and Linux run in the pull request.

## Results 3 (2026-12-31, Windows, hosted run 52881986931, on the branch of F-1658)

All seven tests of `solid_case_states_contact_f1656.rs` passed again together with the change of F-1658, F with the corrected hand value and the unchanged limit. The decision stays partial, for the reasons in results 2.
