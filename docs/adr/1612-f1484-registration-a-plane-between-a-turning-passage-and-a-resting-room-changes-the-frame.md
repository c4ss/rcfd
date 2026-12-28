# ADR 1612: F-1484 registration: a plane between a turning passage and a resting room changes the frame

Status: **REGISTERED 2026-12-27, written before any code of F-1484 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1484-frame-change-plane.md` ([the brief](briefs/f1484-frame-change-plane.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Branch `f1484-frame-change-plane`, base 46b761a97. Scratch folder `E:/projects/cfd/w49i-work/f1484-scratch`.

Size (agent): done; 0; 4; 0; 300000

## The question

A `rotating_frame` source solves its zone for the velocity seen by the rotor. Nothing joins such a zone to cells at rest. F-1483 needs that: the passage of a fan, turning, and the room behind it, at rest, in one mesh.

## The trap, first

The code gives the frame's forces to the cells of the zone, and to a face only if both its cells are in the zone (`face_mask` in `crates/rcfd-fv/src/sources.rs`). Convection, diffusion and gradients read the cell across the edge as it is. So where a zone ends inside the mesh, the relative velocity of one side should pass as the absolute velocity of the other. By reading only; one run shows whether it is so:

**T1.** An empty 40 degree sector between two walls (radius 0.05 to 0.1 m, length 0.1 m, 16 x 10 x 20 cells), closed at both ends, laminar, `Omega r^2/nu` = 10 at the outer wall. The front half is the zone and turns with 20 rad/s. Every wall is at rest in the room: 0 in the back half, `-Omega x r` in the zone. **The right answer is air at rest everywhere.** 1000 iterations of `simplec` from rest, and the same case wholly in the room's frame and wholly in the zone as controls.

- The trap is shown if the largest speed in the back half is above 5 % of `Omega r` at the outer wall and the program says nothing: no error and no warning when the case is built or checked. The two controls have to stay below 5 %.
- Then a zone whose edge lies inside the mesh is refused or warned of in this pull request, and the message names the new key. Which of the two is fixed in an amendment, after the cases below are read.

**Cases and tests with such a zone** (search of `cases`, `crates` and `docs` at the base for `rotating_frame` with a zone other than `all`): no shipped case. Tests: the project files of `crates/rcfd-mcp/tests/rotor_rules_f1033` (`a0`, `a1`, `a2`, `t1` to `t4`, zone `rotor`), the case `r06` of `crates/rcfd-mcp/tests/region_roles_f1117.rs` (zone `b`), and two graph checks in `crates/rcfd-mcp/tests/setup_graph_f1076.rs`. As far as read they check the set-up and run nothing. No existing test is edited here; one that would need a line goes to the lead.

## Design

**D1, the key.** `sources.<name>.frame_change = true` on a `rotating_frame` source. Absent or false: nothing is done, and it is then neither written nor part of the settings hash.

**D2, the plane.** The faces between the zone and the rest are cut into two patches, `<name>_frame` on the zone's side and `<name>_room` on the other, that are coupled as a periodic pair without shift or turn. The seams of a passage are such pairs today: the pressure equation reads across them implicitly, the momentum equation with the values of the iteration before.

**D3, the change of the velocity.** The boundary condition of the velocity on these two patches is that of a periodic pair, but the value of the cell across is first brought into the frame of the reader:

- read from the zone: `u - Omega x (x_c - o)`
- read from the room: `u + Omega x (x_c - o)`

with `x_c` the centre of the cell that is read. All other quantities pass as they are: pressure, `k`, `omega`, `nuTilda`. Convection, diffusion, the gradients of the momentum equation and those of the turbulence models all read the velocity through this one condition, so nothing else in the solver is touched.

**Why the centre of the cell that is read.** For a field that is linear in space, as air at rest is when seen from the zone, the condition then gives exactly what an ordinary inner face would. And with `upwind` as with the linear mean both sides use the same absolute velocity on the face, so what leaves one side enters the other.

**D4, only planes across the axis.** Every cut face must stand across the axis: `|S . a| >= (1 - 1e-10) |S|`. There `(Omega x r) . S = 0`, so the volume flux is the same in both frames; the centrifugal and the Coriolis force have no part through the face either, so the interpolated flux needs no term. A cylinder has these properties only in the mean of its flat faces, so it is refused.

**D5, what is refused by name** with the key: any algorithm but `simple` and `simplec`; the compressible solver; any turbulence model but none, `k_omega_sst` and `spalart_allmaras`; `solver.periodic_gradient_partner` and the like, which read the partner past the condition; a frame driven by a motion; energy, scalars, particles, more than one phase, solids, moving or sliding meshes, `mesh.adapt`; a zone that is not `cell_zone` or `box`; a zone without an edge; an edge that is not made of planes across the axis; two frames that touch. A restart is supported if X1 passes, and refused otherwise.

## Why this one should converge, where that of ADR 0082 did not

[ADR 0082](0082-wave36c-rotating-frame-angular-momentum-source.md), "Verdict on the fix", solved the **whole passage** for the absolute velocity. That brought a new force `-Omega x c` into every cell, taken from the iteration before and as large as the terms it balances, and a frame flux through seams and blades that had to close face by face. It converged on one mesh of three.

Here the passage is solved as it is today, in the form that converges. The change on the plane is a **constant** for every face: it does not depend on the solution, so it cannot feed back into the iteration. For small errors the iteration is that of an ordinary periodic seam.

**Stop early.** If in E2 or P1 the residual of the momentum equation is not below 1e-3 after 2000 iterations while the same case in one frame is, or if it diverges, no further run is made; the failure is reported and the item ends as partial.

## Checks

The sector of T1 has an exact solution of the full equations, laminar, between walls that turn and slide along the axis: `u_theta = a r + b/r`, `u_z = A ln r + B`, the pressure from the radial balance. All walls and ends carry it. The plane is in the middle. `Omega r` at the outer wall equals the largest axial speed, the Reynolds number on the gap is 20, `linear_upwind`; two meshes, 16 x 10 x 20 and 32 x 20 x 40.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| T1 the trap | 5 % of `Omega r`, as above | acceptance: "wrong velocity across its edge"; two controls | 30 % | 6 | code verification |
| C1 on the plane, for a made-up field that is linear in each half: face velocity and its normal gradient of both sides in one frame | equal within 1e-12 of `Omega r` | acceptance, "to rounding"; the condition is exact for it | 1e-15 | 1000 | code verification |
| C2 for a random field: volume flux, axial momentum and absolute angular momentum carried over the plane, from both sides, with air going either way; `upwind` and linear mean | 1e-12 relative | acceptance, "to rounding" | 1e-14 | 100 | code verification |
| E1 air at rest beside the turning half, closed (as T1, with the key): largest speed in the back half | at most 1 % of `Omega r` on the finer mesh, and at least 2.8 times smaller than on the coarser | the turning half errs by `d^2/8` of `Omega^2 r` in the radial balance, `d` the cell angle; second order less the usual half | 0.2 %; 4 | 5; 1.4 | code verification |
| E2 a solid-body vortex with axial flow, towards the room and from it | speed error in the back half at most 1 % of `Omega r` on the finer mesh, 2.8 times smaller than on the coarser | acceptance, "unchanged"; second order | 0.3 %; 4 | 3; 1.4 | code verification |
| E3 a free vortex, both ways | as E2 | as E2 | 0.4 %; 4 | 2.5; 1.4 | code verification |
| E4 a vortex `a r + b/r` with air going to the room at the inner and back at the outer wall | as E2 | acceptance, backflow and swirl | 0.4 %; 4 | 2.5; 1.4 | code verification |
| E5 E4 converged: mass and absolute angular momentum over the plane, both sides | 1e-10 relative at residuals of 1e-11 | acceptance; the residual | 1e-11 | 10 | code verification |
| P1 a fan passage of about 15 000 cells with a duct behind the hub, turbulent: the plane behind the hub end, against the whole in the rotating frame; `simplec` and `simple`, SST | torque 1 %, static rise 1 % of `rho (Omega r)^2 / 2` | E1 of [ADR 1435](1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md) | 0.5 %; 0.7 % | 2; 1.4 | solution verification |
| P2 as P1 with Spalart-Allmaras, `simplec` | the same limits, or the difference explained | as P1 | above 1 %: see below | | solution verification |
| X1 P1 continued from its restart file against one piece | bit-identical | the rule of [run control](../run-control.md) for steady runs | equal | exact | code verification |
| N1 every refusal of D5 and the trap's message | each at its key, by name | acceptance | all | exact | code verification |
| B1 cases without the key | `baseline_hashes` passes untouched; schema golden differs by added entries only | rule 3 | equal | exact | unchanged default output |
| D1 `docs_site` and the hosted checks of the pull request | pass | rule 7 | | | code verification |

**What the two frames do not share.** In the zone `upwind` pushes air at rest around the axis, a known fault of the relative form (ADR 0082, H1), which is why the exact checks use a second-order scheme. E1 is not zero to rounding for the same kind of reason: the turning half is not exact on flat cells. C1 and C2 are what is exact, and they test the plane alone. P1 also compares two discretisations of the duct, so its limits are not limits on the plane.

**Spalart-Allmaras** takes its production from the vorticity. In the rotating frame that is, as far as read, the relative one, which is `2 Omega` for air at rest. If so, the model answers differently on the two sides of the plane, and P2 will show it. That is a fault of the frame with this model and older than this item; it is reported and not repaired here.

**Planned mutations**, Windows and Linux: MU1 the sign of `Omega x r` is turned on both sides, C1 and E1 must fail (committed); MU2 it is left out on the room's side, C1 and C2 must fail; MU3 the edge inside the mesh is not reported, N1 must fail; MU4 a cylinder is accepted, N1 must fail.

## The hours

| Step | Job hours |
|---|---|
| T1 with its build | 0.4 |
| C1, C2, E1 to E5, N1 | 0.8 |
| P1, P2, X1: about 9 runs of 2000 to 4000 iterations | 1.5 |
| mutations, `baseline_hashes`, `docs_site`, two systems | 1.0 |
| **together**, of 4 | **3.7** |

If the hours run out, P2 falls first and `simple` in P1 second, and both are said to be missing. The checks of the pull request itself are not counted.

## Decision

- **Done**: T1 answered and its message in place, C1, C2, E1 to E5, P1, N1, B1 and D1 met, P2 met or explained, X1 met or restart refused, MU1 to MU4 caught.
- **Partial** otherwise, with what is missing named.

## Not covered

Runs in time, sliding, a cylinder as interface, more than one frame, the averaging of the wakes. The room sees the wakes stand still. Whether passage and room then come to rest is the question of F-1483. **No validation.**

## Open questions

None.

## Amendment 1 (2026-12-27): T1 answered; refuse, not warn; written before any run of the new code

**T1** (hosted run 52078847216 at e801177fd, 0.06 job hours). No error and no warning in any of the three cases.

| Case | Largest speed in the zone | Outside | Limit |
|---|---|---|---|
| wholly in the room's frame | none | 0 | 5 % |
| wholly in the zone | 0.8 % of `Omega r` | none | 5 % |
| zone ends inside the mesh | 36.6 % | **36.6 %** | 5 % |

Both controls hold and **the trap is shown**: air that should rest moves with more than a third of the speed of the rotor, the residuals fall to 1e-9, and the program says nothing.

**Decision: refuse.** The result is wrong however long the case runs, and it looks converged; a warning would be one line above a wrong answer. The refusal is made where the simulation is built (`open_edges` in `crates/rcfd-api/src/frame_change.rs`), so `validate_case` reports it as well, as VC120 at `sources.<name>.zone`, and names the key.

**What is right today and stays allowed**: a zone whose edge is made of boundary patches; a frame at rest; two zones of the same frame side by side; an edge at a solid, which turns with the frame; a frozen flow, which solves no velocity. An `mrf` zone solves the absolute velocity and is not concerned.

**Correction of the list of tests.** The search of the registration missed two that write a zone beside a frame. A second search took every file with `rotating_frame` and every form of `zone`. By reading, all stay green **without an edit**:

| Test | Why |
|---|---|
| `a0`, `a1`, `a2`, `t1` to `t4` of `rotor_rules_f1033` | the mesh `rotor_stator_360` has no inner face between rotor and stator (counted in its files: 0 of the inner faces); the zone ends at patches, so nothing is refused |
| `r06` of `region_roles_f1117` | its zone `b` does end inside the mesh, so the case gets one more diagnostic, VC120. It really has the fault. The test compares the roles, and of the diagnostics only VC260 |
| `b05` and `g5` of `setup_graph_f1076` | `b05` names a zone that does not exist and is refused for that, as before; `g5` has no mesh |
| `b05`, `b06` of `validate_case_f1032` and `validate_case_corrected_f1032` (missed before) | the zone does not exist, as above |
| `m7` of `mrf` | the frame covers the whole mesh |

The next hosted run runs the five files of `rcfd-mcp` to check this. No shipped case is concerned.

**D5 is wider than registered.** Also refused with the key: any second frame or `mrf` zone, not only one that touches; user functions, non-Newtonian and variable viscosity, electric fields, radiation, chemistry, lumped components, a mixing plane, `cosim`, a frozen flow; `solver.viscous_stress`, `solver.periodic_partner`, `solver.periodic_scheme` and the seam of the turbulence model other than their defaults. None of them was going to be tested.

**How the checks read their numbers.** The error of E1 to E4 is the largest error of the velocity vector over the cells outside the zone. Every case is also run wholly in the room's frame, without a limit, to tell an error of the plane from one of the mesh. C2 and E5 take the moment about the axis at the face centre; the cells of the sector are aligned across the plane, so the centres of both cells have the same `x` and `y` as the face. Where they are not aligned this holds to second order only, as it does for every inner face.

**The record of T1** is replaced in the test file, since the case is now refused: with the key it is E1, without it part of N1.

## Addendum 1 (2026-12-27): the exact checks

Hosted run 52081426825 at 5551374e3, 0.61 job hours, 0.67 of 4 in all. Every limit is met. Errors are in parts of `Omega r` at the outer wall, largest over the cells outside the zone.

| Check | Limit | Measured | Met |
|---|---|---|---|
| C1 face value; normal gradient | 1e-12 | 3e-16; 4e-15 | yes |
| C2 volume, axial and angular momentum, `upwind` and linear mean | 1e-12 | 1e-15 | yes |
| E1 air at rest | 1 %; ratio 2.8 | 0.05 %; 3.9 | yes |
| E2 solid vortex, to the room and from it | 1 %; 2.8 | 0.19 %; 3.9, both ways | yes |
| E3 free vortex, both ways | 1 %; 2.8 | 0.36 %; 3.7 and 3.8 | yes |
| E4 with backflow | 1 %; 2.8 | 0.22 %; 3.8 | yes |
| E5 balances over the plane | 1e-10 | equal in the 13 digits printed | yes |
| N1 fourteen refusals, the trap, three set-ups that stay allowed | each by name | all | yes |

**The plane costs accuracy in the room, though within the limits.** The same flow wholly in the room's frame has 0.07 % in E2 and 0.11 % in E3, a third of the error with the plane. The zone itself has the same 0.19 % and 0.43 %, so the likely source is the relative form in the zone, whose error the air carries over. Both fall with the square of the cell size.

The momentum equation comes to rest in every case, so the failure of ADR 0082 does not show. The runs ended at their 4000 iterations, since the pressure residual stays at 1e-10 to 6e-9, above the 1e-11 that was asked for. The same flows in one frame do that too.

**Existing tests.** `rotor_rules_f1033`, `region_roles_f1117` and `setup_graph_f1076` pass unedited. `validate_case_f1032` and `validate_case_corrected_f1032` failed for a fault of the hosted job: it did not build the programs `rcfd` and `rcfd-runner` that these tests start ("rcfd missing", `common/mod.rs`, line 147). They say nothing about the change; the checks of the pull request run them.

## Amendment 2 (2026-12-27): the fan passage of P1, P2 and X1, written before their run

- **The fan** is `ComputerFan::default()` at its design flow of 0.065 m^3/s and 3000 rpm on mesh C of [ADR 1397](1397-f1324-registration-convection-scheme-of-the-computer-fan.md), cut at the end of the hub, with a duct of 60 mm behind it about a shaft of half the hub radius that turns with the rotor. The plane stands 10 mm behind the hub. This fan comes to rest with `upwind`, which the small fan does not do everywhere.
- **About 50 000 cells and not 15 000**: this mesh is known to pass the quality gates, a new coarse one is not.
- **The outlet** takes `radial_equilibrium_outlet`, which sees the absolute swirl in both cases, and `simplec` runs with `solver.simplec_boundary_compensation`.
- **End of a run**: from 2000 iterations on, once torque and static rise range over at most 1e-4 of 0.0136 N m and of `rho (Omega r)^2 / 2` in the last 500; at the latest after 3000. The means over these 500 are compared. Limits as registered.
- **Stop rule**: the residual of the momentum equation at 2000 iterations, below 1e-3, is asserted in every run.
- **X1**: the run with two frames is stored at its end and 20 more iterations are compared bit by bit. Spalart-Allmaras has no restart file in any frame, so X1 is for SST and laminar flow.
- **Hours**: at most 2.2 job hours, 2.9 in all, which leaves 1.1 for the mutations.
- **Heavy tests**: E1 to E5 on two meshes took 29 minutes and are now records (`#[ignore]`, rule 7). `e1_e4_e5_on_the_coarser_mesh`, C1, C2 and N1 stay as fast tests on the same code.

