# ADR 1483: F-1206 registration: the compressible mixing plane on the compressible solver

Status: **REGISTERED 2026-12-24, written before any code of F-1206 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1206-compressible-mixing-plane.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-126 (partial). Written by Claude Opus 5.6 (`claude-opus-5-6`). Branch `f1206-compressible-mixing-plane` from 9d6fb50ff.

Size (agent): done; 0; 0; 1; 144972

Acceptance: "Every limit not stated here is registered in the ADR before the run. An opt-in case key couples MixingPlane::average_gas, pass_gas and inlet_characteristic (ADR 1108) to the compressible solver between an outlet and an inlet patch; on a uniform compressible stream through the plane the state passes unchanged, mass and total-enthalpy flux are conserved per band to the converged residual, and a case without the key is bit-identical (baseline_hashes)."

`git log --all --grep F-1206` finds no earlier work.

## What was read

- The files of the brief's reading list, and ADR 0006 through the code that cites it (`compressible_bc.rs::pressure_outlet`).
- **[C]** R. V. Chima, NASA/TM-1998-206613 (NTRS 19980017287), its text, printed pages 3 to 5: eq. (3), the subsonic inlet with `C1..C4 = 0` and `C5` from the interior; eq. (4), the subsonic exit with four waves from the interior and `C5 = 0`, that is, one condition from the other row; page 4, the average of one row is kept for the boundary condition of its neighbour, and "although this interface boundary condition does not guarantee conservation between blade rows, experience has shown that it conserves mass and energy between blade rows about as well as the finite difference scheme".

The acceptance asks for more than [C] promises: conservation to the converged residual. DR2 gives it.

## Derivation

