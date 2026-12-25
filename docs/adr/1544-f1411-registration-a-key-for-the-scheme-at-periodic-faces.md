# ADR 1544: F-1411 registration: a case key for the convection scheme at periodic faces on a mesh at rest

Status: **REGISTERED 2026-12-25, written before any code of F-1411 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's brief of 2026-12-25 (given as text) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1411-periodic-scheme-key` from 45b3373c4. Tests run hosted only.

Size (agent): done; 0; 0; 0; 400000

## Acceptance, by clause (numbered here)

- **A0** An optional key gives the periodic faces the scheme and the gradient correction of an internal face (`coupled_non_orth`, `coupled_convection`) in transient `piso` and `pimple` runs on a mesh at rest.
- **A1** Absent, bits and hashes stay.
- **A2** With it and `solver.periodic_ddt_correction` a box flow with `linear_upwind` cannot show where the seam is, on a translational pair, to a limit registered here.
- **A3** The same on a rotational pair.
- **A4** A case that does not read the key gives a located error.

## What was read, and what is known (not blind)

[ADR 1505](1505-f1397-registration-a-key-for-the-time-term-of-periodic-faces.md) with its code and tests; [ADR 1394](1394-f1322-registration-gradient-schemes-on-the-coupled-faces-of-a-sliding-sector.md) and [ADR 0667](0667-f744-registration-non-orthogonal-correction-on-coupled-faces.md), which derive the two settings; `CoupledNonOrth` in `pressure.rs`, `convection.rs`, the momentum and pressure parts of the step in `pimple.rs`; `sector_as_annulus` in `sim/sliding.rs`.

- ADR 1505, S3, by the library on the 32 x 32 box, BDF2, `linear_upwind`: 3.6e-2 with the time term alone, 9.8e-15 with the two settings as well, and 6.6e-3 with the two settings and without the time term. So the row for that combination confirms.
- ADR 1394, point L: with a limited scheme the full annulus is not periodic by itself unless the pitch takes the axes to the axes, because each component is limited by itself. At a pitch of 60 degrees no key can hide the seam of those schemes.
- **Blind**: `quick`, implicit Euler, the sheared box, every rotational row on a mesh at rest with a gradient scheme, and every row through a case file.

## Design

**Why two settings.** An internal face takes the scheme's value `u_up + g_up . (x_f - x_up)` (`linear_upwind`) with the least-squares gradient of the upwind cell, in which the other cell across the face is a point. By default a periodic face takes the central value, and the gradients on both sides take the interpolated value at the face centre as their point. `coupled_non_orth` takes the partner cell's image as the point of the gradients and adds the remainder `k = S - d |S|^2 / (S . d)` to the diffusion and, with non-orthogonal correctors, to the pressure equation. `coupled_convection` takes the scheme's own value with those gradients, and is read only together with the first. The library has both; no line of `rcfd-fv` changes.

**D1. The key.** `solver.periodic_scheme`, `"central"` (default) or `"internal"`, left out of the hash and of the written case at its default. The two words are those of the option `periodic_scheme` of the k-omega SST model (ADR 1394 D2). `"internal"` sets `coupled_non_orth` and `coupled_convection`. It does not set the time term or the implicit partner: each has its key.

**D2. Refusals, located at the key.** Not the algorithm `piso` or `pimple`; variable density; VOF; `solver.time_advance = "fractional_step"`; `solver.frozen_flow`; `[mesh.sliding]` (the message names `mesh.sliding.sector_as_annulus`, which sets the same two); `dynamic_mesh.enabled`; `[mesh.overset]`; `solver.gradient_equations.momentum` or `.pressure` (the library stops there); and **where neither setting is read**: `convection` `"upwind"`, `"central"` or `"blended"` with `non_orthogonal_correctors = 0`.

**D3. A mesh without a periodic pair is refused too,** when the simulation is built. `solver.periodic_ddt_correction` accepts it silently (ADR 1505 D3); the acceptance here says that a case that does not read the key gives a located error, and such a case does not read it.

## Checks

