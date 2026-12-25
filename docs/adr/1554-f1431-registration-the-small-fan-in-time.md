# ADR 1554: F-1431 registration: the small 120 mm fan in time

Status: **REGISTERED 2026-12-25, written before any code of F-1431 and before any of its registered runs.** Two probes of the cost were made before; what they showed is below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1431-small-fan-in-time.md` ([the brief](briefs/f1431-small-fan-in-time.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1431-small-fan-in-time`, base 55a3449fe. Scratch folder `E:/projects/cfd/w49i-work/f1431-scratch`.

Size (agent): done; 0; 0; 0; 166407

**No validation.** No measured data of this fan exist. This item changes no solver code, no default, no shipped case and no recorded number.

## The question

[ADR 1501](1501-f1394-registration-the-pressure-rise-of-the-small-fan-with-tvd-minmod.md) (F-1394): on mesh B (138168 cells) with `tvd_minmod` the steady solver holds two flows behind the blade, one that fills the duct (static rise 22.97 Pa) and a jet at the hub (16.32 Pa). Neither comes to rest; both cycle, and an iteration is not a time step. Do both stand when the flow is computed in time, and what is the mean pressure rise of each?

## How the rotor is treated

**One passage in the frame that turns with the rotor, solved in time; no sliding mesh.** Hub, casing, inlet and outlet of this case are surfaces of revolution, the inflow and the outlet condition are the same all round, and there is no stator, strut or square frame. In the turning frame nothing in the geometry or the conditions moves. The equations with Coriolis and centrifugal terms are then those of the turning blade, without approximation; a sliding mesh would compute the same flow at a higher cost and add the error of its interface.

**What this cannot show:** flow that differs from passage to passage, such as rotating stall or a jet that lies to one side of the hub, because one passage repeats seven times; anything that comes from struts, a frame or a stator; and the room behind the fan. If a flow stands here, it stands under this symmetry only.

## What the probes showed (disclosed)

Hosted runs 51780862598 and 51784903902, gate branch, both from the stored steady fields of `B/T` (jet) and `B/T*` (filled duct).

1. **With the default pressure correctors no time step tried is stable.** 5e-5, 1e-4 and 2e-4 s with 2, 3 or 6 outer iterations diverge within 0.3 to 1.2 ms, from both flows alike. `periodic_partner = "implicit"` alone and `corrector_control = "adaptive"` diverge too.
2. **With `solver.consistent_correctors.enabled = true` the run is stable.** So it is the known instability at a large cell diffusion number in thin wall cells ([ADR 0214](0214-f299-registration-piso-instability-at-large-cell-diffusion-number-across-a-thin-gap.md), [ADR 0223](0223-f301-registration-consistent-piso-correctors-moving-mesh-lag-estimate-case-key-and-benchmarks.md)), and the remedy made for it works here. A converged step is the default one.
3. At 1e-4 s, 2 and 3 outer iterations differ after 40 steps by 0.03 Pa in static rise and 0.06 % in torque. One outer iteration shows a growing residual. At 2e-4 s with 3 outer iterations and at 5e-4 s the torque makes jumps of 30 to 90 %. **So 1e-4 s with 2 outer iterations is the largest step that I trust.**
4. **After 43 ms the jet was still a jet by its static rise (16.4 Pa), after 20 ms the filled duct still a filled duct (23.1 Pa).** That is less than one flow-through time and decides nothing, but it makes "both stand" likelier.
5. **A cut and continued run was off by 1.2 Pa and took more than 1 ms to come back.** The outlet in radial equilibrium keeps the pressure of the last step (weight 0.5). A run in time that starts from a steady file begins with that of the uniform initial field instead. `save_restart` refuses a transient run with this outlet for the same reason. The start of every probe run had this kick too.

## The runs

Case text of `B/T` and `B/T*`, changed only in: `algorithm = "pimple"`, `time_scheme = "bdf2"`, `dt`, `end_time`, `n_outer = 2`, `n_correctors = 2`, `consistent_correctors.enabled = true`, `periodic_partner = "implicit"`.

**Time scales.** One turn 20 ms, blade passage 2.86 ms. The air crosses the domain (0.125 m, annulus 9.484e-3 m2, 0.01837 m3/s) in 64.5 ms, and the duct behind the blade in 28 ms. **F = 65 ms** is the flow-through time used here: 3.25 turns.

**Time step 1e-4 s**: 1.8 degrees of turn, 28.6 steps per blade passage, 650 per F. The largest Courant number is 73, in the thinnest cells at the blade tip or wall. Courant number 1 there would need 1.4e-6 s and 46000 steps per F, about 70 hours per F; that is out of reach, and motions of the wall layer that fast are not resolved. In the duct, where the two flows differ, cells of 2 to 3 mm and 5 m/s give about 0.2. The Courant number in the duct is stated as a row.

| Run | Start | Step [s] | Length |
|---|---|---|---|
| `J` | last field of `B/T`, the jet | 1e-4 | 5 F to 10 F |
| `D` | last field of `B/T*`, the filled duct | 1e-4 | 5 F to 10 F |
| `H` | the case of one flow: the end of `D` | 5e-5 | 4 F to 6 F |
| `HJ`, `HD` | the case of two flows: the ends of `J` and `D` | 5e-5 | 3 F each |

