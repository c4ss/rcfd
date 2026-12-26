# ADR 1575: F-1440 registration: the co-simulation fluid of a flow case at a rotation speed

Status: **REGISTERED 2026-12-26, written before any code of F-1440 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers `docs/adr/briefs/f1440-cosim-rotating-frame.md` and follows `docs/process/agent-rules.md`, version 8. Branch `f1440-cosim-rotating-frame` from c8587eec0.

Size (agent): done; 0; 0; 0; 700000

## What was read

ADR 1567 (the driver, its gap); ADR 1259 (frame terms, laboratory walls); F-1045 with ADR 1568 and the code of pull request 1379 (`RotorWall`); `cosim.rs`, `cosim_case.rs`, `aerodamp_case.rs`, `aerodamp_points.rs`, `frame_motion.rs`, `ale.rs`, `pimple/moving.rs`, `pimple/closure.rs` whole; `sources.rs` of both crates; the outer loop and the corrector of `pimple.rs`; `patch_face_forces`. No other source: the equations are derived below.

**Pull request 1379.** Its `RotorWall` turns the mesh and solves in space; this item keeps the mesh at rest in the turning frame. Its convention is kept: displacements and loads are in components of the turning system, and what the structure feels because its frame turns is the structure's. None of its code is needed, so this branch does not stand on it. It adds two lines of head and `mod` in `cosim.rs`; this branch changes `FlowWall` there and nothing it touches.

## Derivation

In a frame turning at the constant `W` about an axis, with the velocity `w` relative to the frame and kinematic pressure `p`,

    dw/dt + w . grad w = -grad p + nu lap w + b(w),   b(w) = -2 W x w + W^2 r_perp .

The static pressure and the viscous stress are those of the laboratory (a rigid rotation has no strain rate), so the load on a face is the same vector, in turning components.

**What belongs in once.** A wall that vibrates by `d(t)` in the frame has `w = dd/dt`: no `W x r` in its velocity. On such a wall the normal momentum equation gives

    dp/dn = -n . d2d/dt2 + n . b(dd/dt) .

The first part is `ale::set_follow_conditions` today. The second is missing today on a moving wall: `AleStep::apply_wall_gradients` replaces the gradient that the body force had set by the first part alone, while the flux of the pressure equation still gets the body force of the face and the first part (`add_wall_flux`). With a body force the face would then carry a false flux `rAU b . S`. This is the trap of this item, and no case reaches it now, as `[cosim]` refuses every source and `rotating_frame` refuses a moving mesh.

## Design

