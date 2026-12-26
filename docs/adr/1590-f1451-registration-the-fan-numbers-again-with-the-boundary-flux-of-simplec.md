# ADR 1590: F-1451 registration: the fan numbers again with the boundary flux of `simplec`

Status: **REGISTERED 2026-12-26, written before any code of F-1451 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1451-fan-numbers-with-key.md` ([the brief](briefs/f1451-fan-numbers-with-key.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1451-fan-numbers-with-key`, base 75a66eb9a. Scratch folder `E:/projects/cfd/w49i-work/f1451-scratch`.

Size (agent): partial; 0; 25; 0; 200000

## The question

ADR 1579, addendum 1 (pull request 1401), found that steady `simplec` without `solver.simplec_boundary_compensation = true` gave 18.72 Pa where `simple`, from two starts, and `simplec` with the key give 21.37 Pa, at the same pressure behind the small fan. Its residuals of 1e-11 did not show it. The key adds the part of the flux correction that `simplec` leaves out at pressure outlets and periodic seams ([ADR 0102](0102-wave41b-simplec-boundary-compensation-forward-vent.md)). All steady numbers of the 120 mm fans were made without it. So: which of them change, and which conclusion turns round?

## Method

**No new solver or test code.** The runs use the harnesses that made the old numbers, from the current main, on a temporary branch `gate/f1451-fan-numbers-with-key`, with these text changes and no others:

1. In the solver block, `"tolerance_p": 1e-9` gets `, "simplec_boundary_compensation": true` behind it. The tolerances of velocity and pressure go from 1e-9 to 1e-15, so that the solver does not stop by itself before a window of 1000 iterations can be judged.
2. The early end is switched off or made sharper, since a run may stand near a state for thousands of iterations and then leave it: the harnesses of ADR 1412, 1427 and 1535 run the length given here; those of ADR 1465 and 1548 end a passage only when the largest residual of the last 1000 iterations is at most 1e-7 and torque and rise range over less than 3e-4 (0.01 Pa), after at most 8000 iterations.
3. For the chain in the free jet the harness of ADR 1465 does not stop when the room is a free jet.
4. The harness of ADR 1548 makes only `mean`, `low` and `high`, and not the number it forms from all five.

The old states are the stored artifacts of the old runs. "At the old state" below means a start from the end of the run without the key.

## The runs

In this order. Ceiling 25 job hours in all, at most two jobs at once together with the long mean of F-1439, `ubuntu-24.04`, four threads. `it` is iterations. The times rest on 0.24 s per iteration for 43 000 cells in the runs of ADR 1579 and are uncertain by a factor of three for the larger meshes.

| Order | Run | Old number | What, always with the key | Hours |
|---|---|---|---|---|
| 1 | `C/none` | 15.597 Pa | the short duct **without** the key, 3000 it, from the uniform inflow: the old number on today's code | 0.2 |
| 1 | `C/new` | 15.597 Pa | the short duct from the uniform inflow, 10000 it | 0.7 |
| 1 | `C/old` | | the same from the old state, 10000 it: **second start** | 0.7 |
| 2 | `far/old` | 18.160 Pa | outlet 80 mm behind the frame, from the old state, 6000 it | 0.5 |
| 2 | `M/old` | 15.878 Pa | the short duct on the middle mesh, from the old state, 6000 it | 1.2 |
| 3 | `wall` | 15.26 Pa | the exchange in the wall jet, from its old last round, at most 8 rounds | 1.5 |
| 4 | `high`, `mean`, `low` | 17.36, 21.21, 21.75 Pa | the passage brought to rest against the stored rooms in time of ADR 1548, from the state with the key of ADR 1579, at most 8 rounds each | 3 |
| 5 | `B/U` | 16.922 Pa | middle mesh of F-1394, `upwind`, from the old state, 5000 it | 1.2 |
| 5 | `B/T`, `B/T*` | 16.3 and 23.0 Pa, swinging | `tvd_minmod`, from the jet at the hub and from the filled duct, 5000 it each: **second start** | 3 |
| 5 | `A/U`, `A/T` | 15.797, 25.613 Pa | from the old states, 4000 it each | 0.6 |
| 6 | `plate` | 18.72 Pa | the exchange with the room in the plate, free jet, from the state with the key, at most 8 rounds | 2 |
| 7 | `Y40` | 54.18 Pa total, 13.62 Pa static, 0.01357 N m | the default fan on the mesh that ADR 1546 advises, from the old state, 3000 it | 1.2 |
| 8 | `K/U`, then `K/T`, `K/Tj` | 22.219 Pa; 22.6 and 15.2 Pa, swinging | finest mesh of F-1394, from the old states, 2000 it each, only if they fit under the ceiling; K needed 8 to 12 s per iteration before | 5 each |

