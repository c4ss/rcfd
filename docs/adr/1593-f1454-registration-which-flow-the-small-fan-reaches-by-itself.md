# ADR 1593: F-1454 registration: which flow the small 120 mm fan reaches by itself

Status: **REGISTERED 2026-12-26, written before any code of F-1454 and before any of its runs.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1454-small-fan-start-up.md` ([the brief](briefs/f1454-small-fan-start-up.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1454-small-fan-start-up`, base 402d6f3a0 with the branch of F-1431 merged in. Scratch folder `E:/projects/cfd/w49i-work/f1454-scratch`.

Size (agent): done; 0; 0; 0; 155114

**No validation.** No measured data of this fan exist. No default, no shipped case and no recorded number changes.

## The question

[ADR 1554](1554-f1431-registration-the-small-fan-in-time.md) (F-1431): in time, on 138168 cells, two flows stand behind the blade at the design point. The air fills the duct (run `D`, static rise 23.20 Pa, mean radius of the flow at 90 mm 45.4 mm) or runs as a jet at the hub (run `J`, 16.75 Pa, 30.8 mm). Each was started from itself. **Which one does the calculation reach when it starts from neither?**

**Steady numbers beside these.** The two fields that `J` and `D` started from came from steady `simplec` without `solver.simplec_boundary_compensation`, which is not to be trusted at an outlet with backflow ([ADR 1579](1579-f1439-registration-the-mean-over-a-long-time-behind-the-free-standing-fan.md), addendum 1). The runs in time are not touched by that: they use `pimple`, whose consistent correctors always carry that term on the faces whose flux the pressure sets ([ADR 0214](0214-f299-registration-piso-instability-at-large-cell-diffusion-number-across-a-thin-gap.md), F0). So that both flows stand rests on the runs in time, not on the steady ones.

## The runs of this registration

Case, mesh, scheme, step (1e-4 s) and settings of ADR 1554. `F` = 65 ms, 3.25 turns at full speed. `T` is the time in which the fan comes to full speed.

| Run | Start | `T` | Then at full speed |
|---|---|---|---|
| `S1` | from 5 % of speed and flow, both growing evenly in time | 1 F = 65 ms | 4 F to 6 F |
| `S6` | the same | 6 F = 390 ms | 4 F to 6 F |
| `U` | full speed and flow at once: uniform axial flow without swirl | 0 | 5 F to 8 F |

`S1` and `S6` first, side by side, then `U`. The lead gets a report then and decides on the detours to a lower and a higher flow rate. If they are made, their flow rates, times and limits come in an amendment before they run.

**How long a real fan needs.** By estimate, not by measurement: a rotor with an inertia of about 1e-4 kg m2 holds 5 J at 3000 rpm, and with 1 to 5 W of net power that takes 1 to 5 s. In steps of 1e-4 s that is 10000 to 50000 steps, 20 to 100 hours for one run. **Not affordable: `S6` is 2.6 to 13 times shorter than a real start, `S1` 15 to 77 times.** What matters for the flow is `T` against the time the air needs to pass the duct. In `S6` the air is changed about three times during the run-up, in `S1` half a time. If both end in the same flow, a still slower start probably does too; if not, the longer one counts more, and it is said that the answer hangs on the time.

**Speed and flow grow together**: the flow is at every moment the design flow times the share of the speed, as with a duct whose resistance grows with the square of the flow. A real fan's flow lags behind its speed, because the air has to be set in motion. That is not modelled. Turbulence at the inlet keeps its values of the design point.

**The turning frame speeds up**, by `sources.<n>.motion` with an `angle_expression` ([ADR 1259](1259-f1071-registration-a-rotating-frame-whose-speed-comes-from-a-motion.md)); it adds the term of the angular acceleration. The casing is a wall at rest in the laboratory (`laboratory_walls`). At the end of the run-up the fields go over to the case of ADR 1554 with its constant speed, so that the part that is judged runs in exactly the case of `J` and `D`.

**The outlet.** `radial_equilibrium_outlet` takes the absolute swirl from the constant `radial_frame_rate`. With a frame that speeds up, that is wrong at every speed but one, and nothing refuses it. For this item the library gets one function, `Simulation::set_radial_frame_rate`, which the test calls before every step with the speed of the velocities that the outlet reads. No key, no default and no other caller. The gap itself goes to the lead as a proposal.

**Cuts.** As in ADR 1554. Inside the run-up the frame also needs its last two speeds. The harness makes two steps at the two times before the cut and takes them back.

## Cost

At 6.5 to 7.3 s per step:

| Run | Steps | Hours, at most |
|---|---|---|
| `S1` | 3250 to 4550 | 9.2 |
| `S6` | 6500 to 7800 | 15.8 |
| `U` | 3250 to 5200 | 10.5 |
| checks | | 0.5 |
| **all** | 13000 to 17550 | **36**, at the shortest 24 to 27 |

