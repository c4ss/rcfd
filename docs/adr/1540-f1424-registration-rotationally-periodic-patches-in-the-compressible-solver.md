# ADR 1540: F-1424 registration: rotationally periodic patches in the compressible solver

Status: **REGISTERED 2026-12-25, written before any code of F-1424 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1424-compressible-passage.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1413 (done, [ADR 1531](1531-f1413-registration-a-rotating-zone-in-the-compressible-solver.md)). Written by Claude Opus 5.6 (`claude-opus-5-6`). Branch `f1424-compressible-passage` from 34ac1badb.

Size (agent): done; 0; 0; 1; 250000

Acceptance: "a compressible case takes a pair of rotationally periodic patches, also inside an mrf zone; one passage of the blade row of ADR 1531 between such patches gives the band fluxes and the rothalpy of the full circle, as the same discrete problem by two routes; a case without such patches is bit-identical (baseline_hashes); every limit is registered in the ADR before the run."

## What was read

- ADR 1531 in full, with its tests and mutations; the parts of [ADR 0008](0008-mrf.md), ADR 0077 (F-H0), ADR 0113 and ADR 1483 that the code cites.
- How the incompressible solver couples such a pair: `FvGeometry` holds the partner face (`periodic_partner`, matched by geometry), the rotation of a vector of the partner into the frame of the patch (`periodic_rot`) and the pairs (`periodic_pairs`, ADR 0205); `gradient::periodic_partner_points` gives the displacement from a cell to the image of the partner cell (ADR 0077 F-H0); `MrfZone::seam_pairs` gives the faces of a seam inside a zone, which take the frame flux, and `worst_non_axisymmetry` refuses a pair whose rotation is not about the axis of the zone (ADR 0113).
- The compressible solver has no periodicity of any kind today: a mesh with a cyclic patch is refused at `mesh`, and `mesh.periodic_x`, `mesh.periodic_y` at their keys. It solves the Euler equations, so there is no stress tensor and no turbulence to take across a seam.
- No other source. The equations below are derived here. No vendor code or documentation was used.

## Derivation

A pair is a face `f` with the cell `o` behind it and a face `g` with the cell `q` behind it; `Q` is the rotation that turns `f` onto `g`. The full circle holds the image of `q` beside `o`: at `x_q' = Q^T x_q`, with the state `(rho_q, Q^T u_q, p_q)`.

- **DR1, one flux.** With the image state the seam is an inner face cut in two. The flux `F = (F_rho, F_m, F_E)` through `f` is computed once, out of `o`; `q` receives `(F_rho, Q F_m, F_E)`. Mass, energy and the momentum turned with the frame are conserved exactly. The Riemann fluxes are built from `u.n`, `|u|` and vectors along `u` and `n`, so they turn with their arguments: computing the flux again at `g` would give the same up to rounding.
- **DR2, in a zone.** The zone turns about the axis of `Q`, so `w(Q x) = Q w(x)` and the normal frame speed at `g` is minus that at `f`. The flux is `F.n - (w.n) U` with the frame speed of `f` (ADR 1531 DR1 to DR3); its energy part holds the work `p w.n` of the seam. Both cells take the same number with opposite sign, so the work of the two seams cancels and no rothalpy is made there. The source `-O x (rho u)` belongs to the cell and is not touched.
- **DR3, gradients.** The least-squares gradient of `o` takes the image cell: displacement `d = (x_f - x_o) + Q^T (x_q - x_g)`, value of the image state. This is the inner face of the circle. For the limited reconstruction the slope of `q` towards `o` is needed: the derivative of the five variables of `q` along `d_g = -Q d`, whose velocity part is then turned by `Q^T`. The gradient tensor itself is not formed in the other frame.
- **DR4, where the two routes are the same problem.** With `first_order` every step of the scheme turns with the frame, so the full circle repeats its passage exactly and one passage is the same discrete problem at any angle. With a limiter this is not so: the limiter acts on each Cartesian velocity component, which is not invariant under a rotation. The circle then does not repeat its own passages, unless the angle is a multiple of 90 degrees, where the components only change places and signs (the limiter depends on the ratio of slopes, which is the same for both signs). That is a property of the solver without any seam; changing it would change default results.
- **DR5, step.** `max_dt` sums over the faces of a cell with the state of that cell, so a seam face counts as in the circle without a change.

