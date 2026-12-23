# ADR 1429: F-330 registration: case keys for the compressible impedance boundary, the sponge layer and the mass-spring-damper wall

Status: **REGISTERED 2026-12-23, written before any code of F-330 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f330-acoustic-boundary-keys.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-243 (ADR 0233), F-331 (ADR 0237), F-332 (ADR 0243). Written by Claude Opus 5.6 (`claude-opus-5-6`). Branch `f330-acoustic-boundary-keys` from 7dcfefaa8, scratch folder `E:/projects/cfd/w49i-work/f330-scratch`.

Size (agent): done; 0; 2; 1; 148485

## What is there (base 7dcfefaa8, read, not run)

- The three library parts exist in `rcfd-fv`: `CompBc::Impedance`, `sponge.rs` with `set_sponge`, `MsdWall` with `set_msd_wall`. No file of `rcfd-api` names any of them: nothing has been wired since the item was written.
- Since then the settings tree has `hash_omit_default` (ADR 0156) and `write_omit_default` (ADR 1109). A key with both is in neither the hash nor the written text while it holds its default. This is the "registered normalisation" of the acceptance, and with it `case_hashes_w48u.rs` needs **no** edit; the approval of 2026-11-18 is not used.
- The checks of ADR 0233, 0237 and 0243 start from a pulse or a wave train. A case file can only start from a uniform state or a Riemann problem. So a check "from a case file" also needs an initial field from expressions (D5).
- The test `w6_refusals` of `msd_wall_f332.rs` holds that `set_sponge` refuses a solver with a wall and `set_msd_wall` one with a sponge. The acceptance asks for both together. The existing test stays, so both calls keep their refusal and the pair is set by a new call (D4).
- A restart of a compressible run is refused today; the state of the wall and the memory of the sponge need no restart entry.

## Design

All new keys have `hash_omit_default` and `write_omit_default`. They act with `solver.algorithm = "compressible"` only; elsewhere they are located errors.

- **D1. Impedance.** `boundaries.<patch>.compressible_bc = "impedance"` with `impedance_value` [Pa s/m] (default -1 = unset, an error) and the reference pressure `pressure_value`. It is `CompBc::Impedance { p, z }`. Zero is allowed (pressure release).
- **D2. Mass-spring-damper wall.** `compressible_bc = "mass_spring_damper"` with `wall_mass` [kg/m^2], `wall_stiffness` [Pa/m], `wall_damping` [Pa s/m] (default 0 each) and `pressure_value`. It is `MsdWall { p, r, m, k }`. A negative or non-finite value is an error at its key; all three zero is an error at `compressible_bc`.
- **D3. Sponge.** `boundaries.<patch>.sponge_form` = `none` (default) | `plain` | `matched`, `sponge_thickness` [m] (default 0) and `sponge_reflection` (default 1e-6). The layer lies in front of the patch: `SpongeLayer` with the patch's normal, its front plane `sponge_thickness` before the patch, exponent 2, the peak rate of ADR 0237 DR5 for `sponge_reflection` and the sound speed of the reference state. The patch keeps its own `compressible_bc`. The reference state is `compressible.initial.left`.
  - Located errors: a form with a thickness that is not positive and finite; a reflection outside (0, 1); a thickness without a form; `matched` with a reference velocity that is not zero; `compressible.initial.mode = "riemann"` (there is no single ambient state).
  - With the mesh: a patch that is not planar, a layer that holds no cell centre, a layer that leaves no cell free.
  - Several patches: the rate of a cell is the largest of the layers. All must have the same form; `matched` needs parallel normals, because the source of ADR 0237 uses only `n n^T`, and any profile along `n` is matched (ADR 0237 DR4). Other combinations are located errors.