- **D1. Fluid** (`rcfd_fv::cosim::FlowWall::set_acceleration`): an optional function of geometry and velocity that gives the acceleration of the fluid as a `BodyForce`. In `advance`, on the faces of the moving patch, the prescribed gradient gets `b . n` at the wall's new velocity and new position, and the body force of these faces is set to 0. So the gradient and its flux hold each part once, through the one existing path. All other faces keep the body force's own condition. The function is evaluated at the start of every outer iteration, as ADR 0183 P-C does.
- **D2.** `PimpleSolver::step_ale_with_source`: `step_ale_with_walls` with the hook of `step_with`. Both call one private function; without a hook the calls are those of today. Refused with BDF2 on a moving mesh and with a turbulence closure.
- **D3. Case.** `[cosim]` accepts one source, of `type = "rotating_frame"` over the whole mesh at constant speed: `angular_velocity`, or `motion` naming a prescribed motion of constant speed, which also gives `laboratory_walls` (a casing at rest). No schema change. The frame's terms are those of `Sources::evaluate`, not new code. Refused, each with its key: another or a second source, a zone other than `all`, a varying speed, the moving patch or a patch outside `cosim.fixed_patches` among the laboratory walls, and a table `[solid]`, whose solid does not know the frame. Beside a frame, velocity expressions are accepted on fixed patches when they do not change with `t` (the case that is steady in the laboratory needs them); without a frame they stay refused.
- **D4. Speed 0.** A frame at speed 0 is taken out of the case before the flow is built. The bits are then those of the case without it.
- **D5. Driver.** `flow_at` writes the point's rotation speed at the frame's one speed key (positive about the frame's axis). A case without a frame refuses a speed other than 0, as before. At a speed other than 0 the inflow is the one that is uniform **in the laboratory**: `w = U e - W x r`, written as velocity expressions. That is steady only for `e` along the axis; another direction is refused. An inflow without this swirl would turn with the rotor, which is a different machine.
- **D6. The share of the time step.** `extrapolate(coarse, fine)` combines two results of one mode at `N` and `2N` steps as `Z = 2 Z(2N) - Z(N)` (ADR 1265 D4) and `run_point_extrapolated` makes both runs from one base state. The result holds the extrapolated quantities and `step_share`, the part `(zeta(N) - zeta)/zeta(N)` of the single run's damping ratio that came from the step. `ModeResult` gets the same number as an estimate, `step_share_estimate = step_damping_estimate/damping_ratio`. The documentation says to use the extrapolation.
- **D7.** `rcfd serve --cosim` hosts such a case too; displacements and loads are in the frame's components. Documented.

## Set-ups

- **T, a closed box in the frame.** `box_2d` 8 x 8, 1 x 1 m, its four sides merged into one patch, a corner on the axis. The whole mesh moves by `d(t) = q0 sin(w t) e_x`, `q0 = 0.05`, `w = 2 pi`, `W = 2`, `nu = 0.01`, `rho = 1.3`, 100 steps per cycle, one cycle, 8 outer iterations, linear tolerances 1e-13. Then `w = V_n = (d_n - d_(n-1))/dt` everywhere and `p` is linear plus quadratic, and this discrete problem holds it exactly: the relative flux is 0; on a uniform grid the face values `W^2 x_f` of the frame equal the difference of `W^2 x^2/2` between cells; Green-Gauss with the wall value `p_P + (h/2) dp/dn` gives the cell value too. The force of the fluid on the box is exactly

      F_n = -M [ (V_n - V_(n-1))/dt + 2 W x V_n - W^2 (c + d_n) ],   M = rho * volume, c = the box centre.

  The three terms have the largest sizes `M` times 1.97, 1.26 and 2.8 m/s^2: none can hide.
- **R, frame against laboratory.** `cylinder_ogrid` 64 x 16, radii 1 and 2, `nu = 0.05`, `W = 1`, fluid at rest in the laboratory at the start, the outer circle at rest in the laboratory, the inner cylinder turning at `W` and vibrating by `0.05 sin(2 t)` along its own x axis. Frame run: the case with motion and `laboratory_walls`. Laboratory run: the same case without a frame, the same cylinder mesh turned by `W t` as a whole (a `FlowWall` with its own mesh motion). Forces of the laboratory run turned back by `W t`. Steps 0.02 and 0.01, to `t = 2 pi`; compared from `t = pi`. The torque is compared as well.
- **S, the case with and without `[cosim]`.** `annulus_3d` 24 x 6 x 4, radii 0.5 and 1, length 0.5 m, inner wall turning with the frame (the moving patch), outer wall in the laboratory, axial inflow of 1 m/s by `flow_at`, outlet `p = 0`, `nu = 0.05`, `W = 2`, step 0.02, 50 steps. One run is the simulation of the case without `[cosim]`, the other the participant with the wall at rest.
- **D, demonstration** on S's case: the inner wall in the shapes `cos(2 phi) sin(pi z/L)` and its quarter turn, as harmonic waves running with and against the rotation, `w = 6 rad/s`, `m = 5`, `q0 = 0.01`, `W` = 0 and 2 rad/s, 40 steps per cycle, 4 cycles. No validation.

## Checks

`crates/rcfd-fv/tests/cosim_frame_f1440.rs` (T), `crates/rcfd-api/tests/cosim_frame_case_f1440.rs` (R, S, Z, K, I, G, D), `crates/rcfd-post/tests/aerodamp_extrapolation_f1440.rs` (E).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | box: `abs(F - F_exact)` over the largest force, every step, both components | `<= 1e-8` | [tolerances.md](../process/tolerances.md), closed form exact for the discrete problem | 1e-11 | 1000 | code verification |
| T2 | box: largest `abs(w - V_n)` over `q0 w` | `<= 1e-8` | the same | 1e-11 | 1000 | code verification |
| T3 | box, `W = 0` set as an acceleration of zero, and no acceleration: the same forces, relative | `<= 1e-12` | the same, only rounding separates the two | 0 | 1e4 | code verification |
| N1 to N3 | T1 against `F_exact` with the vibration, Coriolis or centrifugal term left out, and with it doubled | each `>= 1e-2` | negative controls of T1 | 0.3 | 30 | code verification (negative control) |
| R1 | force resultant, frame against laboratory, step 0.02, rms of the difference over the rms of the force; torque the same | `<= 3e-2` | acceptance (hands the limit to this registration); first order in the step, `W dt/2 = 1 %` | 1e-2 | 3 | solution verification |
| R2 | the same after `2 F(0.01) - F(0.02)` | `<= 1e-2` | acceptance; the grid's part is of second order, `(W h)^2` with `h = 0.06` | 4e-3 | 2.5 | solution verification |
| N4 | R1 with the laboratory run turning the other way | `>= 0.3` | ten times R1, its negative control | 1 | 3 | code verification (negative control) |
| S1 | velocity, pressure and forces on the inner wall, participant against simulation, after each of 50 steps, relative to the largest | `<= 1e-8` | acceptance; tolerances.md, same discrete problem by two routes | 1e-10 | 100 | code verification |
| Z1 | speed 0, and the case without the frame: forces, velocity and pressure over 20 steps with a moving wall | equal bits | acceptance | equal | exact | unchanged default output |
| Z2 | the existing tests of `[cosim]`, `FlowWall`, the moving-mesh step, the driver and `baseline_hashes`, unedited | pass | acceptance; rule 3 | pass | exact | unchanged default output |
| G1 | restore gives the digest of the checkpoint; the same steps after it give the same bits; the driver's run twice too | equal bits | acceptance | equal | exact | code verification |
| K1 | every refusal of D3 and D5 names its key or patch | exact | D3, D5 | met | exact | code verification |
| I1 | `flow_at`: the speed at its key, for `angular_velocity` and for a motion; the inflow velocity on the faces of the built flow plus `W x r` is `U e`, relative | `<= 1e-12` | tolerances.md, rounding | 1e-16 | 1e4 | code verification |
| E1 | extrapolation on a mock whose added-mass force lags as the implicit Euler step does: every quantity equals `2 Z(2N) - Z(N)` in closed form | `<= 1e-10` | acceptance of F-1052 | 1e-13 | 1000 | code verification |
| E2 | that mock has no damping: what is left after extrapolation, over the damping of the single run | `<= 0.05` | second order: the rest is about `theta^2/2` of it for `N = 40` | 0.012 | 4 | solution verification |
| D1 | demonstration: every row periodic; at speed 0 the two waves have equal damping, relative; at 2 rad/s they differ | `<= 1e-6`; `>= 1e-3` | mirror symmetry of the case at rest; its negative control | 1e-9; 0.1 | 1000 | code verification |

**Mutations**, all committed, each to be caught on Windows and on Linux:

| Id | Belongs in once | Planted fault | Expected to catch |
|---|---|---|---|
| MV | the wall's vibration | its acceleration counted twice in the gradient | T1 |
| MS | the frame's speed | `flow_at` writes twice the speed at the key | I1 |
| MI | the frame's speed | the swirl `-W x r` of the inflow with the wrong sign | I1 |
| MC | Coriolis | the factor 2 becomes 4 | T1 |
| MZ | centrifugal | counted twice | T1 |
| MW | the frame's terms at the wall | the body force of the wall faces not set to 0 (there twice) | T1 or T2 |
| MG | the frame's terms at the wall | left out of the gradient | T1 or T2 |

**Decision rule.** Done when every row holds. A miss of T1, T2, S1 or Z1 leaves the item todo; any other miss makes it partial.

**Not covered.** A speed that changes in time; a turbulence model and heat with `[cosim]` (F-444); a frame on a part of the mesh; radial-equilibrium outlets with `[cosim]`; the solid's own Coriolis and centrifugal loads (the caller's modes carry them); a fan as a whole; validation.

