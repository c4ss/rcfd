# ADR 1531: F-1413 registration: a rotating zone in the compressible solver

Status: **REGISTERED 2026-12-24, written before any code of F-1413 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1413-compressible-rotating-zone.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1206 (partial, [ADR 1483](1483-f1206-registration-compressible-mixing-plane-on-the-compressible-solver.md)). Written by Claude Opus 5.6 (`claude-opus-5-6`). Branch `f1413-compressible-rotating-zone` from cf79fc2f5.

Size (agent): done; 0; 0; 0; 250000

Acceptance: "an opt-in zone of the compressible solver turns about an axis with the absolute velocity as unknown; a uniform axial stream through a turning zone stays unchanged; along a turning passage the rothalpy of ADR 1108 (Wu 1952, eq. (9)) is constant and, through the plane, mass and total enthalpy are conserved per band; a case without it is bit-identical (baseline_hashes); every limit is registered in the ADR before the run."

## What was read

- [ADR 0008](0008-mrf.md) (the incompressible MRF zone), [ADR 1108](1108-f126-registration-compressible-mixed-out-state-rothalpy-and-downstream-velocity.md) and ADR 1483 in full; ADR 0113 and ADR 0090 D2 through the code that cites them; the code named in the brief.
- **[W]** Chung-Hua Wu, NACA TN 2604 (1952), printed page 9, eq. (9): `I = h + W^2/2 - U^2/2 = H - omega (V_u r)`, and page 27, `I` is constant along streamlines of isentropic flow. Taken from the reading recorded in ADR 1108; the report itself was not opened again.
- No other source. The equations below are derived here from the Euler equations. No vendor code or documentation was used.

## Derivation

`O` is the angular velocity vector of the zone, `w = O x (r - o)` its frame velocity, `u` the absolute velocity, `v = u - w` the velocity relative to the zone.

- **DR1, equations.** For a volume that turns with the zone the balance of `U = (rho, rho u, rho E)` has the flux `F(U).n - (w.n) U` (the flux of a moving mesh, ADR 0090 D2). Its vectors are written in axes at rest. A flow that is steady seen from the zone has a momentum vector that turns with it, `d(rho u)/dt = O x (rho u)`; moved to the right this is the source `-O x (rho u)`. Density and total energy are scalars and get no source. So in the zone:

      d(rho)/dt   + div(rho v)             = 0
      d(rho u)/dt + div(rho v u) + grad p  = -O x (rho u)
      d(rho E)/dt + div(rho E v + p u)     = 0

  The momentum equation is that of ADR 0008 with density. As there, it is the frozen-rotor approximation: exact where the flow is steady in the zone and symmetric about the axis across its boundary.
- **DR2, rothalpy.** From the energy equation and continuity, `rho v.grad H = -div(p w) = -w.grad p`, as `div w = 0`. The momentum equation times `w` gives `w.grad p = -rho v.grad(w.u) + rho u.(v.grad w) - rho w.(O x u)`. Here `u.(v.grad w) = u.(O x v) = -u.(O x w)` (as `u.(O x u) = 0`) `= w.(O x u)`. The last two terms cancel, so `v.grad(H - w.u) = 0`, and `H - w.u` is [W] eq. (9). Entropy does not enter: `I` is also constant through a loss, so it can be asked of a blade row with incidence.
- **DR3, free stream.** For a uniform stream along the axis `O x u = 0`, and a cell keeps it if `sum_f (w.S)_f = 0`. `w` is linear in space with zero divergence, so the sum vanishes when each face carries the exact integral of `w.dS` over the triangle fan that also gives its area vector (`polygon_geometry`). `w` at the face centre times `S` is that integral only for a plane face, as the face centre is the mean weighted by the areas and not by the area vectors.
- **DR4, faces at the edge of the zone.** An open patch and the interface to other cells get no frame flux, so they must be surfaces of revolution (ADR 0008; same check, same limit 1e-6). A slip wall lets nothing through, so its flux is only `p (n, w.n)`: it may have any shape and turns with the zone. That is what makes blades possible, which the incompressible zone refuses. At a surface of revolution `w.n = 0` and nothing changes. The term `p w.n` is the power of the blades.

## Design

