# ADR 1573: F-1249 registration: symmetry planes whose result does not depend on their orientation

REGISTERED 2026-12-26, written before any code of F-1249 and before any run of its checks. Brief: `docs/adr/briefs/f1249-symmetry-orientation.md`. Rules: `docs/process/agent-rules.md`, version 8. Deps: F-531, F-1226.

Read: ADR 1262 whole, ADR 1406 whole (F-1333, not on main), ADR 1529 (F-1226), the entries of F-531, F-1031, F-1331 and F-1333, the head of `docs/component-diagonal-default.md`; `pimple.rs` (step, lag map, rotational links), `pressure.rs` (`pressure_bc_with`), `bc.rs` (`Symmetry`, `SlipWall`), `own_rau.rs`, `vof.rs` (`plane_cross`), `component_opt.rs`.

## What the difference is made of, by reading

On a plane with normal `n` the viscous force on the cell beside it is `-S n (n . u)`, `S = nu |S_f| / d` (twice that for a cell between two planes). Component `k` of the momentum matrix gets the diagonal part `S n_k^2`; the rest, `S n_k n_j u_j` for `j != k`, is taken from the last iterate (`bc.rs`). On a plane along an axis that rest is zero. On an oblique plane three things follow:

1. **The rest is lagged**, in the predictor and, because it sits in the right-hand side, in every pressure corrector. `piso` has one outer iteration, so it never catches up: an error of the order `S dt` of the velocity change in a step.
2. **The plane is open** (F-1333): the pressure equation closes it only along an axis.
3. **The mean diagonal**: with `component_diagonal = "averaged"` the brake along the plane depends on the frame. ADR 1262 measured with that value, the default of its day. Since ADR 1386 the default is `corrected`, whose formula `HbyA = (H + (a_P I - A) u) / a_P` does not depend on the frame once `A` is the whole 3 x 3 block, since `a_P` is a third of its trace.

So the numbers of ADR 1262 are not those of today's default keys, and are measured again (record M). F-1333's key removes part 2 only. Its own record says that the rest stays: `piso` turned against aligned 3.2e-2 at `dt` 0.05 and 1.6e-2 at 0.025, "the implicit treatment of the cross terms" not covered.

**This item is therefore F-1333's closed planes plus the implicit cross terms.** Only the second is built here. The first is had by calling `pressure_bc_with(.., true)`, which is on main since ADR 1194, inside the new option; so the option stands without F-1333's key, and asking for both is the same as asking for this one.

## Design

**D1, the key.** `solver.symmetry_coupling = "lagged" | "implicit"`, default `"lagged"`, left out of hash and written text at its default.

**D2, the scheme** (`PimpleSettings::implicit_symmetry`, `false` by default). `C` is the off-diagonal part of `S n n^T` of a cell, summed over its faces on `symmetry` and slip patches; `plane_cross` of ADR 1529 gives it, with the factor `kappa` of a Navier slip wall. `u_m` is the iterate that the matrices were assembled with, `alpha` the relaxation factor of the outer iteration.

- predictor: `M_k u_k + sum_j (C/alpha)_kj u_j = b_k + sum_j (C/alpha)_kj u_m,j`, one block system for all components, solved by the BiCGStab with ILU(0) of the rotational links (ADR 0664);
- each corrector: `H_k` less `sum_j (C/alpha)_kj (u_j - u_m,j)`;
- the pressure-lag map (ADR 0073) the same, or its estimate would be that of another scheme;
- planes closed, as said.

Both are the deferred correction made exact: at a converged outer loop nothing changes. The whole step is then built from `a_P` (a trace) and from vectors and tensors, so it takes the same values in every frame, relaxed too, up to rounding and the linear solves. A mesh without an oblique plane has `C = 0` and takes the old path, bit for bit. **An aligned plane is thus the reference: the option gives the turned case the result that the aligned one has today.**

**D3, refused, at the key:** `simple`, `simplec`, `coupled`, `compressible`; `time_advance = "fractional_step"`; `component_diagonal` other than `corrected`; variable density, VOF, `mesh.overset`, `mesh.adapt`, `cosim`, `components`, immersed solids; the consistent correctors; `rhie_chow.step_consistent`; `periodic_partner = "implicit"` (its own block system). They are not tried, or (steady) not needed: there the lagged part converges.

Shared solver file: `pimple.rs`. `bc.rs`, `pressure.rs` and `VectorField` are not touched, since F-1333 changes the last two.

## Which orientation is right: two flows with an exact answer

