# ADR 1570: F-1438 registration: why the steady room around a free-standing fan diverges

Status: **REGISTERED 2026-12-26, written before any code of F-1438 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1438-steady-room.md` ([the brief](briefs/f1438-steady-room.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1438-steady-room`, base 02586b287. Scratch folder `E:/projects/cfd/w49i-work/f1438-scratch`.

Size (agent): done; 1; 10; 0; 120000

## The question

The steady run `body/s1` of [ADR 1548](1548-f1427-registration-the-static-rise-of-a-fan-that-stands-free-in-time.md) diverged at iteration 4531. Is that a fault of the program, which every user with an open room could meet, or of the set-up?

The room: a slice of 10 degrees with 88 260 cells, `simplec`, `upwind`, k-omega SST. A round body stands in it and blows and takes in the same flow. Its openings are `outer` (`opening`: on inflow the pressure is the outside pressure less the dynamic head), `zmin` and `zmax` (`pressure_outlet`: the same fixed pressure on inflow and outflow, inflow normal to the face).

## What the old series already say

Read again for this registration; no new run. The *swing* is the mean over 50 iterations of `|p(n+1) - 2 p(n) + p(n-1)| / 4`, for the mean pressure of the jet [Pa]:

| Run | 1000 | 3000 | 3800 | 4200 | 4600 | 5800 |
|---|---|---|---|---|---|---|
| `body/0`, from still air | 0.0009 | 0.0010 | 0.0032 | 0.016 | 0.039 | 0.091 |
| `body/s1`, goes on from it | 0.13 | 0.99 | 40 | 270 | | |

- The pressure changes direction at **every** iteration, in both runs, from the first hundreds on. So this is a movement of the iteration, not of the air.
- **It began to grow in `body/0`**, near iteration 3400 to 4200, not in `body/s1`. It then stood at 0.13 Pa for 2500 iterations and grew by about 0.5 % an iteration from about 2700 on.
- Jet and edge swing alike: the level of the whole room. The largest speed swings by 3e-5 m/s at the same time.
- The rooms with a wall in the plane of the fan (ADRs 1435 and 1465: the same `outer` and `zmax`, no `zmin`, no body) do not swing.

## Estimate by hand

Cell next to an opening, inflow speed `U`, face area `A`, volume `V`, `b` the part of its inflow that comes through the opening, `d` its diffusion over its inflow, `alpha_u` = 0.9. SIMPLEC has `rAU = V/a_P` and `rAtU = V/(a_P - sum|a_nb|)`. With upwind, `a_P = F (1+d)/alpha_u` and `sum|a_nb| = F (1-b+d)`, `F = U A / b`.

The pressure of an `opening` is `-U^2/2` with the speed of the iteration before and without relaxation: `dp = -U dU`. Two ways back to the speed:

1. The pressure of the room follows the opening (its flow is held by the fan). Then the speed gets the kick of [ADR 0102](0102-wave41b-simplec-boundary-compensation-forward-vent.md), `(rAtU - rAU) (A/V) dp` outward. The loop has the factor `G1 = b [1/((1+d)/alpha_u - 1 + b - d) - alpha_u/(1+d)]`, **with the same sign** every iteration. For `d` = 0: 0.38 at `b` = 0.1, 0.47 at 0.25, 0.37 at 0.5, 0 at 1. It is below 1 for every `b` and `d`.
2. The pressure of the room stands. Then the speed answers with `rAU (A/V) dp` inward: factor `-G2`, `G2 = b alpha_u/(1+d)`, at most 0.9, **changing its sign**.

Speed and area cancel in both. So one cell of an `opening` alone does not grow, by this estimate, unless its cell speed is well above the flux through its face over the area, or its face changes between inflow and outflow. `zmin` and `zmax` have no such loop at all: their pressure does not depend on the speed.

What the estimate leaves is a mode of the whole level: `simplec` adds its flux correction `(rAtU - rAU) snGrad(p)` on inner faces and not on faces with a fixed pressure (ADR 0102; the key `solver.simplec_boundary_compensation` adds it). I did not get its factor by hand. A second known mode with period two, that of the gradient correction on steep faces ([ADR 0084](0084-wave37a-sheared-mesh-simplec-linearisation.md)), needs faces steeper than 45 degrees; this mesh has none.