**Cuts.** A hosted job ends after 6 hours, so each run is cut. The harness writes its own file: velocity, pressure, flux, both time levels, the state of the turbulence model. To give the outlet its memory back without a change of the product, it restores the state, makes a step, restores the state again, 20 times over. The kick halves each time (a factor of 1e6 in all). The same is done at the start of `J` and `D`.

## Cost

| Part | Steps | Hours at 5.4 s (AMD EPYC 9V45) | Hours at 7.3 s (Xeon 8573C) |
|---|---|---|---|
| probes, made | | 2.7 | |
| `X1` | 100 | 0.3 | 0.3 |
| `J`, `D`, at the longest | 2 x 6500 | 19.5 | 26.4 |
| `H` at the longest, or `HJ` and `HD` | 7800 | 11.7 | 15.8 |
| **all, at most** | | | **46** |

Inside the 60 job hours. Three jobs per run of 10 F. A second slot is free only when the run of F-1394 has ended.

**The run on 460323 cells**: 3.33 times the cells, a step smaller by 1.5, so 5 times the time per F: 5 to 6.6 hours per F at least, 50 to 66 hours for one start of 10 F. **It is not made in this item**, whatever B gives; if B gives one flow, the lead gets the figure and decides.

## Definitions

Torque, static and total rise as in ADR 1427 and ADR 1501, taken every step. `S` = 32.64 Pa is the scale of the rises.

**Stands still**: at the end of a whole F, not before 5 F (`H`: 4 F), the means over the last 2 F and over the 2 F before differ by at most 0.5 % in torque and by at most 0.5 % of `S` (0.163 Pa) in static and in total rise. The run ends there. Else it ends at its longest length and **does not stand still**. `HJ` and `HD` have their 3 F and are compared by their last 2 F.

**The flow that stands**: mean radius of the flow through the plane at 90 mm, every 65 steps, by the plane cut and the bounds of ADR 1501 (at least 40 mm: fills the duct; at most 37 mm: jet at the hub; else between). A kind stands if every reading of the last 2 F gives it; else the flow **changes**, and the share of each kind is stated.

**One flow**: the same kind stands at the end of `J` and `D`, and their means over the last 2 F differ by at most 1 % in torque and 1 % of `S` (0.326 Pa) in both rises. The same kind with a larger difference is stated as that. Else **two flows**.

## Checks

`crates/rcfd-api/tests/small_fan_in_time_f1431.rs`; no existing test is edited.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | `J`, `D`: stands still or not, kind, mean and range over the last 2 F of static rise, total rise and torque | stated | acceptance | both stand still; jet 16.4 Pa, filled 23 Pa | none | solution verification |
| T2 | one flow or two | stated | acceptance | two | none | solution verification |
| T3 | one flow: the mean static rise of `H` against that of `D`; two flows: that of `HJ`, `HD` against `J`, `D` | `<= 1 %` of `S`, 0.326 Pa | twice the band inside which a run counts as standing still | 0.1 Pa | 3 | solution verification |
| T4 | two flows: the kinds of `HJ` and `HD` | stated | a large step may hold a flow that a smaller one lets go | unchanged | none | solution verification |
| T5 | Courant number in the cells with z above 42 mm: largest and median | stated | above | 1; 0.2 | none | solution verification |
| A1 | mass balance at every step | `<= 1e-3` | ADR 1427 | 1e-8 | 1e5 | solution verification |
| X1 | on B: 20 steps, cut, 40 steps, against the run without a cut | static rise `<= 0.02` Pa, torque `<= 1e-4` of itself, at each step | an eighth of the band above | 0.005 Pa | 4 | code verification |
| P1 | a coarse passage with this outlet: the file gives back every array; after a cut the largest difference of the static rise over 8 steps against that of a cut without the 20 repeats | equal bits; `<= 0.1` | the memory halves at each step | equal; 0.01 | exact; 10 | code verification |
| P2 | on made-up series: stands still just inside and outside each limit; the shortest and the longest length; kind stands or changes; one flow and two | as said | negative controls | as said | exact | code verification |

X1 is read before `J` and `D` start. If it is missed, half an F after each cut is left out of every mean, by an amendment. P1 and P2 stay in the suite; the rest is an ignored test chosen by the environment.

**Mutations** (hosted): MU1 the 20 repeats are left out, P1 must fail (committed); MU2 the rule "stands still" does not look at the static rise, P2 must fail; MU3 the older time level is not written, P1 must fail.

## Decision rule

**Done** if T1, T2, T4 and T5 are stated, T3, A1, X1, P1 and P2 are met, and `docs/fan-flow.md` has the result. "Does not stand still", "changes" and "two flows" are answers. **Partial** if a check is missed. No limit is moved, and each registered run is made once; a job that fails for a reason of the runner continues from its last file.

With two flows it is said that the case has no single pressure rise.

## What I expect

Two flows, both standing still within 8 F: 65 %. The jet fills the duct in time: 15 %. The filled duct falls into a jet: 10 %. No standstill: 10 %.

## Not covered

Validation; differences from passage to passage; the mesh K in time; another point, outlet or model of turbulence; the room; which flow a real fan has.

## Open questions

None.
