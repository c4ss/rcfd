# ADR 1611: F-1483 registration: a fan passage and its room in one mesh

Status: **REGISTERED 2026-12-27, written before any code of F-1483 and before any run.** Registration and plan only; no solver hour was used. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1483-passage-and-room-one-mesh.md` ([the brief](briefs/f1483-passage-and-room-one-mesh.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1483-passage-and-room-one-mesh`, base 46b761a97. Scratch folder `E:/projects/cfd/w49i-work/f1483-scratch`.

Size (agent): partial; 0; 15; 0; 300000

**No validation.** No measured data of the small fan exist.

## The question

The static rise of the small 120 mm fan that stands free is not known. Passage and room, solved apart and exchanging pressure and profile, did not come to one flow in five rounds: see addendum 3 of ADR 1590, on the branch of F-1451: the rise went to and fro between 15 and 22 Pa. If both lie in one mesh there is no exchange. Which static rise does the steady flow then have, does it hang on the start, and does the room's size matter? The same mesh is meant to serve FAN-01 (F-1453).

## Which interface

Read from the code and the records at the base; nothing was run.

| Way | What stands against it | Verdict |
|---|---|---|
| **None**: the room lies in the rotating frame too, its outer walls at rest in the laboratory | Works today without new code (`rotating_frame`, `zone = "all"`). But air at rest is then a solid rotation, 94 m/s at 0.3 m, and `upwind` does not carry a turning vector exactly. Estimate below: a false push around the axis of 660 m/s^2 at 0.3 m | no; shown by one short control, P0 |
| **Mixing plane** (`mixing_plane`) | Gives the room a fixed velocity on every band, so **no air can flow back**, and the backflow at the hub is the whole matter; a band whose flux cancels stops the run. It does not support sectors, and its rotor zone must be `mrf` | no |
| **Frozen rotor with `mrf`** (absolute velocity) | Refused on this passage: hub, casing and blade facets are no surfaces of revolution. A way round it was built once and removed because it did not converge ([ADR 0082](0082-wave36c-rotating-frame-angular-momentum-source.md)) | no |
| **Frozen rotor with a change of frame**: the passage stays in the rotating frame as today, the room is solved at rest, and on the plane between them the velocity is changed by `Omega x r` | Not in the code | **chosen** |

**The estimate for the room in the rotating frame.** In a solid rotation the only flux goes around. With `upwind` the face carries the velocity of the cell behind it, turned by half a cell angle, so the change of momentum of a cell points off the radius by that half angle: a push of `Omega^2 r d/2` around the axis, with `d` the cell angle. With 20 cells in 51.4 degrees `d/2` is 0.022, at 0.3 m that gives 98 700 x 0.3 x 0.022 = 660 m/s^2. The jet itself has some 4 m/s over 0.1 m, about 160 m/s^2. A linear scheme has no such push, but errs in the radial balance by `d^2/6`, about 2 Pa over the room, against a limit of 0.33 Pa here. In the passage the same fault is the "false part of the torque" of [ADR 1427](1427-f1351-registration-does-the-pressure-rise-of-the-small-fan-converge.md).

**Why the change of frame is simple on this plane.** The interface is a plane across the axis, right behind the hub end. There `Omega x r` has no part through the plane, so both sides see the same volume flux; the forces of the frame have no part through it either, and the pressure is the same. Only the velocity of the cell on the other side has to be read as `u + Omega x r` or `u - Omega x r`, in convection, diffusion, gradients and the interpolated flux. The code already reads the cell across a periodic seam through a rotation (`periodic_rot`); the change of frame is meant to go in beside it, as a coupled pair of patches with a shift in place of a turn. How exactly is stated in an amendment before the code.

**What it leaves out.** The room sees the seven wakes standing still. For a room that is the same all round the angle between fan and room does not matter, so no choice is hidden there, but the mixing of the wakes in the room is not that of a turning fan.

## Tools: what exists and what is missing

| Needed | State |
|---|---|
| Passage of the small fan, mesh C, 43 305 cells | exists (`axial_fan_sector`, `c_grid`, `offset_seam`) |
| Cells behind the hub end down to a thin shaft | exists (`mesh.fan.rear_z`, [ADR 1563](1563-f880-registration-fan01-with-the-hub-end-and-the-diffuser-of-the-rig.md)); its casing may open by at most 45 degrees, so it cannot make a room |
| Cells outside the casing, behind and in front of the body | **missing**: the outlet's edges on the casing are drawn outwards as `rear_z` draws those on the hub inwards, and the ring is also drawn forwards past the body. First in the harness, written as a mesh file; a key of the product only if the answer is worth it |
| A mesh file with a rotational seam | exists (`mesh.periodic_pairs`) |
| A cell zone for the passage, `rotating_frame` in that zone only | exists, and it is a trap: no refusal was found for such a frame that ends inside the mesh, and the velocity is then read across the edge without a change. To be reported as a finding of its own |
| Joining two blocks whose cells do not match | exists on cylinders only, not frozen for a sector: not used, the cells match at the plane |
| The change of frame at the plane | **missing**, solver code, off by default |
| Rings, pressure near the hub, backflow, end of a run | exist in the harness of ADR 1590 |

