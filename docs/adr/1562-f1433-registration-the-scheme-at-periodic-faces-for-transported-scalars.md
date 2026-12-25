# ADR 1562: F-1433 registration: k, omega, temperature and scalars take the scheme of an internal face at periodic faces

Status: **REGISTERED 2026-12-25, written before any code of F-1433 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1433-periodic-scheme-scalars.md` ([the brief](briefs/f1433-periodic-scheme-scalars.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1433-periodic-scheme-scalars` from 842f985f6. Tests run hosted only, at most 8 job hours.

Size (agent): done; 0; 0; 1; 150000

## Acceptance, by clause (numbered here)

- **A0** With `solver.periodic_scheme = "internal"` the convection of k and omega of `k_omega_sst`, the temperature and the scalars takes the scheme's own value and gradient at periodic faces on a mesh at rest.
- **A1** With a scheme that uses a gradient, a box flow started half a box further differs by at most 1e-8 of each quantity's largest value.
- **A2** The same for a sector against the full annulus.
- **A3** A quantity that does not take it gives a located error or is named on the case schema page.
- **A4** Absent, bits and hashes stay.

## What was read, and what is known (not blind)

[ADR 1544](1544-f1411-registration-a-key-for-the-scheme-at-periodic-faces.md) (the key), [ADR 1394](1394-f1322-registration-gradient-schemes-on-the-coupled-faces-of-a-sliding-sector.md) (`CoupledNonOrth`, and the option `periodic_scheme` of the SST model, used by sliding sectors only), [ADR 1302](1302-f1252-registration-k-and-omega-with-the-true-seams-at-the-new-level.md) (k and omega of the partner at the new level). [ADR 1557](1557-f1432-registration-a-cell-that-is-its-own-rotational-partner.md) is on an unmerged branch; **it is not needed**: no mesh here has a cell that is its own partner.

- k and omega: everything is in the library, and ADR 1394 has them within 1e-8 on a sliding sector. Only the key does not hand the option over.
- Temperature, passive scalars and species share one sweep, `scalar::sweep_ext`. At a periodic face it has the central value, no non-orthogonal part, and **the partner's value of the last sweep**. A transient step makes one sweep, so nothing removes that lag. The scheme alone can therefore not reach 1e-8.
- `energy.enabled` is refused with the RANS models, so temperature and k-omega SST need two cases.

## Design

**D1. k and omega.** The key sets the SST option `periodic_scheme = "internal"`. It acts with a `turbulence.convection` that needs a gradient; the default, `"upwind"`, has the value of an internal face already. The partner's new level stays with `solver.periodic_partner`, the one diffusivity of a pair with `turbulence.periodic_seam.diffusivity`.

**D2. Temperature, scalars, species.** A flag `coupled` of the shared sweep, set by the key on the temperature and on every scalar and species: the gradient with the partner cell as the point, the scheme's own value, the non-orthogonal part, all by `CoupledNonOrth`; and **the partner's value in the matrix**. The last is part of "a face inside the mesh" and there is no rotation in it, so it does not wait for `periodic_partner`. Without `coupled` no line of the old path changes.

**D3. Named on the page, not refused:** k and epsilon of `k_epsilon`, k and omega of `k_omega_wilcox`, `nuTilda`, the stresses of `rsm`, a plugin's quantities. A refusal would take the key from flows that gain from it for the velocity. `poisson` and `diffusive` scalars have no convection and take the partner in the matrix.

## Checks