**Prediction.** (P1) An open box or a coarse room with `opening` faces alone does not grow. (P2) `outer` as a plain fixed pressure does not cure the room. (P3) `solver.simplec_boundary_compensation = true` cures it. (P4) The growth shows first at an opening, `zmin` more likely than the others, because the rooms without it are quiet. My confidence is moderate for P1 and P2 and low for P3 and P4.

## The runs

**The rule.** A run *grows* if it is stopped by the guard, by a speed above 180 m/s or by a value that is not finite, or if the watch of the pressure mode (`rcfd_api::pressure_mode::Judge`, ADR 1421; without its gate on steep faces) is met after iteration 800, or if the mean swing of its last 200 iterations is at least 10 times that of its iterations 801 to 1000. The swing is here the root mean square over all cells. Otherwise it *holds*. A room run ends at 6000 iterations, or 200 iterations after the first of these signs if the swing is above 5 Pa.

**The recorder** writes per iteration the swing, the product of ADR 1421, the cell with the largest swing of pressure and that with the largest swing of speed, each with its nearest patch, and per opening: flow in, flow out, faces that changed direction, mean pressure at the faces. For the start of the growth it takes the range of the pressure of each cell over iterations 1001 to 2000, widened by its own width and by 0.02 Pa on both sides, and records the first iteration and cell outside, the 20 first cells, and the same for the speed (0.001 m/s).

Small cases first (S), then the room (R). All rooms start from `body-s0.rcfd` of ADR 1548 with the profile of its `exit/s1`; the case comes out of the code of ADR 1548 unchanged.

| Run | What | What it can exclude |
|---|---|---|
| `S-room/2`, `S-room/5` | the room of ADR 1548 on a mesh 2 and 5 times coarser, from still air, 12 000 iterations | that the fine mesh is needed |
| `S-box` | plane box, 40 x 40 cells, a jet and an equal suction in one wall, the other three sides `opening`, laminar with nu = 1e-3 of `U L`, 6000 iterations; the same with all three as `pressure_outlet` | that openings alone are enough |
| `S-*` with the changes below | only for a small case that grows | |
| `R-A` | `body/s1` as it was, recorded | |
| `R-outer`, `R-zmin`, `R-zmax` | this one opening as plain fixed pressure (`velocity = "zero_gradient"`, `pressure = "fixed"`, 0 Pa) | this opening's condition as the cause |
| `R-comp` | `simplec_boundary_compensation = true` | the missing flux correction |
| `R-flux` | `velocity_correction = "face_flux"` | the gradient correction |
| `R-simple` | `simple`, `alpha_u` 0.7, `alpha_p` 0.3; only if neither of the two holds | that the equations have no steady solution near |

Hours: a build with its checks 0.6 (twice), small cases 0.5, seven rooms of 0.45: about 5, at most 15, at most two jobs at a time.

## What each outcome means

*Solver changes* are `R-comp`, `R-flux`, `R-simple`: they change the way to the solution, or a term of the size of the scheme's error, not the case.

| `R-outer`, `R-zmin`, `R-zmax` | Solver changes | Result |
|---|---|---|
| any | at least one holds | **program**: the iteration is unstable where the case has a quiet state. The openings that hold say where it enters. |
| at least one holds | none holds | **set-up or condition**: that condition has no quiet steady state here; for `outer`, whose pressure follows the last iteration, a relaxed pressure is tried by an amendment before it is named |
| none holds | none holds | **set-up**: no steady state near for the steady solver; the runs in time, which stayed bounded, are the way |
| `R-A` holds | | nothing is said; the old run was not repeated |

A run that holds only because it starts elsewhere would mislead; so for the deciding run the swing of its last 200 iterations must be at most a tenth of that of its iterations 1 to 200, else it is called *holds, not quiet* and does not decide.