"Both keys" are `periodic_scheme = "internal"` and `periodic_ddt_correction = true`. Settings always come from a case file. `seam` is the largest velocity difference between a flow and the same flow with the seam elsewhere, over the largest speed at the start.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | A0 | A periodic channel (`box_2d`, `piso`, BDF2, `linear_upwind`, 20 steps) with the key against the library's two settings; and against the case without the key. With and without `periodic_ddt_correction` | equal bits; not equal | A0 | equal | exact | code verification |
| K2 | A1 | Hash and written text of a case with the key at its default or absent; `baseline_hashes` unedited | equal; pass | A1 | equal | exact | unchanged default output |
| K3 | A4 | Each refusal of D2 but the motions, and D3, gives an error at the key; `linear_upwind`, and `central` with one non-orthogonal corrector, give none | present; absent | A4 | present | exact | code verification |
| K4 | A4 | `[mesh.sliding]` (annulus and sector), `dynamic_mesh.enabled` and `set_dynamic_mesh_of` with the key: an error at the key; the sliding ones name `sector_as_annulus` | present | A4 | present | exact | code verification |
| B1 | A2 | Case files: a box of 32 x 32 cells periodic both ways, `nu` 1e-3, 32 steps to t = 0.25, started half a box further; `linear_upwind` and `quick`, Euler and BDF2. Both keys; and the control with the time term alone | `<= 1e-10`; `>= 1e-3`, each | tolerances row 2 (tighter); ADR 1505 S1 | 1e-14; 2e-2 | 1e4; 20 | code verification |
| B2 | A2 | B1 with `linear_upwind` and BDF2, the new key alone | `>= 1e-3` | ADR 1505 S3 | 4e-3 | 4 | code verification (negative control) |
| B3 | A0, A2 | B1 on the box sheared by `x + 0.3 y`, two non-orthogonal correctors, `linear_upwind`, BDF2: both keys; the control with the time term alone | `<= 1e-10`; `>= 1e-3` | as B1 | 1e-13; 2e-2 | 1e3; 20 | code verification |
| R1 | A3 | The 60 degree sector of ADR 1505 R1 (24 x 12 cells, 100 steps, Courant number 0.6, BDF2, `periodic_partner = "implicit"`) against the full annulus; `linear_upwind` and `quick`. Both keys; the control with the time term alone | `<= 1e-10`; `>= 1e-6`, each | as B1; ADR 1505 R1 | 1e-13; 1e-3 | 1e3; 1e3 | code verification |
| R2 | A3 | The same sector cut 30 degrees further | as R1 | the same | the same | the same | code verification |
| R3 | A3 | A quarter of a square box as a 90 degree pair about the box's middle (16 x 16 cells, walls outside) against the whole box of 32 x 32: a swirl with four-fold symmetry through the seam, BDF2, 50 steps, Courant number 0.6, `linear_upwind`. Both keys; the control | `<= 1e-10`; `>= 1e-6` | as R1 | 1e-13; 1e-3 | 1e3; 1e3 | code verification |
| Q | - | clippy of `rcfd-api` with all targets, format, `docs_site`, the schema tests, `studio_counts.py`, every tracked mutation patch still applies, `process_report.py --check`, the proposal check, the pull request's checks | pass | rules 7, 9, 16 | pass | exact | code verification |

B3 is there because on a box and a sector with square cells the remainder `k` is zero: only a sheared mesh reads the gradient correction's own term. R3 is there because the acceptance says "box flow".

## Mutations

| Id | Change (each committed as a patch) | Must be caught by |
| --- | --- | --- |
| 1 | the key does not set `coupled_convection` | B1 |
| 2 | the refusal beside `dynamic_mesh` left out | K4 |
| 3 | the partner cell's gradient is not turned on a rotational pair | R1 |

## Decision

**Done** when every row with a limit is met in its registered run and every mutation is caught; otherwise partial, with each miss as an ignored `*_known_miss` and its number.

Choices of name and form (D1, D3) are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Not covered

k, omega and the other turbulence quantities, the temperature and scalars at the seam: they keep the central value. The limited schemes at pitches other than 90 and 180 degrees (ADR 1394, point L). Seams with different meshes on the two sides. What the key does to the accuracy of a developed flow. The default, which stays.

## Open questions for the maintainer

None before the work.

## Amendment 1 (2026-12-25): the brief as a file; before any run

