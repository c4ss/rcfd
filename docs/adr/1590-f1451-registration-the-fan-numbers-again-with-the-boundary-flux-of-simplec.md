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

## Amendment 2 (2026-12-27, asked for by the lead, before the runs named here): one common flow of the free-standing fan and its room

Known when this was written: ADR 1579, addendum 2 (pull request 1458). With the key the passage gives 21.0 Pa without backflow against the room that got a jet with 11.7 % backflow, and 9.8 Pa with 33 % backflow against the room that got the jet without; its residuals stood at 7e-4. Job 2 of this record was running, nothing of it was read. No limit of the table above is changed; the runs come between rows 4 and 5, with at most **5 of the 25 job hours**.

**Method.** The steady exchange of the harness of ADR 1548 (its room, its passage, relaxation 1/3 of the pressure in each exchange), with the text changes 1 and 2 above and these: a passage makes at most 2000 iterations per exchange and goes on from its last state; a room at most 4500; the exchange is not stopped when it looks at rest but makes always **seven exchanges**, or as many as fit in 145 minutes per start. One exchange is one passage and one room.

| Run | First pressure and profile |
|---|---|
| `common/free` | the third passage of `exit/quiet`: no backflow, 21.0 Pa |
| `common/back` | `exit/long/key/free` of ADR 1579: 33 % backflow, 9.8 Pa. Its state was not kept; its pressure and profile were, and the iteration starts from the state `exit/6` |

**A common flow** is reached if all of these hold between the last two exchanges, and the room's answer has the third against what the passage held:

| Quantity | Limit | Source |
|---|---|---|
| static rise into the room | 0.326 Pa | E1 of ADR 1435 |
| torque | 1 % | E1 of ADR 1435 |
| pressure over the whole jet, mean distance, room against passage | 0.326 Pa | E3 of ADR 1435 |
| pressure near the hub, mean over 21.5 to 28 mm, room against passage | 0.326 Pa | the same size; ADR 1579 showed that the hub decides and that a mean over the jet hides it |
| axial speed over the radius, root of the mean square of the change | 2 % of the mean axial speed | 0.04 m/s; the profile of the two flows differs by much more |
| backflow | 1 percentage point | a thirtieth of the 33 points between the two flows |

**Residuals.** 1e-7 would refuse flows that stand still in every quantity; and small residuals alone are no sign of the right state, as addendum 1 of ADR 1579 shows. So:

- at most 1e-5 over the last 1000 iterations of the last passage, with the rise ranging over at most 0.01 Pa: the rise may be quoted. (The short duct without the key stood at 6e-6 and lay 0.07 Pa from its value at 1e-11.)
- above 1e-5 but standing still in the rise: the flow is described, its rise is given as "about", and it is not quoted as a result.

**What is said**

| Found | Said |
|---|---|
| both starts reach a common flow, rises within 0.326 Pa and backflow within 1 point | one common flow |
| both reach one, but different ones | two flows; the start decides |
| **they swing**: in the exchanges from the third on the change of the rise turns its sign at least twice, each change above 0.326 Pa | the steady exchange has no common flow at this relaxation. Range of the rise, of the backflow and of the pressure near the hub, and the period in exchanges are given; **no number is quoted** |
| a room or passage swings by itself above 0.326 Pa, or diverges | the same, with the domain that does it |
| else, still moving one way | not decided; the last value, its change per exchange and the direction |

An exchange is not a time step: a swing here does not show that the air swings. If it swings, a run in time of fan and room together is proposed with its cost and not started.

**What I expect**: 55 to 45 that both starts meet at one flow, with 5 to 20 % backflow and 14 to 19 Pa; else a swing. The two answers of ADR 1579 lie on opposite sides, which a relaxation of 1/3 damps only while the reaction is weaker than fivefold.

**T3** ("about 21 Pa, up to 4 Pa lower") is turned round already by ADR 1579, whatever these runs give.

## Addendum 2 (2026-12-27): job 2, the wall jet, the three rooms in time, the middle mesh

Hosted run 52018515078, 3.6 job hours. "Change" is key on against key off; the limit is 0.33 Pa.