## Checks

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| K1 the recorder finds a planted growth in made-up fields: cell, iteration, patch; a standing swing and a drift inside the range are not reported | exact | this ADR | exact | none | code verification |
| K2 `R-A` is the old run: jet pressure at iterations 1000 and 2000, and the iteration of the stop | 0.02 Pa; 4531 within 10 % | `body-s1.csv` | equal | wide for another machine | solution verification |
| L1 cell, patch and iteration of the start are recorded, for pressure and speed | present | acceptance | | | solution verification |
| L2 the three replaced openings ran to an end by the rule | 3 of 3 | acceptance | | | solution verification |
| L3 the table gives one result | one row | acceptance | program | | solution verification |
| L4 if program: a small case grows by the rule, below 10 minutes, and the repair or key that is proposed makes it hold | both | acceptance | `S-room/2` | | solution verification (run, and a suite test if below 2 minutes) |
| L5 `rcfd-api/baseline_hashes` | unchanged | rule 7 | | none | code verification (only if solver or product code changes) |

**Planned mutation.** MU1: the recorder compares with the range of the wrong cell or without the widening; caught by K1. If a repair or notice is made: one planted fault in it, named in the amendment that registers it. Both on Windows and Linux.

## Decision

- **Done**: K1, K2, L1, L2, L3 are met, and L4 if the result is program.
- **Partial** otherwise, with the miss named.

A repair is opt-in, or leaves every converged result bit for bit; it is registered by an amendment before its code. Otherwise it is only proposed.

## What I expect, and the risks

P1 to P4 above. The risks: the coarse rooms may be quiet and leave no small case; the growth may need the exact start; a threshold case (0.5 % an iteration) can hold or grow by small changes that have nothing to do with the cause, so one run that holds is weak evidence and the deciding run needs the swing to die out.

## What a user sees today

The watch of ADR 1421 sees such a swing, but says nothing on a mesh without faces above 45 degrees; the guard of ADR 0077 stops the run and advises lower relaxation or another convection scheme. Whether a notice for this case would be right is answered at the end, with the runs.

## Not covered

The flow itself, the static rise (F-1439), other turbulence models, `coupled`, runs in time. No validation. The case of the room is taken from the test of ADR 1548 by a line that lives on the `gate/` branch only.

## Open questions

None for the maintainer.

## Amendment 1 (2026-12-26, after the first eight runs, before the runs named here)

**Known when this was written** (run 51871800553, 1.9 job hours):

| Run | Verdict | What was seen |
|---|---|---|
| `R-A` | grows | the old run: jet pressure and residual equal to 13 digits at 1000, 2000 and 3001; my rule ended it at 3540 with a swing of 10 Pa |
| `R-outer` | **holds** | the swing dies from 0.076 to 1e-5 Pa |
| `R-zmin` | grows (watch met at 1670), then stands at 0.2 Pa | |
| `R-zmax` | grows as `R-A`, 370 iterations later | |
| `S-box`, `opening` | grows: 65 000 m/s after 101 iterations | |
| `S-box`, `pressure_outlet` | grows, but **without a swing**: a flow from `ymax` to `ymin` gets faster by 1 m/s in 18 iterations without end | |
| `S-room/2` | holds: a standing swing of 0.0014 Pa, with 110 to 130 of 280 faces of `outer` turning between inflow and outflow at **every** iteration | |
| `S-room/5` | could not run: the body has two layers of cells, both taken by its two planes | dropped |

P1 and P2 are wrong: the opening is where it enters. My estimate left out the turning face, and named that gap. On a face that turns from outflow to inflow the program takes the dynamic head from the speed under the *old* condition, which is the whole velocity of the cell **with its part along the face**; an iteration later the inflow is normal to the face and that part is gone. So the pressure of a face with almost no flow jumps between 0 and `-|u|^2/2`; the lower pressure draws the air out, the face turns back, and so on. In `R-A` the swing at the faces of `outer` is 0.034 to 0.039 Pa, which is the head of 0.25 m/s along the face. This is an explanation, not yet a proof.

**A second finding, of the set-up:** with plain or static pressures on two sides, inflow is given pressure without paying for its speed, and nothing limits a flow through the room. In `R-outer` the flow in through `zmin` and out through `zmax` rises from 0.0016 to 0.0082 m^3/s and does not stop. So `R-outer` is quiet but not at rest, and "make it a plain pressure" is no advice.

