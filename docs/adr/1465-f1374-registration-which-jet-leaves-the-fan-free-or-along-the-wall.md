# ADR 1465: F-1374 registration: which jet leaves the fan, free or along the wall

Status: **REGISTERED 2026-12-24, written before any code of F-1374 and before any of its runs.** What was probed is disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1374-fan-room-which-jet.md` ([the brief](briefs/f1374-fan-room-which-jet.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1374-fan-room-which-jet`, base 662365722 (B). Scratch folder `E:/projects/cfd/w49i-work/f1374-scratch`.

Size (agent): done; 0; 30; 0; 200000

**No validation.** No measured data of this fan exist. This item changes no solver code, no default, no shipped case and no recorded number.

## The question

[ADR 1435](1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md) brought the exchange between the small 120 mm fan and a room to rest: static rise into the room 18.72 Pa. That holds for a **free jet**. At the same profile and on the same mesh the steady room has a second flow, a **wall jet** that turns out along the plate in which the fan sits. Which static rise should a designer use for a fan that blows into free air, and by how much can it be off because of the two flows?

## What is published

Read as pages for this registration; open unless said.

- Douglas and Lesshafft, "Confinement effects in laminar swirling jets", J. Fluid Mech. 945 (2022) A27, open access (the first two thirds were read). Laminar jets from a rotating pipe. The wall jet is tied to a wall next to the exit through the Coanda effect and, in their words, "cannot appear in a completely unconfined situation". It exists beside the central jet in a range where "the dominant influence is selected by the particular initial conditions". With the pipe's exit moved forward from the wall the wall jet "ceases to exist entirely", at about 1.5 pipe diameters for Re = 100.
- Douglas, Emerson and Lieuwen, "Dynamics and bifurcations of laminar annular swirling and non-swirling jets", J. Fluid Mech. 943 (2022) A35, doi 10.1017/jfm.2022.453, open access (the first part was read). It reports earlier work in which a wall jet of an annular nozzle stayed when the swirl was lowered again, and says that similar pairs of flows are known from turbulent swirling jets.
- Vanierschot and Van den Bulck, "Hysteresis in flow patterns in annular swirling jets", Exp. Therm. Fluid Sci. 31(6) (2007), doi 10.1016/j.expthermflusci.2006.06.001: only the abstract was read. Measured: four kinds of jet by swirl number, with hysteresis between rising and falling swirl.

So the two flows are a known property of such jets and no fault of the program. And the wall around the exit should decide.

## What was probed

On two threads of the local machine, no result was read from it: `pimple` with k-omega SST runs on the room, 1.0 s per step of 0.5 ms with three outer iterations; it starts from a steady file with its turbulence; an expression may depend on `t`; a room with a body cut out of it, which stands free, loads from a mesh file with its periodic pair and holds the first 40 steps. The first 60 steps from rest were printed to see that they hold; they are the start-up. A transient run writes no restart file with these boundary conditions, so each run must fit in one job.

## The method

**The room** is that of ADR 1435: slice of 10 degrees, 2 x 160 x 200 cells, radius 0.3 m, length 0.5 m, the profile of its last room (`profile` in `last.json`, that of `exit/6`), `upwind`, k-omega SST, `k` and `omega` of the profile.

**In time**: `pimple`, `bdf2`, steps of 0.5 ms, three outer iterations, two correctors. From rest the profile is on from the first step.

**Which flow**: `w`, the largest axial speed at 0.1 m behind the fan. Free jet if `w > 1 m/s`, wall jet if `w < 0.5 m/s`, else *between*. The jet's pressures are those of ADR 1435 (mean over the jet, ring at its edge).

**The end of a run**: checked every 0.5 s from 2 s on. *Still*: in the last 1 s mean pressure of the jet and pressure at its edge range over at most 0.05 Pa each. *Repeats*: their means over the last 1 s and the 1 s before differ by at most 0.05 Pa and their ranges by at most a quarter, and the flow is the same in both. At most 5 s. The means of the last 1 s are given.