## Addendum 2 (2026-12-27): the first passage says nothing about the plane

Hosted run 52086807007 at 90dda0b37, 0.50 job hours, 1.17 of 4 in all. The fast tests pass. The heavy test ended at the stop rule of amendment 2, but **in the control**, the case in one frame without the plane. The case with the plane did not run.

| P1 `simplec`, one frame | Value |
|---|---|
| cells | 72 243; amendment 2 said about 50 000, which was a wrong estimate |
| iterations, time | 3000 in 1545 s |
| residual of the momentum equation from iteration 250 on | 1.3e-3 to 3.3e-3, not falling; 1.68e-3 at 2000, limit 1e-3 |
| torque, mean over the last 500 and range | 1.23973e-2 N m, 2.1e-6 |
| static rise, the same | 36.83 Pa, 0.35 |

**The control was unsuited; the method has not failed.** Amendment 2 took the default fan because it comes to rest with `upwind`. That is on record for a hub that runs through the outlet, not for a hub that ends in front of a thin shaft. The air behind a blunt hub can swing, as [ADR 1563](1563-f880-registration-fan01-with-the-hub-end-and-the-diffuser-of-the-rig.md) saw. Nothing is known yet about a passage with the plane.

## Amendment 3 (2026-12-27): a control that is known to come to rest, written before its run