One outer iteration unless said. BDF2. Settings and fields by case files, but for G1. "Difference" is the largest difference of a quantity between the two runs over its range (largest less smallest value), which is stricter than A1 and A2 for quantities that are not negative. All runs have `periodic_ddt_correction = true`, `periodic_partner = "implicit"`, and with SST `periodic_seam.diffusivity = "pair"`; the control is the same run with `periodic_scheme = "central"`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | A0, A1 | A channel of 32 x 16 cells periodic in x, walls at y, `nu` 1e-3, uneven along x, laminar, 32 steps at a Courant number of about 0.25, started half a box further: temperature (uneven wall temperature), a scalar, a species; `linear_upwind` and `quick` | `<= 1e-8`; control `>= 1e-6`, each quantity | A1 | 1e-12; 1e-3 | 1e4; 1e3 | code verification |
| B2 | A0, A1 | The same with `k_omega_sst`, `turbulence.convection` = the same scheme, k uneven at the start: k, omega, and a scalar with a Schmidt number | as B1 | A1 | 1e-11; 1e-4 | 1e3; 1e2 | code verification |
| R1 | A0, A2 | A sector of 60 degrees, 24 x 12 cells between radii 1 and 1.5, against the annulus of 144 x 12: a swirl uneven around, 40 steps: the quantities of B1 | as B1 | A2 | 1e-12; 1e-4 | 1e4; 1e2 | code verification |
| R2 | A0, A2 | R1 with the quantities of B2 | as B1 | A2 | 1e-11; 1e-5 | 1e3; 10 | code verification |
| G1 | A0 | The non-orthogonal part: `ScalarTransport` in a uniform stream on a box of 24 x 24 cells periodic both ways and sheared by `x + 0.3 y`, `linear_upwind`, diffusivity 0.01, 24 steps, started half a box further | `<= 1e-8`; without the flag `>= 1e-6` | A1 | 1e-13; 1e-3 | 1e5; 1e3 | code verification |
| C1 | A0 | The integral of the scalar of G1 over the box after the steps, against the start | `<= 1e-12` relative | a pair is one internal face | 1e-15 | 1e3 | code verification |
| P1 | A3 | The page names every transported quantity that keeps its form | present | A3 | present | exact | code verification |
| K1 | A4 | `baseline_hashes` and all recorded bits unedited in the checks of the pull request | pass | A4 | pass | exact | unchanged default output |
| Q | - | clippy of the crates touched with all targets, format, every tracked mutation patch still applies, `studio_counts.py`, `process_report.py --check`, the proposal check | pass | rules 7, 9, 16 | pass | exact | code verification |

## Mutations

| Id | Change (each committed as a patch) | Must be caught by |
| --- | --- | --- |
| 1 | the partner's value of temperature and scalars stays on the right side | B1 |
| 2 | the key does not hand the option to the SST model | B2 |

## Decision

**Done** when every row is met in its registered run and both mutations are caught; otherwise partial, with each miss as an ignored `*_known_miss` and its number.

## Not covered

The models of D3. The key's effect on the accuracy of a developed flow. Seams with different meshes on the two sides. A sector that reaches its axis. Buoyancy and temperature-dependent properties at the seam.

## Open questions for the maintainer

None before the work.

## Amendment 1 (2026-12-25, after the first run, committed before the second)

The first run, 51831524758 (Windows): B1, G1, C1 and P1 met their limits. B2, R1 and R2 did not start, by faults of their cases:

- `k_omega_sst` runs with `pimple` only and wants the start values of k and omega when no patch gives a speed: B2 and R2 take `pimple` with one outer iteration and no relaxation, `k_initial = 0.01` and `omega_initial = 10`.
- The annulus has no periodic pair and the key refuses such a mesh (ADR 1544 D3): in R1 and R2 the annulus runs without the key, in the control too.

Limits, meshes, flows and steps are the same.

## Amendment 2 (2026-12-25, after the second run, committed before the third)

The second run, 51832437153: every row met its limits but **R2 with `linear_upwind` for k and omega: k 4.3e-1, omega 6.3e-1, the scalar 1.2e-2 against 1e-8**. With `quick` R2 met them (1.3e-12), and so did both schemes in the box.

ADR 1394 (amendment 2) has seen omega of a full annulus run away with this scheme, which has no limiter, on the steep fall off a wall, and the solver warns of it. Whether that is the cause here is not measured yet. The limit stays as the ignored `r2_linear_upwind_for_k_and_omega_known_miss`. New:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D1 | A2 | R2 with `linear_upwind` after 1 to 40 steps: the sector from the annulus, and the annulus, which has no seam, from itself turned by 60 degrees. If rounding grows in the flow itself, the second leaves zero with the first | wherever the first is over 1e-8 the second is `>= 1e-2` of it; the first is over 1e-8 somewhere | the reading above | equal in size | 1e2 | code verification (diagnosis) |
| R2b | A2 | R2 with `linear_upwind` for the flow and `tvd_van_leer`, which also uses a gradient, for k and omega: the set-up of ADR 1394 G2b | as R2 | as R2 | 1e-11 | 1e3 | code verification |

