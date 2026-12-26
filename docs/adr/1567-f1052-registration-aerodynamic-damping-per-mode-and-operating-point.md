# ADR 1567: F-1052 registration: aerodynamic damping and stiffness per mode and operating point

Status: **REGISTERED 2026-12-26, written before any code of F-1052 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's message of 2026-12-26 (no brief file). Rules: `docs/process/agent-rules.md`, version 8. Branch `f1052-aero-damping` from a35193dc3. Item: F-1052, scoped by [ADR 0933](0933-frequency-domain-flutter-milestone-plan.md), section 3.

Size (agent): partial; 0; 0; 0; 400000

## What was read

ADR 0933 (method, items 3, 8 and 9, risks, answers), ADR 1265 (D1 to D6), F-421, F-444, F-1050 and F-1051 in `docs/roadmap.json`; `solid_aerodamp.rs`, `mode_wall.rs`, `cosim_case.rs` (whole), `FlowWall` and the traits of `cosim.rs`, `into_cosim_flow` in `sim.rs`; `docs/process/tolerances.md`. No other source; the formulas are derived below or stand in ADR 0933.

**The gaps of the dependencies.**

| Item | Gap | Does it touch this item? |
|---|---|---|
| F-421 | plane piston, misses at Womersley 5 and the order companion | No: the fit and the refusal of a history that does not repeat are used, not the piston. Its lag damping `tan(w dt)/2` does touch every result with the implicit Euler step: the driver reports the estimate beside the damping and does not subtract it |
| F-444 | the fluid from a case is the incompressible laminar flow alone; one per server | **Yes.** A rotating frame is a source, and sources are refused. A flow case can be brought to an operating point by its inflow speed, not by a rotation speed |
| F-1051 | six-node faces refused in `map_modes` | No: `map_modes_quadratic` (F-1194, ADR 1151) maps them and gives the same `WallModes` |
| F-1050 | two extra rows of the rotating cylinder | No |

So the driver takes both speeds of an operating point, and the modes can depend on both, but a flow case at a rotation speed other than 0 is refused with the reason. This is why the expected outcome is partial.

## Design

- **D1. The driver**, new module `rcfd_post::aerodamp_points`, over any `cosim::Fluid`: `run_points(points, settings, build, modes, digest)`. `build(point)` gives the fluid of an operating point (name, inflow speed, rotation speed), `modes(point, fluid)` its modes: name, shape per wall point, real or complex, angular frequency, modal mass, amplitude. For every point: the base run (D2); a checkpoint; for every mode a restore, the check of the state (D3), `drive_wall_mode` (F-1050, unchanged), the quantities (D4). An error of one mode is that mode's result; the others go on. An error of the base run ends the run of that point only.
- **D2. Base state.** The wall is held at the reference and the flow advanced by the base time step until the wall forces change by at most `tolerance` over a step, `|F_n - F_(n-1)|/|F_n|` over all faces, in `settled_steps` steps in a row. Not reached in `max_steps`: refused with the change. A force that does not change at all counts as settled (a fluid at rest).
- **D3. Same bits.** `digest(fluid)` is a number of the state. It is taken at the checkpoint and compared after every restore, with the time; a difference is an error. `force_digest` works for any fluid (FNV-1a of the bits of the face forces); `rcfd_api::aerodamp_case::flow_digest` takes velocity, pressure, face fluxes and mesh points of a `FlowWall`.
- **D4. Quantities.** The wall moves as the imaginary part of `(R + i I) q0 e^(i w t)`, the face forces are the imaginary part of `F e^(i w t)`, `F = P + i C`. The generalised force is `(R - i I) . F = Q_p + i Q_q`, so with the fits on the two shapes

  `Q_p = P_R + C_I`, `Q_q = C_R - P_I`.

  For `I = 0` this is F-421; `W = pi q0 Q_q` is ADR 1265 D1. Then, with `m` the modal mass of the structure:

