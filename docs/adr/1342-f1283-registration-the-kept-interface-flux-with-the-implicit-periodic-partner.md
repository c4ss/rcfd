# ADR 1342: F-1283 registration: the kept interface flux together with the implicit periodic partner

Status: **REGISTERED 2026-12-22, written before any code of F-1283 and before any run of its checks.** Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1283-kept-flux-with-partner.md)
(`docs/adr/briefs/f1283-kept-flux-with-partner.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1283-kept-flux-with-partner` at 744161af5, scratch folder `E:/projects/cfd/w49i-work/f1283-scratch`.

Size (agent): done; 0; 0; 0; 250000

## Why

`mesh.sliding.keep_interface_flux = true` ([ADR 1327](1327-f1257-registration-case-key-of-the-kept-interface-flux.md)) and `solver.periodic_partner = "implicit"`
([ADR 1318](1318-f1253-registration-the-case-key-of-the-implicit-periodic-partner.md), [ADR 1332](1332-f1279-registration-the-periodic-partner-key-with-bdf2-a-dynamic-mesh-and-the-implicit-coupling.md))
were made on separate branches. A case file may now hold both on a sliding sector; no check refuses it and I know of no test that runs it.

## What was read

ADRs 1292, 1327 and 1332, whole; the result tables of ADRs 0646, 1273 and 1318. Code: `SlidingJoin::step_data` (`motion_mesh.rs`), `kept_flux` (`sliding.rs`),
`keep_interface_flux` (`sliding_periodic.rs`), `pimple/sliding_bdf2.rs`, `sliding_advance` (`pimple/moving.rs`), the use of the defect and of the rotational links in `pimple.rs`,
`check_bdf2`, `check_keep_interface_flux` and `new_sliding` (`sim/sliding.rs`), `check_periodic_partner` (`turb.rs`); the tests of F-1251, F-1257 and F-1279. Nothing was built or run.

What the code says:

- The kept flux replaces the old flux and the old Rhie-Chow defect in the data of a step at rest, before the solve. The implicit partner changes the matrix of the predictor and the k and omega
  equations. Neither reads the other's setting. With BDF2 the first outer iteration extrapolates both the flux (kept or remapped) and the partner velocity (F-1279).
- A step that turns keeps nothing, so the key can only matter in a run that rests in some step. A sector that always turns gives the bits of ADR 1332's runs. The comparison with the annulus is
  therefore made with a rotor that turns, rests and turns again.
- With `ddt_correction` off, as the tight comparison of ADR 1332 needs, the kept defect is not read: only the kept flux acts, as the convecting flux of the first outer iteration. The defect is checked by the rows
  at rest, which have the correction on. `coupled_ddt_correction`, which would give the seam faces their defect, is refused with the kept flux (ADR 1292 D4). So with the settings of a case file the seam faces of a sector at rest lack a term that the annulus has there.
- A case file cannot stop and start a rotor with BDF2: a motion with an `angle_expression` is refused with it (ADR 1308 D2). That combination exists in the library only.

So I expect no defect and no library change.

## Design

No library code. Two test files:

- `crates/rcfd-turb/tests/sector_keep_flux_partner_f1283.rs`: T (against the annulus) and H (held at an angle), on the library pair;
- `crates/rcfd-api/tests/keep_flux_partner_f1283.rs`: K (bits) and R (at rest), from the case file.

## Set-ups

- **T**: G of ADR 1332: the 120 degree sector (48 and 40 chords, 8 radial cells in each block) and its annulus, `nu = 0.01`, three waves around, one outer iteration, steps of `2.3 q/Omega`, `Omega = 2`, `q = 2 pi/720`, start at `200.25 q`.
  The rotor turns for 18 steps, rests for 12 and turns for 24. The pitch, `240 q`, is passed in step 18 (`241.65 q`), so the rest begins directly after the re-imaging, on a mesh with wrap pairs. The kinks lie at step ends, so the mean speed of a step is the speed of its end, which BDF2 needs.
  The nodes meet the same angles as in S of ADR 1332. Both keys on in the sector, the kept flux on in the annulus. *tight*: `ddt_correction` off and `coupled_non_orth` on, both runs. *plain*: the settings of a case file.
- **H**: the same sector held at `200.25 q`, the inner wall at rest, plain settings with two outer iterations and six non-orthogonal correctors (ADR 1292), 10 steps of 0.005, with both keys, against `PimpleSolver::step` on that mesh with the implicit partner.
- **R, K**: the sector case of ADR 1327 (60 degrees, 24 x 8 and 20 x 8, `pimple` with two outer iterations, `dt` 0.005). R: 0 rad/s for 10 steps against the same file without `[mesh.sliding]`, the partner key in both, k and omega solved to `1e-14`. K: 12 steps at rest and turning with Euler and BDF2, and with Euler
  "stops and starts" of ADR 1327. The library run is the file without the three keys and `set_sliding_time_scheme`, `set_sliding_keep_interface_flux(true)` and the two partner settings of ADR 1318 after the build.

## Checks

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K1 the file with both keys against the library run, laminar and SST, the five motions and schemes above (10 cases): velocity, pressure, flux, points, k, omega, nu_t after every step | 0 values differ | the acceptance; ADR 1327 K1, ADR 1332 A1 | 0 | exact | code verification |
| K2 control: K1's file without `keep_interface_flux` | more than 0 differ where the rotor rests in some step; 0 where it always turns | ADR 1327 K2 | as stated | exact | code verification (negative control of K1) |
| K3 control: K1's file without `periodic_partner` | more than 0 differ, each | ADR 1332 A2 | thousands | exact | code verification (negative control of K1) |
| R1 R, Euler and BDF2, laminar and SST: velocity, pressure, k, omega, nu_t over their largest values | `<= 1e-12` each | the acceptance; ADR 1327 Z | 1e-13 | 10 | code verification |
| R2 control: R1 without `keep_interface_flux`, velocity | `>= 1e-6` | ADR 1332 S2; ADR 1273 measured `1.2e-3` on this sector | 1e-3 | 1e3 | code verification (negative control of R1) |
| R3 control: R1 without `periodic_partner` in the sliding run alone, velocity | `>= 1e-6` | ADR 1332 S2 | 1e-4 | 100 | code verification (negative control of R1) |
| H1 H, Euler and BDF2: velocity and pressure over their largest values, every step; the flux kept in 10 of 10 steps | `<= 1e-12` each | ADR 1292 H | 5e-14 | 20 | code verification |
| H2, H3 controls: H1 without the kept flux; with the lagged partner in the sliding run alone; velocity | `>= 1e-6` each | ADR 1332 S2 | 1e-3; 1e-4 | 100 | code verification (negative controls of H1) |
| T1 T laminar, tight, Euler and BDF2, every step: largest velocity difference of sector and annulus over 2; the flux kept in 12 steps of each run | `<= 1e-8` | ADR 1332 S1 | 1e-12 | 1e4 | code verification |
| T2 control: T1 with the lagged partner | `>= 1e-6` | ADR 1332 S2 | 1e-3 | 1e3 | code verification (negative control of T1) |
| T3 control: T1 without the kept flux in the sector alone | `>= 1e-7` | ten times the limit of T1 (tolerance table row 2, a control the other way round) | 1e-6 | 10 | code verification (negative control of T1) |
| T4 T plain, laminar and SST, Euler and BDF2, every step: velocity over 2; k and omega over their largest value | `<= 2e-2` each | ADR 1332 S3, ADR 0646 F1 | 2e-3 | 10 | code verification |
| T5 control: the velocity difference of T4 with the lagged partner over that with the implicit one | above 1, each | ADR 1332 S4 (measured 23 without a rest) | 4 | 4 | code verification (negative control of T4) |
| Q rustfmt, clippy (`-D warnings`, all targets) of rcfd-turb and rcfd-api; `process_report.py --check` | clean; the last may name `docs/adr/index.md` only | rules 7, 9 | clean | exact | code verification |

The least certain estimate is T3. ADR 1292's mutation of the flux alone (MU2) moved the velocity by `1e-10` to `2.2e-4`, on other cases.

Each test prints its numbers. If library code has to change after all, an amendment comes first and adds `--lib` of the crate, the files of F-1251, F-1257 and F-1279 and `baseline_hashes`.

### Mutations

In a copy with a build folder of its own.

- MU1 the switch of the kept flux is not called when the partner is implicit (`sim/sliding.rs`): K1, R1. Committed as `keep_flux_partner_f1283.mutation.patch`.
- MU2 the sector join does not keep the oldest level (`motion_mesh.rs`): R1 and H1 with BDF2. Committed as `sector_keep_flux_partner_f1283.mutation.patch`.
- MU3 the sector join keeps nothing (`motion_mesh.rs`): R1, H1, T1.
- MU4 the rotational faces keep the old level's partner in a BDF2 step (the state before F-1279, `pimple.rs`): T1 with BDF2.

## Decision rule

**done** when every row is met in its one registered run and each mutation is caught. A miss is diagnosed first. A defect of the library is recorded by an amendment, with its cause, before any fix; then it is fixed if the fix is small, or the combination is refused by name at `mesh.sliding.keep_interface_flux` with a test
of the refusal, and the affected rows run again. A row that stays missed becomes an ignored `*_known_miss` test and the item is **partial**. T4 and T5 judge the seams of a case file, not the pair of keys alone: a miss there that T1 shows not to come from the keys is recorded as such.

## Not covered

A solved motion with both keys; a rotor that creeps; node coincidences beyond the start of the case-file runs; the defect carried over a turning step (ADR 1292 D5) and the pressure pulse at a start from rest, whose size is not measured here; the missing defect of the seam faces; SST in T1 and H; planar pairs, which have no
rotational seam and are refused with the kept flux; the order in time of a run that rests and turns.

## For the lead: the roadmap item

> Title: The kept interface flux together with the implicit periodic partner on a sliding sector

> Phase 9. Deps: F-1257, F-1279.

> Acceptance: Every limit not stated here is registered in the ADR before the run. A sliding sector with solver.periodic_partner = "implicit" and mesh.sliding.keep_interface_flux = true in the case file gives the bits of the library run with the same settings, with euler and bdf2, laminar and k_omega_sst. A rotor at rest equals the same sector without [mesh.sliding] within 1e-12, also held at an angle where the seam cuts the interface. A sector whose rotor turns, rests and turns again equals the full annulus within a registered limit, with the settings of ADR 1332 for that comparison. For each of the two keys a run without it misses the limits. If the combination has a fault, its cause is recorded and it is fixed or refused by name at the key.

## Amendment 1 (2026-12-22, before any build or run)

Row Q: at the base 744161af5 `process_report.py --check` names `docs/reference-data.md` as not current beside `docs/adr/index.md`. Both are generated and the lead's to renew. This branch adds no reference data, so the check may name these two and no other.