## Design

- **D1, library.** `CompressibleSolver::couple_rotational_pairs()` couples every periodic pair of the mesh, with the maps, rotations, pairs and displacements of `FvGeometry` and `periodic_partner_points`; nothing of these is written anew. The displacement of a seam face in the solver's own geometry becomes that to the image cell, so that the moment matrix and the gradient loop stay as they are. The flux through a seam uses the reconstruction and the Riemann flux of the inner faces. Without the call every branch is the present one.
- **D2, library errors**: no pair on the mesh; a pair that is a translation; faces of a pair whose area vectors do not turn onto each other (1e-6); on a coupled solver a sponge, a mass-spring-damper wall, `step_ale`, `replace_mesh`, another condition on a seam patch, a mixing-plane face on it, a seam patch named as a turning wall; the coupling after any of a sponge, such a wall, a mixing plane or a zone; a zone with `cyclic_seams` on a periodic mesh that is not coupled.
- **D3, zones.** `RotatingZone` uses `MrfZone::cyclic_seams`: the faces of a seam with both cells in the zone take the frame speed, and the pair must turn about the axis of the zone (mismatch of the two frame fluxes, 1e-6 as in ADR 0113). A seam with one cell in the zone stays an edge that must be a surface of revolution, so it is refused.
- **D4, case.** No new key. A rotationally periodic pair of the mesh (`annulus_3d_sector`, `mesh.periodic_pairs` with `type = "rotational"`) is coupled; such a case was refused, so no result changes. In an `mrf` zone the seams turn by themselves; `cyclic_seams = true` stays refused at its key, as existing tests ask, with a message that says so.
- **D5, located errors of the case**: a translational pair, or a cyclic patch without a rotation, at `mesh`; `compressible_bc` other than `auto` and a `sponge_form` on a seam patch, at that key; a sponge or `mass_spring_damper` on any patch of a mesh with a seam, at its key; `dynamic_mesh.enabled`, at that key; a seam patch as a side of the mixing plane, at `mixing_plane.upstream_patch` or `mixing_plane.downstream_patch`; a pair about another axis than the zone, or a zone with one side of a seam only, at `sources.<name>.zone`.
- **D6.** The mass flux of a seam face for reports is the mean of the two cells, as on an inner face. `docs/case-schema.md` says what the solver takes. No schema key, so no golden and no Studio row.

## Set-ups

Gas `gamma` 1.4, `R` 287; `cfl` 0.8; axis z; radii 0.5 to 1. Library meshes are built by the tests from points on cylinders; the circle is built by turning the points of the passage by `m` times its angle and joining the copies.

- **U**: a sector of 30 degrees, 4 around, 4 radial, 4 axial over 0.4; the inner points, those of the seams included, moved by up to a tenth of a cell, alike on both seams, so that seam faces are warped. Stream `rho` 1.2, `u_z` 120, `p` 1e5, fixed at the inlet, pressure outlet. With the whole sector turning at 300 rad/s and without a zone. HLLC, `rk` 2.
- **S**: a sector of 30 degrees without moved points, 6 around, 4 radial, 4 axial, closed by slip walls at both ends, turning at 100 rad/s as a whole. Start: solid-body rotation, `T = 300 + omega^2 (r^2 - 0.25)/(2 c_p)`, `p = 1e5 (T/300)^(gamma/(gamma-1))`. First order, HLLC, 200 steps.
- **C**: the moved mesh of U with the passage angle 20 degrees (circle: 18 copies) or 90 degrees (4 copies). Start: the stream with `rho` and `p` times `1 + 0.1 s` and the velocity plus `30 s` in the radial, `40 s'` in the angular direction, `s`, `s'` sines of the angle within the passage, `r` and `z` that repeat with it. Passage and circle each take 200 steps of their own `max_dt`. Every cell of every copy is turned back and compared.
- **A**: `annulus_3d_sector`, 30 degrees, 4 around, 4 radial, 8 axial over 0.4, the stream of U, a zone at 300 rad/s over the whole sector and over its middle layers, through a case.
- **P**: the blade row of set-up P of ADR 1531 with its gas, conditions, scheme (`first_order`), plane and stopping rule, through a polyMesh directory and `mesh.periodic_pairs`. *One passage*: 4 of the 72 cells around upstream, from the second cell to the sixth, so that the blade stands in the middle and the seams lie in the gas; downstream 3 of 54 cells. The bands of a plane must have equal areas on both sides, so the pitch of the two sides is the same, and 60 cells around are not divisible by 18: the circle of this route has 54 cells downstream in place of 60. *Three passages*: 12 of 72 and 10 of 60 cells, against the circle of ADR 1531 as it stands.