**The record.** Run A/U with the key, hosted run 52048589632 of item F-1451 (its ADR 1590, addendum 4, still on its own branch): `ComputerFan::rom_reference()` at 0.01836835 m^3/s and 3000 rpm in one frame, mesh A of ADR 1427 with 41 108 cells, `upwind`, `simplec` with `solver.simplec_boundary_compensation`, SST. It comes to rest at residuals below 1e-10, with 2.91493e-3 N m on the wall, 15.471 Pa static and no backflow at the outlet.

**What is taken over, and what is not.** Fan, operating point, fluid, inlet, outlet, scheme and the counts of the mesh are those of the record. Its mesh has no layer of cells on a plane between the blade and the outlet, so the set-up cannot be identical:

- The passage ends at the end of the frame, 40 mm in front of the record's outlet, and `mesh.fan.rear_z` goes on from there with plane layers to the same outlet. The plane stands 10 mm behind that end, as before.
- `rear_z` asks for a shaft thinner than the hub. It gets 0.97 of the hub radius, a step of 0.65 mm in place of 10.75 mm, the smallest that holds the wall cells.

So **the record is a reason to expect rest, not the control itself**. The control is still the same case in one frame, run in the same job. Its distance from the numbers of the record is printed and stated, without a limit.

**Limits and rules.**