| Run | Start | Changed against `rest` |
|---|---|---|
| `rest` | still air | nothing |
| `free` | the steady free jet of ADR 1435 (`room/7`) | for the first 0.2 s the radial speed of the profile is raised by its axial speed, so the jet leaves at 45 degrees outwards or more; then the profile as it is |
| `wall` | the steady wall jet of ADR 1435 (`room/rest`) | nothing |
| `rest/dt` | still air | steps of 0.25 ms, at most 3 s |
| `rest/swirl+`, `rest/swirl-` | still air | swirl times 1.1, 0.9 |
| `rest/turb` | still air | `k` times 4, `omega` times 2 |
| `rest/large` | still air | radius 0.45 m, length 0.75 m, 2 x 183 x 300 cells |
| `rest/plate` | still air | the plate is a wall with a wall law (so far it held the `k` and `omega` of the profile) |
| `rest/scheme` | still air | `linear_upwind` |
| `rest/body` | still air | **the fan stands free**: a round body of 60 mm radius and 25 mm depth (the frame's half width and depth), 0.2 m of room behind its intake, the intake draws the same volume flow evenly over the ring of the passage; no plate |
| `rest/disc` | still air | the same with a body of 100 mm radius: a small plate |

Twelve runs, each made once.

**The wall jet's exchange.** The rules of ADR 1435 to the letter: relaxation 1/3, ends of runs, E1 to E5, at most eight rounds, the next room decides about rest. It starts from the pressure that `exit/6` holds, `room/rest` as its first answer (already made), the fields of `exit/6` and `room/rest`. A room that becomes a free jet (`w > 1`) ends it, with that as the result: at most 8 passages and 8 rooms.

**The free fan's rise.** `exit/body`: the passage from `exit/6` with one relaxed round towards the mean pressure that `rest/body` gives, as `exit/fine` in ADR 1435. One run.

**Cost**: a run of 5 s is 10000 steps, 2 to 3 hours hosted on four threads; `rest/dt` 12000 steps, `rest/large`, `rest/body` and `rest/disc` up to 5 hours. No run needs more than one job of 5.6 hours, less than the 12 hours at which the lead wants to be asked. The exchange 6 to 7 hours in two jobs, which go on from the restart files. Together about 40 machine hours, two jobs at a time: 20 hours by the clock. A run that its job cuts is judged as it stands and said to be cut.

## Checks

`crates/rcfd-api/tests/fan_room_jets_f1374.rs`; no existing file is edited.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| J1 `rest`, `free`, `wall`: which flow each ends in, and its pressures | each ends still or repeating within 5 s; flow stated | acceptance | free or between; free; wall | none | solution verification |
| J2 `rest/dt` ends in the flow of `rest`, mean pressure of the jet | same flow; within 0.326 Pa | 1 % of the scale, as in ADR 1435 | 0.05 Pa | 6 | solution verification |
| J3 `rest/swirl+`, `rest/swirl-`: flow | stated | acceptance | as `rest` | none | solution verification |
| J4 `rest/turb`, `rest/large`, `rest/plate`, `rest/scheme`: flow | stated | the lead's (b) | as `rest` | none | solution verification |
| J5 `rest/body`, `rest/disc`: flow | stated | the lead's (b) | free; free | none | solution verification |
| J6 mass balance of every run | `<= 1e-3` of the fan's flow | ADR 1381, A2 | 1e-6 | 1e3 | solution verification |
| J7 the wall jet's exchange: E1 to E4 of ADR 1435 | as there | acceptance | 6 rounds | 2 rounds | solution verification |
| J8 static rise with the wall jet, of the free fan, against 18.72 Pa | stated | acceptance | 15 Pa; 18.7 Pa | none | solution verification |
| K1 which flow, and the end of a run, on made-up series: still, repeating, drifting, a change of flow, too short | as said | negative controls of J1 | as said | exact | code verification |
| K2 the body: radii and depth, area of exit and intake; after a step the flow out of the exit and into the intake | 1e-9; the fan's flow to 1e-9 | exact by construction | 1e-14 | 1e5 | code verification |
| K3 the disturbance raises the radial speed by the axial one until 0.2 s and not after, and leaves flow and swirl; swirl times 1.1 leaves the axial speed | 1e-9 | exact by construction | 1e-14 | 1e5 | code verification |
| K4 every case is accepted; a steady state goes over into a run in time with its velocities | equal | exact by construction | equal | exact | code verification |

**Mutations** (on a copy): MU1 the free jet's bound is 0, K1 must fail (committed); MU2 the intake draws nothing, K2 must fail; MU3 the disturbance does not end, K3 must fail; MU4 "repeats" does not look at the flow, K1 must fail.

## The answer for the designer

- A flow counts as **reached** by a fan if an unsteady run ends in it.
- For a fan that **stands free** the static rise to use is that of the flow in which `rest/body` ends: the free jet's, corrected by `exit/body`, or the wall jet's.
- For a fan **in a plate** it is that of the flow in which `rest` ends; if `free` or `wall` ends in the other one, both numbers are given and the difference is what the choice can be off.
- If the two flows never both occur, the uncertainty by the flow is none, and that of ADR 1435 stays: 0.2 Pa for the last round and 0.2 Pa for the mesh of the room.
- What the varied runs change of the flow is listed; one that ends in another flow than `rest` is named as a condition on the answer.

## Decision

**Done** if J1, J2, J6, J7 and K1 to K4 are met, the rest is stated and the page on fan flow carries the answer. If the wall jet's exchange ends because the room becomes a free jet, J7 is met by that statement. **Partial** if one of `rest`, `free`, `wall`, `rest/body` neither stands still nor repeats, or a limit is missed. Nothing is tuned.

## What I expect, and the risks

`rest/body` ends in the free jet, as the literature says of an exit without a wall. In the plate both flows last: `free` returns to the free jet, `wall` stays, and `rest` I cannot tell; ADR 1435 found steady runs from rest in either. Static rise with the wall jet between 10 and 17 Pa.

1. **5 s may be too short** for the slow air far from the jet. Then a run ends as not still.
2. **A slice cannot show** a jet that turns to one side, precession of the core, spiral waves, or a wall jet on a part of the circumference. A swirling jet can do all of them; this item says so and does not compute them.
3. **`upwind`** damps, and an eddy viscosity does too; `rest/scheme` and `rest/turb` show a part of that.
4. **The strength of the disturbance** is chosen, not measured on a fan. That `free` returns says nothing about stronger ones.

## Not covered

Everything named in ADR 1435 as not covered; three dimensions; a square frame, struts and grille; walls in front of the fan or beside it; the exchange with the passage during a run in time; mesh convergence of the runs in time.

## Open questions

None.

## Amendment 1 (2026-12-24): one more run, written while the registered runs were being made

Known when this was written: `rest` ends in the free jet, `free` with its disturbance in the wall jet, `wall` in the wall jet, `rest/body` in the free jet, and the wall jet's exchange is at rest. `rest/disc` and the varied runs were not known. No limit is changed.

In the plate the same disturbance that `free` got turns the free jet into a wall jet. `rest/body` got none, so it does not say whether a fan that stands free can be turned over in the same way. The designer's answer needs that.

| Run | Start | Changed against `rest/body` |
|---|---|---|
| `rest/body/disturbed` | still air | from 1.0 to 1.2 s the disturbance of `free`: the radial speed of the profile raised by its axial speed |

The end is judged from 3.5 s on by the same rule, 6 s at most. Made once.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| J9 `rest/body/disturbed`: which flow it ends in | ends still or repeating within 6 s; flow stated | the lead's (b), J1 | free jet | none | solution verification |

If it ends in the wall jet, or in a flow between, the wall jet's static rise counts for the free-standing fan too, by the rule "reached". If it neither stands still nor repeats, the item is partial.

## Addendum 1 (2026-12-25): results of all registered runs and of amendment 1

**A fan that stands free makes the free jet, also after a disturbance that turns the jet over in a plate. A fan in a large plate can hold either jet: from still air it makes the free jet, and one disturbance of 0.2 s turns it into a wall jet that stays. Static rise into the room 18.7 Pa with the free jet and 15.3 Pa with the wall jet, 3.5 Pa less. J2 is missed: with half the time step the flow is the same, but the pressure behind the fan is 2.3 Pa higher. So the item is partial.**

Hosted runs 51502927818 (all but one) and 51706685996 (`rest/body/disturbed`), `ubuntu-24.04`, four threads.

### Which flow each run ends in

Means over the last second. Forward speed is `w`, the largest axial speed at 0.1 m behind the fan.

| Run | End | Flow | Pressure of the jet | At its edge | Forward speed |
|---|---|---|---|---|---|
| `rest` | 4.5 s, repeats | free jet | -2.37 Pa | -0.48 Pa | 2.90 m/s |
| `free`, disturbed until 0.2 s | 3.0 s, repeats | **wall jet** | -0.87 Pa | -6.67 Pa | 0.00 m/s |
| `wall` | 2.5 s, repeats | wall jet | -0.88 Pa | -6.67 Pa | 0.00 m/s |
| `rest/dt` | 3.0 s, neither | free jet | **-0.07 Pa** | -0.59 Pa | 2.81 m/s |
| `rest/swirl+` | 5.0 s, neither | free jet | -1.91 Pa | -0.58 Pa | 2.86 m/s |
| `rest/swirl-` | 5.0 s, neither | free jet | -1.80 Pa | -0.46 Pa | 2.93 m/s |
| `rest/turb` | 4.5 s, repeats | free jet | -2.21 Pa | -0.49 Pa | 2.92 m/s |
| `rest/large` | 4.3 s, cut by its job | free jet | -2.42 Pa | -0.37 Pa | 2.86 m/s |
| `rest/plate` | 5.0 s, neither | free jet | -2.00 Pa | -0.50 Pa | 2.91 m/s |
| `rest/scheme` | 5.0 s, neither, irregular | free jet | +0.54 Pa | -0.22 Pa | 2.91 m/s |
| `rest/body` | 5.0 s, repeats | free jet | -2.28 Pa | -0.55 Pa | 2.88 m/s |
| `rest/disc` | 5.0 s, neither | free jet | -2.54 Pa | -0.48 Pa | 2.87 m/s |
| `rest/body/disturbed`, 1.0 to 1.2 s | 6.0 s, repeats | **free jet** | -2.28 Pa | -0.55 Pa | 2.88 m/s |

The steady flows of ADR 1435 for comparison: free jet -2.53 and -1.39 Pa, wall jet -0.89 and -6.80 Pa. In time the free jet pulsates: 0.1 m behind the fan between about 2.0 and 3.6 m/s, with nearly steady pressures at the fan.

### The wall jet's exchange

| Round | rise into the room | change | the room's answer to it differs by |
|---|---|---|---|
| 1 | 17.22 Pa | | 2.07 Pa |
| 2 | 16.47 Pa | -0.75 Pa | 1.42 Pa |
| 3 | 16.03 Pa | -0.44 Pa | 0.96 Pa |
| 4 | 15.66 Pa | -0.37 Pa | 0.65 Pa |
| 5 | 15.41 Pa | -0.25 Pa | 0.43 Pa |
| 6 | **15.26 Pa** | -0.15 Pa | 0.28 Pa |

Torque 2.908e-3 N m (free jet 2.909e-3), backflow 13.9 %. All changes have one sign and shrink by about 0.6 a round. If that goes on, the rise falls by about another 0.25 Pa, to 15.0 Pa. That is an extrapolation, not a run.

### Checks

| Limit | Measured | Met |
|---|---|---|
| J1 `rest`, `free`, `wall` still or repeating within 5 s | all three repeat, after 4.5, 3.0 and 2.5 s; free jet, wall jet, wall jet | yes |
| J2 `rest/dt`: flow of `rest`; within 0.326 Pa | same flow; 2.30 Pa | **no** |
| J3 swirl plus and minus 10 % | free jet in both; pressure of the jet +0.46 and +0.56 Pa against `rest` | stated |
| J4 turbulence, size of the room, wall law, scheme | free jet in all four | stated |
| J5 `rest/body`, `rest/disc` | free jet in both | stated |
| J6 `<= 1e-3` | runs in time at most 4.9e-10; steady rooms about 1e-6 | yes |
| J7, E1 `<= 0.326 Pa`; `<= 1 %` | 0.149 Pa; 0.001 % | yes |
| J7, E2 0.98 to 1.02 | 1.0014 and 1.0035 to 1.0053 | yes |
| J7, E3 `<= 0.326 Pa` | 0.284 Pa | yes |
| J7, E4 `<= 1e-3` | about 1e-6 | yes |
| J8 static rise against 18.72 Pa | wall jet 15.26 Pa (-3.46 Pa); fan that stands free, `exit/body`, 20.32 Pa (+1.60 Pa), torque +0.9 %, backflow 3.3 % | stated |
| J9 still or repeating within 6 s | repeats at 6.0 s; free jet | yes |
| K1 to K4 | pass on the hosted machine | yes |

Mutations MU1 to MU4 are each caught by the named test, on the hosted machine, in both runs.

### The answer for the designer

- **A fan that stands free**: use the rise of the free jet. 18.7 Pa is the exchange at rest with a steady room and a plate. The registered correction by the room without a plate gives 20.3 Pa, after one relaxed round that was not brought to rest. The wall jet was not reached, so it does not count here.
- **A fan in a large plate**: 18.7 Pa if the jet is free, 15.3 Pa if it runs along the plate. Both were reached. Not knowing which one is there, the static rise can be off by 3.5 Pa, about a fifth.
- **The wall around the fan decides** whether the wall jet can last, as the literature says of a jet without a wall. A larger room changed nothing about the flow. A plate of 100 mm radius gave the free jet from rest; it was not disturbed.
- **Swirl**: 10 % more or less does not reach the change from one flow to the other. How far away it is, is not known.

### What J2 says

`rest/dt` is about 2 Pa higher in the core of the jet, between 27 and 48 mm radius, and has wandered between -0.5 and +0.1 Pa since 1.2 s. `rest/body/disturbed` was at -0.1 to -0.4 Pa for a while too, at 1.4 to 1.8 s, and then went to -2.3 Pa. So the free jet has an inner state that moves. Whether the run with the small step would also have gone on to -2.3 Pa is not known: it was registered for 3 s. `linear_upwind` gives +2.9 Pa against `rest`. What this does to the static rise was not computed. The flow, free or along the wall, did not depend on it in any run.

### What a slice about the axis cannot show

The slice is the same all round. It cannot show a jet that leans to one side, a core that precesses, spiral waves, or a jet that lies on the plate over a part of the circumference only. A real swirling jet can do all of these, and any of them could turn one flow into the other. The profile of the fan is a mean round the circumference, so the wakes of the blades, which could disturb the jet, are missing too.

### Expectation

True: free jet for `rest/body` and `rest/disc`, `wall` stays, wall jet's rise between 10 and 17 Pa. **Wrong**: `free` was to return to the free jet, and it went over. **Wrong**: J2 was to hold with a margin of 6.

### Deviations and weak points

- Amendment 1 and its run.
- `rest/large` was cut at 4.3 s by its job. `rest/swirl+`, `rest/swirl-`, `rest/plate`, `rest/scheme`, `rest/disc` and `rest/dt` neither stood still nor repeated. Their flow is stated as registered; their pressures are means over a state that still moved.
- The steady rooms of the wall jet did not settle in 6000 iterations (edge pressure within 0.31 Pa over the last 1000). The difference in E3 is of that size.
- `exit/body` takes the pressure of a run in time, the 18.72 Pa come from steady rooms. Its +1.60 Pa holds both the missing plate and that change of method; they were not separated.
- One disturbance, of one strength, at one time in each run. A stronger one was not tried on the fan that stands free.
- The radius of the plate in `rest/disc` is 100.93 mm and that of the body 59.99 mm, the nearest edges of rings of cells.
- The runs cost 52 job hours, not the 40 registered.
- The branch took in `origin/main` after the runs. The runs were made with the code of base 662365722.

**Not run:** nothing that was registered.

**Decision by the rule: partial.** J2 is missed. J1, J6, J7, J9 and K1 to K4 are met, the rest is stated, and [the page on fan flow](../fan-flow.md) carries the answer.

Actual size: partial; 0; 26; 0; 230000

### For the lead: roadmap entries

Status: partial.

> ADR 1465, 2026-12-25, partial: runs in time of the room behind the small 120 mm fan. A fan that stands free ends in the free jet, also after a disturbance of 0.2 s. A fan in a large plate ends in the free jet from still air, but the same disturbance turns it into a jet along the wall that lasts. Static rise into the room 18.7 Pa with the free jet, 15.3 Pa with the wall jet (exchange at rest after six rounds), 3.5 Pa apart; for the free-standing fan about 20.3 Pa after one round that is not at rest. Swirl plus and minus 10 percent, turbulence, scheme, size of the room and wall law do not change the flow. Missed: with half the time step the pressure behind the fan is 2.3 Pa higher (limit 0.33). No validation, no measured data, no default changed.

Gap: J2 is missed: the pressure behind the free jet depends on the time step (2.3 Pa) and on the scheme (2.9 Pa), and what that does to the static rise is not known. For the fan that stands free the exchange was not brought to rest. Follow-up with its acceptance in `docs/roadmap/proposals/1465-F-1374.json`.