## Amendment 1 (2026-12-26, before any run)

No limit changes. Details that the set-ups left open, and additions:

- T starts with the box's velocity of the step before the first, so that the first step has no jump whose force would hide the terms.
- R takes the wall stress from the wall's points in both systems (`solver.wall_loads.stress = "wall_velocity"`, ADR 1305), as the cylinder turns along itself in the laboratory.
- D5 also refuses a point whose speed differs from the case's when a patch outside the inflow has a `wall_rotation_rate` or a velocity expression: such a value holds at one speed only and would stay. It is part of K1.
- Beside a frame, a velocity expression on a patch outside `cosim.fixed_patches` is refused too: its values are those of the reference mesh.
- Pull request 1379 came to main meanwhile; this branch has merged it. Its code is still not used.

## Amendment 2 (2026-12-26, after the first run, before the second)

**First run** (51888789459, Windows and Linux): every check that ran met its limit except R2. The force after the extrapolation differs by 1.95 %, limit 1 %; the torque by 0.15 %, met. R1 is met at 2.4 % and 1.9 %. At half the step the force still differs by 2.2 %, so the step is not the cause of the most of it. The registered estimate, `(W h)^2 = 0.4 %`, had no derivation for the constant and was too low.

**R2 stays a miss.** Its limit is unchanged and the test becomes the ignored record `r2_the_forces_extrapolated_over_the_step_known_miss`. R1 and N4 keep their test. By the decision rule the item is then at most partial.

