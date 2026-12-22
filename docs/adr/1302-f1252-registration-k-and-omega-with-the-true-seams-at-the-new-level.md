# ADR 1302: F-1252 registration: k and omega solved with the true seams of a sector at the new level

Status: **REGISTERED 2026-12-22, written before any code of F-1252 and before any run of its checks.** Results go in addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1252-sst-true-seams.md` ([the brief](briefs/f1252-sst-true-seams.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1252-sst-true-seams` at 4e0ecdb68.
Scratch folder `E:/projects/cfd/w49i-work/f1252-sst-true-seams-scratch`.

Size (agent): done; 0; 0; 1; 300000

## Why

With 2 outer iterations a uniform k and omega do not stay uniform on a sector: [ADR 1273](1273-f1046-registration-sst-on-the-sliding-mesh.md)
measured 1.3e-4, at rest too, and had to use 30 outer iterations. The true seams take the partner's value of the last sweep.

## What was read

The brief, the rules, `docs/process/tolerances.md`; ADR 0205 (as cited in the code), 0664, 1273, 1292, 1295. Code: `sst.rs`, `sst/moving.rs`,
`model.rs`, `eddy.rs` in rcfd-turb; `bc.rs`, `convection.rs`, `diffusion.rs`, `geometry.rs`, `RotationalLinks` of `pimple.rs` in rcfd-fv; the places in
`sim.rs` and `sliding_turb.rs` that call the model; the tests `sliding_sst_f1046`, `sliding_keep_flux_f1251`, `f302_transient_seam`. Nothing was run.

**How the momentum equation does it (ADR 0664).** Its links add the partner's column to the matrix and take the lagged term off the right
side. For a rotated pair they join the three components in one block system. k and omega are scalars, so no rotation and no block
is needed. **The wrap pairs of the sliding interface already do exactly this** for k and omega (`solve_moving`, ADR 1273 D4).

## Design

**D1. The same path for every pair.** With the opt-in, `solve_moving` builds the links for all periodic pairs of the mesh and not only for the wrap
pairs, on a mesh at rest as well. For a face of cell P with partner Q the periodic condition puts `a q_Q(last)` on the right side,
`a = min(phi, 0) - Gamma A/(dn_P + dn_Q)`; the link takes it off and puts `a` in column Q.

**D2. The opt-in** is the model option `periodic_partner` = `lagged` (default) or `new_level` of `k_omega_sst`, through `TurbulenceModel::set_option`, like
`linear_tolerance`. No case key: ADR 0664 took none for the momentum either, and one would change the schema golden (question below).

**D3. Cost.** One cyclic matrix per solve instead of the plain one, two solves per outer iteration, and no extra sweep. The links are 2 per
pair. The plain path already copies its matrix to CSR for BiCGStab with ILU(0); the new one builds it from triplets, which sorts them. The alternative
is more sweeps: ADR 1273 estimated a contraction of 0.31 per sweep, so 21 sweeps, each with a pressure solve. Row P records the cost.

**D4. By name.**

| Case | Decision |
| --- | --- |
| interface partner of the sliding pair (wrap pairs) | at the new level always, with or without the opt-in, as today |
| the monitor `sliding_k_flux` | counts the links of the interface only; those of the true seams are left out (row C) |
| kept interface flux (F-1251) | independent; Z1 uses both |
| BDF2 | supported: the links do not touch the time derivative; U1 to U3 run it |
| wall distance at the seam | unchanged: the frozen model takes the walls of the mesh, the moving one also their images (ADR 1273 D3) |
| diffusivity of the seam | still `turbulence.periodic_seam.diffusivity`. With `owner` the two faces of a pair have two values, and the partner is still new; A uses `pair`, with which the seam is an internal face |
| cross diffusion, F1, F2, strain, limiter | from the fields at the start of the sweep on every face, seam or internal: no change |
| the deferred part of a higher-order convection scheme | from the start of the sweep, as on internal faces |
| steady sweeps | the opt-in acts there too; the relaxation's dominance sum does not count the links, which matters only where the flux does not close |
| moving or deforming mesh with periodic patches | the same path through `move_to` |
| momentum, pressure, other models | unchanged; other models refuse the option |

**D5. Bits.** Without the opt-in the pairs solved are the wrap pairs of today, and none on a mesh at rest: the same calls.

## Set-ups

- **A (library)**: `annulus_3d` with 24 chords, 6 radial cells, 1 layer, radii 1 and 2, height 0.1, against `annulus_3d_sector` with 4 chords over 60
  degrees. `nu = 0.05`; swirl `u = 4 (r - 1)(2 - r)` about z with walls at rest, the flux `u(x_f) . S_f`; `k = 0.1 (1 + 0.5 sin(6 t + 0.4))`,
  `omega = 5 (1 + 0.3 sin(6 t + 1))` of the angle t; k and omega zero gradient on the walls; pair diffusivity; linear tolerance 1e-14. Three runs: Euler and
  BDF2, 4 steps of 0.05 with 2 sweeps; 5 steady sweeps. *Checked for degeneracy:* the flux through the seam is not zero, the fields have a gradient
  there, the strain is not zero, and no wall cell is above the y+ of 5 at which omega is prescribed.
