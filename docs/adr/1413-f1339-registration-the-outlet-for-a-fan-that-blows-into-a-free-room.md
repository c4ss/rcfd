# ADR 1413: F-1339 registration: the outlet for a fan that blows into a free room

Status: **REGISTERED 2026-12-23, written before any code of F-1339 and before any of its runs.** Set-ups were probed without a flow and a finished solution of ADR 1402 was read; both are disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1339-fan-free-room.md` ([the brief](briefs/f1339-fan-free-room.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1339-fan-free-room`, base 11a70ef55 (B). Scratch folder `E:/projects/cfd/w49i-work/f1339-scratch`.

Size (agent): done; 0; 13; 0; 250000

**No validation.** No measured data of this fan exist. This item changes no solver code, no default, no shipped case and no recorded number.

## The question

`ComputerFan::rom_reference()` at 0.01836835 m^3/s and 3000 rpm was computed with an annular duct of 40 mm behind the frame. Its outlet is in radial equilibrium, and the **area mean** of the pressure there is the reference: static rise 15.6 Pa on mesh C (ADR 1402). A computer fan has no duct. Behind it is the room, and the room's pressure stands at the **edge** of the jet, not in its middle.

Witte and others, "Potential of Static Pressure Recovery of Rotor-Only Low-Pressure Axial Fans", Int. J. Turbomach. Propuls. Power 2023, 8(3), 33 (open access, sections 2.1 to 2.3 read) state this for a rotor without guide vanes: the ambient pressure is imprinted on the shear layer, the swirl keeps the mean pressure at the fan's exit below it, and further out that difference is won back. With radial equilibrium, no radial speed and no losses they give the gain as

`recovery = (1/A) * integral over A of ( integral from r to r_tip of rho v_theta^2 / r' dr' ) dA`.

They compute no flow; their formula rests on these assumptions.

**On the finished solution `radial` of ADR 1402** (read for this registration, nothing was run): in the last 8 mm before the frame's exit plane the formula gives 15.0 Pa, and the pressure near the casing is 15.4 Pa above the mean. So the static rise into a room should be about 30 Pa, **twice** the 15.6 Pa of the duct.

## What the program can do today

| Way | Finding |
|---|---|
| One domain, passage and room in the rotating frame | Needs a mesh of several blocks behind the frame, which no generator makes. The still air of the room would move at 94 m/s at a radius of 0.3 m, and `upwind` makes false swirl of that (ADR 1381). Refused. |
| `mixing_plane` | It has no periodic sector and does not carry the turbulence over. The passage is a sector with k-omega SST. Would need both built. |
| `mrf` zone, frozen joins (`mesh.interfaces`) | `mrf` is refused on the bladed passage (ADR 0113); the frozen join does not cover a sector pair. |
| `opening` | Works as entrainment boundary: total pressure for air that comes in, normal direction, constant density. |
| `annulus_3d_sector` | A thin periodic slice of a room about the axis, with patches `inner`, `outer`, `zmin`, `zmax`. It cannot include the axis itself. |
| Tables in expressions | A measured or computed profile over the radius can be given as velocity on `zmin`. |
| A pressure over the radius on the outlet of the passage | Not from a case file. From a harness yes: the pressure field of the solver has a public `set_bc`, and the solver does not overwrite it for a patch without `bc_kind`. |

## The set-up: two domains that exchange profiles

**The cheapest one that answers the question** keeps the passage in its rotating frame and computes the room by itself at rest. They exchange means over the circumference at the frame's exit plane.

- **Passage**: mesh C of ADR 1381, cut at the exit plane (`axial_extent` 0.055 m in place of 0.095). 43305 cells.
- **Room**: `annulus_3d_sector`, 10 degrees, radius 1 mm to 0.3 m (5 fan radii), 0.5 m long, 2 x 160 x 200 = 64000 cells, radial grading 8. `outer` and `zmax` are `opening` at 0 Pa. `inner` is a wall at rest, a thin wire on the axis. `zmin` holds the profile of the passage between the radii 21.5 and 59 mm and is at rest elsewhere. So the hub ends in a flat face at rest (the holder of the motor), and the fan sits in a wall, as on the panel of a case.
- **From the passage to the room**: axial, radial and absolute circumferential speed as means over the rings of cells at the outlet, then scaled so that the volume flow and the flow of angular momentum are those of the passage. `k` and `omega` as one value each, the means weighted with the mass flow (a case has no profile for them).
- **From the room to the passage**: the pressure on `zmin` over the radius, relative to the room.