- **D1, library.** New file `crates/rcfd-fv/src/rotating_zone.rs`: the zone (`MrfZone` and its cells), the check of DR4 and the normal frame speed of every face, `int w.dS / S`. `CompressibleSolver::set_rotating_zones` takes the zones and, per patch, whether it turns with them. `residual_walled` hands the speeds to the existing flux of a moving mesh, whose slip wall already mirrors relative to the wall, and adds the source of DR1. `max_dt` then is `max_dt_moving` with these speeds. Without zones every branch is the present one. With zones, a sponge, a mass-spring-damper wall, `step_ale` and `replace_mesh` are errors, in either order of the calls.
- **D2, case.** The zone is the existing source `sources.<name>` with `type = "mrf"` and its keys `zone`, `box_min`, `box_max`, `cell_zone`, `rotation_axis`, `rotation_origin`, `angular_velocity`. The opt-in is `compressible.mrf` (boolean, default false, left out of the hash and of written files at its default), beside `compressible.mixing_plane` and for the reason given in amendment 2 of ADR 1483. With another algorithm it changes nothing. Slip walls turn; the two patches of a mixing plane are open patches.
- **D3, refusals**, before the run, each at its key:
  - an `mrf` source without the key: as before, at `sources.<name>.type`, and every other type of source with or without it;
  - `compressible.mode = "transient"`, at `compressible.mrf`; with it a moving mesh, which needs `transient`;
  - `cyclic_seams = true`, at that key: the compressible solver has no periodic patches;
  - a sponge, at `boundaries.<patch>.sponge_form`, and `mass_spring_damper`, at `boundaries.<patch>.compressible_bc`: both hold a state fixed to a mesh at rest;
  - an open patch or an interface that is no surface of revolution, overlapping zones, an empty zone, at `sources.<name>.zone`, as for the incompressible zone;
  - a zone from a register of initial fields, at its register: the registers read the incompressible initial fields.
- **D4, registry.** The condition `mr_alg` must hold with the key, but its line is context of the committed patches of F-1110 and F-1230, so it cannot change. A new list `widened_f1413` in the registry file names a condition and a further alternative; the parser joins them with `any`. The refusals of D3 that need no mesh go in a new list `conditions_f1413`. The mesh property `mrf_non_axisymmetry` leaves out the walls that turn.
- **D5.** One row in the Studio inventory, and `docs/case-schema.md`.

## Set-ups

Gas `gamma` 1.4, `R` 287; HLLC, `rk_order` 2, `cfl` 0.8. Axis z. Meshes are built by the tests from points on cylinders.

- **A**: the ring and stream U of ADR 1483 (24 around, 4 + 4 axial, 4 radial, `rho` 1.2, `u_z` 120, `p` 1e5, mixing plane with 4 bands), a zone at 300 rad/s (300 m/s at the tip) over the whole upstream block, and over its two middle layers.
- **W**: one closed ring, radii 0.5 to 1, 12 around, 4 radial, 4 axial over 0.4, every inner point moved by a fixed pattern of up to a tenth of the cell, so that inner faces are warped; the same stream and speed, through the library.
- **B**: a duct between two radial planes 30 degrees apart, radii 0.5 to 1, length 0.25, all four walls slip, turning at 100 rad/s. Exact solution: `u = w + (0, 0, 100)`, `T = 300 + omega^2 (r^2 - 0.25)/(2 c_p)`, `p = 1e5 (T/300)^(gamma/(gamma-1))`. It solves DR1: `v = (0, 0, 100)` is uniform, and `dp/dr = rho omega^2 r`. Its rothalpy is `c_p 300 - omega^2/8 + 100^2/2` everywhere. The inlet holds the exact state and the outlet the exact pressure, layer by layer. `n` radial, `n` around, `n/2` axial cells, `n` = 4, 8, 16; `tvd_van_leer`; started from the exact solution, 4000 steps or until the density changes by less than 1e-12 per step.
- **P**, a blade row before the plane: upstream block of length 0.4, radii 0.5 to 1, 72 around, 6 radial, 16 axial; 18 flat blades without thickness in planes through the axis, from z = 0.1 to 0.35 (every fourth cell around), the cell zone of the whole block turning at 140 rad/s; downstream block of length 0.2 with 60 around, 6 radial, 6 axial. `zmin` `total_inlet` 116410 Pa, 300 K, along the axis; `zmax` `pressure_outlet` 1e5; other walls slip. Start `rho` 1.2128, `u_z` 160, `p` 1e5 (the isentropic state at 160 m/s). `first_order`, `steady_tolerance` 1e-12; plane with 2 bands, `relax` 0.5, `tolerance` 1e-10; at most 20000 steps. The mesh goes through a polyMesh directory. Mean incidence 32 degrees.

