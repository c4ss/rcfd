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

## Addendum 1: results (2026-12-22)

The one registered run is on 95712309d, release profile, Windows, the shared machine. No set-up, limit or library line was changed after it.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | `1e-12` | Euler `1.3e-15`, BDF2 `3.2e-15`, steady `1.5e-15` | yes |
| A2 | `>= 1e-6` | `2.39e-3` | yes |
| U1 Euler | `1e-10` | sliding `1.32e-14`, frozen `8.95e-15` | yes |
| **U1 BDF2** | `1e-10` | sliding **`2.98e-10`**, frozen `9.30e-15` | sliding **no**, frozen yes |
| U2 Euler | `1e-12` | `7.05e-15` | yes |
| **U2 BDF2** | `1e-12` | **`2.98e-10`** | **no** |
| U3 | `1e-12` | Euler `1.55e-15`, BDF2 `3.22e-15` | yes |
| U4 | `>= 1e-5` | `1.96e-4` | yes |
| Z1 | `1e-12` | 0 in all five fields, Z3 and Z4 | yes |
| Z2 | `1.1` | 1.0000 in every field, Z3 and Z4 (u `1.271e-3` and `1.190e-3`, k `6.439e-4` and `2.341e-4`, with and without) | yes |
| C | `1e-10` | `1.07e-16`, up to 8 wrap pairs, smallest value `4.85e-3` | yes |
| E | refused | both refused | yes |
| D1 | equal | equal, sliding and frozen | yes |
| D2 | equal | equal: sliding `d0a0c9f7473f1221`, frozen `5fd8779229f5142a` | yes |
| X | 0 failed | 0 failed; `baseline_hashes` unchanged | yes |

**The miss.** Measured afterwards in a scratch copy with a test that is not committed: with BDF2 the sliding sector is non-uniform by the same `3e-10` without the option,
with 30 outer iterations, and with both. It appears at step 2, the first three-level step, and is `9e-15` for a rotor at rest; the velocity stays uniform
to `6e-15`. So it belongs to the BDF2 sliding step of ADR 1286 and not to the seams. The probable cause, by derivation and not isolated by a run: D6 of
that ADR takes the sources over `(1 + r) V0 - r V00`, which is exact for a q linear in time, and a decaying k is not. This registration expected
rounding there and was wrong. The acceptance does not name BDF2. The two rows are kept in `u_bdf2_free_stream_on_the_sliding_sector_known_miss`; the test of the registered
run was split for this into three, with the same set-up and limits.

**P, recorded.** Sweep on 32000 cells, three rounds: 25.8, 29.3, 35.0 ms without and 44.1, 47.9, 38.6 ms with the option, so 1.1 to 1.7 times. A step of FS (352 cells): 11.0 to
11.3 ms without, 10.9 to 11.6 ms with. The machine was shared; the scatter is as large as part of the effect.

**Mutations**, six of six caught: MU1 A1 `0.36` (BDF2 omega), U3; MU2 A1 `5.3e-3`; MU3 U1 `1.3e-4`; MU4 A1 `9.2e-3`; MU5 C `9.7e-4`; MU6 D1, A2. MU1 is committed as a patch
beside the library test. The monitor needs no list of its own: outside the interface its flux and diffusivity are zero, so MU5 takes the unmasked ones.

**Deviation.** The first D2 comparison was void: the base program was built in the target folder of the mutations and cargo reused the library of MU6, whose hashes it
printed. The comparison above is from a build of 4e0ecdb68 in a folder of its own.

Size (actual): partial; 0; 0; 1; 350000

Decision: **partial** by the registered rule, because U1 and U2 missed for BDF2 on the sliding sector. Every clause of the acceptance was met in the registered run.

### Open questions for the maintainer

Should the case file have a key for this option? 1. *Recommended:* yes, additive, `turbulence.periodic_seam.partner` with `lagged` as the default (second follow-up). 2. No key; the
option stays a library call, like `rotational_periodic_implicit` of ADR 0664.

### For the lead: roadmap entries

> status: partial

> ADR 1302, 2026-12-22, partial by its own rule: the model option periodic_partner = new_level of k_omega_sst (library, default lagged, no case key) solves k and omega with the partner's new value on every periodic pair, on a sliding, moving or frozen mesh, with Euler, BDF2 or steady sweeps. Every clause of the acceptance is met in the one registered run: US of ADR 1273 with 2 outer iterations stays uniform to 1.3e-14 sliding and 9.0e-15 frozen (limit 1e-10; 2.0e-4 without the option), sliding equals frozen to 7.1e-15 (1e-12), at zero speed the sliding sector is the frozen one exactly with the kept interface flux and as closely as before without it (ratios 1.0000). Sweeps on a 60-degree sector equal those on the full annulus to 3.2e-15 (1e-12). Defaults keep their bits. Missed: two rows the registration added beyond the acceptance, US with BDF2 on the sliding sector, 2.98e-10 against 1e-10 and 1e-12; it is the same without the option and with 30 outer iterations. Six of six mutations caught.

> gap: US with BDF2 on the sliding sector is uniform to 2.98e-10 only (rows U1, U2 of ADR 1302: 1e-10, 1e-12), with or without the new option; probably the BDF2 source volume of ADR 1286 D6, exact only for k and omega linear in time. The clauses of the acceptance itself are met. No case key (maintainer's question). The momentum's rotated seam stays lagged.

> Follow-up `bdf2-sliding-uniform-decay`: Every limit not stated here is registered in the ADR before the run. The run US of ADR 1302 with BDF2 on the sliding sector stays uniform within 1e-10 and equals the frozen sector within 1e-12 at every step (ADR 1302 measured 2.98e-10), or the ADR derives why no source volume gives this together with the second order and registers the bound that holds; the order in time and the k flux balance of ADR 1286 keep their limits; Euler runs keep their bits.

> Follow-up `periodic-partner-case-key`: Every limit not stated here is registered in the ADR before the run. With the maintainer's word, an additive key turbulence.periodic_seam.partner = lagged (default) or new_level selects the option periodic_partner of k_omega_sst, gives the bits of the run made with set_option, and is refused by name with the other models; a case without the key keeps its bits; the schema golden gets additive rows only.

The same entries are in `docs/roadmap/proposals/1302-F-1252.json`.