Nothing in the program is built: the exchange is code in the test file. No mesh extension is needed.

Probed: `rcfd run --check-only` accepts the cut passage (43305 cells) and a room case of this form with a made-up profile (64000 cells); `rcfd check` reports nothing on the room.

## The runs

Steady, `simplec`, k-omega SST, `upwind`, as in ADR 1402.

| Run | What |
|---|---|
| `exit/0` | the cut passage with `radial_equilibrium_outlet`, area mean 0: what the cut alone does |
| `room/1`, `exit/1` ... `room/4`, `exit/4` | up to four rounds of exchange. From the second round on, the pressure given to the passage is the mean of the old and the new one. The rounds stop when static rise into the room and torque both change by at most 1 % (of the scale, of the torque) |
| `exit/M` | the passage on mesh M (121572 cells in the full length) with the last pressure profile |
| `room/fine` | the last room with 2 x 240 x 300 cells |
| `room/large` | the last room with 0.45 m radius and 0.75 m length, cells of about the same size |
| `room/turb` | the last room with `k` four times and `omega` twice as large |

At most 13 runs, each made once; a run after the first of its domain starts from the one before. A passage run is at least 2000 and at most 4000 iterations, a room run at least 2000 and at most 6000.

**Cost, estimated from 0.6 s per iteration on 43305 cells with four threads (ADR 1402) and scaled with the cells:** the chain about 4 hours in one job, `room/fine` 2.5, `room/large` 2, `room/turb` 1, `exit/M` 1.5; together about 11 machine hours, 6 to 7 hours by the clock. The speed of the room is not measured. Hosted, `ubuntu-24.04`, four threads, a temporary workflow on `gate/f1339-fan-free-room`, at most four jobs at a time, when the lead gives the machines free. A chain that the time cuts goes on once from its restart files.

## Definitions

- **Static rise into the room**: pressure of the room less the total pressure at the inlet, the area mean as in ADR 1381. This is the definition of a fan curve, static at the outlet less total at the inlet (ANSI/AMCA 210-99, 3.4.5, as read in ADR 1397), with the pressure that stands around the jet as the static pressure at the outlet. The static rise **at the exit plane**, with the area mean there, is given beside it.
- **Static rise with the duct**: area mean at the outlet less total at the inlet, from `design/C` of ADR 1412.
- **Short form**: `design/C` read differently, with the pressure at the casing on the outlet in place of the area mean. It costs no further run.
- **Scale** 32.64 Pa, the model's total rise. **Settled** for the passage as in ADR 1381; for the room the same with the mean pressure on the jet's part of `zmin` in place of static rise and torque.
- **Matters**: more than 3 % of the torque, or more than 3 % of the scale (0.98 Pa) in a pressure, as in ADR 1412.

## Checks

`crates/rcfd-api/tests/fan_free_room_f1339.rs`; no existing file is edited.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| R1 with the duct and into the room: static rise by the definition, torque, backflow; the difference | stated | acceptance | 15.6 and 30 Pa; torque +-3 %; backflow 1 to 5 % | none | solution verification |
| R2 which set-up a designer should use | stated by the decision below | acceptance | short form | none | solution verification |
| E1 the exchange has come to rest | both changes `<= 1 %` within four rounds | a third of "matters" | 2 or 3 rounds | 1 round | solution verification |
| E2 factor that restores volume flow and angular momentum after the means over the rings | within 0.98 to 1.02 | the loss in averaging must stay below "matters" | 0.995 | 4 | solution verification |
| E3 mass balance of every run | `<= 1e-3` | ADR 1381, A2 | 1e-7 | 1e4 | solution verification |
| V1 `room/fine`, `room/large`, `room/turb`: change of the mean pressure on the jet's part of `zmin` | stated; "matters" or not | the definition | 0.3, 0.2, 0.5 Pa; no | none | solution verification |
| V2 `exit/M` against the last `exit` | stated; "matters" or not | the definition | 1 to 3 Pa; yes | none | solution verification |
| P1 the recovery formula on solid rotation between two radii | `rho w^2 (r_t^2 - r_h^2)/4` to 1e-3 with 200 rings | derived by hand | 1e-5 | 100 | code verification |
| P2 means over the rings and their table: a flow that depends only on the radius comes back; volume flow and angular momentum after the scaling | 1e-3; 1e-12 | derived by hand | 1e-4; 1e-15 | 10; 1e3 | code verification |
| P3 the outlet of the passage really holds the profile that was given, face by face, after one iteration | equal | exact by construction | equal | exact | code verification |
| P4 every case is accepted; the rule of the rounds and "settled" on made-up numbers | as said | negative controls of E1, R1 | as said | exact | code verification |