| Quantity | Formula |
|---|---|
| added mass | `m_a = Q_p/(w^2 q0)` |
| aerodynamic stiffness | `k_a = -Q_p/q0` |
| damping | `c = -Q_q/(w q0)` |
| work per cycle of the fluid on the structure | `W = pi q0 Q_q`, negative when stable |
| moving mass | `M = m + m_a` |
| damping ratio | `zeta_a = -W/(2 pi w^2 q0^2 M)` |
| frequency with the flow | `w_eff^2 = w^2 - Q_p/(M q0)` |

  The mass in the last two is that of ADR 0933 ("1 for a mass-normalised mode, plus the measured in-phase added mass"). It is consistent: `w^2 - w^2 m_a/M = w^2 m/M = k/M` is the exact frequency of the structure with the added mass, and `c/(2 M w)` its damping ratio. Read as a stiffness on `m` alone the two differ in second order of `m_a/m`. `M <= 0` is an error.
- **D5. Periodic.** Every cycle is fitted. The change between the last two cycles is taken over all parts together, `|(P_R, C_R, P_I, C_I)_C - (..)_(C-1)|/|(..)_C|`, which for a real mode is F-421's number. Above the tolerance the mode is refused with the change.
- **D6. Flag.** `|w_eff - w|/w` above `frequency_tolerance`, default `1e-2`, sets `flagged`; the row is kept. At that size the two readings of D4 differ by about `4e-4` relative.
- **D7. Work by a second way.** `drive_wall_mode` sums the work of the face forces along the face displacements by the trapezoid rule. Over a repeating cycle of `N` steps this is exactly `W sin(theta)/theta`, `theta = 2 pi/N` (the products of `sin` and `cos` at the midpoints; the mean and the higher harmonics give 0). The driver returns `work_by_faces`, that sum over the last cycle times `theta/sin(theta)`. It uses neither the fit nor D4, so a wrong sign in them shows.
- **D8. Blades.** `with_harmonic_index(shape, imag, blade, n, k)`: the shape of every blade in the same phase, times `e^(i 2 pi k j/N)` for a point of blade `j`. Index `N - k` is the wave the other way. `k >= N` and a blade number `>= N` are errors.
- **D9. From cases**, new module `rcfd_api::aerodamp_case`: `flow_at(case, inflow_patches, point)` sets the speed of the fixed velocity of the named patches and keeps its direction (a patch without a direction and a rotation speed other than 0 are errors); `driven_modes(wall_modes, fluid, amplitude, keep)` takes the mapped modes of F-1051, which are mass-normalised (`m = 1`), and puts them in the order of the fluid's wall points, matched by the bits of the coordinates, since the two orders differ; `run_case_points` joins these with `fluid_from_case` and `run_points`.
- **D10.** Additive only: no case key, command, tool, golden, registry or inventory row. The command and the tools are F-1058. No existing file changes but two `pub mod` lines and the page `docs/cosimulation-protocol.md`.

## Set-ups

**Mock.** Three blades of 4 faces with 10 points each, points shared by neighbouring faces. Two modes per blade, one along y and one along x, so that they are orthogonal on every face. For the wall mode `m` with index `k` at the point `(U, O)` the set gain is `G = -k_a - i w c`; the blades answer each other with `gamma_(j-l) = (1/N) sum_k G_k e^(i 2 pi k (j-l)/N)`, the real part on the displacement, the imaginary part on the velocity over `w`. The mock has only the displacements at the steps; for a harmonic motion the velocity over `w` is exactly `(a_n cos(theta) - a_(n-1))/sin(theta)`. Added to it: a steady force that relaxes by half in every step (the base state), and on request a force that decays over the cycles. `k_a` and `c` differ for every mode, index and point; one `c` is negative. `w` = 7 and 19, modal masses 2 and 0.5, amplitudes 1e-2 and 3e-3, `N` = 48, 3 cycles, base tolerance 1e-14.

**Demonstration.** A steel-like strip under a channel flow, clamped at both ends. Solid: 1 x 0.02 x 0.1 m, Hex20 20 x 1 x 1, `E = 6e7`, `nu = 0.3`, `rho = 1e4`, no displacement along z. Flow: channel 1 x 0.2 x 0.1 m on top of it, `box_2d` 40 x 16, `nu = 1e-3`, `rho = 1`, uniform inflow, outlet `p = 0`, the lower wall moved by the first two modes, `pimple` as in ADR 1265 D6. Inflow speeds 0, 0.5 and 1 m/s; base step 0.02 s, tolerance 1e-6 in 5 steps, at most 2000; `q0 = 3e-3`; 40 steps per cycle, 4 cycles, periodicity `1e-2`. It is a demonstration that the parts work together. It validates nothing: coarse mesh, one time step, no reference value.