## The mesh

Sector of 360/7 degrees, the body and room of [ADR 1548](1548-f1427-registration-the-static-rise-of-a-fan-that-stands-free-in-time.md): body of 60 mm radius and 25 mm depth, room of 0.3 m radius, 0.5 m behind the fan and 0.2 m in front, `opening` around and `pressure_outlet` behind. The passage keeps its own inlet with the fixed flow, and the same flow leaves the room at the intake face of the body. All counts are estimates until the mesh is built.

| Part | Around x radial x axial | Cells |
|---|---|---|
| passage, mesh C | | 43 000 |
| room behind the fan | 20 x (14 behind the hub + 30 + 38 outside) x 80 | 131 000 |
| room beside and in front of the body | 20 x 38 x 10, 20 x 82 x 20 | 40 000 |
| **together** | | **about 215 000** |
| with a room twice as large in every length | 12 more radial, 25 and 8 more axial | about 300 000 |

20 cells around are twice `n_side`, what the wake block of mesh C leaves at the outlet. The room of ADR 1548 was finer over the radius and the axis (160 x 280) and had 2 cells around. **So this room is coarser, and no second mesh is planned in the first answer.**

## Cost

Measured on hosted runners with four threads, in the runs of ADR 1590, addenda 2 and 3: passage mesh C 0.24 s per iteration, the room of 88 260 cells 0.33 s, mesh M with 122 000 cells about 0.8 s. That gives 0.9 to 1.5 s per iteration for 215 000 cells and 1.3 to 2.1 s for 300 000. A room needed 3000 to 4500 iterations, a passage 2000; 8000 are planned for both together. All of this is an estimate; older runs of 138 000 cells took 2.7 s.

| Step | What | Job hours |
|---|---|---|
| P0 | meshes built and counted; the control: air at rest in the rotating frame, room only, 500 iterations | 0.5 |
| P1 | the checks of the change of frame, two systems | 1.5 |
| R1 | start without backflow, 8000 iterations | 2.0 to 3.3 |
| R2 | start with 33 % backflow, 8000 iterations | 2.0 to 3.3 |
| R3 | the room twice as large, from the end of R1 laid over the new mesh, 8000 iterations | 2.9 to 4.7 |
| | **together** | **8.9 to 13.3** |

**15 hours are realistic for this first answer only**: one mesh, `upwind`, and runs that come to rest in 8000 iterations. They do not hold a finer mesh, a second scheme, a second solver or a run in time. If one run needs twice the iterations the cap is reached; then R3 is dropped first and said to be missing. After P1 the time per iteration is measured over 50 iterations; if R1 to R3 then come to more than what is left, the lead is told before R1.

## The runs

`simplec` with `solver.simplec_boundary_compensation = true`, `upwind`, k-omega SST, tolerances 1e-14, 0.01836835 m^3/s, 3000 rpm: the set-up of ADR 1590, so that the passage differs from it in nothing but what stands behind it.

- **R1, no backflow**: passage from `exit/quiet/3` of ADR 1579 (21.0 Pa, 0 %), room from the first room of `common/free`.
- **R2, 33 % backflow**: passage from `exit/long/key/free` of ADR 1579 (9.8 Pa). Its fields were not kept, but its pressure and profile were; the passage is made again against its kept pressure, 2000 iterations, 0.15 hours. Room from the first room of `common/back`.

The rooms are laid onto the new mesh ring by ring, the same all round.

## Rules

**Static rise into the room** as in [ADR 1413](1413-f1339-registration-the-outlet-for-a-fan-that-blows-into-a-free-room.md): the pressure of the still air of the room less the total pressure at the inlet of the passage.

Over the last 2000 iterations of a run:

| Found | Said |
|---|---|
| the rise ranges over at most 0.05 Pa, backflow over at most 1 point, pressure near the hub (21.5 to 28 mm) over at most 0.05 Pa | at rest |
| the rise ranges over more than 0.326 Pa and does not move one way | swings; range and period in iterations, no number |
| anything else | not at rest; the last value and its direction, no number |

Residuals are stated and do not decide: the rooms stood still in every pressure at 1e-2, and a passage with 1e-11 was wrong by 2.7 Pa ([ADR 1579](1579-f1439-registration-the-mean-over-a-long-time-behind-the-free-standing-fan.md), addendum 1).

**If both starts are at rest**: rises within 0.326 Pa and backflow within 1 point mean one flow; else two flows, and the start decides. 0.326 Pa is 1 % of the pressure scale of [ADR 1435](1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md), E1.