Library, one cell between two planes: 16 x 4 x 1 cells, 1 x 1 x 0.1, periodic in the first two directions, `nu` 0.01, `dt` 0.05, 20 steps, `piso`, implicit Euler, `corrected`; upright and turned by 40 degrees about (1, 2, 3). Here `S dt = 0.2`.

- **E1, a layer set in motion** by a body force `g = 1` along the plane: `u = g t`, exact in space and for implicit Euler.
- **E2, a decaying shear layer** `sin(2 pi x)` along the plane: exact in time `exp(-4 pi^2 nu t)`; the discrete problem has the exact factor `1/(1 + dt nu 4 sin^2(pi/16)/h^2)` per step.

Expected: upright right today, turned slower by about `S dt n_k n_j`, up to 1e-1.

## Set-ups

**G0, T0** as in `sliding_turned_axis_f1209.rs`, 10 steps, NA's own solver keys (`piso`, one outer iteration), `angular_velocity` 1 and 0. The differences as defined there.
**B**, the quarter duct of ADR 1406: 8 x 5 x 4 cells, 2 x 1 x 1, planes `ymin` and `zmin` that meet at a right angle, wall `zmax`, lid `ymax` along the duct at speed 2, inflow 1, `nu` 0.1; `piso`, `dt` 0.05, 10 steps; upright and turned by 40 degrees about (1, 2, 3). Planes: `Symmetry`, shear with stress zero, Navier slip with length 0.1.
**BP**, B with `pimple`, 3 outer iterations, `alpha_u` 0.7, `alpha_p` 0.5.
Linear tolerances 1e-13 relative.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G | acceptance | T0 against G0, key `implicit`: velocity, pressure, sliding and at rest | each `<= 1e-8` | roadmap | 1e-10 | 100 | code verification |
| GF | acceptance | the same runs: face flux | `<= 1e-8` | as G | 1e-10 | 100 | code verification |
| NG | negative control | T0 against G0 with the default key, sliding and at rest | velocity `>= 1e-4` | the negation of G, four decades off | 1e-2 | 100 | code verification |
| NW | negative control | T0 with `angular_velocity = -1` against G0, key `implicit` | velocity `> 1e-8` | rule 16 | 1 | 1e8 | code verification |
| E1 | task 2 | E1 against `g t`: upright default; upright and turned with the option | each `<= 1e-9` | tolerance table, closed form | 1e-12 | 1e3 | code verification |
| E2 | task 2 | E2 against the discrete factor: the same three | each `<= 1e-9` | as E1 | 1e-12 | 1e3 | code verification |
| NE | task 2 | E1 and E2 turned, default | each `>= 1e-3` | the negation of E1 | 5e-2 | 50 | code verification |
| B | any angle, two planes, slip | B turned against upright, option on, three kinds: u, p | each `<= 1e-8` | as G | 1e-10 | 100 | code verification |
| BF | planes closed | B: largest flux through a plane face over speed 1 times area | `<= 1e-14` | ADR 1406 Z1 | 3e-16 | 30 | code verification |
| BP | relaxed | BP turned against upright | each `<= 1e-8` | as G | 1e-10 | 100 | code verification |
| BL | lag estimate | the amplification that `lag_trial` gives for B turned against upright, 20 iterations, 2 correctors | relative `<= 1e-6` | as G, through a power iteration | 1e-9 | 1e3 | code verification |
| D1 | default | `baseline_hashes`, unedited | passes | rule 3 | - | exact | unchanged default output |
| D2 | default | G0 and T0, default keys: digest of u, p and flux at the tip against the base | equal | rule 3 | equal | exact | unchanged default output |
| D3 | default | key absent against `"lagged"` written: bits, case hash, written text | equal | rule 3 | equal | exact | unchanged default output |
| D4 | aligned | G0 with `implicit` against the default | equal bits | D2 | equal | exact | unchanged default output |
| L | refusals | every combination of D3 | an error at `solver.symmetry_coupling` | design | all | exact | code verification |
| X | counts, pages | the tests that count or list keys, settings and rules, `docs_site`, `case_schema_page`; the pull request's checks | 0 failed | rule 7 | 0 | exact | unchanged default output |

**Records, no limit.** M: T0 against G0 on the base with today's default; with `averaged`; with F-1333's key on its branch, `corrected` and `averaged`. This answers how much F-1333 removes. T: wall time of T0 with and without the option.

**Planted fault**, committed: the correctors keep the lagged cross terms (the shift of `H` is dropped). Must fail G; on `windows-latest` and on `ubuntu-24.04`.

Tests: `crates/rcfd-api/tests/symmetry_orientation_f1249.rs` (G, GF, NG, NW, D2 to D4, L), `crates/rcfd-fv/tests/symmetry_orientation_f1249.rs` (E, B).