## Checks

`crates/rcfd-post/tests/aerodamp_points_f1052.rs` (M, N), `crates/rcfd-api/tests/aerodamp_case_f1052.rs` (C, D).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| M1 | mock, 2 points, 2 modes, index 0: every quantity of D4 and `work_by_faces` against the set gain, relative | `<= 1e-10` | acceptance | 1e-14 | 1e4 | code verification |
| M2 | mock, three blades, indices 0, 1 and 2: the same | `<= 1e-10` | acceptance | 1e-14 | 1e4 | code verification |
| M3 | sign: `c > 0` gives `W < 0`, `work_by_faces < 0`, `zeta_a > 0`; `c < 0` the opposite | exact | acceptance | met | exact | code verification |
| M4 | a history that does not repeat is refused; the message holds the change, equal to the change computed by the test from F-421's `periodic_response` | exact | acceptance | met | exact | code verification |
| M5 | a point just above and one just below the frequency tolerance: flagged, not flagged, both kept | exact | acceptance | met | exact | code verification |
| M6 | the same run twice; a mode run alone and after another one | equal bits | acceptance | equal | exact | code verification |
| M7 | a fluid whose restore leaves a part of its state is refused | exact | acceptance ("checked") | met | exact | code verification |
| M8 | a base state that does not settle is refused with the change; wrong input (D4 `M <= 0`, D8) is refused | exact | acceptance | met | exact | code verification |
| N1 | the shape of index 1 against the gain of index 0 | `>= 1e-8` | [tolerances.md](../process/tolerances.md), negative control of M2 | 1e-1 | 1e7 | code verification (negative control) |
| C1 | the mapped shapes on the fluid's wall points equal those of `WallModes` at the same coordinates, and the two orders differ | exact | D9 | equal | exact | code verification |
| C2 | the inflow speed is set and its direction kept; a rotation speed, an unknown patch and a patch without a direction are refused | exact | D9 | met | exact | code verification |
| D1 | demonstration: all 6 rows come out periodic, and twice with the same bits; the second mode run alone has the bits of the second mode after the first | exact | acceptance | met | exact | code verification |
| D2 | demonstration, speed 0: `W < 0` for both modes, as a fluid at rest can only take energy | exact | second law | met | exact | code verification |
| D3 | demonstration: `|W - work_by_faces|/(pi q0 |Q|)` in every row | `<= 1e-2` | the periodicity tolerance: the two differ by the force at the seam of the cycles | 1e-4 | 100 | code verification |
| Q1 | fmt, clippy, the pull request's checks; the existing tests of F-421, F-1050 and F-1051 unedited | pass | rules 3 and 7 | pass | exact | unchanged default output |

**Mutations**, all committed; each must be caught on Windows and on Linux: MU1 the sign of `Q_q` (M3); MU2 `C_R + P_I` in place of `C_R - P_I` (M2); MU3 no restore before a mode (M6); MU4 the phase of the blades the other way round (M2); MU5 the shapes in the order of the map (C1).