Inside the 40 job hours. The detours need what is left: 4 to 16 hours.

## Definitions

Torque, rises, the kinds of flow by the mean radius at 90 mm, "stands still", "stands" and "changes" as in ADR 1554. `F` is counted from the end of the run-up. The first possible end is 4 F after it (`U`: 5 F), because the rule compares two stretches of 2 F.

**The flow of `D`** (or of `J`): the run ends with the same kind standing, and its means over the last 2 F differ from those of `D` (or `J`) by at most 1 % in torque and 1 % of 32.64 Pa in both rises, the rule "one flow" of ADR 1554. The same kind with other means is stated as that.

## Checks

`crates/rcfd-api/tests/small_fan_start_up_f1454.rs`; no existing test is edited.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V1 | `S1`, `S6`: kind that stands, still or not, mean and range over the last 2 F, the flow of `D`, of `J` or another; the radius over the run-up | stated | acceptance | the filled duct | none | solution verification |
| V2 | whether `S1` and `S6` end in one flow | stated | the lead's point 2 | yes | none | solution verification |
| V3 | `U`, as V1 | stated | acceptance | the filled duct | none | solution verification |
| A1 | mass balance at every step | `<= 1e-3` | ADR 1554 | 1e-11 | 1e8 | solution verification |
| O1 | an empty annulus with an axial flow without swirl, its frame speeding up from 0 to 1 rad/s: largest outlet pressure over `(Omega R)^2`, with the function | `<= 1e-3` | the absolute swirl is zero, so the outlet in radial equilibrium is flat; ADR 1259 kept fluid at rest within 5e-5 of `Omega R` | 1e-4 | 10 | code verification |
| O2 | the same with the constant rate of full speed | `>= 0.05` at half speed | negative control: `(1 - 1/2)^2 / 2 = 0.125` between axis and rim, less for the annulus | 0.09 | 2 | code verification |
| O3 | the function with the rate that the case has: every bit of the run | equal | the function writes the same number | equal | exact | unchanged default output |
| P1 | the coarse passage in its run-up: 10 steps, cut, 8 steps, against the run without a cut; the largest difference of the static rise, over that of a cut without the two steps that restore the speeds | `<= 0.1` | the frame's rate is then that of the run without a cut | 0.01 | 10 | code verification |
| P2 | on made-up numbers: the flow of `D`, of `J`, neither, just inside and outside; the angle gives the speed asked for at the start, half way and at the end | as said; 1e-9 | closed form | exact | exact | code verification |

O1 to O3, P1 and P2 stay in the suite. The flow runs are an ignored test chosen by the environment.

**Mutations** (hosted): MU1 the function does nothing, O1 must fail (committed); MU2 the two steps that restore the speeds are left out, P1 must fail.

## Decision rule

**Done** if V1 to V3 are stated, A1, O1 to O3, P1 and P2 are met, the detours are made or the lead leaves them out in writing, and `docs/fan-flow.md` names the flow that the calculation reaches by itself, or says that it hangs on the start. If the detours are left open: **partial**. No limit is moved; each registered run is made once; a job that fails for a reason of the runner goes on from its last file. A run that diverges in the run-up is stated; a changed set-up comes by amendment.

## What I expect

All three end in the filled duct: 55 %. All in the jet: 20 %. The starts differ: 25 %.

## Not covered

Validation; a real start with its lag of the flow; differences from passage to passage; other meshes, points, outlets and models; the case of a room behind the fan.

## Open questions

None.

## Amendment 1 (2026-12-27): one detour, from the jet to a higher flow rate and back

Written before the code and before the run of the detour. The lead decided for one detour from `J` instead of the two of `J` and the two of `D`, with what is left of the 40 job hours after `U`. Known when this was written: `S1` and `S6` had ended, both with the duct filled; the first part of `U` (4.2 `F`) filled the duct too; `U` was still running. Nothing above is changed.

**The question.** Every start so far leads to the filled duct. Does the jet at the hub survive a disturbance, or does it go over too?

**Run `JH`.** Case, mesh and step of ADR 1554 at full speed, from the last state of `J` (t = 0.325 s).

| Part | Length | Flow rate |
|---|---|---|
| up | 0.2 F = 13 ms | evenly from 100 % to 120 % of the design flow |
| hold | 0.8 F = 52 ms | 120 % |
| down | 0.2 F = 13 ms | evenly back to 100 % |
| after the return | 2 F to 3 F | 100 % |

120 % is a disturbance that a user makes when going from one point of a fan curve to the next. That it is a higher and not a lower flow rate is the lead's choice on my proposal, which was a guess. In the 1.2 F of the detour the air of the duct is changed about 1.4 times. Speed and the turbulence at the inlet stay as they are.