Size (agent): done; 0; 0; 1; 300000

## Decision rule

**done** if every row holds and the planted fault is caught on both systems. **partial** if G holds and another row is missed; what it shows is then refused or named. G missed: the option is not offered as a case key, and the item is partial or todo by what is learned.

## Not covered

What D3 refuses. Steady and variable-density solvers. A set-up warning: whether one exists today is reported, none is built. The default stays.

## Amendment 1 (2026-12-26): record M, and row BL

Written after record M (run 51880070560) and the first run of the tests (51880971939), before the runs named here.

**Record M**: with today's default keys T0 and G0 differ by 7.3e-3 in velocity and 6.4e-3 in pressure (sliding), 7.3e-3 and 4.5e-3 (at rest). The 6.5e-2 and 1.9e-1 of ADR 1262 come back with `averaged` alone. The solver lines of F-1333, applied to today's main, change none of these four numbers in the digits printed; they lower the face flux difference from 1.0e-2 to 3.1e-3 and from 3.5e-1 to 2.9e-2.

**BL is missed: 2.6e-2 against 1e-6. Its set-up is defective.** `lag_amplification_n` starts its power iteration with a product of cosines over the box of the cell centres along the axes. A turned mesh has another box, so the two runs start with different vectors, and 20 iterations need not have forgotten that. This is code of ADR 0073 and has nothing to do with planes. The row stays as an ignored test. In its place:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| BL2 | BL with 2000 iterations in place of 20 | relative `<= 1e-6` | as BL | 1e-9, if one real mode leads | 1e3 | code verification |
| BLW | control of the cause: the duct with no-slip walls in place of the planes, option off, 20 iterations, turned against upright | relative `> 1e-6` | the negation of BL | 1e-2 | 1e4 | code verification |
| NB | negative control of B, left out of the registration: B `symmetry` with the option off | velocity `>= 1e-6` | the negation of B, two decades off | 1e-3 | 1e3 | code verification |

If BL2 is missed too, the lag estimate at a turned plane is named as not shown, and the item is partial. **done** now needs BL2, BLW and NB in place of BL.

## Addendum 1 (2026-12-26): results

**With `solver.symmetry_coupling = "implicit"` the turned case is the aligned one: T0 and G0 agree to 1e-13 in velocity and 6e-11 in pressure.** With today's default keys they differ by **0.73 % in velocity and 0.64 % in pressure**; the 6.5 % and 19 % of ADR 1262 belong to `averaged`, the default until ADR 1386.

Hosted runs: 51880070560 (record M), 51881027916 (tests and planted fault, both systems), 51882325231 (selected gate, 45 binaries, `windows-latest`: 216 passed, 0 failed, 24 ignored), 51883924640 (numbers of the library tests). Run 51880656698 stopped at the formatting of one comment, before any test.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| G sliding: velocity, pressure | `<= 1e-8` | 1.8e-13, 5.5e-11 | yes |
| G at rest | `<= 1e-8` | 4.5e-14, 1.2e-13 | yes |
| GF face flux, sliding, at rest | `<= 1e-8` | 2.8e-13, 3.7e-13 | yes |
| NG default keys, velocity | `>= 1e-4` | 7.3e-3, 7.3e-3 | yes |
| NW other sense of rotation | `> 1e-8` | 1.4 | yes |
| E1, E2: upright default, upright and turned with the option | `<= 1e-9` | at most 2.4e-15 | yes |
| NE turned, default: E1, E2 | `>= 1e-3` | 2.4e-3, 3.9e-3 | yes |
| B turned duct, three kinds of plane: u, p | `<= 1e-8` | at most 1.1e-15, 4.3e-15 | yes |
| NB the same, default | `>= 1e-6` | 2.0e-2 | yes |
| BF flux through the planes | `<= 1e-14` | 2.1e-16 | yes |
| BP relaxed `pimple` | `<= 1e-8` | 1.1e-15, 7.6e-15 | yes |
| BL lag estimate, 20 iterations | `<= 1e-6` | 2.6e-2 | defective set-up (amendment 1) |
| BL2, 2000 iterations | `<= 1e-6` | 1.5e-12 | yes |
| BLW the cause, walls and no option | `> 1e-6` | 8.0e-2 | yes |
| D1 `baseline_hashes` | passes | passes, unedited | yes |
| D2 digests of G0 and T0, default, base against tip | equal | four of four equal | yes |
| D3, D4 | equal | equal | yes |
| L refusals | all | 16 of 16 at the key | yes |
| X selected gate | 0 failed | 0 failed; the rest in the pull request's checks | yes |