**The larger room**: R3 at rest and within **0.326 Pa** of R1, backflow within 1 point. Else the room is too small and no rise is quoted.

**A static rise may be quoted** only if R1 and R2 are one flow, R3 agrees and S1 to S5 pass; and always with these words: on one mesh, with `upwind`, for steady flow. **A steady run at rest does not show that the air stays there**: the solver's damping can hold a flow that the air would leave. That is the reason for which a stronger damping of the exchange was turned down, and one mesh does not remove it. What one mesh removes is the exchange as a cause of the swing.

## Checks

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| S1 without the new key, all results | bit-identical; `baseline_hashes` untouched | rule on defaults | equal | exact | unchanged default output |
| S2 with the key and `Omega = 0`, against the same mesh without it | bit-identical, 50 iterations | the shift is zero | equal | exact | code verification |
| S3 flux of volume, of axial momentum and of absolute angular momentum over the plane, seen from both sides | 1e-12 relative | the same face flux carries both | 1e-14 | 100 | code verification |
| S4 the front half of an empty sector in the rotating frame, the field set to uniform axial flow in the room's frame: convection and diffusion in the first cell layer behind the plane, assembled once, no run | at most 1e-10 of what the same cells give without the shift | behind the plane the field is uniform, so nothing may be left | 1e-13 | 1000 | code verification |
| S5 an empty sector with walls at rest, laminar, `linear_upwind`, `Omega r` at the casing equal to the axial speed, once with the front half in the rotating frame and once wholly at rest: pressure loss of the whole | within 1 % on the finer of two meshes, and smaller there | the same flow in two frames | 0.3 % | 3 | code verification |
| P0 air at rest in the rotating frame, `upwind`: largest absolute speed after 500 iterations | stated; the way without interface is out if above 0.1 m/s | 2 % of the jet's speed | above 5 m/s | 50 | solution verification |
| M1 mesh: largest angle, skewness | at most 70 degrees; at most 4 | the gates SV101, SV102 | 56; 3 | 14; 1 | code verification |
| R0 mass balance of every run | at most 1e-3 | ADR 1548 | 1e-6 | 1000 | solution verification |
| R1, R2 at rest, one flow or two | stated by the rules | the lead | see below | none | solution verification |
| R3 the larger room | 0.326 Pa, 1 point | the lead asked for a share; 1 % as E1 | 0.2 Pa | 1.6 | solution verification |
| D1 `docs_site` and the hosted checks of the pull request | pass | rule 7 | | | code verification |

S4 and S5 are set where they can hold: in the rotating half `upwind` makes the false push too, so S4 judges only the cells behind the plane and S5 uses a second-order scheme and a slow frame.

**Planned mutations**, Windows and Linux: MU1 the shift is left out on one side, S3 must fail; MU2 the shift has the wrong sign, S4 must fail; MU3 the shift is left out of the gradients, S5 must fail (if S5 does not see it, a direct check of the gradient is added by an amendment).

## What I expect

45 % that both starts come to rest at one flow, with 3 to 10 % backflow and 16 to 20 Pa; 15 % two flows; 40 % that at least one run swings or does not come to rest. In the exchange the passage jumped from 7 to 20 % backflow at a pressure near the hub of about -6 Pa, and that jump is still there in one mesh.

## Order

1. P0. If the meshes miss M1, an amendment names another before any run.
2. The change of frame, S1 to S5 with their mutations, as a pull request of its own. **It is solver code behind a key that is off by default; the lead decides on it before it is written.**
3. R1 and R2, then R3.
4. For F-1453: the same plane right behind the hub end of FAN-01, with the diffuser of `rear_z` in the room at rest. The 128 424 cells of ADR 1563 hold passage and diffuser; the room comes on top. Its cost is estimated after R1.

## Decision

- **Done**: S1 to S5, P0, M1, R0 to R3 and D1 answered and met, and `docs/fan-flow.md` says what was found. "Swings" and "two flows" are answers too.
- **Partial** otherwise, with what is missing named.

## Not covered

A finer mesh, `tvd_minmod`, a second solver, runs in time, a fan in a plate, FAN-01 itself (F-1453), wakes that turn over the room, a sliding mesh.

## Open questions

For the lead: may the change of frame be written as solver code (order, point 2)? Without it there is no sound way to one mesh, and the item ends with P0.

## Amendment 1 (2026-12-27, decision of the lead, before any code or run)

- The change of frame is an item of its own, F-1484, registered in ADR 1612 on its own branch, with its checks and at most 4 job hours before its pull request. S1 to S5 and MU1 to MU3 of this record are replaced by the checks there. **F-1483 waits for it.**
- The control in P0, air at rest in a room that turns, is dropped: the reason above is clear enough without it. P0 is the meshes alone.
- The rules in force at the base are version 10, not 8 as written above and in the brief.