Rothalpy at a station of P: the sums over the faces of an axial plane of the solver's own flux of energy less `omega` times that of angular momentum, over that of mass. At the upstream patch of the plane, per band, `GasBandState::rothalpy`. Reference: `c_p` 300, the total enthalpy that the inlet holds without swirl.

## Checks

`crates/rcfd-fv/tests/rotating_zone_f1413.rs` (W, B, X) and `crates/rcfd-api/tests/compressible_mrf_f1413.rs` (the others). Each registered run is made once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 A, both zones, `first_order` and `tvd_van_leer`, 200 steps: largest relative change of `rho`, `p` and `u` (over 120) in any cell | `<= 1e-12` | acceptance ("stays unchanged"); [tolerances.md](../process/tolerances.md), only rounding | 1e-14 | 100 | code verification |
| W1 W, 200 steps: the same measure | `<= 1e-12` | as A1 | 1e-14 | 100 | code verification |
| W2 W: largest `abs(sum_f w(x_f).S_f)` of a cell over `sum_f abs(w(x_f)) abs(S_f)`, the frame flux from face centres | `>= 1e-6` | negative control of W1: without DR3 the stream would change | 1e-4 | 100 | code verification (negative control) |
| B1 B, `n` = 16: largest `abs(I - I_exact)/H` of any cell, `H` = `c_p` 300 | `<= 1e-3` | acceptance; tolerances.md, closed form exact only for the continuum | 3e-4 | 3 | code verification |
| B2 B, `n` = 16: mean over the volume of the relative error of `p` | `<= 1e-3` | tolerances.md, as B1 | 2e-4 | 5 | code verification |
| B3 B: observed order of B2 from `n` = 8 to 16 | `>= 0.9` | tolerances.md, formal order less 0.1; the wall pressure of the solver is of order 1 | 1.5 | 1.7 | solution verification |
| B4 B, `n` = 16: largest less smallest total enthalpy over `H` | `>= 1e-2` | negative control of B1: ten times its limit | 2.2e-2 | 2.2 | code verification (negative control) |
| P1 P: converged; mass and total-enthalpy flux of each band, one side of the plane against the other | converged; `<= 1e-8` | acceptance; tolerances.md, same discrete problem by two routes; ADR 1483 N1 | 1e-10 | 100 | code verification |
| P2 P: rothalpy at every station from the inlet to the plane, and per band at the plane, against `c_p` 300, relative | `<= 1e-3` | acceptance; tolerances.md, closed form exact only for the continuum | 1e-4 | 10 | code verification |
| P3 P: total enthalpy at the plane less that of the inlet, relative, in each band | `>= 1e-2` | negative control of P2: ten times its limit; the row does work | 2e-2 | 2 | code verification (negative control) |
| P4 P: normal, angular and radial momentum of each band across the plane, scaled as in ADR 1483 N3 | `<= 1e-8` | tolerances.md, as P1; the first solved run with swirl at this plane | 1e-10 | 100 | code verification |
| R1 the refusals of D3, each at its path | refused | D3 | refused | exact | code verification |
| R2 the registry entry `mrf` fires exactly where `sources::check` refuses: 6 algorithms, 2 modes, key absent, false, true, and 5 sets of sources and patches | 180 of 180 | ADR 1306 B1; D4 | 180 | exact | code verification |
| X1 library: zones with a sponge, a mass-spring-damper wall, `step_ale`, `replace_mesh`, either order; an open patch that is not of revolution | an error each | D1 | errors | exact | code verification |
| K1 a case with the key false has the hash and text of the case without it; a SIMPLEC run with an `mrf` zone and the key true has the bits of the run without the key | equal | D2; rule 3 | equal | exact | unchanged default output |
| K2 a compressible run with a zone at 0 rad/s has the values of the run without the zone, 50 steps of A | equal | D1; tolerances.md, bit-identity | equal | exact | code verification |
| K3 `baseline_hashes` | passes | acceptance | passes | exact | unchanged default output |
| Y existing tests, unedited: unit tests of `rcfd-fv` and `rcfd-api`; the tests of the compressible solver, MRF, the mixing plane, the registry, the feature list, the schema and the case hashes; `docs_site` | no failure that the base does not have | rules 3, 7 | 0 | exact | unchanged default output |
| Z rustfmt, clippy with `-D warnings`, every tracked mutation patch with `git apply --check`, proposal check, `process_report.py --check` | clean; the last may name `docs/adr/index.md` | rules 7, 9 | clean | exact | unchanged default output |