| Run | Without the key | With the key | Change | Backflow, off and on | Largest residual | By the rule |
|---|---|---|---|---|---|---|
| `mean`, round 3 | 21.21 Pa | 21.18 Pa | -0.03 Pa | 0; 0 | 2e-11 | at rest, **not changed** |
| `low`, round 3 | 21.75 Pa | 21.72 Pa | -0.03 Pa | 0; 0 | 1e-11 | at rest, **not changed** |
| `high`, round 6 | 17.36 Pa | 17.25 Pa | -0.11 Pa | 4.1; 3.6 % | 8e-11 | at rest, **not changed** |
| `M/old` | 15.88 Pa | 16.10 Pa | +0.22 Pa | 5.5; 5.3 % | 1.7e-6 | still in the rise (1e-4 Pa), residual above 1e-7; **not changed** |
| `wall`, passage of round 1 | 15.26 Pa | 14.41 Pa | -0.85 Pa | 13.9; 15.6 % | 5e-8 | at rest, **changed** |
| `wall`, room of round 1 | wall jet | **free jet**, 3.1 m/s forward | | | 3e-5 | the exchange ends |

- **The wall jet**: the passage changes by 0.85 Pa, of which about 0.1 Pa can come from the pressure, which moved by a third of the 0.28 Pa that the old exchange had left. The room started from the wall jet, got the profile of that passage and, with the key, left the wall jet for the free jet. So there is no steady exchange in the wall jet to give a number for. Whether the key or the slightly changed profile makes the room leave was not separated. The runs in time of ADR 1465, which showed that the jet stays at the wall after a disturbance, are not touched.
- **T2 is not known**: the 15.3 Pa is taken back, and with it "3.5 Pa lower than the free jet".
- **T3**: `high` is not within 0.98 Pa of 21.0 Pa, so by this table T3 is not turned round here; ADR 1579, addendum 2, has turned it round for another reason.
- **Expectation**: right for `mean` and `low`; wrong for `high` (19 to 20.5 Pa expected), `M` (17 to 20 Pa) and `wall` (up expected, it went down).

So far the key changed the rise only where 12 % or more of the air flows back. That is what was seen in the ten passages of this record and of ADR 1579, not a rule.

## Addendum 3 (2026-12-27): the common flow of the free-standing fan and its room (amendment 2)

Hosted run 52042540987, 4.9 job hours of the 5 allowed. The 145 minutes per start were enough for four exchanges and a fifth passage, not for seven exchanges. "Hub" is the mean pressure over 21.5 to 28 mm: what the passage held, and what the room answered to the jet of that passage. "Jet" is the mean distance of the two pressures over the whole jet.

| Start | Exchange | Static rise | Change | Backflow | Hub held, answered | Jet | Speed profile, change | Largest residual | Range of the rise |
|---|---|---|---|---|---|---|---|---|---|
| `common/free` | start | 21.04 Pa | | 0 | | | | | |
| | 1 | 20.52 Pa | -0.52 Pa | 0.1 % | -6.6, -3.3 Pa | 0.7 Pa | 16 % | 2e-9 | 4e-6 Pa |
| | 2 | 15.13 Pa | -5.40 Pa | 19.2 % | -5.5, -11.8 Pa | 2.5 Pa | 64 % | 1e-6 | 0.005 Pa |
| | 3 | 17.50 Pa | +2.38 Pa | 14.8 % | -7.7, -9.6 Pa | 0.8 Pa | 20 % | 2e-4 | 0.25 Pa |
| | 4 | 21.14 Pa | +3.64 Pa | 2.7 % | -8.4, -3.8 Pa | 1.4 Pa | 43 % | 3e-4 | 0.12 Pa |
| | 5, room cut | 20.26 Pa | -0.89 Pa | 4.1 % | -6.9, none | | 11 % | 6e-6 | 0.13 Pa |
| `common/back` | start | 9.81 Pa | | 33.4 % | | | | | |
| | 1 | 20.26 Pa | +10.45 Pa | 2.8 % | -8.3, -3.7 Pa | 1.3 Pa | 106 % | 4e-9 | 9e-6 Pa |
| | 2 | 19.79 Pa | -0.47 Pa | 3.0 % | -6.8, -4.1 Pa | 0.7 Pa | 13 % | 6e-9 | 7e-6 Pa |
| | 3 | 18.86 Pa | -0.94 Pa | 7.0 % | -5.9, -5.5 Pa | 0.6 Pa | 15 % | 3e-6 | 0.04 Pa |
| | 4 | 15.04 Pa | -3.82 Pa | 20.1 % | -5.8, -14.3 Pa | 2.5 Pa | 42 % | 6e-7 | 0.004 Pa |
| | 5, no room, passage cut at 1904 of 2000 | 21.93 Pa | +6.89 Pa | 0 | -8.8, none | | not computed | 2e-10 | 2e-8 Pa |

The rise of the last row is worked out from the monitor file and the pressure held; the same way gives the row before it within 0.001 Pa.

**Reading by the rule of amendment 2**