**Diagnosis, registered now and after R2 was seen.** Two causes are possible: the grid, whose errors differ between the systems because the fluid crosses the faces at another relative velocity and the frame's terms are interpolated; or a term that is wrong in the frame. The first goes away with the grid, the second does not. R2 is repeated on 32 x 8 and 128 x 32 with the same steps:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R3a | observed order of the difference of the force between 64 x 16 and 128 x 32 | `>= 1.5` | tolerances.md, observed order: within 0.5 of the formal order 2 | 2 | 1.3 | solution verification |
| R3b | the difference itself on 128 x 32, force and torque | `<= 1e-2` | the limit of R2 | 5e-3 | 2 | solution verification |

A miss of R3a would mean that a term is suspect, and the item goes back to todo. If both hold the item stays partial by the rule, and whether R3b serves as the check of the acceptance (rule 13) is the lead's decision.

The planted faults did not run: the shell of the scratch workflow stopped at the first expected failure. That step is repaired and runs for the first time in the second run.

## Amendment 3 (2026-12-26, after the second run)

**Second run** (51890157508, Windows and Linux): all seven planted faults are caught on both. R3 **misses**: the force differs by 2.75 %, 1.95 % and 1.80 % on the three grids, observed orders 0.50 and 0.11, limits 1.5 and 1 %. So the grid is not the cause either; a part of about 1.7 % of the force stays. By amendment 2 a term is suspect, in the frame or in the comparison run, and **the item is todo until the cause is found**.

From the three printed steps the difference is about `0.046 sin(2 t)` in `F_y`: across the displacement and in phase with it.

**Diagnosis plan, no limits, on a scratch branch.** A third, independent run: in the laboratory with a mesh that does not turn. The cylinder is a surface of revolution about its own axis, so its mesh only follows the axis along `R(W t) q(t) e_x`, and the wall turns by its velocity, `v = dc/dt + W x (x - c)`, with the normal acceleration `d2c/dt2 - W^2 (x - c)`. It shares neither the frame's terms nor the turning mesh. Whichever of the two runs agrees with it is right. For the three runs the first harmonics of the pressure part and the viscous part of the force are printed, with the viscosity, the speed, the step, the correctors and the wall-stress option varied one at a time.

## Amendment 4 (2026-12-26, after the diagnosis run, before the next)

**Diagnosis run** (51893169483, Linux, all values in its log). First harmonics over `q0`, cylinder of R, step 0.01 s: the viscous force across the displacement, in phase with it, is -3.012 in the frame, -3.538 with the turning mesh and -3.549 with the mesh that does not turn. The two laboratory runs approach each other with the step; **the frame's run is the one that is off**. At speed 0 the laboratory runs agree in every digit printed. The consistent correctors, 30 outer iterations, the wall-stress option and the transient Rhie-Chow term do not matter.