**Decision rule.** All rows hold: the driver is delivered. The item is then proposed as partial, because a flow case cannot be brought to a rotation speed (F-444's gap). A miss of M1, M2 or M4 means the item stays todo.

**Not covered.** A command, a case file and tools (F-1058); the stability table (F-1053); turbulence and rotating frames in the flow; the extrapolation in the time step; building the shapes of a whole rotor from one blade; validation (F-1055, F-1056).

## Amendment 1 (2026-12-26, before any run)

- The lead's message is on record as `docs/adr/briefs/f1052-aerodynamic-damping-driver.md`.
- Demonstration: `box_2d` makes its one layer of cells `lx/nx` deep, so the channel is 0.025 m deep, not 0.1 m, and the strip is made as wide, 1 x 0.02 x 0.025 m. The displacement along z is held on its two side faces.
- No limit, check or mutation changes.

## Amendment 2 (2026-12-26, after the first run, before the second)

The first hosted run (51870516840, Ubuntu; the Windows job was cancelled) failed in three tests, all by faults of the test set-ups. No limit, check, mutation or line of the driver changes.

- M4, index 1: the decaying force of the mock was equal on the three blades. Such a force does no work on a shape of index 1, so that history did repeat (change 3e-16) and was rightly accepted. The force now acts on blade 0 alone. The real mode was refused as registered.
- C1 and D: the modal analysis of the strip stopped at a relative residual of 2.1e-10, above its default tolerance 1e-10. The tolerance of this set-up is now 1e-8. MU5 failed in the same place in that run, so it was not shown to be caught.

## Addendum 1: results (2026-12-26)

Verdict: **partial**, by the registered rule. Every check is met on Windows and on Linux; a real flow case still cannot be brought to a rotation speed.

Hosted run 51871734991 (windows-latest and ubuntu-24.04, a scratch workflow on a branch that is deleted since), with the code of this branch. The run before it is described in amendment 2.

| Id | Limit | Measured, Windows and Linux | Result |
|---|---|---|---|
| M1, M2 | `<= 1e-10` | largest 9.7e-15 on both, over 2 points, 2 modes, real and indices 0, 1, 2 | met |
| M3 | exact | the signs of `W`, the work by faces and the ratio, both ways | met |
| M4 | exact | refused with the changes 5.867e-2 (real) and 6.236e-2 (index 1), as computed by the test | met |
| M5 | exact | 1.000001e-2 flagged, 0.999999e-2 not | met |
| M6, M7, M8 | exact | as registered | met |
| N1 | `>= 1e-8` | 0.30 | met |
| C1, C2 | exact | as registered; the two orders of points do differ | met |
| D1 | exact | 6 rows periodic (largest cycle change 1.2e-5), equal bits | met |
| D2 | exact | `W` = -5.48e-6 J and -8.67e-6 J | met |
| D3 | `<= 1e-2` | 3.8e-7 | met |
| Q1 | pass | fmt, clippy and process check pass; the pull request's checks are read there | open until they end |

**Demonstration** (not a validation; `w` = 10.59 and 29.15 rad/s, `m` = 1):

| Inflow, m/s | Mode | Added mass | Damping `c` | `zeta_a` | of it, the time step (estimate) | `w_eff` change |
|---|---|---|---|---|---|---|
| 0 | 1 | 7.24e-3 | 1.83e-2 | 8.57e-4 | 5.69e-4 | 3.6e-3 |
| 0 | 2 | 1.79e-3 | 1.05e-2 | 1.80e-4 | 1.41e-4 | 8.9e-4 |
| 0.5 | 1 | 7.08e-3 | 2.77e-2 | 1.30e-3 | 5.57e-4 | 3.5e-3 |
| 0.5 | 2 | 1.79e-3 | 1.06e-2 | 1.81e-4 | 1.42e-4 | 8.9e-4 |
| 1 | 1 | 7.04e-3 | 3.75e-2 | 1.76e-3 | 5.53e-4 | 3.5e-3 |
| 1 | 2 | 1.81e-3 | 1.07e-2 | 1.84e-4 | 1.43e-4 | 9.1e-4 |

At 40 steps per cycle the implicit Euler step makes about 80 % of the damping of the second mode and a third to two thirds of the first. **`damping_ratio` of one run is therefore not yet a physical damping, and D2 at this step says little beyond the sign convention.** A user must run two steps per cycle and extrapolate the impedance (ADR 1265 D4); the driver reports the estimate, it does not do this.

**Mutations**, on Windows and on Linux each: MU1 caught by M3 (`W` turns to +4.4e-4 while the work by faces stays at -4.4e-4), MU2 and MU4 by M2, MU3 by M6 (the state check stops the run), MU5 by C1.

**Tests that pin counts.** No case key, setting, feature, command, tool or schema entry is added, so none of them changes; none was edited.

### Open questions for the maintainer

1. The roadmap text writes `zeta_a = -W/(2 pi w^2 q0^2 m)`; ADR 0933 defines that `m` as the modal mass plus the added mass, and the driver follows it. Recommendation: keep it. In air the two agree to `m_a/m`.

### For the lead: roadmap entries

> F-1052: partial, note and gap in `docs/roadmap/proposals/1567-F-1052.json`, with one follow-up: a flow case of `[cosim]` at a rotation speed.

> F-1053 and F-1055 can use the driver as it stands; a rotor at speed needs the follow-up, and a turbulent flow (likely F-1056) more than the laminar fluid of `[cosim]`. F-1053 should take the step extrapolation into its table, since one run's damping holds the step's share.