- **A common flow: no, from neither start.** In the last whole exchange (4) none of the six limits is met in either start. The nearest was exchange 3 of `back` (hub 0.55 Pa, jet 0.56 Pa, limit 0.326 Pa); the next step left it again.
- **"They swing": not shown for both, so not said.** The rule asks for two turns of the sign from the third exchange on. `free` has two, at exchanges 3 and 5, if the turn between the changes of exchanges 2 and 3 counts, and one if it does not; the rule did not say which. `back` has one, at exchange 5. The rule was written for seven exchanges and five were not enough for it.
- **"Still moving one way" does not fit either.** By the remaining row the case is **not decided**. The last values are 20.3 and 21.9 Pa with changes of -0.9 and +6.9 Pa; no direction can be given.
- **The static rise stays not known.** No number of this table is a result.

**Seen, and not a registered measure.** After the first exchange both starts move in the same range: 15.0 to 21.9 Pa, 0 to 20 % backflow, -3.3 to -14.3 Pa answered at the hub. Twice the rise crept down and then fell by 4 to 5 Pa in one exchange. The room answers evenly: about -3.5 Pa at the hub without backflow and some 0.5 Pa less for each percent that flows back. The passage does not: with -5.9 Pa at the hub 7 % flowed back, one exchange later with -5.8 Pa 20 %. So the jump is in the passage, at a pressure near the hub of about -6 Pa. That looks like a swing of the exchange with a period of about three to four exchanges; one period is too little to say so.

**What it says about ADR 1579**: the 10 Pa with 33 % backflow does not last. The first exchange left it by 10.5 Pa and no later one came back to it. So "between about 10 and 21 Pa" is the span of two answers to pressures that do not go together. The exchanges from the first on lie between 15 and 22 Pa; that is the range they visited, not an error band.

**Expectation**: wrong. One common flow was expected at 55 to 45.

**Deviations**: five and four exchanges in place of seven. The residuals of the rooms stood near 1e-2 while the pressures over the jet stood still within 0.04 Pa; only the first room of `back` had not settled (5.8 Pa). No limit was registered for the rooms.

**Not run:** exchanges 6 and 7; another relaxation; the run in time.

### The run in time, proposed and not started

Fan and room exchange profile and pressure in every step of the passage. No case file can do this; the harness would have to be extended for it, without a change of the product. All costs are estimates.

- The passage on mesh B took about 1.4 job hours per 65 ms of air at a step of 0.1 ms ([ADR 1554](1554-f1431-registration-the-small-fan-in-time.md)); on mesh C (43 000 cells, by the ratio of the cells) about 7 hours per second of air. The room at 0.5 ms takes 0.7 hours per second.
- So **about 8 job hours per second of air and start**. The room alone took 10 s to come down and stood still for the 12 s after that. A first look of 3 s from both starts costs **about 50 hours** and shows whether the flow at the hub changes over in time, not a mean. 10 s from both starts cost **about 160 hours**, and a mean needs more.
- Cheaper and to be asked first: the steady exchange with a relaxation of 1/10 in place of 1/3, from both starts, 20 exchanges each, **about 22 job hours** at the pace of this run. If a common flow exists and only the relaxation misses it, that can find it; it cannot say whether the air stays there.

## Amendment 3 (2026-12-27, decision of the lead after addendum 3, before the runs concerned)

- **The run in time is not made**: too expensive for now (about 50 job hours for a first look, 160 for 10 s, as above). **The exchange with a relaxation of 1/10 is not made**: a flow held by strong damping would not show that the air stays there.
- **Row 6, `plate`, is not run.** The same exchange has just failed to settle for the free-standing fan. The static rise in the plate with the free jet stays not known: 18.72 Pa is wrong, as addendum 1 of ADR 1579 shows, and 21.37 Pa holds only against the pressure of the old room. T7 stays not known.
- Row 7, `Y40`, runs after row 5. Row 8 is unchanged.
- Passage and room in one mesh is an item of its own, F-1483, registered in ADR 1611 on its own branch.
- So A1 can no longer be met in full, and this item ends as partial at most.

## Addendum 4 (2026-12-27): row 5, the pair of F-1394 on the meshes A and B

Hosted run 52048589632, 4.6 job hours, about 15.1 of the 25 in all. "Change" is key on against key off.