- **US**: the run US of ADR 1273 with 2 outer iterations (`u = (0, 0, 1)`, 60 degrees, 20 rad/s, `dt = 0.0021`, 30 steps with one re-imaging, k0 = 1,
  omega0 = 2, `inner` with zero gradient), its text from `sliding_sst_f1046.rs`; the sliding and the frozen sector, both with the opt-in; Euler and BDF2.
  *Symmetry:* the uniform axial flow has no flux through the seam, so US sees the diffusive half of the link; A sees both.
- **Zero speed**: Z3 (`automatic`, `piso` against `n_outer = 1`) and Z4 (`low_re`, 2 outer iterations) of ADR 1273, 10 steps.
- **FS** of ADR 1273: 1 rad/s, 2 outer iterations, 40 steps with the opt-in. Six non-orthogonal correctors in all api cases.

## Checks

A in `crates/rcfd-turb/tests/sst_true_seams_f1252.rs`, the others in `crates/rcfd-api/tests/sst_true_seams_f1252.rs`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | A, after every sweep, three runs: k, omega, nu_t of the sector against the annulus, largest difference over the largest value | `<= 1e-12` | tolerances row 2, rounding only | 1e-14 | 100 | code verification |
| A2 | control: A1 without the opt-in, after the first sweep, k | `>= 1e-6` | tolerances, negative control of A1 | 1e-3 | 1e3 | code verification |
| U1 | US, every step, sliding and frozen, both schemes: `max abs(q - mean)/mean` for k and omega | `<= 1e-10` | acceptance | 1e-14 | 1e4 | code verification |
| U2 | US, every step: sliding against frozen, k and omega | `<= 1e-12` relative | acceptance | 1e-14 | 100 | code verification |
| U3 | US frozen, every step, against the recurrence of one cell: per sweep `k = K/(c + beta* w dt)`, `w' = W/(c + beta w dt)`, w the last value, `c, K, W` those of the time scheme | `<= 1e-12` relative | tolerances row 2 | 1e-14 | 100 | code verification |
| U4 | control: U1 without the opt-in, frozen, Euler | `>= 1e-5` | ADR 1273 measured 1.3e-4 | 1.3e-4 | 13 | code verification |
| Z1 | zero speed with the kept interface flux, opt-in on both sides: u, p, k, omega, nu_t of sliding against frozen | `<= 1e-12` relative | ADR 1292 Z, the limit without the opt-in | 1e-14 | 100 | code verification |
| Z2 | zero speed with the default interface flux: the difference of each of u, k, omega, nu_t with the opt-in on both sides over the one without on both sides | `<= 1.1` | acceptance ("as closely as"); the difference is the remap of the flow (ADR 1273 amendment 2), about 1e-3, on which the seam acts at second order | 1.00 | 1.1 | code verification |
| C | FS: `sliding_k_flux`, every step; wrap pairs present; k and omega positive | `<= 1e-10` | ADR 1273 C1 | 1e-15 | 1e5 | code verification |
| E | a wrong value of the option and the option on k-epsilon | refused | D2 | refused | exact | code verification |
| D1 | FS sliding and frozen, default, 10 steps: the bits of u, p, flux, k, omega with `lagged` written out against the option not touched | equal | rule 3 | equal | exact | unchanged default output |
| D2 | the hash of the same fields from this program and from the program of 4e0ecdb68 | equal | rule 3 | equal | exact | unchanged default output |
| P | time of a sweep with and without the opt-in, A's sector refined to 32000 cells; time of an FS step | recorded | the brief | none | none | code verification |
| X | unedited: `baseline_hashes`; `--lib` of rcfd-turb and rcfd-api; rcfd-turb `f286_transient_sst`, `f295_seam_diffusivity`, `f302_transient_seam`, `sliding_bdf2_sst_f1047`, `sst_deforming_f1048`; rcfd-api `sliding_sst_f1046`, `sliding_keep_flux_f1251`, `sst_dynamic_mesh_f1048`, `f286_default_bits`; `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

One registered run of the two new files. No row compares with a measurement; the acceptance claims none.

### Mutations

In a copy with a build folder of its own.

- MU1 the lagged term stays on the right side: A1, U3. Committed beside the library test.
- MU2 the opt-in is not read on a mesh at rest: A1.
- MU3 the opt-in is not read on a moving mesh: U1.
- MU4 the link takes the outflow (`max`) and not the inflow: A1.
- MU5 the monitor counts the true seams: C.
- MU6 `new_level` is the default: D1 and A2.

## Decision rule

Every row with a limit met in the one registered run and each mutation caught: **done**. A row that misses is recorded with its limit and
becomes an ignored `*_known_miss` test, and the item is **partial**.

## What is not covered

The momentum's own lag at a rotated seam, so a flow with few outer iterations still differs between a sector and the full annulus (ADR 0664 has the
opt-in for that); a pairwise equal diffusivity by default; a case key; other models; agreement with a measured case.