## Checks

`crates/rcfd-fv/tests/compressible_seam_f1424.rs` (U, S, C, X) and `crates/rcfd-api/tests/compressible_passage_f1424.rs` (A, P, R, M). Each registered run is made once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| U1 U, with and without the zone, first order and van Leer, 200 steps: largest relative change of `rho`, `p` and `u` (over 120) in any cell | `<= 1e-12` | [tolerances.md](../process/tolerances.md), only rounding | 3e-15 | 300 | code verification |
| S1 S: largest difference between cells of one ring in `rho`, `p` (relative) and the cylindrical velocity (over 100 m/s): the seam cells against those in the middle | `<= 1e-12` | tolerances.md, only rounding | 1e-14 | 100 | code verification |
| S2 S, from the start of C in place of the solid body: relative change of total mass and energy | `<= 1e-12` | tolerances.md, only rounding (DR1) | 1e-14 | 100 | code verification |
| C1 C, 20 degrees, first order, zone at 300 rad/s, HLLC, Roe, Rusanov and AUSM+: largest difference of any cell of the circle, turned back, from the passage; `rho`, `p` relative to the stream, `u` over 120 | `<= 1e-12` | tolerances.md, same discrete problem, only rounding | 2e-14 | 50 | code verification |
| C2 C, 90 degrees, van Leer, HLLC: with the zone and `rk` 2, without it and `rk` 3 | `<= 1e-12` | as C1; DR4 | 5e-14 | 20 | code verification |
| C3 C, 20 degrees, van Leer: largest difference between the copies of the circle itself | `>= 1e-10` | negative control of DR4: a hundred times the limit of C2 | 1e-4 | 1e6 | code verification (negative control) |
| A1 A, both zones, `first_order` and `tvd_van_leer`, 200 steps: as U1 | `<= 1e-12` | as U1 | 3e-15 | 300 | code verification |
| P1 P, one passage against the circle with 54 cells downstream: both converged; the five fluxes of each band on both sides of the plane times 18 (mass, total enthalpy, normal, angular and radial momentum; the last two over mass flux times 120 m/s) | converged; `<= 1e-10` | acceptance; tolerances.md, same discrete problem by two routes (1e-8), set tighter | 1e-12 | 100 | code verification |
| P2 the same runs: rothalpy at every station and of each band at the plane, over `H` = `c_p` 300 | `<= 1e-10` | as P1 | 1e-12 | 100 | code verification |
| P3 the same runs: every cell of the circle against its cell in the passage, scaled as C1 | `<= 1e-10` | as P1 | 1e-12 | 100 | code verification |
| P4 P, three passages against the circle of ADR 1531: P1 (times 6), P2 and P3 | `<= 1e-10` | as P1 | 1e-12 | 100 | code verification |
| P5 one passage alone: rothalpy at every station and band against `H` | `<= 1e-3` | ADR 1531 P2 | 3.5e-4 | 3 | code verification |
| P6 one passage alone: rise of the total enthalpy over `H` in each band | `>= 1e-2` | ADR 1531 P3, negative control of P5 | 2.6e-2 | 2.6 | code verification (negative control) |
| M1 P, one passage: `mass_flow` reports of the two seam patches of the row: their sum over the larger of them | `<= 1e-12` | tolerances.md, only rounding; D6 | 1e-15 | 1000 | code verification |
| R1 the located errors of D5 | each at its path | D5 | refused | exact | code verification |
| X1 the errors of D2 | an error each | D2 | errors | exact | code verification |
| K1 `baseline_hashes` | passes | acceptance | passes | exact | unchanged default output |
| Y existing tests, unedited, that the pull request check selects, `rotating_zone_f1413`, `compressible_mrf_f1413`, `mixing_plane_compressible_f1206` among them | no failure that the base does not have | rules 3, 7 | 0 | exact | unchanged default output |
| Z rustfmt, clippy with `-D warnings`, every tracked mutation patch with `git apply --check`, proposal check, `process_report.py --check` | clean; the last may name `docs/adr/index.md` | rules 7, 9 | clean | exact | unchanged default output |