| Run | Static rise without the key | With the key | Change | Total rise, torque | Backflow, with the key | Largest residual | By the rule |
|---|---|---|---|---|---|---|---|
| `A/U` | 15.80 Pa | 15.47 Pa | -0.33 Pa (0.326) | -1.3 %; -0.3 % | 0 | 4e-11 | at rest, **changed**, by the total rise |
| `A/T` | 25.61 Pa | 25.60 Pa | -0.01 Pa | 0; 0 | 0 | 1e-5 | still in the rise, residual above 1e-7; not changed |
| `B/U` | 16.92 Pa | 16.77 Pa | -0.15 Pa | -0.7 %; -0.1 % | 3.5 % | 2e-11 | at rest, **not changed** |
| `B/T`, from the jet at the hub | 16.3 Pa, swinging | 16.49 Pa, 16.16 to 16.79 | ranges overlap | | 10.9 % | 3e-3 | **swings**, not changed |
| `B/T*`, from the filled duct | 23.0 Pa, swinging | 22.97 Pa, 22.70 to 23.20 | ranges overlap | | 0 | 2e-3 | **swings**, not changed |

- **T4 stands**: with the key too the start decides on the middle mesh, 16.5 against 23.0 Pa, 6.5 Pa apart. Neither value is a result, since both runs swing.
- **T6 stands**: with `tvd_minmod` the steady run on B swings, from both starts.
- **T5 stays open**: it needs `K/U`. The step from A to B is 1.3 Pa with the key and was 1.1 Pa.
- **`A/U` changed although no air flows back.** So the sentence at the end of addendum 2, that the rise moved only where 12 % or more flows back, does not hold for the total rise. The key also acts on the seams of the passage; and the default of `component_diagonal` changed on main between the two runs, which did nothing in `C/none` but was not tested on this mesh. Which of the two moved `A/U` was not separated.
- **Expectation**: right for `A/T`, `B/T*` and, against 60 to 40, wrong for `B/T`, which keeps the jet; wrong for `A/U` (no change expected) and `B/U` (up expected).
- `B/T` and `B/T*` were cut by their clocks at 10508 and 10231 iterations, more than 4000 after the start.

## Addendum 5 (2026-12-27): row 7, the default fan

Hosted run 52080329232, 0.6 job hours, about 15.7 of the 25 in all. 3000 iterations from the old state, no air flowing back.

| Quantity | Without the key | With the key | Change |
|---|---|---|---|
| static rise | 13.616 Pa | 13.660 Pa | +0.04 Pa |
| total rise | 54.179 Pa | 54.209 Pa | +0.05 % |
| torque | 1.35698e-2 N m | 1.35759e-2 N m | +0.05 % |

**Not changed, and T8 stands.** The rise ranges over 1e-4 Pa in the last 1000 iterations, but the larger residual stays at 2.3e-5, as it did without the key; by the rule that is "still moving" and not "at rest".

## Amendment 4 (2026-12-27): row 8, written before the run

Only `K/U` is run, since it decides T5. It gets up to **4000** iterations in place of 2000 and a clock of 290 minutes. `B/U` needed 0.86 s for an iteration and was at rest well within 4000, so 2000 iterations on the finest mesh might end before the run is at rest. The most it can cost is 5 job hours, as planned, 20.7 in all. `K/T` and `K/Tj` do not fit after it and stay "not known".

## Addendum 6 (2026-12-27): row 8, the finest mesh, and the end of F-1451

Hosted run 52086329391, 4.8 job hours, about **20.6 of the 25 in all**. `K/U`, 460 323 cells, `upwind`, 2977 iterations from the old state at 5.8 s each, ended by its clock. Means over the last 1000 iterations; the old run is read over its own last 1000 from the same monitor file.

| Quantity | Without the key | With the key | Change | Range with the key |
|---|---|---|---|---|
| static rise | 22.2187 Pa | 22.2173 Pa | -0.001 Pa | 0.0034 Pa |
| total rise | 33.1652 Pa | 33.1572 Pa | -0.008 Pa, -0.02 % | 0.0034 Pa |
| torque | 3.10930e-3 N m | 3.10875e-3 N m | -0.02 % | 2.7e-7 N m |
| backflow | 2e-7 | 0 | | 0 |
| largest residual | 4.7e-6 | 3.7e-5 | | |

**Not changed.** By the rule of this record neither run is at rest: the rise meets its limit of 0.01 Pa, the residual does not meet 1e-7. It is "still moving". The word "settled" that the harness prints follows the looser rule of ADR 1427.

**A slow wave grows in the run with the key.** The larger residual fell to about 3e-6 near iteration 3700 and then rose without a break to 3.7e-5. The range of the torque over 250 iterations went from 3e-8 to 2.7e-7 N m, by a factor of 1.4 at first and of 1.1 at the end. In the run without the key residual and range were still falling at its end, at 3000 iterations; it was not carried on, so it is not known whether the key makes the wave. Whether it stops growing is not known either. At its end it is a hundredth of the limit of 0.33 Pa.