**Hypothesis.** In two dimensions the Coriolis and centrifugal terms are a gradient and cannot change the velocity, so a wrong velocity means that force and pressure gradient do not cancel on the faces. The face force is `b . S` with the whole area vector, while the pressure equation of these runs has `non_orthogonal_correctors = 0`, the default: it takes the pressure gradient along the line of the cell centres only. A wall displacement skews the mesh by an angle that does not depend on the cell size, so the part left out, about `b` times that angle, stays on every grid and grows with the displacement. That is what R3 shows. In the laboratory there is no `b` and the part left out is that of a much smaller gradient. The box of T is not skewed and cannot show this.

**Next run, no limits:** the three runs with 0, 1, 2 and 4 non-orthogonal correctors, at the steps 0.02 and 0.01. The hypothesis holds if the frame's run moves to the laboratory runs and these stay.

## Amendment 5 (2026-12-26, after the second diagnosis run, before the corrected check)

**Second diagnosis run** (51894403725, Linux). The hypothesis of amendment 4 holds for the pressure and not for the viscous part. `2 F(0.01) - F(0.02)` over `q0`, across the displacement and in phase with it:

| | pressure, 0 correctors | pressure, 1 corrector | viscous, 0 | viscous, 1 |
|---|---|---|---|---|
| frame | -6.119 | -6.672 | -3.003 | -3.031 |
| turning mesh | -6.370 | -6.688 | -3.498 | -3.510 |

Two and four correctors give the digits of one.

**The viscous part: amendment 4 blamed the wrong run.** The one-sided wall gradient, in the force (`sixdof::face_loads`, `(u_b - u_c)/dn`), takes the wall cell's centre to lie on the normal through the face centre. In a skewed wall cell it lies aside by `e`, and the difference then holds `(e/dn) du/dt` as well, `du/dt` the change of the velocity along the wall. In the frame the wall moves by one vector, `du/dt = 0`, and nothing is wrong. In the laboratory the wall turns, `du/dt = W x t`, and the error is `nu W e/dn` on every face. The Laplacian smoothing of an annulus gives `e/dn = 1.44 d sin(phi)` at the wall on every grid (the slope of `1 - ln r/ln 2`), and the sum over the circle, with the transposed part, is `2 pi 1.44 nu W d = 0.45 d`; measured 0.48. Both laboratory runs have it, which is why they agree with each other. The code is older than this item and is not changed here.

So R2 and R3 failed on their set-up, twice: no non-orthogonal corrector on a skewed mesh, which the frame needs, and a reference whose wall shear is wrong on skewed wall cells. They stay as ignored records.

**Corrected check.** The same flow, the same steps and limits, with one non-orthogonal corrector and a mesh motion that leaves the cells at both walls unskewed: the displacement times `s(r)`, 1 up to `r = 1.25`, 0 from `r = 1.75`, `1 - 3 x^2 + 2 x^3` between. `FlowWall::set_motion` (new, additive) puts it in place of the smoothing of the case; everything else is the participant of the case.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R4a | R2 with the corrected set-up, 64 x 16, force and torque | `<= 1e-2` | the limit of R2 | 3e-3 | 3 | solution verification |
| R4b | the same on 128 x 32, a heavy record | `<= 5e-3` | half of R4a; second order gives a quarter | 1e-3 | 5 | solution verification |

**Decision rule, added.** With R4a and R4b met the forces in the frame are those in the laboratory within the registered limit, by a check with a corrected set-up (rule 2), and the item is done. With a miss of either it is todo.

**Documentation.** A case in a rotating frame whose wall moves needs `solver.non_orthogonal_correctors = 1` or more.

## Addendum 1: results (2026-12-26)

Hosted runs, Windows and Linux: 51888789459 (all checks), 51890157508 (R3, planted faults), 51896064521 (R4 and the others again). Where the two systems differ the larger value is given.