- P1, P2 and X1 keep their limits. The residual limit stays at 1e-3 at 2000 iterations, and the end of a run stays as in amendment 2; the scale of the torque is now 0.0029 N m, that of this fan.
- One rule is stricter: a run that reaches 3000 iterations with a range above 1e-4 of the scales does not count as at rest either.
- A control that does not come to rest ends its pair: nothing is said about the plane there. If the control rests and the case with the plane does not, that is the failure of ADR 0082 and the item stops, as registered.
- P2 is a test of its own, runs last, and starts only if the job is less than 75 minutes old.

**If this control swings too**, the two frames are compared by means and ranges, on the set-up of run 52086807007 taken unchanged from 90dda0b37, so that its numbers can serve as the control. The case with the plane then runs 3000 iterations and the means over the last 500 are compared. A difference within the control's own swing, 0.35 Pa and 2.1e-6 N m, **cannot be seen**: that reads "no difference larger than the swing", not "equal". A larger one is a visible difference and is stated as such. P1 then counts as not met, since its case never came to rest, and the item ends as partial.

**Hours.** This job: about 1.3 to 1.8, ended by the clock at 1.83, so at most 3.0 of 4 in all. The mutations get the remaining 1.0.

## Addendum 3 (2026-12-27): the second control blew up; P1 and P2 have no answer

Hosted run 52094520740 at be57a7522, 1.84 job hours, 3.0 of 4 in all; stopped by the clock. The fast tests pass. The heavy test never got past its **control**, one frame and no plane:

| P1 `simplec`, one frame | Value |
|---|---|
| cells | 79 648 (41 108 in front of the end of the hub and 38 540 behind it); expected were about as many as the record's 41 108 |
| at 250 iterations | torque 3e75 N m, static rise -5e81 Pa, residual 0.76 |
| at 500 iterations | torque 9e176 N m, static rise -2e184 Pa, residual 0.81 |
| after that | no further line in about 100 minutes |
| case with the plane, X1, `simple`, P2 | not run |

**The control neither settled nor swung: it blew up within 250 iterations.** The estimate of 1.3 to 1.8 hours is not what failed, since there was no solution to time; the cell count behind it was wrong as well, by a factor of two.

**Two faults of the test, mine.** It asked `failure()`, which reports user functions, and not `diverged()`; and it printed values of 1e75 and went on. The guard of a steady run is on by default, so by its description the right question would have ended the run early and saved most of the 1.84 job hours; that is read, not tried.

**Not known:** why this case blows up. It differs from the settled record by the end of the hub with its step of 0.65 mm, by the mesh behind it, and by starting without a stored state. None of these was tested alone. Nothing is said about the plane: it was not in the case.

## Amendment 4 (2026-12-27): the passage leaves this item, written before the checks of the pull request

- **P1 and P2 are not run again here.** About one job hour is left. The comparison by means that amendment 3 holds ready needs about 0.55 of it, would leave too little for the mutations and could by its own rule not end better than "not met". Two set-ups without a control at rest are a reason to find the control first. P1 and P2 become a follow-up. By the decision rule the item ends as **partial**.
- **The code of P1, P2 and the old X1 is taken out of the test file.** A record that cannot pass is no record; it stays readable at be57a7522.
- **X1 anew, small**: a solid vortex between turning walls over the plane, 16 x 10 x 20 cells, SST, `simplec` and `simple`; 60 iterations, stored, 20 more against 20 from the file. Limit: the same bits in velocity, pressure and flux; the largest speed below 2 `Omega r`. It is a test of the restart and no evidence for turbulent accuracy.
- **`simple`**, which only P1 would have covered: E1 and E4 on the coarser mesh and E5 also run with it, with the limits of the fast tests, 1 % of `Omega r` and 1e-6.
- **Mutations**: MU1 is committed and runs in the checks of the pull request. MU2 to MU4 need one more hosted run and are not run yet.

## Addendum 4 (2026-12-27): the state at the draft pull request

| Check | Result |
|---|---|
| T1 the trap; its refusal, VC120 at `sources.<n>.zone`, names the key | shown; in place |
| C1, C2, E1 to E5, N1 | met (addendum 1, run 52081426825, `simplec`, laminar) |
| `simple` in E1, E4, E5 on the coarser mesh; X1 anew | with the checks of the pull request |
| P1, P2 | **not met: no control came to rest**; nothing known about a passage |
| B1, D1, the two files of `rcfd-mcp` | with the checks of the pull request |
| MU1 | with the checks of the pull request |
| MU2, MU3, MU4 | not run |