Where the estimates come from (arithmetic only, nothing was run):

- B: at a slip wall the flux has the pressure of the cell. Balancing the last cell gives it an error of `h/4 dp/dr`, 95 Pa of 1.05e5 at the outer wall for `n` = 16, in one cell of 16. As an enthalpy that is 76 J/kg of 3e5.
- P2: energy is conserved exactly, angular momentum only to truncation. A first-order flux on the faces around loses `v_theta D_theta/(2 u_z r)` of the angular momentum per unit of length, 0.4 % over the row, that is 0.4 % of the work of 7000 J/kg, 1e-4 of `H`.
- P3: `omega^2 r^2` is 7600 J/kg in the mean of the inner band; with a slip factor of 0.85, 2.1e-2 of `H`.

### Mutations

- MU1 the source `-O x (rho u)` is left out: B1. Committed as `crates/rcfd-fv/tests/rotating_zone_f1413.mutation.patch`.
- MU2 the slip walls do not turn: B1. Committed as `crates/rcfd-fv/tests/rotating_zone_f1413.walls.mutation.patch`.
- MU3 the case gives the zone the opposite sense: P2. Committed as `crates/rcfd-api/tests/compressible_mrf_f1413.mutation.patch`.

## Runs

No test runs on the shared machine. All rows but Z run hosted, on Windows, by `gate.yml` with `only`; the mutations by `scripts/pr_check.py mutations` on a temporary gate branch. Order: first the two new test files, then the mutations, then K3 and Y. A run that ends before a test has given its result (runner, build) is repeated and named; it is not a second run of the check.

## Decision rule

**done** when every row is met in its one run and MU1 to MU3 are caught; otherwise partial, a missed row an ignored `*_known_miss` record with its limit.

## Not covered

- Agreement with a measured rotor or stage (F-126), viscosity, turbulence, tip gaps (a wall at rest that is not of revolution inside the zone), one passage between periodic patches (the solver has none; a row is meshed over the full circle), transient runs, moving meshes, supersonic flow through the plane.
- Reports of force and moment stay refused with this solver, so the torque of the row is not a report; it follows from the total enthalpy.
- A flow that is not symmetric about the axis across the edge of the zone is the frozen-rotor approximation, as for the incompressible zone.

## Amendment 1 (2026-12-24, after run 51635576033, before any corrected run)

Run 51635576033 (commit e925f2978) met A1, W1, W2, B1 to B4, P1, P2, P3, R1, R2, X1, K1 and K2. It missed **P4**: the angular and radial momentum of a band agree to 2.3e-12 and 4.9e-14, but the normal momentum is 4.36e-4 apart (limit 1e-8).

The registration is wrong there, not the plane. The two sides of P are polygons of 72 and 60 sides, so the area of a band differs, by `1 - (1 - (2 pi/60)^2/6)/(1 - (2 pi/72)^2/6)` = 5.6e-4. The step between them is a wall under pressure, and by ADR 1483 DR4 the plane passes `I2' = I2 + p_m (A' - A)`, not `I2`. N3 of ADR 1483, from which P4 takes its scale, had 24 cells on both sides, where the step is zero. With `p` 1e5 against `p + rho u^2` of about 1.3e5 the force is 4.3e-4 of `I2`, the size of the miss.

- P4 stays missed. It becomes the ignored test `p4_normal_momentum_without_the_step_known_miss`, with its limit.
- New row, one run:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| P5 P: normal momentum of each band of the downstream side against that of the upstream side with the force `p_m (A' - A)` of the step, over the latter; `A`, `A'` from the area vectors, `p_m` the mixed-out pressure on the upstream side's own area (`average_gas`, `pass_gas`; not `step_force`) | `<= 1e-8` | tolerances.md, same discrete problem by two routes; ADR 1483 DR4 | 1e-11 | 1000 | code verification |

The test of P then asserts P1, P2, P3, P5 and the angular and radial part of P4. No code of the solver or the case changes. The gate log holds no output of a test that passed, so the run of P5 repeats both files and prints their numbers; the verdict of the other rows is that of run 51635576033.