**Mutations** (on a copy): MU1 the swirl goes to the room without the rate of the frame, P2 must fail (committed); MU2 the pressure profile is not set, P3 must fail; MU3 the rule of the rounds looks at the torque only, P4 must fail.

## Decision

**What the designer should use.**

1. If the static rise into the room and the one with the duct differ by at most 0.98 Pa: the duct as it is.
2. Otherwise, if the short form is within 0.98 Pa of the static rise into the room and the torque does not differ in a way that matters: the duct with radial equilibrium, read by the short form.
3. Otherwise: the two domains.

**Done** if R1 and R2 are stated, E1 to E3 and P1 to P4 are met, V1 and V2 are stated, and the page on fan flow carries the answer. A room that does not settle is a result: if its mean pressure swings by at most 0.98 Pa the exchange goes on with means over the last 1000 iterations, and that is said. If it swings more, the exchange stops, R2 is not answered and the item is **partial**. Nothing is tuned.

## What I expect, and the risks

The static rise into the room is about 30 Pa, near 28 to 32, and the short form is close to it. Torque hardly changes.

1. **The room may not settle.** From the solution of ADR 1402 the swirl number at the exit is about 1.0 (angular momentum over axial momentum times the tip radius, without the pressure term). A free jet breaks down with a region of reversed flow above about 0.6 (Taghavi, NASA, 1988, gives 0.61; only the search excerpt was seen, not that page). A steady, axisymmetric run can miss an unsteady core. This is the largest risk.
2. **The turbulence model.** An eddy-viscosity model with strong swirl is known to be weak, and the wire on the axis brakes the core. `room/turb` shows only a part of that.
3. **The means over the circumference** leave out the wakes of the blades.
4. **The exit plane is close to the blade.** The flow there still changes, so the exchange may need all four rounds.

## Not covered

Validation; a fan curve; towards stall; `ComputerFan::default()`; a square frame, struts and grille; a fan that stands free, with air drawn past it from behind; walls or parts close behind the fan; a transient run; an inlet other than the duct.

## Open questions

None.

## Amendment 1 (2026-12-23), before any code and before any run

The lead asked for three things. No run is added.

**1. The exchange is tested on a flow with a known answer.**

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| X1 A free vortex with uniform axial flow between two cylinders (radii 0.5 and 1 m, axial 1 m/s, `u_theta = 0.4 m^2/s / r`, density 1.2) crosses the plane. It solves the equations of motion exactly, and its pressure is `p0 - rho Gamma^2 / (2 r^2)`. Upstream a sector of 360/7 degrees in a frame at 5 rad/s, downstream one of 10 degrees at rest with other radial cells, laminar, joined by the functions of the fan runs, three rounds. On both sides of the plane: swirl and axial speed against the exact ones, and the pressure against the exact one **with its level**, which is set only at the far end of the downstream part | 2 % of the largest speed `sqrt(W^2 + (Gamma/r_in)^2)`; 2 % of the pressure difference between the cylinders | stays below "matters", 3 % | 0.5 %; 1 % | 2 | code verification |
| X2 the same flow: volume flow and angular momentum that leave the upstream part and enter the downstream part, before the correction of E2 and after it | factor within 0.98 to 1.02; 1e-10 | as E2; exact by construction | 0.999; 1e-14 | 20; 1e4 | code verification |