**Deviations.** Three times the set-up of P1 was wrong in what I expected of it: the cell count twice, the rest of the default fan with a hub that ends, and the divergence question of addendum 3. Together the two passages cost 2.3 of the 3.0 job hours and gave no answer. E1 to E5 are ignored records; fast forms of E1, E4 and E5 stay in the suite. X1 changed its case, E1 and E4 gained `simple` (amendment 4).

**Not run:** any passage with the plane; any turbulent accuracy check over the plane; MU2 to MU4; Windows before the checks of the pull request.

**Decision by the rule: partial.** P1 is not met. The refusal of the trap stands on its own.

**Existing tests edited:** none. **Clean room:** open sources only.

Actual size: partial; 4; 4; 0; 420000

### For the lead: roadmap entries

Status: partial

> ADR 1612, 2026-12-27, partial: a `rotating_frame` zone that ends inside the mesh ran silently wrong (36.6 % of `Omega r` in air at rest) and is now refused. With `sources.<n>.frame_change = true` the plane changes the frame: laminar vortices, air at rest and backflow pass within 0.4 % at second order, mass and angular momentum in equals out to rounding. No passage with blades was solved: both controls without the plane failed.

Gap: no passage with blades has been solved over the plane, with `simplec` or `simple`, SST or Spalart-Allmaras. The two controls in one frame failed: one swings, one blows up. Turbulent accuracy over the plane is not shown.

Follow-up: a passage with a hub that ends and a control at rest, then P1 and P2. F-1483 needs it first.

## Addendum 5 (2026-12-27): where the edge is cut

The job `plan` of pull request 1472 was red: the change of the last line of `mesh_in_place` took away the context of an existing patch, `refine_built_mesh_f1099.mutation.patch`. `built.rs` and `build_mesh` are again as on main, and the cut is the last step inside `mesh_transform::apply`. By reading, not by a run: that function has two callers, `build_mesh` (generated and file meshes, also refined ones) and `mesh_in_place` (the coarse mesh in the place of a built file), and both called the cut directly after it before, so the order is the same. In `mesh_in_place` the recipe is built first, but it holds the mesh section and `nu` alone, so nothing is cut there and the edge is cut once.

## Amendment 5 (2026-12-27): `simple` runs away in E1; the control, written before its run

In the checks of pull request 1472 (Windows, tests shard 3) E1, E4 and E5 on the coarser mesh hold with `simplec`. With `simple` E1 ends at 1e95 after 1000 iterations; E4 with `simple` was not reached.

**By reading.**

- The cut faces are a periodic pair for the pressure equation: one coefficient for both sides (`coupled_gamma`), implicit, the same under `simple` and `simplec`. The added velocity is a constant per face and does not depend on the algorithm. Nothing in the code of the plane asks which algorithm runs.
- The relaxation does not follow the algorithm either: `solver.alpha_u` is 0.9 and `solver.alpha_p` is 1.0 unless the case sets them, and the schema itself says "SIMPLE: ~0.3, SIMPLEC: 1.0". Amendment 4 only changed the word `simplec` to `simple`, so `simple` ran with the pressure relaxation of `simplec`. `simple` without relaxation of the pressure is known to run away.

So the suspicion is the set-up and not the plane. That is not shown until the same flow without a plane has been run.

**The control**, coarser mesh, `simple`, at most 4000 iterations, ended when `diverged()` says so:

| Flow | Set-ups |
|---|---|
| E1 | wholly in the turning frame; with the plane |
| E4 | wholly in the room's frame; wholly in the turning frame; a cut pair whose frame stands still; with the plane |

each with the relaxation 0.9 and 1.0 (as run) and 0.7 and 0.3 (the value of the schema for the pressure). The flow of X1 with `simple` is run without and with the plane at 0.9 and 1.0.

**Reading.**

| Found | Said |
|---|---|
| without a plane it runs away too at 0.9 and 1.0, and at 0.7 and 0.3 the plane holds the limits of the fast tests | not the plane; the set-up of amendment 4 was wrong |
| only the set-ups with a pair run away, at either relaxation | the pair, or the change of frame if the pair at rest holds: cause to be found, else `simple` is refused by name |
| anything else | stated as found, no decision |

No limit is changed. The test is not changed before the lead has read the result.

## Addendum 6 (2026-12-27): one existing test file edited, with the maintainer's approval

`crates/rcfd-api/tests/motion_diagnostics_f1077.rs` has three frames that end inside the mesh: the seed "MO005 a frame" of `n1_each_new_code_fires_on_its_seed_which_runs`, which failed in the checks of pull request 1472, and two cases of `n2_the_clean_neighbours_give_no_mo_code`. The search of amendment 1 missed them.