**The end.** The run ends 3 F after the return. It ends earlier, cleanly and with its state, rows and fields kept, when its time is up; the time is what is left of the 40 job hours less 15 minutes for building and saving, at most 310 minutes. **It is one job and is not carried on.** If less than 5 job hours are left after `U`, it is not made, and that is said.

**What counts** (V4, stated; no limit to meet). `R1` is the mean radius of the flow at 90 mm over the last 1 F, `R0` the one over the 1 F before it, from readings every 0.1 F; the kinds are those of ADR 1554.

| Verdict | Rule |
|---|---|
| not decided at the end of the hours | less than 2 F after the return |
| jet kept | all readings of the last 1 F are "jet at the hub", and `R1` and `R0` differ by at most 2 mm |
| duct filled | the same with "fills the duct" |
| not decided | anything else |

"Jet kept" says that it outlived this detour and 2 to 3 F after it, not that it stands for ever. No static rise is confirmed by a run this short; it is stated with its range.

**Checks.** P3, in the suite: the flow rate at the start, half way up, in the hold, half way down and after, against the closed form, `<= 1e-9`; the inflow of the coarse passage at each step of a shortened detour against it, `<= 1e-9`; the four verdicts on made-up readings, just inside and outside. Kind: code verification. A1 as before. Mutation MU3: the detour stays at the design flow, P3 must fail.

**Cost.** 2080 to 2730 steps, 3.9 to 5.2 hours at 6.8 s per step. A slow runner (8.6 s) reaches 2160 steps in 310 minutes, just past the 2 F.

**What I expect.** Jet kept: 60 %. Duct filled: 25 %. Not decided: 15 %.

**Outcome.** The item ends as **partial** whatever `JH` gives. The other three detours (`J` to a lower flow rate, `D` to a lower and to a higher one) stay in the acceptance and go to a follow-up.

## Addendum 1 (2026-12-27): results

**Every start tried so far leads to the filled duct.** `S1`, `S6` and `U` all end with the air filling the duct; none ends in the jet at the hub. **None of them stands still**: all three ran into their longest registered time. So the kind of flow is known, and no settled pressure rise is. The jet, taken to 120 % of the flow and back, ended in the filled duct as well, but by the rule of amendment 1 that run is **not decided**.

Case and mesh as registered, 138168 cells, one passage. Over the last 2 F:

| Run | Speed-up | At full speed | Radius at 90 mm [mm] | Torque [N m] | Static rise, mean and range [Pa] | Total rise [Pa] | By the 1 % rule |
|---|---|---|---|---|---|---|---|
| `S1` | 65 ms | 6 F | 44.67 (44.43 to 44.85) | 3.113e-3 | 23.36 (22.67 to 23.78) | 32.22 | the flow of `D` |
| `S6` | 390 ms | 6 F | 45.31 (44.95 to 45.72) | 3.123e-3 | 23.01 (21.26 to 23.98) | 32.06 | the flow of `D` |
| `U` | none | 8 F | 45.34 (45.09 to 45.70) | 3.088e-3 | 22.81 (20.71 to 24.15) | 31.76 | **neither `D` nor `J`** |
| `D`, ADR 1554 | | 5 F | 45.4 | 3.129e-3 | 23.20 (23.19 to 23.20) | 32.17 | |
| `J`, ADR 1554 | | 5 F | 30.8 | 3.146e-3 | 16.75 (16.34 to 17.13) | 31.20 | |

The means are of runs that still move and are **not a pressure rise of the fan**.

- `U` misses the rule narrowly: torque 1.3 %, static and total rise 1.2 % below `D`. It is the kind of flow of `D` at another mean.
- `D`, started from a steady field, was steady within 0.01 Pa. The three starts here begin to swing by up to 3.4 Pa after 3 to 5 F. Whether they come to rest later was not computed.
- During both run-ups the radius stays between 43 and 47 mm: the duct is full from the start, and the jet never shows.

**The detour `JH`**, from the last state of `J`, 3.00 F after the return, ended at its length:

| Stretch | Radius at 90 mm [mm] | Static rise [Pa] | Backflow at the outlet |
|---|---|---|---|
| at 120 % of the flow | 32.9 to 34.9 | 6.1 to 10.3 | 0.03 to 0.06 |
| after the return, 1st F | 33.6 to 35.0 | about 20 | falls from 0.10 to 0.04 |
| 2nd F (`R0` = 37.4) | 35.2 to 40.9 | 20.3 to 23.2 | falls to 0 |
| 3rd F (`R1` = 43.4) | 41.6 to 44.6 | 23.17 to 23.43 | 0 |