Two mutations act on this: MU1 (no rate of the frame in the swirl) must fail X1, and a new MU4, the pressure given to the passage is measured from its own mean and not from the room, must fail X1 by the level. MU1 and MU4 are both run; MU1 is the committed one.

**2. The answer may not be a product of the box.** V1 gets a limit: `room/fine` and `room/large` each change the mean pressure on the jet's part of `zmin` by at most 0.98 Pa ("matters"). If one misses it, the static rise into the room is given with that change as its uncertainty, and R2 is answered only if the decision is the same at both ends of it; otherwise the item is partial. `room/turb` stays without a limit. These three start from rest: the program does not carry the state of a turbulence model to another mesh, and `room/turb` starts as they do. `exit/M` starts fresh for the same reason.

**3. The expectation, and what would refute it.** Expected before any run: a static rise into the room of **30 Pa**.

- 27 to 33 Pa confirms the estimate.
- Outside of that it is refuted as a number.
- Below 22.8 Pa, nearer to the 15.6 Pa of the duct than to 30, the explanation itself is refuted: then the room's pressure does not stand at the edge of the jet. The same holds if the pressure on the ring of `zmin` at the edge of the jet differs from the room's by more than 3 Pa. Both are stated.

**Details fixed here.** What is exchanged is the mean over the last 1000 iterations, taken every 10. A passage run ends at the first multiple of 500 from 2000 on at which it is settled, a room run likewise. The profile is laid on the rings of the room's mesh by shares of area.

## Amendment 2 (2026-12-23): the set-up of X1, changed after its first results

X1 missed its limits at first. No fan run was made, and **no limit is changed**. The set-up of the test and the way the profile is laid on the room's mesh were changed after I had seen these numbers:

| Set-up of X1 | Error of the speeds | Error of the pressure |
|---|---|---|
| frame at 5 rad/s as registered, viscosity 0.1 m^2/s, 8 x 12 x 6 and 2 x 17 x 8 cells | 1.1 % (without the radial speed) | 172 % |
| the same with 16 x 24 x 6 and 2 x 34 x 8 cells, the radial speed counted | 2.5 % | 39 % |
| frame at 1 rad/s, same meshes | 0.4 % | 2.6 % |
| the final set-up below | 0.14 % | 1.0 % |

- **The miss at 5 rad/s is the upstream part, not the exchange.** Computed alone, with the exact pressure on its outlet, it has the same error in the speeds (0.02521 against 0.02521). The air moves at up to 4.6 m/s through that frame and its real swirl is 0.4 to 0.8 m/s, so small errors of the mesh weigh much. The frame now turns at 1 rad/s. The swirl is still wrong by up to 1 m/s without that term, so MU1 stays a sharp test. The passage of the fan has this kind of error too; ADR 1381 and ADR 1412 measure it as the false part of the torque, and X1 says nothing about it.
- Viscosity 0.02 m^2/s in place of 0.1, which was not registered: at 0.1 the friction from a 0.1 % difference in the axial speed is of the size of the limit. Final meshes 16 x 32 x 6 and 2 x 50 x 8.
- **The profile is laid on the rings with its slope**, and a ring that the jet covers in part takes the whole swirl with the smaller flow. With steps in place of slopes the swirl erred by 0.4 %; with the swirl thinned out as well, the factor of E2 for the angular momentum was 1.013 on the meshes of the fan, now 1.001. The fan runs use the same function.
- The test starts and relaxes as the fan runs do: radial equilibrium first, then the mean of old and new pressure from the second round on. With the full pressure of the other side each time the errors changed sign from round to round and grew. This is a warning for the fan: the exchange need not come to rest in four rounds (E1).

## Amendment 3 (2026-12-23): the guard on the speed in a room

Short local starts of every run (20 iterations, not results; only their stop is used here) showed that a room that starts from still air reaches 100 to 270 m/s in its first iteration and is slower in every one after it. The guard of ADR 1381 stops a run above 180 m/s and stopped three rooms after one iteration. It now acts in a room from iteration 101 on, in a passage as before. The guard on the residuals and on values that are not finite stays from the first iteration.

## Amendment 4 (2026-12-23): the far end of the room holds a pressure

