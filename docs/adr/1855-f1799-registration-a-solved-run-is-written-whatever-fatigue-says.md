# ADR 1855: F-1799 registration: a solved run is written, whatever the fatigue check says

- Status: registered 2027-01-01, before the run of its code
- Item: F-1799, from a user's case: all states of a cycle with friction were solved, then one point had a mean stress above the strength, and the run ended with an error and without a file
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `fatigue-verdict`, on `land-solid-d`

Size (agent): small

Brief: [docs/adr/briefs/f1799-a-solved-run-is-written.md](briefs/f1799-a-solved-run-is-written.md)

## What happens today

Goodman, Gerber and Soderberg divide by what the mean stress leaves of the strength. Where it leaves nothing, there is no equivalent amplitude, and the library refuses the point. A solid case passes this on as the error of the run, after all solves. Such a point is normal at the sharp edge of a press fit.

## Design

- **D1.** The library keeps its refusal, which four test files expect. `FatigueSpec::judging_beyond()` turns it off, and the solid case uses that. A mean at or above the strength then gives: life 0, no end to the equivalent amplitude and to the damage, and a safety factor by the same formula as everywhere.
- **D2, the factor.** It scales the whole cycle at that point, mean and amplitude together, until the life is `design_life` (ADR 0449 D2). With `s` the strength at the design life, Goodman and Soderberg have `s / (sa + s sm / S)`; the formula holds on both sides of `sm = S`. It is at most `S / sm`, so never above 1 there, and below 1 as soon as the stress swings. It is a number about one point: no factor on the loads where preload, press fit, contact or temperature take part. Without `design_life` there is none.
- **D3, told.** The report has `beyond_strength` with the number of nodes and for the worst one the node, place, body, material, states, mean stress, strength and safety factor; `warnings` says the same in a sentence. The worst is the node with the largest mean stress over strength. Numbers without an end are `null` in the report and `inf` in the `.vtu`; the life is 0.
- **D4.** The same for `[fatigue]` with `mean_loads` and `alternating_loads`, and for the results of each material. In `[damage]` the sum has no end, the passes are 0, and the factor on the loads is found as before, below 1.
- **D5.** `[random_vibration]` with `fatigue.method`: a point that cannot be judged no longer ends the run. `fatigue` in the report then has `not_judged` with the reason, `warnings` too, and the tables of the response are written. There is no table of the fatigue then.
- **D6.** What is known before the solve is refused before it: a strength or a design life that is not positive.

**Looked at and left:** the safety against yield is a number already. A temperature outside a table of strengths is refused before the states are solved. Creep has no verdict after the solve.

**Follow-up, no work here:** a cycle whose states do not repeat after the allowed passes ends with an error and throws the states away too. That solve did not settle, so it is another question.

## Rows

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| V1 | a block pressed into a plate with a sharp edge, friction, `state_path = "cycle"`, a strength below the mean stress at some nodes: the run ends well, `.vtu` with the displacement and contact arrays of each state, report, one warning that names node, body, material and states; the number of nodes equals a count made in the test from the stresses of the states | met; the same number | D3 | met | exact | code verification |
| V2 | library: means of 0.5, 1 and 1.5 times the strength for the three rules, amplitude 0 and not: the factor against the closed form of D2 | 1e-12 relative | rounding | 1e-15 | 1e3 | code verification |
| V3 | library: both stresses of V2 times the factor: life by the refusing specification over the design life | 1e-9 relative | rounding times the slope 1/b | 1e-13 | 1e4 | code verification |
| V4 | a bar in two states, mean above the strength, loads times the factor of its worst node: smallest factor of the new run | 1 within 1e-9 | linear case | 1e-13 | 1e4 | code verification |
| V5 | the same bar with `[damage]`: no end to the sum, 0 passes, and with the loads times `factor_on_loads` the sum at the worst node over the allowed one | met; 1 within 1e-6 | ADR 1740 D14 | 1e-10 | 1e4 | code verification |
| V6 | the same bar with strengths over temperature, beyond the strength only when hot | the warning has the strength at the hot end | D3 | met | exact | code verification |
| V7 | the same bar with `mean_loads` and `alternating_loads`: as V4 | 1 within 1e-9 | linear case | 1e-13 | 1e4 | code verification |
| V8 | random vibration with a curve whose damage is not a finite number | the run ends well, the table of the response is there, `not_judged` and a warning | D5 | met | exact | code verification |
| V9 | a strength of 0, a design life of 0 | refused when the case is built | D6 | met | exact | code verification |
| V10 | every older test of fatigue, damage, materials and random vibration, unedited, without the two below; the arrays of a case without such a point | 0 failed | default output | 0 | exact | unchanged default output |

**Two older tests expect today's error** and need an edit by the maintainer: `r1_r2_a_mean_at_or_above_the_strength` in `solid_case_fatigue_fields_f533.rs`, and the last check of the refusals in `solid_case_fatigue_states_f1628.rs`. They stay as they are here and fail until then.

**Planted faults.** (1) The solid case does not turn the refusal off: V1 must fail. (2) The factor is taken from the amplitude alone: V2 must fail.

**Decision rule.** Done if V1 to V10 hold.

## Addendum 1, before any run

- V3 is asked only with an amplitude above 0. Without one the factor leads to the strength itself, which the refusing specification refuses.
- The body, the count and the place in V1 are found in the test from the mesh and the stresses of the two states, the strength of V1 is a number chosen so that some but fewer than half of the nodes lie beyond it.
- The new wording of the two older tests is run as a patch beside this branch, on both systems, and given to the lead. It is not part of the branch.

## Amendment 1 (2027-01-01): the first hosted run

Run 53157452729: rows on Linux and Windows, older tests on Linux, on the code before the solid stack was merged in.

- V1 to V9 are met on both systems. In V1 80 of 264 nodes are beyond the strength. The factors of V2 are within 2e-15, the sum of V5 within 2.5e-11. Both planted faults are found.
- **V10 is missed as registered.** Not two but five older tests expect the error: also `k_a_sum_at_the_ultimate_strength` in `solid_case_fatigue_sines_f1645.rs`, `g_a_refusal_names_the_node_and_the_material` in `solid_case_fatigue_two_materials_f1665.rs` and `l_both_measures_from_one_run` in `solid_case_states_contact_f1656.rs`. They were not found before because the search was for one wording of the error and not for what the tests expect. In each the run now ends well and says the same place, material and factor. The row stays missed until all five are edited with a yes, and the older tests then run again with the edits, on both systems.
- Red for other reasons: four tests of the library and one of the solid case hold bits recorded on Windows, a checksum of the schema belonged to the older base, and the tests of the tool server had no `rcfd` beside them, a fault of the workflow.

## Amendment 2 (2027-01-02): the second hosted run

Run 53198595041, on Linux and Windows, on the code with the solid stack merged in and with the edits of the five older tests laid over it. The edits are not part of this branch.

- V1 to V9 are met on both systems. Both planted faults are found, and so is the older one of F-1628, for which the line that picks the worst pair was put back as it was.
- **V10:** with the edits the five tests are green on both systems. The other older tests of fatigue, damage and random vibration are green unedited on Windows. On Linux four of the library are red, `sa_broadband_default_bits`, `sa_density_bits`, `sa_estimate_default_bits` and `sa_random_stress_default_bits`; they hold bits recorded on Windows. The four tests of the tool server are green with the programs beside them.
- As registered, without edits, V10 stays missed. Whether the five tests may be edited is for the maintainer.