**New runs.** All are the registered rule and recorder. Two switches are tried first in code that lives on the `gate/` branch only:

- `normal`: the head of an inflow face is that of the normal speed alone, `(n.u)^2/2`. Where no face turns, this is what the program does now.
- `relax`: half the new head and half the last one, as `vent` and `total_pressure_inlet` have it.

| Run | What it decides |
|---|---|
| `box` with `comp`, `flux`, `simple`, `normal`, `relax`, `normal+relax`, `normal+comp`, `relax+comp`; 6000 iterations each | which change holds in the small case |
| `box+xmax`, `box+ymin`, `box+ymax` | whether one side is enough |
| `R-comp`, `R-flux` | as registered |
| `R-normal`; `R-relax` only if `R-normal` grows | whether the turning face is the cause in the room |

`normal`, `relax`, `comp`, `flux`, `simple` count as solver changes in the table of outcomes: `normal` and `relax` leave the steady state as it is wherever its faces do not turn.

**Prediction.** (P5) `R-normal` holds: high confidence that the face swing falls below 0.005 Pa, moderate that the room's does. (P6) The box needs more than `normal`, because its start from still air is violent (ADR 0022 saw plain `simplec` from rest fail between two pressure ends). (P7) `R-comp` weakens the growth and does not end the turning.

**The repair**, if `normal` or `relax` holds in the room: one key of the boundary, default as today, no new default. It gets its own amendment with its planted fault before its code.

Hours: small runs 0.2, rooms 4 x 0.5.

## Amendment 2 (2026-12-26, after the runs of amendment 1, before the runs named here)

**Known when this was written** (run 51879580535, 0.7 job hours; together 2.6):

| Run | Verdict | Swing [Pa], first 200 and last 200 iterations |
|---|---|---|
| `R-comp` | **holds**; no face of `outer` turns; the jet comes to rest at -2.53 Pa | 2.8e-4, 9e-9 |
| `R-flux` | grows, in 576 iterations | |
| `R-normal` | **grows** as `R-A`, 300 iterations later | |
| `box` with `simple` | holds | |
| `box` with `comp`, `normal`, `normal+relax`, `normal+comp`, `relax+comp` | holds, not quiet: 1.4 m/s, an unsteady flow | |
| `box` with `flux`, `relax`, and with one side as plain pressure | grows within 66 to 168 iterations | |

By the table the result is **program**: `R-comp` holds, and is quiet. P3 is right. P5 is wrong: the head along the turning face, which amendment 1 gave as the explanation, is not the cause in the room. It is enough in the box. So **the box is not yet the small case of the room**: another change cures it.

**New runs**

| Run | What it decides |
|---|---|
| `R-relax` | due by amendment 1, as `R-normal` grew: whether the half step alone is enough |
| box with 20, 40 and 80 cells a side, viscosity 1e-3 and 1e-4 of `U L` (`thin`), each as it is, with `normal` and with `comp`; 6000 iterations | a small case that behaves as the room: **grows as it is, grows with `normal`, holds with `comp`** |

If one of the six boxes does so, it is the small case of L4; the smallest one, then the more viscous one, is taken. If none does, L4 is counted as missed and the box is only called a relative. *Holds, not quiet* counts for the box if the fastest air of the last 200 iterations stays below 3 m/s (the jet has 1 m/s, the box 1.4 with `simple`): the flow of a jet in an open box moves by itself.

**The repair.** The key exists and is opt-in: `solver.simplec_boundary_compensation` (ADR 0102, F-248). No solver code is changed by this item. A test with the small case goes into the suite, the pages that speak of this room are corrected, and a notice during the run is proposed, not made.

## Amendment 3 (2026-12-26, before the run named here)

K2 asks for the iteration at which `R-A` stops, and the rule that ends a run 200 iterations after its swing passes 5 Pa cut it at 3540: the registration contradicts itself. `R-A` is made once more without that cut (`F1438_WHOLE`), 0.5 job hours. Limits unchanged. It also says whether the guard of the program stops the run before 180 m/s, and with which words.