The decision rule stays: with P4 missed, the item is partial by its letter.

## Addendum 1 (2026-12-24): results

Hosted, Windows, release. Run 51635576033 (e925f2978) gave the verdicts of the two new test files, run 51638333359 (the same code, the test file of amendment 1) their numbers, the verdict of P5 and the mutations, run 51642380984 (7614305c8) K3 and Y. The two runs of the test files print the same digits where both print.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | `<= 1e-12` | first_order 1.38e-15 and 1.40e-15, tvd_van_leer 1.45e-15 and 1.55e-15 (whole block, two layers) | yes |
| W1 | `<= 1e-12` | first order 1.62e-15, van Leer 2.09e-15 | yes |
| W2 | `>= 1e-6` | 1.84e-3 | yes |
| B1 | `<= 1e-3` | 1.53e-4 | yes |
| B2 | `<= 1e-3` | 5.05e-5 | yes |
| B3 | `>= 0.9` | 1.59 | yes |
| B4 | `>= 1e-2` | 2.35e-2 | yes |
| P1 | converged; `<= 1e-8` | 3155 steps; mass 2.98e-12, total enthalpy 3.29e-12 | yes |
| P2 | `<= 1e-3` | 3.50e-4 (inner band at the plane; outer band 6.2e-6, stations up to 1.45e-4) | yes |
| P3 | `>= 1e-2` | 2.65e-2 (inner band; outer band 4.87e-2) | yes |
| P4 | `<= 1e-8` | normal **4.36e-4**; angular 2.3e-12, radial 4.9e-14 | **no** (amendment 1) |
| P5 | `<= 1e-8` | 1.56e-12 | yes |
| R1 | refused | 12 of 12, each at its path | yes |
| R2 | 180 of 180 | 180; the registry fires in 100 | yes |
| X1 | an error each | 10 of 10 | yes |
| K1 | equal | equal (768 values) | yes |
| K2 | equal | equal (768 cells) | yes |
| K3 | passes | passes | yes |
| Y | no failure that the base does not have | 184 binaries, 1468 tests passed, 0 failed, 258 ignored | yes |
| Z | clean | clean; every tracked `*.mutation.patch` applies; `process_report.py --check` named `docs/adr/index.md` before it was written anew | yes |

Mutations, all caught by the named test for its own reason: MU1 by B1 (3.80e-3), MU2 by B1 (3.6e3), MU3 by P2 (9.7e-2).

What this shows and what it does not:

- With `n` = 8 and 16 the duct B stopped at 4000 steps with a density change of 1.8e-7 and 3.6e-7 per step, not at 1e-12. The registration allows that, but the errors of B hold a small unsteady part, and the order 1.59 with them. The cause was not looked for; without the source (MU1) the same meshes settle to 1.5e-10 and below.
- P2 is met with a margin of 3, not the estimated 10. The rothalpy of a first-order run drifts by 1.4e-4 of `H` over the row; that is 0.4 % of the mean work, as estimated. The value of a band at the plane also holds what the bands exchange with each other, which was not measured.
- P4 is an error of the registration (amendment 1). It stays as an ignored record.
- Not run: the workspace suite, the full gate, the Studio tests (one inventory row and its counts).

Existing tests, goldens and mutation patches edited: none.

Size (actual): partial; 0 further registrations, 1 amendment; 0; 1; about 300000.

Decision by the registered rule: **partial**, by its letter, as P4 is missed. Every clause of the acceptance is met, each in its first run.

## Open questions for the maintainer

Q1. May F-1413 count as done? (a) Yes: the acceptance is met; P4 went beyond it and left out a force that ADR 1483 had already derived. (b) Partial until something further is shown. Recommendation: (a).

## For the lead: roadmap entries

> Status of F-1413: partial (by the letter of the registered rule; see question 1).

> Note, gap and one follow-up (rotationally periodic patches in the compressible solver): `docs/roadmap/proposals/1531-F-1413.json`.

## Note of the lead (2026-12-24): F-1413 counts as done

Question 1 is answered (a), under the maintainer's standing instruction to take the recommended option. Every clause of the acceptance is
met in its first run. P4 stays missed and stays in the tests as an ignored record; P5 shows that the missing force of the step is its
whole cause. No limit changed.