All ten readings of the last F are "fills the duct", but `R1` and `R0` differ by 6.1 mm and the rule allows 2 mm. **Verdict: not decided.** What is observed: the jet outlived the detour itself, then left the hub at the design flow over about 2 F, and had not come back when the run ended. The radius was still growing, by 0.2 mm per 0.1 F.

| Id | Limit | Result | Verdict |
|---|---|---|---|
| V1 | stated | above; neither run stands still | stated |
| V2 | stated | the same kind; the means of `S1` and `S6` differ by 0.35 Pa in the static rise, just over the 0.33 Pa of the 1 % rule, by 0.3 % in torque and 0.16 Pa in the total rise | the same kind of flow; not one flow by the rule |
| V3 | stated | above; neither `D` nor `J` | stated |
| V4 | stated | above | not decided |
| A1 | `<= 1e-3` | `S1` 3.4e-12, `S6` 1.1e-11, `U` 7.9e-12, `JH` 5.9e-13 | met |
| O1 | `<= 1e-3` | 4.3e-5 | met |
| O2 | `>= 0.05` | 0.099 | met |
| O3 | equal | equal | met |
| P1 | `<= 0.1` | 0.032 (0.026 Pa against 0.79 Pa) | met |
| P2, P3 | as said | pass | met |
| MU1, MU2, MU3 | the test must fail | caught | caught |

**To be disclosed.**

- `S1` had a burst in its run-up: the largest Courant number rose from 12 to 1727 at step 36 (3.6 ms) and was back at 16 by step 61. The static rise moved by less than 1 Pa. **The cause was not found.** `S6` has nothing like it; its largest is 71, as in `D`.
- `U` begins with an impact: static rise from -57 to 255 Pa and a Courant number of up to 307 within the first F.
- O1 leaves out the first 12 of its 50 steps. The outlet starts from a pressure made with the rate that the case has, which halves at every step. The registration did not say so.
- The first check run stopped because the annulus of O1 to O3 had no axis. That was mended before any flow run.
- The times of a real start (1 to 5 s) are an **estimate**, not a source and not a measurement. By it `S6` is 2.6 to 13 times shorter than a real start.

**Cost**: 38.3 of the 40 job hours: `S1` 9.6 (0.4 above its estimate, a slow runner), `S6` 13.6, `U` 9.7, `JH` 5.2, checks 0.3. Hosted runs: 51949906692 (`S1`), 51949906547 (`S6`), 52024513451 (`U`), 52086003702 (`JH`); checks 51947551277, 51948467192, 52058358317.

**What I expected**: the filled duct for all three starts, 55 %: so it came. For the detour "jet kept", 60 %: wrong.

**Outcome: partial.** Three of the four detours of the acceptance were not run, and the one that was is not decided.

**Not proven.**

- Which flow a real fan has, or reaches when it is switched on. No measurement of this fan exists.
- That the flow of the three starts settles, and at which pressure rise.
- That the jet always gives way. `J` stood for 5 F undisturbed; one disturbance of one size was tried. A detour to a lower flow rate, and whether the filled duct survives one, are open.
- A start of real length, or one in which the flow lags behind the speed. Anything that differs from passage to passage. Any other mesh, scheme, outlet or point.

Size (agent), actual: partial; 1; 0; 1; 420000

The last value is an estimate; the agent has no counter.

### Open questions

None.

### For the lead: roadmap entries

`docs/roadmap/proposals/1593-F-1454.json`: F-1454 partial, and two follow-ups. The maintainer decided on 2026-12-27 that the mesh builders go. **Neither follow-up needs a new or extended fan mesh:**

- The three other detours: the question holds on any mesh. The recorded states of `J` and `D` belong to the mesh of ADR 1554, so that mesh has to be saved to a file and read back. If it is not kept, the item starts anew on an imported mesh and loses the comparison with ADR 1554.
- The outlet in radial equilibrium of a frame that speeds up: has nothing to do with how the mesh was made.

A note, no item: the tests of this item, the coarse passage and the annulus of O1 to O3, build their meshes with generators. Whoever removes the generators has to give them mesh files.

## Addendum: the test of the coarse passage and the runaway stop (2026-12-28)

P1 and P3 of `small_fan_start_up_f1454.rs` were recorded before `turbulence.stop_on_runaway` became true by default (F-1340, merged a few hours before this item). Omega does run away in these short runs on a coarse mesh: 4.1e14 at step 5 in P1 and 5.6e10 at step 7 in P3, against 2e7 explained by the start, the boundaries and the speed. With the new default both ended as diverged on main (run 52205887605). The case of the test now sets `stop_on_runaway = false`, as in the runs that were recorded; no limit changed, and all five tests passed (run 52206883222).

So P1 and P3 check the procedure: that a cut in the run-up does not show, and that the detour gives its verdict. **They say nothing about the flow of the fan.**