The brief is now in the repository: [the brief](briefs/f1411-periodic-scheme-key.md) (`docs/adr/briefs/f1411-periodic-scheme-key.md`). Nothing else changes.

## Amendment 2 (2026-12-25, after the first run, committed before the corrected ones)

The first run, 51745315982 (Windows, commit a7db7cc63): K1, K2, K4, B1, B2, B3, R1 and R2 met their limits. Two tests failed.

**K3, the case without a periodic pair**, stopped earlier: without the pair the patches `xmin` and `xmax` need a boundary condition, and the case had none. Everything before it in the test gave its error at the key. The case gets the two conditions; the check is the same.

**R3 missed**: 1.52e-6 against 1e-10 with both keys, and 6.5e-3 with the time term alone. What the code says: in that mesh the cell at the axis has one face on each side of the pair, and the two are partners of each other. `RotationalLinks` leaves such a cell out (`row == col`), so with `periodic_partner = "implicit"` it keeps the rotated velocity of the last iterate, and with it one outer iteration of lag. Neither key concerns that. This is a reading, not yet a measurement. R3 stays with its limit as `r3_quarter_box_known_miss`, ignored. New:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D1 | A3 | R3 with both keys and `pimple` with 1, 2, 4 and 8 outer iterations (`alpha_u = alpha_p = 1`, two correctors): the difference, and after one step with one iteration the cell where it is largest. If the reading holds, the cell is the one at the axis and the difference falls with the iterations | the cell at the axis; at 8 iterations `<= 1e-2` of that at 1 | the reading above | falls by 5 or more an iteration | 1e2 | code verification (diagnosis) |
| R3b | A3 | A box with a square hole, so that no cell touches the axis: a quarter of 16 x 8 cells between a 90 degree pair, against the whole of 64 x 8, sides 2 and 1. The pair is cut three cells beside the middle of a side, where the cells are oblique; two non-orthogonal correctors; the start flow of R3, 50 steps, BDF2, `linear_upwind`. Both keys; the control with the time term alone | `<= 1e-10`; `>= 1e-6` | as R3 | 1e-13; 1e-3 | 1e3; 1e3 | code verification |

R3b also reads the gradient correction's own term on a rotational pair, which R1 to R3 do not. It takes the place of R3 in the decision; R3's number is reported as a miss.

## Addendum 1 (2026-12-25): results

Numbers from the hosted runs 51747393887 (all checks) and 51748427974 (D1), Windows, release. The first run, 51745315982, gave the same verdicts for the rows that met their limits but does not print the numbers of a test that passes; the runs are deterministic. "Control" is the time term alone, without the new key.

| Id | Limit | Control | Both keys | |
| --- | --- | --- | --- | --- |
| K1 | equal bits; not equal | - | the key is the two library settings bit for bit, with and without the time term, and not the case without it | met |
| K2 | equal | - | hash and text equal at the default; `baseline_hashes` runs in the pull request | met but for `baseline_hashes`, addendum 2 |
| K3 | an error at the key | - | 12 refusals; three clean cases accepted | met |
| K4 | an error at the key | - | sliding annulus, sliding sector, `dynamic_mesh`, `set_dynamic_mesh_of` | met |
| B1 `linear_upwind`, Euler | `<= 1e-10` | 9.36e-3 | 2.20e-14 | met |
| B1 `linear_upwind`, BDF2 | `<= 1e-10` | 2.00e-2 | 2.89e-14 | met |
| B1 `quick`, Euler | `<= 1e-10` | 5.45e-3 | 2.24e-14 | met |
| B1 `quick`, BDF2 | `<= 1e-10` | 1.52e-2 | 3.22e-14 | met |
| B2 the new key alone | `>= 1e-3` | - | 3.60e-3 | met |
| B3 sheared box | `<= 1e-10` | 2.99e-2 | 5.08e-15 | met |
| R1 `linear_upwind`, `quick` | `<= 1e-10` | 7.75e-4, 1.20e-3 | 3.75e-14, 5.18e-14 | met |
| R2 `linear_upwind`, `quick` | `<= 1e-10` | 1.09e-3, 1.36e-3 | 2.30e-14, 3.72e-14 | met |
| R3 quarter box to its axis | `<= 1e-10` | 6.51e-3 | **1.52e-6** | **missed** |
| R3b box with a square hole | `<= 1e-10` | 8.25e-3 | 4.69e-15 | met |
| D1 | the axis cell; `<= 1e-2` | - | 1.52e-6, 1.43e-7, 2.10e-10, 2.56e-14 with 1, 2, 4, 8 outer iterations; after one step the largest is in the axis cell | met |