R2b does not take the place of R2: by the decision rule the item is **partial**, and the lead rules.

## Addendum 1 (2026-12-25): results

Hosted run 51833174265 (Windows, one outer iteration). Each cell has the largest and the smallest of the quantities named; the limits are `<= 1e-8` with the key and `>= 1e-6` in the control (`"central"`).

| Id | Quantities | With the key, largest | Control, smallest | |
| --- | --- | --- | --- | --- |
| B1 `linear_upwind`; `quick` | T, scalar, species | 5.43e-12; 5.65e-12 (T; the others below 1e-13) | 3.57e-3; 3.49e-3 | met |
| B2 `linear_upwind`; `quick` | k, omega, scalar | 1.53e-12; 9.64e-13 | 2.86e-3; 1.13e-3 | met |
| R1 `linear_upwind`; `quick` | T, scalar, species | 1.03e-12; 6.69e-13 | 5.01e-3; 4.82e-3 | met |
| R2 `quick` | k, omega, scalar | 1.34e-12 | 4.58e-3 | met |
| **R2 `linear_upwind`** | k; omega; scalar | **4.26e-1; 6.33e-1; 1.21e-2** | 1.26e-1 | **missed** |
| R2b `linear_upwind`, k and omega `tvd_van_leer` | k, omega, scalar | 1.05e-12 | 1.39e-3 | met |
| G1 | scalar on a sheared box | 8.65e-14 | 4.92e-2 | met |
| C1 | its integral, `<= 1e-12` | 3.33e-16 | - | met |
| P1 | the page | named | - | met |

**D1: the miss is in the flow and not at the seam.** Up to step 10 the sector is the annulus to 8e-14. Then omega of the annulus, which has no seam, jumps from 170 to 2.7e6 at step 12 and 2e10 at step 16, and rounding grows with it:

| Step | Sector from the annulus | The annulus from itself, turned by a pitch | Largest omega |
| --- | --- | --- | --- |
| 10 | 4.49e-14 | 7.05e-14 | 170 |
| 12 | 2.84e-11 | 9.28e-12 | 2.65e6 |
| 16 | 1.27e-7 | 1.87e-4 | 1.95e10 |
| 20 | 8.16e-2 | 2.43e-1 | 9.00e9 |
| 40 | 6.33e-1 | 1.00 | 2.61e9 |

It is what ADR 1394 found and what the solver warns of: `linear_upwind` has no limiter beside the fall of omega off a wall. With `quick` or a limited scheme for k and omega the runs are bounded and equal.

**By clause.** A0: all rows. A1: B1, B2, G1. A2: R1, R2 with `quick`, R2b; not R2 with `linear_upwind`. A3: P1. A4: K1, with the checks of the pull request.

**Decision: partial**, by the rule: a registered row missed. The lead rules.

Size, actual: done; 0 further registrations, 2 amendments; 3 hosted runs of a few minutes each; 0 questions; bytes read not measured

## Addendum 2 (2026-12-25): the lead's ruling, and where the runaway belongs

The lead rules **partial**: R2 with `linear_upwind` was registered and missed, and R2b was registered after that miss.

The runaway of omega with `turbulence.convection = "linear_upwind"` is roadmap item **F-1340**, which ADR 1394 led to: [ADR 1415](1415-f1340-registration-a-runaway-of-the-turbulence-quantities-is-reported.md) found its cause, the extrapolated face value below zero beside the fall of omega off the wall, and the solver warns with SV309. So no new item is proposed. The annulus of R2 is a small case that shows it on a mesh at rest: 144 x 12 x 1 cells, no periodic face, runaway between steps 10 and 12 (D1).