Amendment 3 says that a room is slower in every iteration after its first. That was true for 20 iterations of the registered room and is wrong in general: over 120 iterations the finer and the larger room slowed down to 5 to 7 m/s and then blew up, from iteration 73 on in the larger one, to 370 m/s. The registered room did not in that time. The fast cells lie on the far end `zmax`, most of them near the edge that it shares with `outer`, where two entrainment boundaries meet in almost still air.

Four other pairs were tried on the larger room, 200 iterations at most and stopped without looking at the pressure at the fan. The change with the least effect on the registered set-up runs on: **`zmax` becomes `pressure_outlet` at 0 Pa**, the uniform pressure far away that the acceptance names, and `outer` stays the entrainment boundary. With it all three later rooms were started again for 300 iterations; their residuals fall and no speed exceeds 8 m/s from iteration 100 on. This holds for every room of the chain too. The guard of amendment 3 stays.

These starts used a profile of the passage after 20 iterations. Their pressures say nothing about the fan and are not used.

## Amendment 5 (2026-12-23): the chain job starts with a trial of its room

The three later rooms ran with the far end of amendment 4, but the room of the chain itself did not. So the chain job first runs a trial (`F1339_RUN=trial`): 400 iterations of the passage and 400 of the room behind it. If either diverges or trips the guard of amendment 3, the job fails there and no registered run starts. The trial writes to a folder of its own; the chain does not continue from it, and its pressures are not used.

## Addendum 1 (2026-12-23): results

Hosted run 51379828298, all 13 registered runs, each made once. The trial of amendment 5 passed first. MU1 to MU4 were caught there: MU1, MU2 and MU4 by X1, MU2 also by P3, MU3 by P4. No measured data of this fan exist; nothing here is a validation.

### The exchange

| Round | Static rise into the room [Pa] | At the exit plane [Pa] | Torque [N m] | Backflow | Mean pressure of the jet in the room [Pa] | At its edge [Pa] |
|---|---|---|---|---|---|---|
| `exit/0` (cut passage, radial equilibrium) | | 19.52 | 2.97909e-3 | 0.01 % | | |
| 1 | 9.63 | 8.09 | 2.89678e-3 | 34.6 % | -1.54 | -5.94 |
| 2 | 22.71 | 18.64 | 2.97945e-3 | 2.3 % | -6.66 | -2.71 |
| 3 | 16.66 | 14.03 | 2.89782e-3 | 17.6 % | -1.16 | -1.69 |
| 4 | **18.71** | 15.67 | 2.90617e-3 | 12.8 % | -3.46 | -1.56 |
| `exit/M` with the profile of round 4 | 18.78 | 15.74 | 2.99826e-3 | 17.2 % | | |

The rise swings from round to round by +13.1, -6.1 and +2.1 Pa. The swing shrinks, but the exchange is not at rest.

`exit/1` to `exit/4` are settled. `exit/0` missed the criterion by its residual (3.5e-4) and swings by 0.04 Pa. `exit/M` did not settle; its means contain the start of the run (range 6.6 Pa) and are weak. No room is settled by the criterion: the residual of the speed stays near 8e-4, while the pressure of the jet moves by at most 0.02 Pa. By the rule of the decision the exchange went on.

### Checks