G and GF give the larger value of the two systems. **Planted fault** (the correctors keep the lagged terms): caught by G on `ubuntu-24.04` and `windows-latest`, velocity 1.0e-2.

### How much of it is F-1333

T0 against G0, sliding, then at rest:

| Keys | velocity | pressure | face flux |
| --- | --- | --- | --- |
| today's default | 7.3e-3, 7.3e-3 | 6.4e-3, 4.5e-3 | 1.0e-2, 3.5e-1 |
| with F-1333's closed planes | 7.3e-3, 7.3e-3 | 6.4e-3, 4.5e-3 | 3.1e-3, 2.9e-2 |
| `averaged` | 6.5e-2, 6.5e-2 | 1.9e-1, 1.8e-1 | 5.2e-2, 1.9 |
| `averaged` with closed planes | 6.5e-2, 6.5e-2 | 1.9e-1, 1.8e-1 | 3.9e-2, 9.0e-1 |
| `implicit` | 1.8e-13, 4.5e-14 | 5.5e-11, 1.2e-13 | 2.8e-13, 3.7e-13 |

Nothing of the velocity and pressure difference, part of the flux difference. Most of the old numbers went with ADR 1386.

### Which orientation is right

**The aligned one.** It meets both exact answers to 1e-15 with the default. The turned one is wrong by 0.24 % (a layer set in motion) and 0.39 % (a decaying layer) after 20 steps, and the turned duct is 2.0 % off the upright one after 10. The flow beside an oblique plane follows a change too slowly; a flow that has settled is not affected by this part.

### Deviations

- BL was replaced and NB added by amendment 1, after the first run.
- The estimate for NE was 5e-2, twenty times too high: the error is `S dt n_k n_j` of the change in one step, not of the velocity.
- Three planted faults of other items have their context where the first version put its lines. The lines were moved, the patches are untouched.
- Record T: T0 takes 0.4 s with and without the option on this small mesh, too short to say what a coupled solve costs on a large one.

### A warning for users without the option (proposal, not built)

None exists on main: SV305 speaks of `averaged` only, SV308 is on F-1333's branch and speaks of flux, not of the lag. Proposed: one warning for `piso` and `pimple`, before the run, with `lagged` and any symmetry or slip face off the axes. It names the patch, its tilt, and the estimate `e = dt max |C_kj|` over the cells (`C` of D2 over the volume), the share of a step's velocity change that arrives one iteration late, and offers `symmetry_coupling = "implicit"`. For T0 `e` is 9.4e-3 and the measured difference 7.3e-3. It should be one message with SV308, since the same key cures both in these two solvers. `rotor_walls_f1250` records the warnings of a case with such planes and would have to change, as ADR 1406 found for SV308.

### What is not proven

Turbulent flow, energy and scalars with the option; deforming meshes; BDF2; planes on a curved patch; more than a few thousand cells; an adaptive corrector count at an oblique plane. All that D3 refuses.

**Additive golden edits**: one row and the counts in `apps/studio-web/capabilities/inventory.json` and `docs/studio-coverage.md`.

### Decision

**done** by the registered rule as amended, if the pull request's checks are green. BL is kept as an ignored test.

Size (agent), actual: done; 0; 0; 1; not measured

## Open questions for the maintainer

1. Shall `implicit` become the default? It would change every transient case with an oblique plane, and no other. (a) Not now; decide together with F-1333's default, since both act on the same planes. (b) Yes. Recommended: (a).

## For the lead: roadmap entries

F-1249: done. Note:

> ADR 1573, 2026-12-26, done: solver.symmetry_coupling = "implicit" (piso, pimple; opt-in) makes the cross terms of an oblique symmetry plane or slip wall implicit and closes the plane. T0 and G0 of ADR 1262 agree to 1.8e-13 in velocity and 5.5e-11 in pressure (limit 1e-8), sliding and at rest. With today's default keys they differ by 0.73 % and 0.64 %; the 6.5 % and 19 % belong to component_diagonal = averaged. The aligned case was the right one, by two exact answers; F-1333's closed planes remove none of the difference in velocity and pressure. Defaults keep their bits.

Follow-up `oblique-plane-lag-warning`, "A warning before the run where an oblique symmetry plane lags", deps F-1249, F-1333:

> Every limit not stated here is registered in the ADR before the run. For piso and pimple with symmetry_coupling = "lagged" a set-up warning names every symmetry or slip patch with faces off the axes, its tilt and the estimated lag of ADR 1573, in one message with SV308, and offers symmetry_coupling = "implicit". It fires on T0 of ADR 1262 with an estimate within a factor of 3 of the measured 7.3e-3, and is silent on G0, with the key, and on every shipped case. The existing tests that record warnings of such a case are named before any edit.