The maintainer approved the edit on 2026-12-27 (point 42 of the lead's list; patch with sha256 60d856d2647d6a90ea8897131278f90470f7b30edbb78a3d978dc108817a133a, applied unchanged). The three frames now cover a whole mesh of the same box. In the seed the axis stands at [2, 0, 0], outside that mesh, and the expected region is "whole" in place of "rotor". MO005 is still tested for a frame. No other expectation changes. This replaces "Existing tests edited: none" in addendum 4. The edit was compiled; it runs first in the checks of the pull request.

## Addendum 7 (2026-12-27): `simple` runs away without the plane too

Run 52135994447, the control of amendment 5, coarser mesh. The errors are the largest ones in parts of `Omega r`; the limit of the fast tests is 1 % outside the zone.

| Flow | Set-up | 0.9 and 1.0 | 0.7 and 0.3: error in the zone, outside |
|---|---|---|---|
| E1 | wholly in the turning frame | diverged, iteration 12 | 0.74 %, no room |
| E1 | with the plane | diverged, iteration 12 | 0.76 %, 0.21 % |
| E4 | wholly in the room's frame | diverged, iteration 13 | no zone, 0.36 % |
| E4 | wholly in the turning frame | diverged, iteration 13 | 1.12 %, no room |
| E4 | a pair at rest | diverged, iteration 14 | no turning zone, 0.83 % |
| E4 | with the plane | diverged, iteration 15 | 1.13 %, 0.82 % |

All six runs at 0.7 and 0.3 went to 4000 iterations without divergence, with residuals of 7e-8 and below; they did not reach the tolerance of 1e-11.

**By the first row of the reading rule: not the plane; the set-up of amendment 4 was wrong.** `simple` at the default pressure relaxation of 1.0 runs away in these flows in one frame as well. In the zone E4 has 1.1 % with and without the plane, so that error is not made by the plane; the limit has always been read outside the zone.

**Not answered: the flow of X1.** The run ended with a failure there: the case has no speed from which the start value of k could be derived, and is refused at `turbulence.k_initial`. The test X1 in the pull request leaves out the same line, so it cannot pass as it stands. That is a second mistake of amendment 4. The balances of E5 were not evaluated in the control.

## Amendment 6 (2026-12-27): the set-up of `simple` and of X1, written before their next run

- `simple` runs with `alpha_u = 0.7` and `alpha_p = 0.3` in E1, E4, E5 and X1. `simplec` keeps its defaults.
- X1 gets `k_initial = 0.015` and `omega_initial = 15`: 5 % of `Omega r` as turbulence, and ten times the viscosity as eddy viscosity.
- No limit, mesh, number of iterations or row changes: 1 % outside the zone and 1e-6 for the balances after 1000 iterations; the same bits, no divergence and a speed below 2 `Omega r` in X1.
- `docs/case-schema.md` says that `simple` needs `alpha_p` below its default. The default itself stays; it belongs to every case with `simple` and not to this item.

The corrected tests run first in the checks of the pull request.

## Addendum 8 (2026-12-27): X1 is missed with `simple`

Run 52144327031, tests shard 1, Windows, 80 iterations from rest.

| Algorithm | Same bits after the restart | Diverged | Largest speed, limit 2 `Omega r` |
|---|---|---|---|
| `simplec` | yes | no | 1.62 |
| `simple` | yes | no | **2.08: missed** |

**The limit stays and the row is a miss.** Amendment 4 set the 2 as a guard, so that equal bits of a run that blows up do not count. It gave no source for the number, and none exists: it says nothing about a restart.

**The number is not explained.** The exact flow is a solid vortex with a largest speed of 0.5 `Omega r`, so both runs are three to four times above it at iteration 80. That can be the way from rest to the solution at a low viscosity, or a fault at the plane. The control that amendment 5 planned for this flow never ran (addendum 7), so neither is shown.

## Amendment 7 (2026-12-27): the control of X1, written before its run

The flow of X1 with `simplec` and with `simple` at 0.7 and 0.3, same mesh and start: wholly in the room's frame, wholly in the turning frame, and with the plane. At most 4000 iterations; the largest speed is printed at 80 iterations, over the run and at the end, with the residuals and the error against the vortex.

| Found | Said |
|---|---|
| a run without the plane also passes 2 `Omega r` with `simple`, and with the plane the speed at the end is at most 0.1 `Omega r` above the larger one of the two without it | the way from rest, not the plane; the guard had no basis |
| only the run with the plane passes 2 `Omega r`, or its end lies further off | a fault or a weakness of the plane with SST: cause to be found, no merge before |
| anything else | stated as found, no decision |

X1 is not changed before the lead has read the result. The miss stays recorded in every case.

## Amendment 8 (2026-12-27): how the control of X1 is read, written before its run

This replaces the table of amendment 7 and adds a fourth set-up.

**Runs**, each with `simplec` and with `simple` at 0.7 and 0.3, up to 4000 iterations, in one hosted run: wholly in the room's frame; wholly in the turning frame; a cut pair whose frame stands still; with the plane. The first two are the control. The third tells the pair from the change of frame.

**Printed** every 5 iterations up to 100, every 50 up to 500, then every 500: the largest speed in parts of `Omega r`, its radius and `z`, its distance from the plane in cells, and both residuals. At the end: the peak of all iterations and where it was, the largest speed of the last 500 iterations, and the largest error against the vortex.

**Words.** The speed is that of the stored field, as X1 reads it; the exact one is 0.5 `Omega r` in every frame. "Alike": the peak with the plane is at most 1.25 times the larger peak of the two controls with the same algorithm. "Stays": the largest speed of the last 500 iterations with the plane is more than 0.1 `Omega r` above the larger one of the two controls, or the run diverges and the controls do not. Both numbers are my choice, for reading only; no check rests on them.

| Outcome, for each algorithm | Meaning |
|---|---|
| alike, and does not stay | start-up of the case, not of F-1484. The guard of 2 `Omega r` had no basis; the miss stays recorded, and the lead decides about the assertion |
| larger with the plane, and stays | a fault of F-1484, to be corrected before a merge. If the pair at rest does the same it lies in the pair, otherwise in the change of frame. A peak within two cells of the plane supports this; one elsewhere is stated |
| larger with the plane, but dies out | start-up that the plane makes stronger. The solution is not wrong; the peak and its place are recorded as a limit of the plane, and the lead decides |
| alike, but stays | the plane keeps a higher speed at the end: a fault, as in the second row |
| a control diverges, or its own last 500 iterations stay above 1 `Omega r` | the flow has no steady solution to be compared with. It says nothing for or against the plane, and X1 needs another flow |

If the two algorithms fall in different rows, each is stated for itself and the worse one decides about the merge.

## Addendum 9 (2026-12-28): the control of X1

Hosted run 52191357871, Linux, commit 3c91644c9 of the gate branch, 4000 iterations each. No run diverged and none reached the tolerance of 1e-11. Speeds and errors in parts of `Omega r`; the exact largest speed is 0.5.

| Algorithm | Set-up | At 80 | Peak, iteration | Largest of the last 500 | Largest error at the end | Residuals at the end |
|---|---|---|---|---|---|---|
| `simplec` | room's frame | 0.47 | 0.47, 1456 | 0.47 | 0.055 | 4e-6, 8e-10 |
| `simplec` | turning frame | 2.06 | **2.51**, 1867 | 2.33 | 1.75 | 0.16, 0.022 |
| `simplec` | pair at rest | 0.52 | 0.56, 858 | 0.56 | 0.23 | 0.018, 2e-4 |
| `simplec` | plane | 1.62 | 2.10, 825 | 2.05 | 1.11 | 0.060, 0.009 |
| `simple` | room's frame | 0.46 | 0.47, 3600 | 0.47 | 0.050 | 1e-6, 2e-9 |
| `simple` | turning frame | 1.90 | **2.20**, 1612 | 2.05 | 1.48 | 0.074, 0.076 |
| `simple` | pair at rest | 0.45 | 0.59, 3013 | 0.59 | 0.23 | 0.007, 5e-4 |
| `simple` | plane | 2.08 | 2.11, 78 | 1.46 | 1.12 | 0.009, 0.030 |

**Outcome by amendment 8, both algorithms: the fifth row.** The control in the turning frame stays above 1 `Omega r` in its last 500 iterations. The flow has no steady solution in that frame to be compared with. The run says nothing for or against the plane, and X1 needs another flow. "Start-up" is not the outcome: the speed does not die out.

**What the numbers show beside that.**

- A speed above 2 `Omega r` needs no plane: the turning frame alone gives a higher peak than the plane, with both algorithms.
- With the plane the peak is at the outer wall, 8.5 cells from the plane, inside the turning zone.
- Why the turning frame swings here and the room's frame does not is not known. It is the same flow.

**A finding about the pair.** With the frame at rest the cut changes no velocity, yet the largest error is 0.23 against 0.05 without a cut, the residuals stop at 1e-2, and the fastest cell lies beside the cut. In the laminar flow E4 the same cut was right within 0.83 %. So a cut pair is not neutral with SST in this flow. The registered words call it "alike" and "does not stay"; by those it is no fault, but the excess of 0.09 and 0.11 at the peak is close to the number I chose, and the error is not small. The cause is not known. It lies in the pair and not in the change of frame, and it adds to the gap: **turbulent accuracy over the plane is not only not shown, there is a sign against it.**

X1 stays recorded as missed: 2.08 against 2 `Omega r`. The bits after the restart are the same in both algorithms.

## Amendment 9 (2026-12-28): laminar only, and a new flow for X1, written before their run

The lead agreed after reading addendum 9.

**Every turbulence model is refused** beside `frame_change`, at `turbulence.model`. The message says why (with SST the cut itself changed the flow, with the frame at rest) and what works (laminar, or one frame for the whole mesh). This narrows D5. N1 gets the rows `k_omega_sst` and `spalart_allmaras` and checks the words. Spalart-Allmaras was never run over a cut; it is refused because nothing speaks for it.

**X1 with another flow.** The flow is that of E4, the vortex with backflow, laminar, 16 x 10 x 20 cells, `simplec` at its defaults and `simple` at 0.7 and 0.3. In run 52135994447 `simple` brought it to residuals of 1e-5 in 300 iterations, with and without the plane.

- 60 iterations, stored, 20 more against 20 from the file. **Limits as before:** the same bits in velocity, pressure and flux; no divergence; the largest speed below 2 `Omega r`.
- **Control in the same test:** the flow without the plane, wholly in the room's frame and wholly in the turning frame, 600 iterations. It has settled when it has not diverged and its largest speed ranges over at most 1e-3 `Omega r` in the last 100. The plane's run goes on to 600 too, and its peak and range are printed without a limit.
- **When a control does not settle the row is not judged.** The test then fails and says so. It does not count as passed.
- I expect about 1.2 `Omega r` with the plane, from the exact flow in the turning frame.

**The earlier miss stays:** X1 with SST and `simple`, 2.08 against 2 `Omega r`, run 52144327031. The new X1 is another flow and does not answer it.

**Decision: partial, laminar only.** The gap names SST at the cut pair.

## Addendum 10 (2026-12-28): whom the cut pair could hit beyond this item, by reading only

**It is the machinery of main.** The cut makes two patches of the kind `Cyclic` that name each other, as `set_periodic` does. With the frame at rest the value that is added to the velocity is zero, so what remains is the condition `Periodic`. The same pair serves the periodic boxes, the seams of the sector meshes, `mesh.periodic_pairs`, and the seams and wrap patches of a sliding sector. `mesh.interfaces` is not among them: it joins two blocks with inner faces.

**What differs between a pair and an inner face with SST, steady, at the defaults:**

| Term | At a pair | Switch today |
|---|---|---|
| eddy viscosity of momentum, k and omega at the face | each side takes that of its own cell, so what leaves one side need not enter the other | `turbulence.periodic_seam.diffusivity = "pair"`, also steady |
| momentum convection with `linear_upwind` | the central value, no non-orthogonal correction | `solver.periodic_scheme = "internal"`, transient only: refused with `simple` and `simplec` |
| `simplec`: the off-diagonal part of the pressure coefficient, and the coefficient of a body force in the face flux | those of the own cell, without the partner | in the library only (`coupled_offdiag_in_h1`, `coupled_body_pair_mean`) |
| partner's velocity, k and omega | from the iteration before | `solver.periodic_partner = "implicit"`, transient only |
| gradient of the velocity by least squares, for `linear_upwind` | reads the mean at the face, not the cell across | `solver.periodic_gradient = "partner_cell"`, also steady |

**What does not differ:** the gradients of k and omega (Green-Gauss with the same mean on this mesh), hence the cross diffusion and the blending functions as formulas; the production, which reads the velocity gradient with the same mean; and the wall distance at this cut, because it is measured to all wall faces of the mesh, wherever the cells are joined.

**Wall distance at a true seam is another matter.** On a mesh at rest SST measures it without the images of the walls across the seam; only the sliding model adds them. Where the nearest wall lies across a seam, as a blade close to it can, the distance is too large. That is a second question and does not explain the number here.

**Whom it could hit:** steady and transient SST on a sector, a periodic box or `mesh.periodic_pairs`, most of all steady runs, which can switch only the first and the last term. How large it is there is not known. The 0.23 `Omega r` comes from one flow, whose exact solution has no flow through the cut and which the same solver does not hold in the turning frame at all. Sector and annulus agree below 1e-8 with the switches set (ADR 1357), so for a transient sector the known terms are all there are. Which of them makes the 0.23 is for the item below; none is shown.

**Proposed item, "A cut pair at rest changes a k-omega SST flow"** (the lead has set aside F-1627 and ADR 1708): its text is in the proposal of this ADR.

## Addendum 11 (2026-12-28): the cause named in addenda 9 and 10 was wrong

**The 0.23 is made neither by the pair nor by SST.** The diagnosis of F-1627 (its record 1708 is on branch `f1627-seam-sst`) ran the flow of addendum 9 on the uncut mesh: 0.234 `Omega r` as soon as a `rotating_frame` source with the speed zero is present, 0.055 without one. Laminar the same, and an `acceleration` source of zero does it too. With the cut and
without a source the error is 0.055, as on the uncut mesh. The row "pair at rest" of addendum 9 had both, a cut and a source at rest, and I read the difference as the cut's.

**What the sources share** is the flag `wall_pressure_trapezoid`: at every wall of the mesh the pressure is set so that its slope in the wall cell equals the body force there. Where the force is zero but the air turns along a curved wall, the slope `u^2 / r` is missing. That this flag is the cause is by reading; it has no key. It gets its own item, F-1635.

**So these words fall:** in addendum 9 "a cut pair is not neutral with SST in this flow" and "there is a sign against it"; in amendment 9 the reason given in the message; in addendum 10 the last two paragraphs, as far as they lead the 0.23 back to the pair. The table of addendum 10 stands as a reading of the code. The pair has an error of its own, smaller and with every model; the record of F-1627 has the numbers.

**The refusal of the turbulence models stays, for another reason:** none has been checked beside `frame_change`. The message, the row in the documentation and the gap say so now.

## Amendment 10 (2026-12-28): are E1 to E5 and X1 touched by the idle source, written before the runs

**They carry the flag, and one of their controls does not.** With `frame_change` the source sets the flag for the whole mesh, the room included. The control "wholly in the room's frame" has no source and so no flag; the control "wholly in the turning frame" has it. So the flag can be part of the error that E1 to E4 show outside the zone. Two numbers point there: addendum 1 has 0.19 % in E2
with the plane and 0.07 % in the room's frame, and addendum 7 has 0.83 % in E4 for a pair at rest and 0.36 % in the room's frame.

**The limits are not in doubt.** E1 to E4 are held against exact solutions, with the flag on, so what it does is inside the 0.05 to 0.36 % measured. E5 is a balance and X1 compares bits of two runs of the same case; neither asks how right the flow is.

**Runs, to say how much of the error is the flag's:** `docs/investigations/f1484-idle-source/still.py`, a local program (not a commit of main), the uncut sector wholly in the room's frame, without a source and with a rotating frame of speed zero in the lower half; E1, E2 and E3 both ways, E4; `simplec` on both meshes, `simple` (0.7, 0.3) on the coarser.
**Reading:** largest error above half the length, as in the tests. If the idle source brings it from the value of the room's frame to that of the plane within a quarter, the flag explains what addendum 1 called the cost of the plane. If it adds less than a tenth of the value with the plane, these flows are not touched. Between the two the share is given. I expect E1 untouched, since nothing turns in the room, and E2 to E4 touched.

**Shorter runs, written after the first seven and before the others:** in the three runs of E2 and E3 on the coarser mesh looked at, the residuals had stopped falling by iteration 500, at 1e-11 (velocity) and 3e-10 (pressure), so the 4000 of the tests add nothing. The runs now end at 1000. All are done with that; one counts when its residuals are below 1e-7.

## Addendum 12 (2026-12-28): E2 to E4 are touched, their limits hold; E1, E5 and X1 are not

36 local runs. Largest error in the upper half, in parts of `Omega r`, coarser / finer mesh, `simplec`. "With the plane" is the hosted run of addendum 1; for the coarser mesh it is the finer value times the ratio given there.

| Flow | Room's frame, no source | The same with an idle source | With the plane |
|---|---|---|---|
| E1 | 0 / 0 | 0 / 0 | 0.20 / 0.05 % |
| E2 | 0.26 / 0.07 % | 0.74 / 0.19 % | 0.74 / 0.19 % |
| E3 | 0.42 / 0.11 % | 1.31 / 0.35 % | 1.3 / 0.36 % |
| E4 | 0.56 / 0.15 % | 0.94 / 0.25 % | 0.84 / 0.22 % |

`simple` on the coarser mesh is the same within 0.04 %. Both ways of E2 and E3 agree within 0.01 %. Two of the 36 runs, one direction each of E2 and E3 on the finer mesh, ended at residuals of 7e-7 and 2e-7 and do not count by the rule; the other direction does and gives the same numbers.

**By the rule of amendment 10 the flag explains the whole difference in E2, E3 and E4** (within a quarter: 0, 3 and 12 %). So "the plane costs accuracy in the room" in addendum 1 was a wrong reading, and so was the likely source named there: **it is not the plane and not the relative form, but the wall pressure that every rotating frame sets.** Without it the plane should cost nothing measurable in E2 and E3; that is not shown until F-1635 has a repair.

- **E1** is not touched: the air in the room is at rest. Its 0.05 % come from the turning half.
- **E2 to E4** are touched. The limits (1 %, ratio 2.8) were met with the flag on, against exact solutions, so they stand. The error falls with the square of the cell size with the flag too (ratios 3.7 to 3.9).
- **E5** is a balance of what leaves one side and enters the other, from one solution. An error in that solution does not enter it.
- **X1** compares two runs of one case bit by bit. Of its two controls the one in the turning frame has the flag and the one in the room's frame has not. They need only settle, each by itself, and are not compared with each other, so the flag does not change what X1 says. I did not run X1 for this.

**What it means for a user:** the flag acts on the whole mesh, also in the room. At a low viscosity, where wall layers are thin for the mesh, it made 0.055 into 0.234 (addendum 11). That limits `frame_change` as it does any rotating frame on main that covers part of a mesh in which air turns along a curved wall.

The three texts are changed: the refusal at `turbulence.model`, the row in `docs/case-schema.md` and the gap in the proposal. The proposal no longer asks for the item on the cut pair, which is F-1627. The test N1 of this branch, not yet on main, looks for the new words.