Without a run these stay "not known": the meshes C and M with one outlet pressure, `h_slit`, the stall points, the other meshes of the default fan and its flow sweep, `design/F`, and what of row 8 does not fit. FAN-01 is repeated under F-880 by another agent.

## Rules

**At rest**: over the last 1000 iterations the static rise ranges over at most 0.01 Pa and the larger residual is at most 1e-7. **Swings**: the range is more than 0.33 Pa; mean and range are given and no value is called a result. Between the two: "still moving", the value with its range.

**Changed**: the static rise by more than 0.33 Pa (1 % of the scale 32.64 Pa, the limit of ADR 1435 and 1579), or the torque or total rise by more than 1 %. Else **not changed**. For a run that swings the ranges are compared: changed if they do not overlap or if it swings on one side only.

**Two starts** agree if both are at rest within 0.05 Pa. If they are at rest further apart, the flow has two states at these settings.

**The conclusions**, each with the finding that would turn it round, told to the lead at once:

| | Conclusion on `docs/fan-flow.md` | Turned round if, with the key |
|---|---|---|
| T1 | the place of the outlet matters: 80 mm gives 2.6 Pa more than the short duct | `far` less `C` is below 0.98 Pa (the limit of ADR 1412) or negative |
| T2 | the wall jet costs a fan in a plate 3.5 Pa against the free jet | `wall` is not lower than `plate` by 0.98 Pa |
| T3 | the free-standing fan gives 21 Pa, up to 4 Pa lower | `high` is within 0.98 Pa of 21.0 Pa: then "up to 4 Pa lower" falls |
| T4 | the start decides on the middle mesh, by 6.7 Pa | `B/T` and `B/T*` end in the same flow (rule of ADR 1501) |
| T5 | with `upwind` the rise jumps by 5.3 Pa from B to K | only with `K/U`: the step is below 2.66 Pa (half of the jump) |
| T6 | with `tvd_minmod` the steady run on B swings | it is at rest |
| T7 | a free room gives 3.1 Pa more than the short duct | `plate` less `C` is below 0.98 Pa |
| T8 | the numbers of the default fan can be used | `Y40` is changed |

## Checks

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| A1 every number of the list that a user could rely on has a run with the key and stands in one table, old and new | rows 1 to 7 complete; those without a run named | acceptance | rows 1 to 7 | none | solution verification |
| A2 what changes in the conclusions, T1 to T8 | one answer each, or "not known" | acceptance | T1 or T4 turns | none | solution verification |
| A3 at rest, swings or moving | stated for every run by the rule | the lead | all `upwind` runs at rest | none | solution verification |
| A4 two starts, `C` and `B/T` | stated by the rule | the lead | `C` agrees within 1e-3 Pa; `B/T` two flows | none | solution verification |
| R0 `C/none` gives the old number | 0.01 Pa; torque 1e-4 relative | the same case on newer code; the old run stood still to 1e-5 | 1e-4 Pa | 100 | solution verification |
| R1 the case file of each run differs from that of the old run in the key and the two tolerances only | exactly these lines | negative control of A1: another change would be taken for the key | three lines | exact | code verification |
| R2 mass balance of every run | `<= 1e-3` | ADR 1548 | 1e-9 | 1e6 | solution verification |
| D1 the pages: `rcfd-cli/docs_site` and the hosted checks of the pull request | pass | rule 7 | | | code verification |