The estimates are arithmetic only: rounding of 1e-16 per operation, some ten operations per face, growing at most with the root of 400 stages where the scheme damps; U1 and A1 from the measured 2.1e-15 of ADR 1531 W1; P from the stopping rule 1e-12, which one route can meet a step earlier than the other.

### Mutations

Each is committed beside its test and must fail there for its own reason.

- MU1 the velocity of the partner cell is not turned: C1. `crates/rcfd-fv/tests/compressible_seam_f1424.mutation.patch`.
- MU2 the momentum flux handed to the partner cell is not turned: C1. `crates/rcfd-fv/tests/compressible_seam_f1424.flux.mutation.patch`.
- MU3 the slope of the partner's velocity is not turned: C2. `crates/rcfd-fv/tests/compressible_seam_f1424.slope.mutation.patch`.
- MU4 the seam faces of a zone take no frame speed, so the work term and the frame flux are missing there: U1. `crates/rcfd-fv/tests/compressible_seam_f1424.frame.mutation.patch`.

MU1 cannot show in U1: an axial stream is the same in every frame. That is why C stands beside it.

## Runs

No test runs on the shared machine. All rows but Z run hosted: the two new files on Windows by `gate.yml` with `only`, then K1, Y and the mutations by the checks of the pull request. A run that ends before a test has given its result (runner, build) is repeated and named; it is not a second run of the check.

## Decision rule

**done** when every row is met in its one run and MU1 to MU4 are caught; otherwise partial, a missed row an ignored `*_known_miss` record with its limit.

## Not covered

- Agreement with a measured rotor or stage; viscosity and turbulence (the solver has none).
- A limited reconstruction at a passage angle that is not a multiple of 90 degrees gives one passage that differs from the circle, as the copies of the circle differ among themselves (DR4, C3). The size of that difference is of the order of the truncation error and has no limit here.
- Whether the values at open patches repeat with the passage (a fixed velocity or flow direction across the axis does not) is not checked, as in the incompressible solver.
- Translational pairs, moving meshes, sponges and spring walls with a seam (refused); different pitches on the two sides of a mixing plane (refused by its area check).
- A flow of the full circle that does not repeat from passage to passage.

## Amendment 1 (2026-12-25, after runs 51708263010 and 51708352800, before the run of the new row)

Both runs met every row of the two new test files. Their output shows that C1 and C2 ask less than they should: the waves of the start leave through the open ends, and after 200 steps the state is only 1.6e-5 to 2.7e-5 (C1) and 1e-7 to 4.3e-7 (C2) off the uniform stream. The comparison at the end is then one of two nearly uniform states; MU1 still shows, but with 5e-7. C1 and C2 stay as they are. A new row compares while the waves are there:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| C4 the set-ups of C1 (four fluxes) and C2 (both): the largest difference as there, over all cells after every one of the first 40 steps | `<= 1e-12` | [tolerances.md](../process/tolerances.md), same discrete problem, only rounding | 2e-14 | 50 | code verification |
| C5 the same runs: the state of the passage after the first 10 steps is off the stream by | `>= 1e-2` | control of C4: ten thousand million times its limit | 1e-1 | 10 | code verification (negative control) |

