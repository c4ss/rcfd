# ADR 1332: F-1279 registration: the periodic partner key with BDF2, on a dynamic mesh and with the implicit coupling

Status: **REGISTERED 2026-12-22, written before any code of F-1279 and before any run of its checks.** Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1279-partner-key-combinations.md)
(`docs/adr/briefs/f1279-partner-key-combinations.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1279-partner-key-combinations` at e35cf29f3, scratch folder `E:/projects/cfd/w49i-work/f1279-scratch`.

Size (agent): done; 0; 0; 0; 400000

## Why

Three keys were made on separate branches and checked alone: `solver.time_scheme = "bdf2"` with `[mesh.sliding]` ([ADR 1308](1308-f1047-registration-case-key-of-bdf2-on-the-sliding-mesh.md)),
`solver.periodic_partner = "implicit"` ([ADR 1318](1318-f1253-registration-the-case-key-of-the-implicit-periodic-partner.md)), and k-omega SST with `[dynamic_mesh]`
([ADR 1309](1309-f1048-registration-case-key-of-sst-on-a-dynamic-mesh.md)). A case file may now hold them together, and with `[motions.<n>.coupling]`. Nobody has run that.
ADR 1286 and ADR 1318 both name BDF2 with the implicit partner as not covered.

## What was read

ADRs 0646, 0661, 0664, 0667, 0674, 0675, 1286, 1295, 1302, 1304, 1308, 1309, 1318 and the [tolerance table](../process/tolerances.md). Code: `pimple.rs` (`RotationalLinks`, the coupled non-orthogonal correction),
`pimple/sliding_bdf2.rs`, `pimple/moving.rs`, `motion_mesh.rs` (the join), `sst/moving.rs`, `sim/sliding.rs`, `sim/dynmesh_turb.rs`, `motions.rs`, and the tests of the items above. Nothing was run.

What the code says:

- The implicit momentum partner changes the matrix of the predictor and nothing in the time derivative, so it should be neutral to BDF2. k and omega likewise.
- On a dynamic mesh `move_to` makes the list of implicit pairs again from the new mesh.
- A trial of the implicit coupling restores the solver, the closure and the history of BDF2 before the next trial.
- When the case is built, BDF2 is switched on first and the coupling second.

So I expect no defect and no library change.

## Design

No library code. Two test files, because a case file cannot start the rotor away from a node coincidence with a prescribed speed, cannot vary the step, and has no key for the non-orthogonal correction of coupled faces:

- `crates/rcfd-turb/tests/sector_bdf2_partner_f1279.rs`: the numerical checks of (a) on the library pair (U, S, O);
- `crates/rcfd-api/tests/partner_key_combinations_f1279.rs`: the case files, bit for bit against the library settings (A1, B1, C1), and the free streams from the file (A3, B3).

A1 ties the two together: the file is the library run whose numbers U, S and O measure.

## Set-ups

- **G**: the order case of ADR 1286 on a sector. There the field has three waves around, so the sector is 120 degrees (48 and 40 chords, 8 radial cells in each block) and holds the same cells and the same flow as
  the annulus of ADR 1286 (144 and 120 chords). `nu = 0.01`, `Omega = 2`, the inner wall turns, the outer is at rest, central convection, two non-orthogonal correctors, solver tolerances `1e-16` absolute and `1e-14`
  relative. SST: `k0 = 0.01`, `omega0 = 5`, k = 0 at the walls, one diffusivity on the periodic pairs. `q = 2 pi/720` is the period of the node pattern. The rotor starts at `200.25 q`, so it passes the pitch (`240 q`) and is
  re-imaged once, and every step ends a quarter period from a coincidence where the step is a multiple of q.
- **S**: G with **one** outer iteration, so that a lagged partner shows, for 64 steps of `2.3 q/Omega`. The nearest coincidence is then `0.05 q` away. Sector cells are matched with the three images on the annulus by their centres.
  *tight*: `ddt_correction` off in both runs and `coupled_non_orth` on in both. ADR 0675 found that these two are what separates a sector from its annulus once the partner is implicit. *plain*: the settings of a case file.
- **O**: G with 3 outer iterations to `T = 128 q/Omega` with steps 4q, 2q and q. The observed order is `p = log2(rms(u4 - u2)/rms(u2 - u1))`. ADR 1286 used a reference step of q/2, which visits two phases of the node pattern; on a
  sector the wrap faces are coupled without the non-orthogonal correction, and that error may depend on the phase. Its limit, a ratio of 3.5 against the reference q/2, is met by an error `C dt^p` from `p = 1.71` on. That is the limit here.
- **V**: the 3-D sector of ADR 1286 U (60 degrees), axial velocity 1, 24 steps with the step sizes and turns of that test.
- **US**: the free stream of ADR 1318 U on the sliding sector, with BDF2. **DS**: the same stream on `annulus_3d_sector` whose whole mesh turns at 20 rad/s through `[dynamic_mesh]`, `rigid`, without following patches, so that the flow
  crosses the seam at `Omega r` relative to the mesh.
- **K (bits)**: 10 steps; velocity, pressure, flux, points, k, omega, nu_t and, with a solved motion, its history. The library run is the text without the keys, with the library settings made after the build.

**The axial stream is blind to the momentum partner**: its velocity has no component that the rotation of the seam turns, so with a lagged partner it stays uniform too. The laminar control of "uniform flow kept" is therefore a wrong mesh flux (V2), and the
momentum partner is judged by S.

**What is not blind.** The estimates come from ADRs 1286, 1302, 1304 and 1318, which measured the parts. No combination has been run by me.

## Checks

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| V1 (a) V with the implicit partner and BDF2: velocity and pressure against the uniform state | `<= 1e-10` each | ADR 1286 U1, U2 | 1e-14 | 1e4 | code verification |
| V2 control: V with the two-level mesh flux in the BDF2 step, velocity | `>= 1e-5` | ADR 1318 U2 | 1e-3 | 100 | code verification (negative control of V1) |
| A3 (a) US from the case file with both keys: departure of k and omega from their mean, of the velocity from (0, 0, 1) | `<= 1e-10` each | ADR 1302 U1, ADR 1318 U1, ADR 1286 U1 | 1.3e-14 | 1e4 | code verification |
| A4 control: US with BDF2 and without the partner key, k and omega | `>= 1e-5` | ADR 1302 U4, ADR 1318 U2 | 1e-4 | 10 | code verification (negative control of A3) |
| S1 (a) S laminar, tight, every step: largest velocity difference of sector and annulus over `Omega r_in = 2` | `<= 1e-8` | tolerance table row 2, two routes; not the `1e-12` of ADR 1302 A1, which had no pressure solve and no projection of an old flux between the two runs | 1e-12 | 1e4 | code verification |
| S2 control: S1 without the implicit partner | `>= 1e-6` | ADR 1302 A2 | 1e-2 | 1e4 | code verification (negative control of S1) |
| S3 (a) S plain, laminar and SST, every step: velocity over 2; k and omega over their largest value | `<= 2e-2` each | ADR 0646 F1 (none of the four named ADRs has a limit for a sliding sector) | 6e-3 | 3 | code verification |
| S4 control: the largest velocity difference of S3 without the implicit partner over that with it, laminar and SST | above 1 | ADR 1286 O3 (the better scheme has the smaller error) | 3 | 3 | code verification (negative control of S3) |
| O1 (a) order p with the implicit partner: velocity laminar; velocity, k and omega with SST | `>= 1.71` each | ADR 1286 O1, ADR 1304 O (ratio 3.5, converted above) | 1.9; 1.8 to 2.1 | 0.1 to 0.4 above | solution verification |
| O2 (a) each p of O1 against that without the implicit partner | not lower by more than 0.1 | the goal ("not worse"); tolerance table row 4 | 0.0 | 0.1 | solution verification |
| O3 control: p of the velocity with Euler and the implicit partner, laminar and SST | `< 1.71` | negative control of O1; ADR 1286 O2 (ratio 2.32) | 1.1 | 0.6 | solution verification (negative control of O1) |
| A1 (a) K, the keys `bdf2` and `implicit` on the sector at constant speed, laminar and SST, against `set_sliding_time_scheme` and the two partner settings | 0 values differ | ADR 1308 K1, ADR 1318 K1, K2 | 0 | exact | code verification |
| A2 control: A1's file without the partner key; without `bdf2` | more than 0 differ, each | ADR 1318 K4, ADR 1308 K2 | thousands | exact | code verification (negative control of A1) |
| B1 (b) K, the partner key with SST on a dynamic mesh, against the two partner settings and `set_dynamic_mesh_of`: a turning sector with `piso` and with `pimple`; a channel periodic along x with a moving wall and smoothing | 0 values differ | ADR 1309 P1, ADR 1318 K2 | 0 | exact | code verification |
| B2 control: B1's files without the partner key | more than 0 differ, each | ADR 1318 K4 | thousands | exact | code verification (negative control of B1) |
| B3 (b) DS with the key: departure of k and omega from their mean, of the velocity from (0, 0, 1) | `<= 1e-10` each | ADR 1295 F1, ADR 1302 U1 | 1e-14 | 1e4 | code verification |
| B4 (b) DS at the end: k and omega against the same case on the mesh at rest, both with the key, relative | `<= 1e-12` | ADR 1302 U2, ADR 1295 F2 | 1e-14 | 100 | code verification |
| B5 control: DS without the key, k and omega | `>= 1e-5` | ADR 1302 U4 | 1e-4 | 10 | code verification (negative control of B3) |
| C1 (c) K, `bdf2` and `[motions.rotor.coupling] scheme = "implicit"` in one file, against `set_sliding_time_scheme` and `set_rotation_coupling`: annulus laminar (least squares) and SST (Aitken); the sector the same with the partner key and its settings | 0 values differ, some step sub-iterated | ADR 1308 K1, ADR 1318 K1, K2 | 0 | exact | code verification |
| C2 control: C1's files with Euler; with the coupling `explicit` | more than 0 differ, each | ADR 1308 K2 | thousands | exact | code verification (negative control of C1) |
| Q rustfmt, clippy (`-D warnings`, all targets) of rcfd-turb and rcfd-api; `process_report.py --check` | clean; the last may name `docs/adr/index.md` only | rules 7, 9 | clean | exact | code verification |

Each test prints its numbers. If library code has to change after all, `--lib` of the crate, the sliding files of F-1047, F-1253 and F-1259 and `baseline_hashes` are added by an amendment.

### Mutations

- MU1 BDF2 is not switched on for a motion with an implicit coupling (`sim/sliding.rs`): C1. Committed as `partner_key_combinations_f1279.mutation.patch`.
- MU2 a BDF2 step leaves the implicit momentum partner out (`pimple.rs`): S1. Committed as `sector_bdf2_partner_f1279.mutation.patch`.
- MU3 on a moving mesh only the wrap pairs are implicit (`sst/moving.rs`): A3 and B3.
- MU4 the coupling is dropped with BDF2 (`sim/sliding.rs`): C1.

## Decision rule

**done** when every row is met in its one registered run and each mutation is caught. A miss is diagnosed first. A defect with a small fix is fixed under an amendment and its row run again. One without a small fix is refused by name at the key,
with a test of the refusal; the goal is then met by the refusal and the item is **partial** only if a row stays missed without one of the two. S3 and S4 judge the seams of the case file, not the key alone; a miss there that S1 shows not to come from the
partner is recorded as a known miss and keeps the item partial.

## Not covered

BDF2 on a dynamic mesh with SST (refused, ADR 1295); the accuracy of a coupled BDF2 rotor against a closed form; planar pairs; node coincidences of a sector with BDF2 beyond the start of the case-file runs; more than one mesh; scalars and the temperature, whose partner lags.

## Amendment 1: the registered run, a defect of BDF2 at rotational seams, and its fix (2026-12-22, written before the corrected run)

The registered run was made once on ad768aca9. Met: V1, V2, A1 to A4, B1 to B5, S2, S3, O1, O3. Not met, limits unchanged:

| Check | Limit | Measured |
| --- | --- | --- |
| S1 | `<= 1e-8` | `1.01e-2` |
| S4 | above 1 | 0.85 laminar, 0.85 SST |
| O2 omega with SST | not lower by more than 0.1 | 1.760 against 2.159 (0.40 lower) |
| C1, C2 | 0, and more than 0 | C1 0 on three of four cases; the run stopped in C2 `explicit` of the laminar sector, so the SST sector was not reached |

**S1: a defect, older than the keys.** A diagnostic copy of the test (not committed) gave the difference per step. With Euler the sector equals the annulus to `1.5e-13` for 20 steps at three step sizes. With BDF2 the first step, an Euler step, agrees to
`2.5e-14` and the second is off by `5.5e-4` at the seam. Cause: on the first outer iteration of a BDF2 step the predictor extrapolates the convecting flux and the velocity of the deferred central part in time. The faces of a rotational pair kept the velocity of the
old level there, so the seam had a central part of first order in time. ADR 0687 (amendment 1) found this for translational pairs and gave them `periodic_partner_extrapolated`; it left the rotational pairs out by name. Further outer iterations
reduce it, which is why the orders of O1 are met with three.

**The fix** (`crates/rcfd-fv/src/pimple.rs`): where the rotational partner is implicit and the step extrapolates, the rotational faces take the partner of the extrapolated velocity, and the implicit links remove that same value. Nothing changes with Euler, without
`rotational_periodic_implicit`, on translational pairs, or in later outer iterations. So the defaults and every Euler run with the key keep their bits; a BDF2 run with the implicit rotational partner changes. The diagnostic run then gave at most `1.5e-13` over 20 steps with BDF2.
A BDF2 run with the *lagged* partner keeps the defect, as its bits are the default's.

**S4 and O2** compared runs that had this defect on the side of the key. On the full annulus the same case has an omega order of 2.042 (diagnostic run). O has not been run since the fix, so whether O2 is met is open.

**C2: a defective set-up of the control.** With `explicit` coupling the light laminar rotor on the sector turns backwards in its third step and the run stops; that instability is why the implicit coupling exists (ADR 1274). The corrected control compares the first **2** steps. The first version stays as the ignored `c_first_setup`.

**Run again, with every limit as registered:** both files in full. Added, because library code changes:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R1 `--lib` of rcfd-fv, rcfd-turb and rcfd-api; the files of F-743, F-744, F-753, F-754, F-757, F-1047, F-1252, F-1253, F-1262 and the sector and SST files of F-1067 | 0 failed, none edited | rules 3 and 7 | 0 | exact | unchanged default output |
| BH `baseline_hashes` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| MP every tracked mutation patch applies | all | rule 16 | all | exact | code verification |

Added mutation: MU5 the rotational faces keep the old level's partner in a BDF2 step (the state before the fix): S1.

## Addendum 1: results (2026-12-22)

Written by Claude Opus 5.6 (`claude-opus-5-6`). Release profile, Windows, a shared machine. The first registered run is on ad768aca9 (amendment 1), the corrected run on 33c3df324. After it the fix was moved into a block of its own, because its first form broke the
context of F-757's mutation patch, and both files were run once more on eef9c3ff1. The third run printed the values of the second in every row of the table that I compared (V, S, O). The numbers below are of the corrected run.

| Check | Limit | First run | Corrected run | Met |
| --- | --- | --- | --- | --- |
| V1 velocity; pressure | `1e-10` each | `9.8e-15`; `2.7e-14` | `1.1e-14`; `2.2e-14` | yes |
| V2 | `>= 1e-5` | `7.96e-3` | `7.96e-3` | yes |
| A3 k and omega; velocity | `1e-10` each | `1.3e-14`; `5.3e-15` | the same | yes |
| A4 | `>= 1e-5` | `1.15e-4` | the same | yes |
| S1 | `1e-8` | **`1.01e-2`** | `1.7e-13` | yes, after the fix |
| S2 | `>= 1e-6` | `9.14e-3` | the same | yes |
| S3 laminar velocity | `2e-2` | `1.03e-2` | `3.8e-4` | yes |
| S3 SST velocity; k; omega | `2e-2` each | `1.01e-2`; `1.16e-2`; `6.6e-3` | `3.8e-4`; `2.0e-4`; `7.2e-5` | yes |
| S4 laminar; SST | above 1 | **0.85; 0.85** | 23.4; 22.7 | yes, after the fix |
| O1 laminar velocity | `>= 1.71` | 2.031 | 1.934 | yes |
| O1 SST velocity; k; omega | `>= 1.71` each | 2.053; 1.825; 1.760 | 1.950; 1.824; 2.034 | yes |
| O2 laminar velocity, against 1.961 | 0.1 lower at most | 0.070 higher | 0.027 lower | yes |
| O2 SST velocity, k, against 1.974, 1.810 | 0.1 lower at most | both higher | 0.024 lower; 0.014 higher | yes |
| O2 SST omega, against 2.159 | 0.1 lower at most | **0.40 lower** | **0.125 lower** | **no** |
| O3 laminar; SST | `< 1.71` | 0.989; 0.990 | the same | yes |
| A1, B1 | 0 differ | 0 in all five cases | 0 in all five | yes |
| A2, B2 | more than 0 | 20000 to 36000 | the same size | yes |
| B3 k and omega; velocity | `1e-10` each | `9.8e-15`; `6.7e-16` | the same | yes |
| B4 | `1e-12` | `1.6e-15` | the same | yes |
| B5 | `>= 1e-5` | `1.08e-4` | the same | yes |
| C1 | 0 differ | 0 in three cases, the fourth not reached | 0 in all four | yes |
| C2 Euler; explicit (2 steps, amendment 1) | more than 0 | run stopped | 38666 or more; 8662 or more | yes |
| R1, BH | 0 failed | | 0 failed, none edited; `docs_site` passed too | yes |
| MP | all apply | | 421 of 421 | yes |
| Q | clean | | rustfmt and clippy clean | yes |

**O2, omega: a miss.** Kept with its limit as the ignored `o2_the_order_of_omega_known_miss`; the test asserts O2 for velocity and k. What the numbers show: the full annulus, which has no seam, has the order 2.042 (diagnostic run), and the run with the key has 2.034. The lagged run
has the higher order and the larger differences: `9.05e-2` and `2.03e-2`, against `7.30e-2` and `1.78e-2` with the key and `7.29e-2` and `1.77e-2` on the annulus. In the runs whose places were printed (before the fix) the largest differences lay in the wall cells of the rotor near its seam. So the lagged partner adds an
error that falls faster than second order between these two step sizes, and O2 reads that as a better order. I infer this from the comparison with the annulus; I did not separate the lagged error itself.

**Mutations**, five of five caught:

| Mutation | Caught by |
| --- | --- |
| MU1 (committed) | the test of C1: the first step fails, so the comparison of bits is not reached |
| MU2 (committed) | S1 `9.2e-3`, S4 1.00 |
| MU3 | A3 `1.1e-4`, B3 `1.1e-4`, B4 `1.9e-4`, B2 |
| MU4 | the test of C1: no sub-iteration |
| MU5 | S1 `1.0e-2`, S4 0.85 |

MU1 and MU4 are stopped by an assertion in front of C1's comparison. That the comparison can fail is shown by C2 alone.

**Library change.** `crates/rcfd-fv/src/pimple.rs`: `rot_extrapolated` in the momentum predictor, its use on the rotational faces and in `rot.fix_rhs`, and two field comments. It changes a result only for BDF2 together with the implicit rotational partner.

**Deviations.** The registration expected no library change. A diagnostic copy of the test was run twice, before and after the fix; it is in the scratch folder, not in the repository.

Size, actual: partial; 0; 0; 1; about 700000.

**Decision by the rule: partial.** Every row is met but O2 for omega, which is neither fixed nor refused. A refusal of the key would be wrong here: with it the sector gives the annulus's order and smaller differences than without it. Each of the three combinations runs, and the goal holds for (b) and (c) without exception.

## Open questions for the maintainer

1. **BDF2 with the lagged partner.** The default run of a sector with BDF2 keeps the seam error that amendment 1 describes (`9e-3` of the wall speed with one outer iteration, against `3.8e-4` with the key). (a) Leave it and say so in the documentation, which this change does; (b) give the lagged rotational partner the extrapolated velocity too, which
   changes the bits of every BDF2 run with a rotational pair. Recommendation: (a) now; (b) only together with ADR 0664's question 1 on the default.

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 1332, 2026-12-22, partial by its own rule: the periodic partner key runs with BDF2 on a sliding sector, with k-omega SST on a dynamic mesh, and with BDF2 and the implicit coupling of a solved motion in one file, each equal to the library run bit for bit; free streams stay uniform to 1.3e-14. The run found a defect of BDF2 at rotational seams (the first outer iteration did not extrapolate the partner velocity in time), fixed where the partner is implicit: the sector equals the full annulus to 1.7e-13, before 1.0e-2. Defaults keep their bits.

> gap: One row is missed: the observed order of omega with the key is 2.034 against 2.159 without it, 0.125 lower where 0.1 is allowed (ignored test o2_the_order_of_omega_known_miss). The full annulus has 2.042 and the lagged run has the larger differences. BDF2 with the lagged partner, the default, keeps the seam error.

> Follow-up proposed (key bdf2-seam-order-against-annulus, phase 9, deps F-1279): The order in time of BDF2 on a sector judged against the full annulus. Acceptance: Every limit not stated here is registered in the ADR before the run. On the order case of ADR 1332 with k_omega_sst the observed orders of velocity, k and omega on the sector with the implicit partner differ from those of the full annulus by at most 0.1, and at each step size the differences of the lagged run that exceed the annulus's are recorded with their place.

## Addendum 2: the lead's choice on question 1 (2026-12-22)

The lead takes option (a), as its own choice and not as an answer of the maintainer: defaults stay bit-identical by the standing rule, so BDF2 with the lagged partner keeps its documented seam error. Option (b) belongs to the open question 1 of
[ADR 0664](0664-f743-registration-implicit-momentum-coupling-of-periodic-pairs.md) on the default. The lead accepted F-1279 as partial and made the follow-up F-1282 ([ADR 1341](1341-f1282-registration-the-order-in-time-of-bdf2-on-a-sector-against-the-full-annulus.md)).