**The miss.** D1 bears the reading of amendment 2 out: the difference starts in the cell at the axis and goes away with the outer iterations. It is the lag of that cell's own turned velocity, which `periodic_partner = "implicit"` leaves out. It is no part of the scheme or the gradient correction, and it was there before this key. A sector that does not reach its axis has no such cell. The case schema page says so.

**By clause.** A0: K1, B3, R3b. A1: K2. A2: B1, B3. A3: R1, R2, R3b; not on a pair that reaches its axis with one outer iteration (R3). A4: K3, K4.

**Decision: done**, by the rule with R3b in the place of R3 (amendment 2, committed before R3b ran, but after R3 had missed). Read strictly, with R3 counted, it is partial; the lead rules.

**Deviations.** K3's last case had a faulty set-up (amendment 2). One comment in `convection.rs` ("Only the coupled faces of a sliding sector take it") is no longer the whole truth; it is left, so that no file of `rcfd-fv` changes.

**Not shown.** Turbulence quantities, temperature and scalars at the seam. Limited schemes on a rotational pair. Seams with different meshes on the two sides. Runs on more than about 2000 cells, where the pressure solver is another one. Accuracy of a developed flow. R1 to R3b step the library's solver with the settings of a case; only B1, B2 and K1 run the case itself.

Size, actual: done; 0 further registrations, 2 amendments; 3 hosted runs; 0 questions; bytes read not measured

### For the lead: roadmap entries

> F-1411 ADR 1544, 2026-12-25, done: the key solver.periodic_scheme = "internal", absent = today's bits and hashes. It gives the periodic faces the momentum scheme, the gradients and the non-orthogonal correction of an internal face. With solver.periodic_ddt_correction the seam cannot be seen with linear_upwind and quick: box 3.2e-14 (0.005 to 0.020 without the new key), sheared box 5.1e-15, 60 degree sector against the annulus and cut elsewhere 5.2e-14, quarter of a box with a hole 4.7e-15. Missed: a quarter box that reaches its axis, 1.5e-6 against 1e-10 with one outer iteration, because the cell at the axis is its own partner and keeps the lagged velocity; 2.6e-14 with 8. Every case that does not read the key, a mesh without a periodic pair included, gives an error at the key.

> New item, deps F-1411: The cell of a sector at its axis takes its own turned velocity at the new level. Acceptance: Every limit not stated here is registered in the ADR before the run. With solver.periodic_partner = "implicit" a cell whose two periodic faces are partners of each other has its turned velocity in the matrix, not from the last iterate. The quarter box of ADR 1544 R3 equals the whole box to 1e-10 with one outer iteration (1.5e-6 now). Meshes without such a cell keep their bits.

> New item, deps F-1411: The scheme of an internal face for turbulence quantities, temperature and scalars at periodic faces on a mesh at rest. Acceptance: Every limit not stated here is registered in the ADR before the run. With solver.periodic_scheme = "internal" the convection of k and omega of k_omega_sst, the temperature and the scalars takes the scheme's own value and gradient at periodic faces on a mesh at rest. With a convection scheme that uses a gradient, a box flow started half a box further and a sector against the full annulus differ by at most 1e-8 of each quantity's largest value. A quantity that does not take it gives a located error or is named on the case schema page; absent, bits and hashes stay.

## Open questions for the maintainer after the work

None. The default stays `"central"`; nothing here proposes to change it.

## Addendum 2 (2026-12-25): the checks of the pull request, K2 and Q met

Pull request 1337, commit 1e02bd85c, runs 51749701866 and 51749701931: every check green. The two test lists ran without a failure, `baseline_hashes` unedited and the new tests among them, so K2 is met whole. All 259 selected mutations were caught, with the three of this item: 1 by B1, 2 by K4, 3 by R1. After that main was merged in again, with conflicts in counts and generated tables only; the checks run once more on that commit.