- **DR1, how many conditions.** At a subsonic plane four waves enter the downstream row and one enters the upstream row, five per band. The mixed-out state has five values, and on a given area they and the five fluxes of a band (mass, normal momentum, angular momentum, radial momentum, total enthalpy) determine each other. So five conditions per band can make all five fluxes equal.
- **DR2, conservation at the fixed point.** Let `q_u` be the mixed-out state of the upstream faces' solver fluxes and `q_d` that of the downstream faces' solver fluxes, both on the downstream area. With the state `q` of [C] eq. (3) set to `q_u`, the downstream faces still differ from `q_u` by their waves `C5`. If `C5` varies within a band, the band fluxes differ from the donor's in second order. So `q` is not set, it is corrected: `q <- q + relax (q_u - q_d)`. And the pressure of the upstream outlet: `p <- p + relax (p_d - p_u)`. Nothing changes only when `q_u = q_d`, and then the five band fluxes are equal by DR1, whatever varies within the band.
- **DR3, the loop.** For small deviations wave `k = 1..4` of `q_d` is wave `k` of `q`, so the error falls by `1 - relax` per exchange. Wave 5 of `q` does not reach the faces in first order and would only add up; so after each correction `q` takes wave 5 from `q_d`, which is `inlet_characteristic(q, n, q_d)`. The outlet pressure enters `p_u` with factor 1 and leaves `p_d` as it is, so its error falls by `1 - relax` too.
- **DR4, unequal areas.** `pass_gas` spreads the normal force `I2`, which holds `p A`, over the receiver's area. `p` is absolute here: 24 against 20 sides of the ring differ by 0.5 % in area (`sin(pi/n)/(pi/n)` form of the polygon area), so the pressure would be wrong by 0.5 %, about 500 Pa of 1e5. The step between the two areas is a wall and carries the force `p_m (A' - A)`, with `p_m` the mixed-out pressure on the donor's own area. With `I2' = I2 + p_m (A' - A)`, `(p_m - p') A' = m (u' - u)`, which is `dp = -rho u du` for a small step. Mass and total enthalpy are untouched.
- **DR5, why the wave `C5` is taken per face.** The face flux is the physical flux of the face state. If the outgoing wave were replaced by its band mean, its remainder would be prescribed at a face where it leaves, which an upwind scheme does not damp.

## Design

- **D1. Library, plane.** `MixingPlane::step_force(bands, donor, recv, heat_ratio)`: the band states with `I2'` of DR4. New method; no existing line of `mixing_plane.rs` changes.
- **D2. Library, solver.** `CompressibleSolver` gets an optional set of face conditions, one per boundary face: `Pressure(p)`, the existing `pressure_outlet` with that pressure, or `Inlet { average, normal }`, `inlet_characteristic` about `average` with the interior state of the current Runge-Kutta stage. They replace the condition of the patch and go through the existing path of the characteristic conditions, so the flux is the physical flux of the face state. `None` by default. A step on a moving mesh with such conditions is an error. A read function gives the face states, whose fluxes are the solver's own.
- **D3. Case.** `mixing_plane.compressible` (boolean, default false, left out of the hash and of written files at its default) lets `mixing_plane` run with `solver.algorithm = "compressible"` and `compressible.mode = "steady"`. With another algorithm it changes nothing, as `transient_coupled` does. One exchange before every `every`-th step. The first exchange sets `q = q_u` and the outlet pressure to that of `q_u`, one value per band; its upstream faces take the states of their cells. The run is converged when the density criterion holds and `res_mixing` is below `mixing_plane.tolerance` after at least two exchanges; `res_mixing` is the largest of the area sums of `abs(du)` over `abs(u)`, `abs(dp)` over `rho u^2/2` and `abs(drho)` over `rho`, for `q_u - q_d`.
- **D4. Refusals, each located.** The algorithm without the key (as before); `compressible.mode = "transient"`; a `compressible_bc` or `sponge_form` on one of the two patches, since the plane sets their conditions; band areas of the two sides that differ by more than 5 % (DR4 is for the sides of a polygon, not for a step in the channel; a design choice). At run time: a normal velocity of an upstream face at or above the speed of sound, since the mixed-out state takes the subsonic root. `velocity` and `pressure` of the two patches are not read by the compressible solver and not checked.
- **D5.** The feature registry gets the key in the entry `mixing_plane`; the inventory gets one row; `docs/case-schema.md` a paragraph.

## Set-ups

Gas `gamma = 1.4`, `R = 287`. `annulus_3d_stage`, radii 0.5 to 1, `lz` 0.4, 24 cells around, 4 layers, 4 + 4 axial. `zmin` a fixed state `rho` 1.2, `p` 1e5; `zmax` `pressure_outlet` 1e5; `inner` and `outer` slip. HLLC, `rk_order` 2, `cfl` 0.8, `reconstruction` first_order unless said, `steady_tolerance` 1e-12, `mixing_plane.tolerance` 1e-10, `relax` 0.5, at most 20000 steps.

- **U**: `u = (0, 0, 120)` (Mach 0.35), 4 bands, started from that stream.
- **V**: U started from `rho` 1.25, `u_z` 100, `p` 1.02e5.
- **N**: `zmin` with `u = (30, 0, 120)`, a cross flow round the hub, so that the plane sees a stream that varies around and across; 2 bands of 2 layers.
- **M**: N with 20 cells around in the downstream block.

Band fluxes are sums over the solver's own face states after the last step.

## Checks

`crates/rcfd-api/tests/mixing_plane_compressible_f1206.rs` (all but A) and `crates/rcfd-fv/tests/mixing_plane_step_f1206.rs` (A). Each registered run is made once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| U1 U, 200 steps, first_order and tvd_van_leer: largest relative change of `rho`, `p` and `u` (over 120) in any cell | `<= 1e-12` | acceptance ("passes unchanged"); [tolerances.md](../process/tolerances.md), only rounding | 1e-14 | 100 | code verification |
| U2 V converges, and its state against the uniform stream, same measure | converged; `<= 1e-8` | acceptance; tolerances.md, same discrete problem by two routes | 1e-10 | 100 | code verification |
| U3 V: mass and total-enthalpy flux of each band, one side against the other | `<= 1e-8` | acceptance; tolerances.md, as U2 | 1e-10 | 100 | code verification |
| N1 N: converged; mass and total-enthalpy flux of each band | `<= 1e-8` | acceptance; tolerances.md, as U2 | 1e-10 | 100 | code verification |
| N2 M: as N1, unequal tilings | `<= 1e-8` | as N1 | 1e-10 | 100 | code verification |
| N3 N: normal momentum with pressure, over itself, and angular and radial momentum, over mass flux times 120 (times the outer radius for the angular one), of each band | `<= 1e-8` | DR2; tolerances.md, as U2 | 1e-10 | 100 | code verification |
| N4 N: spread of the normal velocity over the upstream faces of a band, over 120 | `>= 1e-2` | negative control of N1: the stream is not uniform | 5e-2 | 5 | code verification (negative control) |
| A1 `step_force` and `pass_gas` for a uniform stream from 24 to 20 sides, against the isentropic flow through the area change: `p`, `u`, `rho` | relative `<= 1e-3` | tolerances.md, closed form exact only for the continuum | 1e-5 | 100 | code verification |
| A2 the same without `step_force`: relative error of `p` | `>= 3e-3` | negative control of A1; DR4 gives 5e-3 | 5e-3 | 1.7 | code verification (negative control) |
| R1 the refusals of D4, each with its path; the run-time one ends the run with `mixing_plane:` in the reason | refused | D4 | refused | exact | code verification |
| R2 the registry entry fires exactly where `mixing_run::check` refuses the algorithm or the mode: 6 algorithms, key absent, false, true, 2 modes | 36 of 36 | ADR 1306 B1 | 36 | exact | code verification |
| K1 a case with the key false has the case hash of the case without it, and a SIMPLEC run with the key true the bits of the run without it | equal | D3; rule 3 | equal | exact | unchanged default output |
| K2 `baseline_hashes` | passes | acceptance | passes | exact | unchanged default output |
| X existing tests, unedited: unit tests of `rcfd-fv` and `rcfd-api`, the tests of the compressible solver, the mixing plane, the registry, the schema page and the case hashes, and `docs_site` | no failure that the base does not have | rules 3, 7; the lead's brief | 0 | exact | unchanged default output |
| Z rustfmt, clippy with `-D warnings`, every tracked mutation patch with `git apply --check`, proposal check, `process_report.py --check` | clean; the last may name `docs/adr/index.md` | rules 7, 9 | clean | exact | unchanged default output |

### Mutations

- MU1 `step_force` returns the bands unchanged: A1. Committed as `crates/rcfd-fv/tests/mixing_plane_step_f1206.mutation.patch`.
- MU2 the outlet pressure is not corrected: N1.
- MU3 `q` is set to `q_u` with `relax`, without `q_d` (the interface of [C]): N1. This tells whether DR2 is needed.
- MU4 the convergence of the run does not ask the plane: not planned; no row isolates it.

## Decision rule

**done** when every row is met in its one run and MU1 to MU3 are caught; otherwise partial, a missed row an ignored `*_known_miss` record with its limit.

## Not covered

- **A turning row.** The compressible solver has no rotating frame, so both rows stand still. The plane works with absolute velocities and needs nothing more for a rotor, but no rotor can be run, and ADR 1108's rothalpy has no user.
- Blades, viscosity and turbulence (the solver is inviscid), a supersonic normal velocity, a measured stage (F-126), transient runs, moving meshes, restart files (the compressible solver writes none).
- The reports `mass_flow` on the two patches keep the flux of the adjacent cells, as on every patch of this solver.

## Amendment 1 (2026-12-24): the test code of R1 and K1, before their second run

The first run of the case tests met U1, U2, U3, N1 to N4 and R2. R1 and K1 failed in their own set-up, before they compared anything:

- R1: the case without the key is already refused when the text is parsed, with the expected text at `mixing_plane.enabled`; the test took only the refusals of `Simulation::new` and panicked. It now takes both.
- K1: the SIMPLEC case started from rest, so the plane of ADR 0059 stopped it at the first exchange, with and without the key (no flux through a band). It now starts from `initial.velocity = [0, 0, 1]`.

No limit and no library line changes. Both tests are run once more.

## Amendment 2 (2026-12-24): the key is `compressible.mixing_plane`

Row X found one failure that the base does not have: `t13_flagged_keys_are_not_required` (ADR 1109 amendment 4) states that `transient_coupled` is the only key of `mixing_plane` left out of written files at its default, so `mixing_plane.compressible` broke it. An existing test is not edited, and a key without that flag would change the written text of every case. The key moves to the section of the solver, with the same meaning, default and flags: `compressible.mixing_plane`. D3, D4 and D5 are read with that name; no other line of the design changes. All rows of the case test file and row X are run once more, with their limits.

## Addendum 1 (2026-12-24): results

Release profile, 2 build jobs, 2 test threads. The rows of the case test file are those of the run after amendment 2; the numbers of the first run were the same.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| U1 | `<= 1e-12` | first_order 1.20e-15, tvd_van_leer 1.17e-15 | yes |
| U2 | converged; `<= 1e-8` | 297 steps; 8.21e-12 | yes |
| U3 | `<= 1e-8` | mass 2.3e-16, total enthalpy 3.2e-16 | yes |
| N1 | converged; `<= 1e-8` | 332 steps; mass 6.41e-12, total enthalpy 7.30e-12 | yes |
| N2 | converged; `<= 1e-8` | 332 steps; mass 6.52e-12, total enthalpy 7.42e-12 | yes |
| N3 | `<= 1e-8` | normal 3.63e-12, angular 1.8e-17, radial 8.73e-12 | yes |
| N4 | `>= 1e-2` | 8.57e-2 | yes |
| A1 | `<= 1e-3` | `p` 3.04e-6, `u` 2.90e-6, `rho` 2.90e-6 (area ratio 0.994958) | yes |
| A2 | `>= 3e-3` | 6.08e-3 | yes |
| R1 | refused | all, each at its path; the supersonic one ends the run | yes, second run (amendment 1) |
| R2 | 36 of 36 | 36 | yes |
| K1 | equal | equal (1152 values) | yes, second run (amendment 1) |
| K2 | passes | passes | yes |
| X | no failure that the base does not have | `rcfd-fv` 119 unit tests and 18 test files, `rcfd-api` 180 unit tests and 28 test files, `docs_site`, three test files of `rcfd-mcp`: 0 failed | yes, second run (amendment 2) |
| Z | clean | see addendum 2 | |

Mutations: MU1 caught by A1 (`p` 6.08e-3). MU2 caught by N1: not converged in 20000 steps, mass 8.4e-4 and total enthalpy 7.2e-4 apart. MU3 caught by N1, but only because the run does not converge in 20000 steps; its band fluxes agree to 1.9e-9 and 5.7e-9, within the limit.

What this shows and what it does not:

- **DR2 is not shown to be needed for conservation.** On N the interface of [C] conserves nearly as well (MU3) and only converges much more slowly. A row with blades close to the plane would be the test; there is none here.
- N3's angular momentum is zero by the symmetry of the set-up, so its row says nothing about swirl. ADR 1108 C3 tested the swirl of the mixed-out state at library level; no solved run with swirl through this plane exists, because a case has no way to give the compressible inlet a swirl.
- The mutations were run in the worktree and taken back, MU2 and MU3 before amendment 2, which does not touch the lines they change.

Not run: the workspace suite and the gate on GitHub (no row asks for them; nothing here is long), the Studio tests (one inventory row).

Size (actual): partial by the letter; 0 further registrations, 2 amendments; 0; 1; about 200000 (with parts of `compressible.rs`, `sim.rs` and [C] beyond the list).

Decision by the registered rule: **partial**, by its letter: every row is met and every mutation caught, but R1, K1 and X needed a second run. No limit was changed, and every clause of the acceptance was met in its first run.

## Open questions for the maintainer

Q1. May F-1206 count as done? (a) Yes: the acceptance is met, and the three second runs came from test code and the name of a key. (b) Partial until a run with blades or swirl exists. Recommendation: (a).

## For the lead: roadmap entries

> Status of F-1206: partial (by the letter of the registered rule; see question 1).

> Note: ADR 1483, 2026-12-24, partial by the letter of its rule: with compressible.mixing_plane = true the mixing plane runs in the steady compressible solver. A uniform stream passes unchanged (1.2e-15), and mass and total enthalpy agree per band to 7e-12 for a stream that varies around and across, also with 24 cells around against 20 (limit 1e-8). The band areas of unequal polygons get the force of the step between them (3e-6 off isentropic flow; without it the pressure is 0.6 % wrong). Three mutations caught; two set-ups of test code and the name of the key were corrected by amendment.

> Gap: Every row of ADR 1483 is met, three of them in a second run after an amendment, which its rule does not allow for done; the maintainer may accept it as done (question 1). Not shown: a solved run with swirl or blades at the plane, and that correcting by the difference of both sides conserves better than Chima's interface. Both rows stand still: the compressible solver has no rotating frame.

> Follow-up: "Rotating frame in the compressible solver, so that a turning row can stand before the compressible mixing plane"; deps F-1206; acceptance: an opt-in zone of the compressible solver turns about an axis with the absolute velocity as unknown; a uniform axial stream through a turning zone stays unchanged; along a turning passage the rothalpy of ADR 1108 (Wu 1952, eq. (9)) is constant and, through the plane, mass and total enthalpy are conserved per band; a case without it is bit-identical (baseline_hashes); every limit is registered in the ADR before the run.

## Addendum 2 (2026-12-24): row Z

Formatting of every crate, clippy of `rcfd-fv` and `rcfd-api` with all targets, and the proposal check are clean; all 598 tracked mutation patches apply. `process_report.py --check` names only `docs/adr/index.md`. Row Z is met. Left to the lead, who sets them per batch: the index, and the counts of the Studio inventory and of `docs/studio-coverage.md` for the one new row (`compressible` 23 instead of 22, `case_key` and `total` one more).