| id | Limit | Result | Met |
|---|---|---|---|
| R1 | stated | with the duct (`design/C` of ADR 1412): 15.60 Pa, 2.90296e-3 N m, backflow 1.3 %. Into the room, last round: 18.71 Pa, 2.90617e-3 N m, 12.8 %. Difference +3.11 Pa (20 % of the duct's figure), torque +0.1 % | stated |
| R2 | stated by the decision | rule 3, see below; provisional | open, because of E1 |
| E1 | both changes `<= 1 %` within four rounds | torque 0.29 %; static rise 2.05 Pa, 6.3 % of the scale | **no** |
| E2 | 0.98 to 1.02 | volume flow 1.0016 to 1.0557; angular momentum 1.0080 to 1.0249 | **no** |
| E3 | `<= 1e-3` | at most 1.6e-7 | yes |
| V1 `room/fine`, `room/large` | `<= 0.98 Pa` each | +0.83 and +0.55 Pa | yes |
| V1 `room/turb` | stated | +0.90 Pa, does not matter | stated |
| V2 | stated | static rise +0.07 Pa; torque +3.2 %, matters | stated |
| X1, X2, P1 to P4 | as said | pass on the hosted machine | yes |

E2 is worst where air flows back through the plane: 1.056 follows round 1 with its 35 %. The means over the rings lose more there.

### The expectation is refuted

I expected 30 Pa. The result is 18.7 Pa, below the 22.8 Pa at which, by amendment 1, the explanation itself counts as refuted. Its second sign does not show: the pressure at the edge of the jet differs from the room's by 1.6 Pa, less than 3.

What the numbers show, read afterwards and not registered: the pressure does stand near the room's at the edge of the jet, but it is hardly lower inside. The formula of the first section, put on the profile that the passage really sends into the room, gives 3.5 to 6.0 Pa of recovery and not 15.0. The 15.0 came from the solution **with** a duct. Without the duct air flows back along the hub, and the profile is another one.

**The short form is refuted with it.** On the outlet of `design/C` the pressure at the casing is 13.7 Pa above the mean, so the short form gives 29.3 Pa, 10.6 Pa more than into the room.

### What a designer should use

- By the registered decision rule 3 applies: the duct is off by 3.1 Pa and the short form by 10.6 Pa, both more than 0.98 Pa. It stays rule 3 with the value of round 3 (16.66 Pa, 1.06 Pa from the duct), and with the largest change of V1. **So neither way of reading the duct replaces the room.**
- This answer is provisional. E1 is missed, and the margin at round 3 is thin.
- The two domains are a test harness and no function of the program. Until that changes: use the duct with radial equilibrium, always with the same length, **to compare** fans. Do not take its static rise as the rise into a room, and do not add the pressure at the casing.

### Deviations and weak points

- **V1 compares with `room/4`, which had the profile of `exit/3`, while the three variations had that of `exit/4`.** The registration did not see this. The changes of V1 therefore contain one more round of the exchange. Among themselves the three lie within 0.35 Pa.
- **The mean over the last 1000 iterations contains the start of a run that converges early.** `exit/1` ended at iteration 926 and `exit/3` at 1045. Their exit-plane rise is 8.09 and 14.03 Pa as a mean, 7.94 and 13.99 Pa at the end. The harness does what amendment 1 says; the rule was badly chosen. For `exit/4` both are 15.67 Pa. The effect is far below the swing of the exchange.
- `exit/M` ran its 4000 iterations without settling.
- After the chain two runs went at a time in place of four, because other runs shared the machines.
- The rest is as in ADR 1412: on mesh C the static rise with the duct is not converged with the mesh either (15.6, 15.9 and 21.2 Pa on C, M and F). The two set-ups are compared on the same mesh C.

**Not run:** nothing that was registered.

**Decision by the rule: partial.** E1 and E2 are missed, so R2 is not finally answered.

Actual size: partial; 0; 13; 0; 250000

### For the lead: roadmap entries

Status: partial.

> ADR 1413, 2026-12-23, partial: the small 120 mm fan blowing into a free room, computed as two domains that exchange profiles at the frame's exit plane (mesh C, upwind). Static rise into the room 18.7 Pa after four rounds against 15.6 Pa with the short duct and radial equilibrium; torque the same within 0.2 percent; backflow 13 against 1.3 percent. The exchange did not come to rest: the last round still moved the rise by 2.1 Pa. The expected 30 Pa, the duct's result read with the pressure at the casing, is refuted. A finer room, a larger room and more turbulence each move the pressure behind the fan by less than 1 Pa. By the registered rule neither duct reading replaces the room; the two domains exist only as a test harness. No validation, no measured data, no default changed.

Gap: The exchange between passage and room is not at rest after four rounds (9.6, 22.7, 16.7, 18.7 Pa; limit 0.33 Pa between rounds), and the means over the rings lose more than 2 percent of volume flow or swirl in some rounds. So the difference to the duct, about 3 Pa, is not a settled number.

Follow-up, with its acceptance in `docs/roadmap/proposals/1413-F-1339.json`: Bring the exchange between fan passage and room to rest.