For the two harnesses that write no case file (`wall`, `plate`, `high` and its two), R1 is the printed difference of their source instead: the changes named under Method and nothing else.

**Planned mutations: none**, because no code is added. `baseline_hashes` is not touched.

## Direction expected, before each run

With the key less air flows back and the rise goes **up** where the old state had backflow; without backflow it moves by less than 0.33 Pa.

| Run | Expected |
|---|---|
| `C` | up, 16 to 18 Pa; 1.3 % backflow is little |
| `far` | not changed |
| `M` | up, 17 to 20 Pa |
| `wall` | up, 16 to 18 Pa, still below the free jet |
| `high` | up, 19 to 20.5 Pa; `mean` and `low` not changed |
| `B/U` | up, 17 to 21 Pa, perhaps into the filled duct |
| `B/T` from the jet | 60 to 40 that it leaves the jet for the filled duct; `B/T*` keeps it and still swings |
| `A/U`, `A/T` | not changed |
| `plate` | 20 to 21.5 Pa: with less backflow the room answers with a higher pressure, which lowers the rise |
| `Y40` | not changed |
| `K/U` | not changed |

## Decision

- **Done**: A1 to A4 answered, R0 to R2 and D1 met, the table and the changed conclusions on `docs/fan-flow.md`.
- **Partial** otherwise, with the numbers that stay "not known" named.

## Not covered

Whether the default of the key should change: a question for the maintainer after F-1451 and F-1446; nothing is prepared here. `simple` as a second solver beyond ADR 1579. Runs in time. Other fans and flows. **No validation: no measured data of these fans exist**; a changed number is a better solution of the same equations on the same mesh, not a truer fan.

## Open questions

None for the maintainer.

## Amendment 1 (2026-12-26, after hosted run 51958935377, which made no iteration)

The four runs of that job were refused before their first iteration: the case file allows no tolerance below 1e-14. The tolerances are 1e-14 in place of 1e-15. No limit is changed and nothing of a flow was seen.

## Addendum 1 (2026-12-26): job 1, the short duct

Hosted run 52000581207, 1.9 job hours. Values over the last 1000 iterations; "change" is against the old run.

| Run | Static rise | Change | Total rise, torque | Backflow | Largest residual | By the rule |
|---|---|---|---|---|---|---|
| `C/none` | 15.5973 Pa | 0 in every digit written | 0; 0 | 1.34 % | 6.2e-6 | at rest in the rise, not in the residual |
| `C/new` | 15.6642 Pa | +0.07 Pa | +0.2 %; +0.02 % | 1.46 % | 1.2e-11 | at rest, **not changed** |
| `C/old` | 15.6642 Pa | +0.07 Pa | +0.2 %; +0.02 % | 1.46 % | 1.2e-11 | at rest, **not changed** |
| `far/old` | 17.8973 Pa | -0.26 Pa | -0.8 %; -0.12 % | 0 | 1.3e-11 | at rest, **not changed** |

- **A4, `C`**: the two starts agree within 1e-9 Pa.
- **R0** met. **T1 stands**: the outlet 80 mm behind the frame gives 2.23 Pa more than the short duct (2.56 without the key).
- **R1 not as registered**: the case files differ in a fourth line, `component_diagonal`, `averaged` before and `corrected` now. Its default changed on main with ADR 1386 after the old runs. `C/none` has that line too and repeats the old number in every digit, so it does nothing in this case.
- **Expectation wrong**: 16 to 18 Pa for `C`. The 15.6 Pa of the short duct was right.

So a little backflow does not by itself make a number wrong. This does not answer the rest: the runs still to come had 3 to 14 % backflow or swing.