**R1**: the case files differ in the key, the two tolerances and `component_diagonal`, as in addendum 1. **R2**: mass balance 8e-13.

### The three meshes of the second family, `upwind`

| Mesh | Cells | Static rise, off and on | Total rise, off and on | Torque, off and on |
|---|---|---|---|---|
| A | 41 108 | 15.80, 15.47 Pa | 30.5, 30.07 Pa | 2.92e-3, 2.915e-3 N m |
| B | 138 168 | 16.92, 16.77 Pa | 30.3, 30.12 Pa | 3.05e-3, 3.050e-3 N m |
| K | 460 323 | 22.22, 22.22 Pa | 33.17, 33.16 Pa | 3.109e-3, 3.109e-3 N m |

**T5 stands.** The step from B to K is 5.45 Pa with the key and was 5.30 Pa; below 2.66 Pa it would have been turned round. So the jump is no product of the missing flux. The pressure rise does not converge on these meshes with the key either.

**Expectation**: right.

### What this says about the default, and what not

- Without backflow, on the finest mesh, the setting of the key does not move the result: 0.001 Pa in the static and 0.02 % in the total rise and the torque.
- It does **not** show that the default is safe. The error of 2.65 Pa in addendum 1 of ADR 1579 came in a passage with 11.7 % backflow and the 0.85 Pa of the wall jet in one with 13.9 %. `K/U` has none, so it cannot test that.
- Nor does it show that the key is free of side effects: see the wave above.
- Whether the default should change stays the maintainer's question. Nothing is prepared.

### The conclusions

| | Conclusion | With the key |
|---|---|---|
| T1 | the place of the outlet matters | stands: 2.23 Pa |
| T2 | the wall jet costs 3.5 Pa | **taken back, not known** |
| T3 | the free-standing fan gives 21 Pa, up to 4 Pa lower | **taken back** by addendum 2 of ADR 1579; no common flow found, not known |
| T4 | the start decides on the middle mesh | stands: 6.5 Pa |
| T5 | the rise jumps from B to K | stands: 5.45 Pa |
| T6 | `tvd_minmod` swings on B | stands |
| T7 | a free room gives 3.1 Pa more | **not known**: `plate` was not run |
| T8 | the numbers of the default fan can be used | stands for the advised mesh |

### Checks

| Check | Result |
|---|---|
| A1 rows 1 to 7 complete | **not met**: `plate` was not run (amendment 3) and the wall jet has no steady number. The rest stands in one table on `docs/fan-flow.md`; what was not repeated is named there |
| A2 one answer for each of T1 to T8 | met |
| A3 at rest, swings or moving | stated for every run. At rest: `C`, `far`, `mean`, `low`, `high`, the passage of `wall`, `A/U`, `B/U`. Moving: `M`, `A/T`, `Y40`, `K/U`. Swinging: `B/T` from both starts |
| A4 two starts | `C` agrees; `B/T` has two flows |
| R0, R2 | met |
| R1 | one line more than registered, `component_diagonal`, from a changed default on main |
| D1 | with the checks of the pull request |

**Deviations.** `plate` and `K/T`, `K/Tj` not run; four to five exchanges of amendment 2 in place of seven; `K/U` ended by its clock at 2977 of 4000 iterations; the fourth line in R1, whose effect was tested for `C` only.

**Not run:** `plate`; `K/T`, `K/Tj`; the short duct on 342 000 cells; the stall points; every passage with one outlet pressure; `h_slit`; the other meshes, flows and the designs of the default fan; a run in time; a second start of `K/U`; FAN-01, which belongs to F-880.

**Decision by the rule: partial.** No existing test, no solver code and no default is changed. **No validation.** Clean room: open sources only.

Actual size: partial; 0; 20.6; 0; 420000

### For the lead: roadmap entries

Status: partial

> ADR 1590, 2026-12-27, partial: the fan numbers repeated with `solver.simplec_boundary_compensation = true` hold their static rise within 0.33 Pa: short duct on five meshes (15.5 to 25.6 Pa), outlet 80 mm behind, default fan (54.2 Pa total). Taken back: the wall jet (15.3 Pa) and "3.5 Pa lower". The jump from 16.8 to 22.2 Pa between the meshes and the choice by the start stay. No validation, no default changed.

Gap: The free-standing fan and its room reach no common flow in five exchanges (15 to 22 Pa is the range visited, not an error band), and the fan in a plate was not run, so neither has a static rise to quote. Not repeated: `tvd_minmod` on the finest mesh, stall points, one outlet pressure, `h_slit`, the default fan off its advised mesh.

Follow-up: none of its own; passage and room in one mesh is F-1483, which is not in the roadmap yet.