- **D4. Wall and sponge in one step.** `CompressibleSolver::set_sponge_with_walls(sponge)` sets a sponge on a solver whose walls are set; `set_sponge` and `set_msd_wall` refuse as before, and their messages name the new call. `step` then takes one more path, whose stages advance the conserved state, the sponge memories and `(xi, v)` with the same weights. The three existing paths are not touched.
- **D5. Initial field.** `compressible.initial.mode = "expression"` with `density_expression`, `pressure_expression`, `velocity_expression_x`, `_y`, `_z` in `compressible.initial`: expressions of x, y, z at the cell centres with the dimensions of the quantity; an empty one takes the value of `left`. An expression with another mode is a located error. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): the alternative, a test that writes the wave into the solver, would not be a run from a case file.
- **D6. Moving meshes.** `mass_spring_damper` and a sponge are located errors with `[dynamic_mesh]` (the library refuses the wall, and the frame of a sponge on a moving mesh is a choice of ADR 0265 and 0344 that has no key). `impedance` is allowed (ADR 0233 D3).
- **D7. The step with a sponge.** `max_dt`, and `max_dt_moving` alike, is at most `1/s` with `s` the largest over the cells of `(rate_1 + rate_2) max(1, along) + shift`. Derivation: each stage of the three schemes is a convex combination of Euler steps; an Euler step of `dU/dt = -s (U - U_ref)` with `s dt <= 1` does not pass the reference. In the
  disc `|z + 1| <= 1` of ADR 0243 DR5 the source shifts the disc of an upwind step (centre `-cfl`, radius `cfl`) by at most 1, which stays inside for `cfl <= 1/2` (default 0.4). For the shifted form the pair (perturbation, memory) has the eigenvalues 0 and `-(rate + shift)`. The step is a minimum, so a run in which the limit does not bind keeps its bits; the layers of ADR 0237 have `rate dt` = 0.10.

## Set-ups

Common: gamma 1.4, density 1, pressure 1/1.4, so `c = rho c = 1`; solver defaults; waves are exact isentropic simple waves written as expressions; amplitude `1e-4 p0`. Every case is written to a file and read by `Case::load`, and stepped by `Simulation::step`.

- **P** (ADR 0233): 1600 x 1 cells on length 1, the pulse of width 0.05 at 0.5, `xmin` fixed ambient, to t = 1; probe and `R = A_ref/A_inc` as there.
- **N** (ADR 0237, A0): 240 x 1 cells on 1.2, the pulse of width 0.04 at 0.5, layer 0.2 in front of `xmax`, to t = 1.6. `Simulation` cannot step two runs together, so the measure is not the lockstep difference but the plain one: the probe is the cell nearest x = 0.72, `R = max |p - p0|` for t > 0.5 over the maximum before. The incident tail of five widths has passed at t = 0.42, the earliest reflection arrives at 0.58. It holds everything the lockstep measure holds and the scheme's own trail besides, so it is not weaker.
- **Z** (ADR 0243): 6400 x 1 cells on length 8, the train of wavelength 0.5, wall M (`m = 1/pi`, `k = 16 pi`, `r = 0.5`), the 400 probes, the window 4.6 to 6.6 and the least-squares split as there. **Zf**: the same on 1600 cells (100 cells per wavelength), for a fast test.
- **D30**, one oblique angle. A duct of height H = 0.625 with slip walls carries the first transverse mode, which is a pair of plane waves at +-30 degrees for the wavelength 0.625: `k = 2 pi/0.625`, `k_y = k/2 = pi/H`, `k_x = k cos 30`. Initial field: `p' = eps E(x) cos(k_y y) sin(k_x x)`, `u' = (k_x/k) p'`, `v' = eps E(x) (k_y/k) sin(k_y y) cos(k_x x)`, density isentropic. `E` is 1 on [1.7, 6.4] with sin^2 ramps of length 1.5 outside.
  Wall M at x = 8, 1024 x 80 cells (80 per wavelength), run to t = 6.1. Probes: cells at 0.1 to 0.6 from the wall; per column the projection of `p - p0` on `cos(k_y y)`; window 4.85 to 6.1; split with the wavenumber `k_x`. Closed form (ADR 0233 DR2): `R = (Z cos - 1)/(Z cos + 1)`, `Z = 0.5 - 1.8 i`: magnitude 0.783381, phase -1.092212 rad (at normal incidence 0.797309, -0.965685).
  Timing at the group speed 0.866: the plateau reaches the wall at 1.85 and settles for 2.3 (`e^{-2.6 x 2.3}` = 2.5e-3) before the reflection reaches the farthest probe at 4.85; the rear end of the plateau is at 6.98 at t = 6.1, before that probe (7.4).
- **C**, wall and sponge: 400 x 1 cells on length 1, the pulse of width 0.05 at 0.5; `xmax` a wall with `r = 3`, `m = 0.002`, `k = 0`; `xmin` slip behind a matched layer of 0.2; to t = 1.9. `R` at the probe as in P. `D` = the largest `|p - p0|` over the cells with x > 0.2 and the times t >= 1.6, over the incident peak (the reflected pulse has entered the layer by 1.55).

## Checks