No code of the solver changes. The decision rule stays, with C4 and C5 among its rows.

## Addendum 1 (2026-12-25): results

Hosted, Windows, release. Run 51708263010 (`gate.yml`, `only`) gave the verdicts of the two new test files; run 51708352800, the same code on a gate branch, printed the numbers and ran the mutations; run 51712563268 gave C4 and C5 and printed the library numbers again, with the same digits.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| U1 | `<= 1e-12` | 3.4e-15 at most (no zone, zone; first order, van Leer) | yes |
| S1 | `<= 1e-12` | 6.1e-15 | yes |
| S2 | `<= 1e-12` | mass 2.2e-16, energy 2.2e-16 | yes |
| C1 | `<= 1e-12` | HLLC 4.7e-15, Roe 4.4e-15, Rusanov 1.9e-15, AUSM+ 5.3e-15 | yes, on a state close to the stream (amendment 1) |
| C2 | `<= 1e-12` | zone 3.1e-15, no zone 2.1e-15 | yes, likewise |
| C3 | `>= 1e-10` | 2.4e-6 among the copies; passage against circle 3.6e-6 | yes |
| C4 | `<= 1e-12` | 5.7e-15 at most over six set-ups | yes |
| C5 | `>= 1e-2` | 1.2e-2 (Rusanov) to 2.1e-1 | yes |
| A1 | `<= 1e-12` | 3.7e-15 at most | yes |
| P1 | converged; `<= 1e-10` | 3145 and 3146 steps; mass 1.85e-12, total enthalpy 1.94e-12, normal 6.9e-13, angular 1.47e-12, radial 1.2e-14 | yes |
| P2 | `<= 1e-10` | 1.1e-13 | yes |
| P3 | `<= 1e-10` | 4.9e-12 | yes |
| P4 | converged; `<= 1e-10` | 3155 and 3155 steps; fluxes 9.2e-15, rothalpy 3.3e-15, cells 2.2e-14 | yes |
| P5 | `<= 1e-3` | 3.50e-4 | yes |
| P6 | `>= 1e-2` | 2.65e-2 | yes |
| M1 | `<= 1e-12` | 2.3e-16 (15.3 kg/s through the seams of the row) | yes |
| R1 | each at its path | 11 of 11 | yes |
| X1 | an error each | 17 of 17 | yes |
| K1, Y | pass | run by the checks of the pull request | see there |
| Z | clean | rustfmt, clippy, every tracked mutation patch applies, proposal check, `process_report.py --check` | yes |

Mutations, each caught by the named test for its own reason: MU1 by C1 (5.1e-7), MU2 by C1 (1.2), MU3 by C2 (3.6e-9), MU4 by U1 (1.4).

What this shows and what it does not:

- P1 to P3 are larger than P4 because the passage stopped one step before its circle, by the stopping rule at 1e-12.
- One passage (P1) is compared with a circle that has 54 cells downstream; the circle of ADR 1531 with 60 is compared with three passages (P4). The row itself is the same in both.
- C3 is measured after the waves have left. It proves that a limited circle does not repeat itself at 20 degrees; it does not measure how far a limited passage is from its circle in a real flow.
- Not run: the workspace suite, the full gate, the Studio tests.

Existing tests, goldens and mutation patches edited: none. New schema keys: none.

Size (actual): done; 0 further registrations, 1 amendment; 0; 1; about 300000.

Decision by the registered rule: **done**, once K1 and Y are green in the checks of the pull request.

## Open questions for the maintainer

Q1. Should the limiter act on velocity components that turn with the frame, so that one passage is the circle at every angle with `tvd_*` reconstruction too? (a) Leave it: the difference is an error of the scheme that the circle has as well. (b) A new item with an opt-in key, as it would change results by default. Recommendation: (a) until a limited run of a real row shows a difference that matters.

## For the lead: roadmap entries

> Status of F-1424: done.

> Note: `docs/roadmap/proposals/1540-F-1424.json`.
