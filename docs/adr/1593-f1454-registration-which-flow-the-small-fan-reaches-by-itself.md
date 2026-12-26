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