`crates/rcfd-api/tests/acoustic_boundary_keys_f330.rs` (rows I to V), `crates/rcfd-fv/tests/sponge_with_wall_f330.rs` (rows L). Each is run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| I1, I2, I3 set-up P, `impedance_value` 1/3, 1, 3: difference to -0.5, 0, +0.5 | `<= 1e-2` each | acceptance | 5.4e-4, 2.1e-5, 5.5e-4 (ADR 0233 measured) | 18 | code verification |
| S1, S2, S3 set-up N: matched before `nonreflecting` with `reflection_value` 0; matched before `slip`; plain before `slip` | `R <= 1e-2` each | acceptance | below 1e-3 (lockstep 1.1e-6; the trail is not known) | 10 | code verification |
| S0 set-up N, `slip`, no sponge | `R >= 0.9` | negative control of S1 to S3; ADR 0237 NC0 | 0.93 | 1.03 | code verification (negative control) |
| M2 set-up Z, heavy: magnitude; phase | `<= 2e-2`; `<= 2e-2` rad | acceptance, read as ADR 0243 fixed it | 2.9e-4; 2.3e-4 | 69; 87 | code verification |
| M2f set-up Zf, the same | the same | acceptance | 1e-3; 7.4e-3 (ADR 0243 G, one refinement scaled) | 20; 2.7 | code verification |
| M2s set-up Zf with a matched sponge of 0.2 before `xmin` | the same | ADR 0243, proposed follow-up ("stays within 2 percent") | as M2f | as M2f | code verification |
| O30 set-up D30, heavy: magnitude; phase | `<= 5e-2`; `<= 5e-2` rad | ADR 0243, proposed follow-up ("at 30 degrees within 5 percent"), phase read as there | 2e-3; 1.3e-2 | 25; 3.8 | code verification |
| O30n the same measurement against the closed form of normal incidence: phase | `>= 0.1` rad | negative control of O30 (closed forms differ by 0.127) | 0.127 | 1.27 | code verification (negative control) |
| C1 set-up C: difference of `R` to 0.5; `D` | `<= 1e-2`; `<= 1e-2` | acceptance (reflection limits of both parts) | 6.0e-3 (ADR 0243 S1 on this grid); 1e-4 | 1.7; 100 | code verification |
| C0 set-up C without the sponge: `D` | `>= 0.2` | negative control of C1 | 0.49 | 2.5 | code verification (negative control) |
| W the case against the library solver set up by hand, 200 steps on 200 cells: impedance; wall M; matched and plain sponge; plain sponge with wall M: largest difference of a conserved variable over its ambient scale | `<= 1e-12` | [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-14 | 100 | code verification |
| V located errors, each at the named key: `impedance_value` negative, unset, NaN; `pressure_value` 0 and negative with `impedance` and with `mass_spring_damper`; each `wall_*` negative; all three zero; `sponge_thickness` 0, negative, infinite; `sponge_reflection` 0, 1, 1.5; thickness without a form; `matched` with a moving reference; `riemann` with a sponge; two forms; `matched` on two patches that are not parallel; wall and sponge with `[dynamic_mesh]`; wrong dimension of an initial expression; an initial expression with another mode; the new conditions without the compressible solver | an error at the key | acceptance; D1 to D6 | all | exact | code verification |
| V2 with the mesh: sponge before a curved patch; a layer thinner than half a cell; a layer over the whole mesh | an error at the sponge's key | D3 | all | exact | code verification |
| V3 the same cases with valid values | accepted | negative control of V | accepted | exact | code verification (negative control) |
| H1 every new key written with its default against the case without it: hash, written TOML and JSON | equal; no new key in the text | acceptance | equal | exact | unchanged default output |
| H2 every new key at another value: hash; text read back | differs; the same hash | D1 to D5 | as stated | exact | code verification |
| H3 `case_hashes_w48u`, unedited | pass | acceptance ("every existing case file's settings hash and written text unchanged") | pass | exact | unchanged default output |
| L1 `max_dt` with the layer of ADR 0237 D7 against no sponge | bit for bit | D7; rule 3 | equal | exact | unchanged default output |
| L2 `max_dt` with a steep layer (0.01 thick, two cells, `R0 = 1e-12`), and with the shifted form (`along` 2, `shift` 500) | `1/s` of D7 exactly; and below the CFL step | acceptance ("max_dt takes the sponge rate into account") | 1/2331 s | exact | code verification |
| L3 the pulse of N into the steep layer before a rigid wall, to t = 1.6: all states finite; largest `abs(p - p0)` over the incident peak | finite; `<= 2.05` | D7; a rigid wall doubles the pressure | below 2 | 1.03 | code verification |
| L4 merged step with a zero-rate sponge against the walled step; with `m = k = 0`, `r = 3` and a D7 layer against `CompBc::Impedance` with the same layer: plain, matched, shifted; Euler, RK2, RK3; 400 steps | bit for bit | rule 3; ADR 0243 DR3 | equal | exact | code verification |
| L5 the existing refusals of `set_sponge` and `set_msd_wall`; the merged step above the wall's limit; `set_sponge_with_walls` with an invalid sponge | refused | D4 | refused | exact | code verification |
| X existing tests, unedited: `rcfd-fv` `--lib`, `impedance_f243`, `msd_wall_f332`, the four `sponge_*`, `compressible_*`; `rcfd-api` `--lib`, the compressible, schema, hash, registry and moving-mesh files; `baseline_hashes`; `docs_site`; Studio inventory | 0 failed | rules 3, 7 | 0 | exact | unchanged default output |
| Q rustfmt, clippy with `-D warnings`, tracked mutation patches, proposal check, `process_report.py --check` | clean; the last may name generated files | rules 7, 9 | clean | exact | code verification |

M2 and O30 are ignored heavy records run once; M2f and L4 cover their code path in the fast set.

### Mutations

- MU1 `wall_mass` and `wall_stiffness` exchanged in the wiring: W, M2f. Committed as `acoustic_boundary_keys_f330.mutation.patch`.
- MU2 the sponge limit left out of `max_dt`: L2, L3. Committed as `sponge_with_wall_f330.mutation.patch`.
- MU3 the merged step does not advance `(xi, v)`: L4 alone may miss it (`m = k = 0` has no memory); C1, W and M2s.
- MU4 the merged step leaves out the sponge source: L4, C1.
- MU5 the front of the layer placed behind the patch (sign of the normal): S1 to S3, W.
- MU6 `impedance_value` read as a multiple of `rho c` of twice the value: I1 to I3, W.
- MU7 `write_omit_default` missing on `sponge_reflection`: H1, H3.

## Decision rule

**done** when every row is met in its one run and every mutation is caught; otherwise partial, the missed row an ignored `*_known_miss` record with its limit. Each of the three parts is named with its own rows: impedance I, sponge S and L1 to L3, wall M, O30, C1 and L4. An existing test that breaks stops the work on its part, and its text goes to the lead.

## Not covered

The shifted form, a corner of two matched layers and the frames of a moving mesh have no key. No restart. A layer damps every cell behind its front plane, also beside the patch in a domain that is wider there. Gas at rest and Cartesian grids in the checks; no measured case is compared, and the acceptance claims none.

## Sources

The derivations of ADR 0233 (DR1, DR2, DR5), ADR 0237 (DR1, DR4, DR5) and ADR 0243 (DR1 to DR5, DR7), read in the repository; D7 and set-up D30 are derived here from the linear acoustic equations. No vendor code or documentation was used.

## Open questions for the maintainer

None before the runs. The initial field from expressions (D5) and the new library call (D4) are named in the report, because the item's text does not name them.

## Amendment 1 (2026-12-23, after the first run of the fast rows at c7e87ebf1, before the corrected run)

The first run met I, S1 to S3, M2f, M2s, C1, C0, W, V2, L1, L2, L3 and L5. Three rows stopped on a defect of the test, not of a measured value. No limit is changed.

- **L4.** The row says 400 steps. On the grid of N that is t = 0.4, and the pulse from 0.5 meets the wall at 1.2 only at t = 0.7, so the wall never moved; the test's own check of that stopped it. Corrected to 1000 steps (t = 1.0). The three forms with Euler had been bit-identical at 400 steps.
- **H1.** The check "no new key in the text" looked for the name anywhere in the text, and the name occurs in another table of the settings. Corrected to look in the table of the key.
- **V, two forms.** The test expected the error at `xmax`; boundaries are read in the order of their names, `xmax` before `xmin`, so the error stands at `boundaries.xmin.sponge_form` and names `xmax`. Corrected expectation.

**S0 is a miss and stays one**: 0.8904 against `>= 0.9`. The set-up ran as registered; the estimate 0.93 was wrong for it. The row becomes the ignored record `s0_rigid_wall_without_a_sponge_known_miss` with its limit.