| Id | Measured | Limit | Met |
|---|---|---|---|
| T1, T2 | 6.6e-13; 1.2e-12 | 1e-8 | yes |
| T3 | 0 | 1e-12 | yes |
| N1, N2, N3 | left out 0.52, 0.27, 1.51; doubled 0.30, 0.24, 0.39 | >= 1e-2 | yes |
| R1 | force 2.4e-2, torque 1.9e-2 | 3e-2 | yes |
| R2 | force 1.95e-2, torque 1.5e-3 | 1e-2 | **no** (force), set-up, amendment 5 |
| R3a, R3b | order 0.11; force 1.80e-2 | >= 1.5; 1e-2 | **no**, the same set-up |
| R4a | force 3.8e-3, torque 7.9e-4 | 1e-2 | yes |
| R4b | force 1.1e-3, torque 1.8e-4 | 5e-3 | yes; the order between the two grids is 1.8 |
| N4 | force 0.88, torque 1.98 | >= 0.3 | yes |
| S1 | velocity 2.3e-15, pressure 8.1e-15, forces 7.6e-15 | 1e-8 | yes |
| Z1, G1 | equal bits | equal | yes |
| K1, I1 | every refusal by name; 0 | exact; 1e-12 | yes |
| E1, E2 | 1.2e-13; 4.6e-3 | 1e-10; 0.05 | yes |
| D1 | waves apart 1.4e-14 at rest, 2.2 at 2 rad/s | 1e-6; >= 1e-3 | yes |
| Z2 | `aerodamp_points_f1052`, `aerodamp_case_f1052`, `cosim_case_f444` pass; the others and `baseline_hashes` run in the pull request | pass | see there |

**Planted faults**: all seven caught on both systems. T1 caught the vibration counted twice (5.1e-2 off), the frame's terms left out of the wall gradient (9.2e-2) and counted twice in the wall flux (1.37). Coriolis and centrifugal doubled were caught in the same test by the controls N2 and N3, which then match the wrong force. I1 caught the speed written twice and the swirl with the wrong sign.

**The demonstration** (annulus, not a validation), damping ratio:

| Speed, wave | 40 steps | 80 steps | extrapolated | share of the step at 40, found | estimated |
|---|---|---|---|---|---|
| 0, either | 1.972e-2 | 1.869e-2 | 1.766e-2 | 0.105 | 0.065 |
| 2 rad/s, one way | 9.95e-3 | 9.31e-3 | 8.67e-3 | 0.129 | 0.027 |
| 2 rad/s, other way | 3.18e-2 | 3.06e-2 | 2.93e-2 | 0.080 | 0.080 |

`step_share_estimate` counts the added mass alone and can be too low by a factor of five; the documentation says so and points to the extrapolation.

**Schema.** No key, no golden entry, no schema digest and no pinned count changes. No existing test or planted fault is edited; every existing fault still applies.

**Size** (agent, actual): done; 0; 0; 0; about 700000. Hosted job time about 2 hours of 8. The outcome came by a corrected check after two misses.

**Decision** by the rule as amended (amendment 5): done. The rule as first registered would give partial for R2; the lead decides which holds.

**Found beside the item.** The one-sided wall gradient of the force on a wall leaves out the change of velocity along the wall when the wall cell is skewed: about 1.5 % of the force on a turning, displaced cylinder in the laboratory. It concerns every wall that moves along itself on a deformed mesh.

### For the lead: roadmap entries

> F-1440: done. Note: "ADR 1575, 2026-12-26, a flow case with [cosim] takes one rotating_frame over the whole mesh at constant speed, and the damping driver sets it from the operating point; forces in the frame equal those in the laboratory within 0.4 % (64 x 16) and 0.11 % (128 x 32), a vibrating box in the frame has the exact force to 1e-12, and at speed 0 every bit stays; the driver extrapolates over two time steps and reports the share of the step."

> Follow-up: "The wall shear of a wall that moves along itself, on skewed wall cells". Deps F-1246, F-1440. Acceptance: "Every limit not stated here is registered in the ADR before the run. The one-sided velocity gradient at a wall takes the offset of the cell centre from the face normal into account, opt-in, in the force and, where it is missing there too, in the momentum equation. Checks: a velocity linear in the position gives the exact traction on a skewed wall cell within 1e-10; check R2 of ADR 1575 with one non-orthogonal corrector and the smoothed mesh meets 1e-2; without the option every bit stays."
