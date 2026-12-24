# `solver.component_diagonal = "corrected"` as the default: what would change

This page is the analysis record of what would change if the corrected component diagonal became the default for the
segregated kernels. It is for the user, who decides, and for anyone who wants to know what that change would move. The
default changed to `corrected` with ADR 1386; the text up to that update describes the time before, when `averaged` was the default. For the key itself and its
values see the solver keys in [case-schema.md](case-schema.md).

## Summary

The correction removes the sink that symmetry-type boundaries add to the tangential velocity. How much results change
depends on how diffusion-dominated the cells next to those boundaries are. One registered baseline hash (`packed_bed`) moves,
every other shipped case is bit-identical, and the tests that assert today's default or its defect would need rewording.

The heat-exchanger channel that stopped converging with the flipped default turned out to be a relative stationarity
criterion applied to a round-off pressure field, not a solver defect (see the update at the end of this page). Its two tests
would still need an absolute stationarity criterion, or the averaged setting made explicit, if the default changed.

Status of the decision: it is the user's. The options are listed in "Options".

This is the analysis for ADR 0074 part C, wave 34C (the [glossary](glossary.md) defines ADR and wave). All numbers below were
measured in wave 34C on the tree at HEAD fbc409b plus the wave-34C changes. The harness is
`crates/rcfd-api/tests/w34c_component_diagonal_default.rs` (ignored diagnostics, C1 and C2) and one full workspace test run of
a scratch copy whose schema default was flipped to `corrected` (never committed).

## What the key does

The segregated pressure-based kernels build the pressure equation and `HbyA = H/a_P` with `a_P`, the mean of the diagonals of
the velocity-component matrices. Where a condition acts on one component only (a `symmetry` plane puts a Dirichlet term on the
normal component; `shear`, `partial_slip`, `marangoni` do the same), the component diagonals differ in the adjacent cell. The
converged tangential velocity then satisfies `a_P u_t = H_t + V (f - grad p)_t` instead of `a_t u_t = ...`. The result is an
extra sink `(a_P - a_t) u_t` (with under-relaxation, of the relaxed diagonals) that acts like a partial no-slip wall. The
`corrected` setting adds `(a_P - a_k) u_k` to `H_k` (ADR 0010), which removes it exactly.

| kernel | with `corrected` | default today |
|--------|------------------|---------------|
| steady SIMPLE/SIMPLEC (`simple`, `simplec`) | correction in every cell whose component diagonals are not bit-equal; bit-identical elsewhere | averaged |
| transient PISO/PIMPLE constant density (`piso`, `pimple`) | the key reaches this kernel since ADR 0074 W1 (before: silently ignored although documented); correction in every cell whose component diagonals are not bit-equal, bit-identical elsewhere (ADR 1386; before, the split was applied in every cell) | averaged |
| overset meshes (`[mesh.overset]`) | as the transient kernel, also in its pressure-lag estimate (ADR 1386; before, refused) | averaged |
| variable density (`vd.rs`) | `VdSettings.component_diag_correction` | averaged |
| MRF zones | always corrected, whatever the key | corrected |
| VOF (`multiphase.enabled`) | not affected by this key; its own key `multiphase.component_diagonal` (library `VofSettings::component_diagonal`, ADR 0103) is `corrected` by default since ADR 0114 | corrected |
| coupled (block) solver, compressible density-based | not affected by the key (not examined further) | n/a |

## Why it matters: exact solutions (ADR 0074 part A)

The defect matters where the cells next to a symmetry-type plane are diffusion-dominated (wall-resolved meshes touching a
symmetry plane, half channels, run-ups, low-Re flows, Stokes-like regions). It is negligible on a coarse free-stream symmetry
top at high Reynolds number.

| case | averaged (default) | corrected |
|------|--------------------|-----------|
| laminar half-channel Poiseuille, `Symmetry` top, 4 x 40 | u_max 12.75 / 15.57 (h_from_solution off / on) against 50; wall shear -49.5 / -44.2 percent | derived discrete solution to 1e-10, wall shear exact to 7e-11 |
| graded half channel against the mirrored full channel | not run | equal to 2e-11 of u_max |
| shear-free plug (moving wall, `Symmetry` top), exact u = U_w | error 81 percent | 1e-13 |
| plane Couette with `Symmetry` side planes (3-D) | error 8.1e-2 U, spurious cross-flow 7e-4 U | 6e-13 |
| transient plug started at the exact solution, 40 PISO steps | drifts to an error of 0.79 U | 2e-16 |
| packed bed with PISO (dt 0.01, 100 steps), exact u_y = 0 | max abs(u_y) 8.4e-7 | 4.2e-14 |
| SST half channel Re_tau 395 against the mirrored full channel | bulk velocity -73 percent, the wall carries only 24 percent of the driving force | equal to the printed digits, force balance 1 + 3.5e-8 |
| SST Re_tau 1e6 half channel (ADR 0070 P3, Karman measure against NASA TMR) | KM 1.07 to 1.91 against 0.37 to 0.41 (ADR 0070) | KM within 0.01 of TMR, identical to the full channel |
| SST flat plate with a `Symmetry` run-up upstream of the leading edge (wall-resolved cells on the symmetry plane) | not converged in 14000 iterations, Cf at x = 0.97 12 to 13 percent low | converges in 594 / 1863 iterations |
| SST flat plate, `Symmetry` top only (ADR 0070 meshes) | reference | Cf(x = 0.97) changes by -1e-6 (coarse) and < 1e-6 (medium) relative |

## Steady channels and ramps under a symmetry plane (F-1331, ADR 1403, 2026-12-23)

Laminar, viscosity 0.1, inlet speed 1, `simplec` with `face_flux`, both tolerances 1e-10. With `averaged` every run stood still
(pressure residual at most 2e-10, velocity residual 2e-3 to 1e-1) and ended with exit code 5. With `corrected` every run
converged.

| Half channel, against the exact profile | 40 x 20 | 80 x 40 | 160 x 80 |
| --- | --- | --- | --- |
| `averaged`, error of the profile | 19.3 % | 23.3 % | 30.0 % |
| `corrected` | 0.15 % | 0.093 % | 0.075 % |
| `averaged`, speed beside the plane (exact 1.50) | 0.73 | 0.56 | 0.39 |

| `averaged` against `corrected` on the same mesh, velocity | 80 x 40 | 160 x 80 | 320 x 160 |
| --- | --- | --- | --- |
| ramp of 30 degrees | 9.3 % | 12.3 % | 16.4 % |
| ramp of 60 degrees | 4.1 % | 5.1 % | 7.0 % |

The pressure drop of the ramps was 3 to 19 percent too high. The difference grows as the mesh is refined, while `corrected`
converges.

## Baseline hashes (`crates/rcfd-api/tests/baseline_hashes.rs`), measured with the key injected (C1)

Exactly one registered hash moves: `packed_bed`.

| case | registered (steps, hash) | with `corrected` | moves? |
|------|--------------------------|------------------|--------|
| cavity-simple | (60, 07e7461c36893384) | same | no |
| cavity-simplec | (60, 58d5c4fd29432b05) | same | no |
| cavity-coupled | (59, 123b5330dae3f36a) | same | no |
| cavity-piso | (30, 2a042a42594c418b) | same (the transient split is now active; 2-D walls only, bit-identical) | no |
| cavity-pimple | (30, 2a042a42594c418b) | same | no |
| heated-simple | (60, 30a23d946786fd8a) | same | no |
| heated-simplec | (60, 7d35b1f2f7fcc4b7) | same | no |
| heated-piso | (40, fe7b5aa0a252ec0f) | same | no |
| packed_bed | (60, 19e53df373637262) | (16, fb46cdfee5d0d781) | YES |
| sod | (60, e1612365139bf898) | same (density-based, key not used) | no |
| wedge | (60, e198a93b898bd79b) | same | no |
| kepsilon_channel | (60, 6ddc55969af2a835) | same | no |
| rotating_channel (ignored test) | (60, 54d9bee17b5895e8) registered; today (60, dd45d309f7acc28a) with either setting | same as today | no (the registered value is already stale since ADR 0005, unrelated) |

## Shipped cases (`cases/*/*.toml`), averaged against corrected at the same budget (2000 iterations or the case's own limit), C2

Only `packed_bed` changes; every other shipped case is bit-identical.

| case | iterations averaged / corrected | converged averaged / corrected | largest change (max abs, relative to the field's max) |
|------|---------------------------------|--------------------------------|-------------------------------------------------------|
| packed_bed (symmetry side walls) | 1700 (cap) / 16 | no / yes | u_x 2.0e-6 (1.3e-5), u_y 9.6e-7 (exact 0; the corrected value is 1e-13 level), p 1.0e-3 (6.8e-6) |
| axial_fan_cgrid, axial_fan_sector | 358 / 358, 356 / 356 | yes / yes | bit-identical |
| channel: kepsilon_channel, kepsilon_inlet, profile_inlet, sst_channel | 2000 / 2000, 232 / 232, 172 / 172, 2000 / 2000 | as averaged | bit-identical |
| rotating_channel | 875 / 875 | yes / yes | bit-identical |
| sod (density-based) | 172 / 172 | as averaged | bit-identical |
| wedge | 1122 / 1122 | as averaged | bit-identical |

The files `cases/*/case.json` are benchmark-registry descriptors (`rcfd-io::cases`), not solver cases. They carry no solver
settings and are not affected.

## Test suite with the default flipped

One `cargo test --workspace --release --no-fail-fast` of a scratch copy (the wave-34C tree with only the schema default flipped
to `corrected`) gave 1777 passed, 6 failed, 422 ignored. The verdict on the two heat-exchanger tests in the table of the six
failures was revised later: see the update at the end of this page.

| test | why it fails with a `corrected` default | kind |
|------|------------------------------------------|------|
| `baseline_hashes::shipped_cases_match_registered_hashes` | `packed_bed` (60, 19e53df373637262) becomes (16, fb46cdfee5d0d781) | registered hash moves (would need an explicit re-registration) |
| `component_diagonal::averaged_is_the_default_and_accepted_explicitly` | asserts that the default equals `averaged` | true by definition today |
| `w34c_component_diagonal_transient::w1_component_diagonal_key_reaches_the_transient_kernel` | W1a asserts that the default equals `averaged` | true by definition today |
| `duct_diagnosis::a6_default_deviation_is_located_in_the_wall_cells` | asserts that the default run shows its deviation in the wall cells (it documents the averaged-diagonal defect recorded in ADR 0022/0033); with `corrected` the wall-cell deviation is 4.4e-13 and the interior one 1.6e-12, i.e. the defect is gone | test written for the averaged behaviour |
| `lumped::z4_heat_exchanger_energy_balance` and `lumped::z4_effectiveness_duty_follows_reported_inlet_temperature` | the heat-exchanger channel (`channel_2d` 100 x 2, `symmetry` on both walls, SIMPLEC, `h_operator = "from_solution"`, a `heat_exchanger` component) is not stationary after 1500 iterations (p changes by 0.18 of its maximum over the next 300). A probe of the fixed-duty case: `averaged` is stationary to 4e-10 from iteration 1000 on; `corrected` keeps changing p by 3 to 26 percent per 500 iterations up to 10000 iterations | a genuine convergence regression of `corrected` on this case; cause not investigated |

All other tests pass with the flipped default (the other lumped fan and porous-jump channels with the same symmetry walls,
the duct, MRF, rotating-frame, slip-wall and packed-bed tests included).

## What was not measured

* Numbers that change inside tests that still pass (only outcomes were compared). Ignored heavy tests were not run with the
  flipped default.
* Library defaults (`SimpleSolver::new`, `PimpleSettings`, `VdSettings`) are not part of the case key; fv-level and
  turbulence-crate tests set them directly and do not move with the key.
* User cases outside the repository. Any case with `symmetry`, `shear`, `partial_slip` or `marangoni` velocity boundaries and
  a segregated algorithm would change. How much depends on how diffusion-dominated the adjacent cells are (from 1e-6 on the
  high-Re plate top to O(1) in a laminar half channel).
* Convergence cost. The corrected iteration is not uniformly faster. In the laminar half channel it converged to the right
  answer in 60302 iterations (h_from_solution on) and 220481 (off), where the averaged iteration stopped earlier
  (6636 / 21284) at a wrong answer. On the packed bed it is faster (16 against a stall at 1700).

## Options

1. Keep `averaged` as the default (today). No hash moves. Users must know to set `corrected` with symmetry-type boundaries;
   since option 3 is in place the failure is no longer silent.
2. Make `corrected` the default. One registered baseline (`packed_bed`) moves and must be re-registered by an explicit decision.
   Every shipped case other than `packed_bed` is bit-identical. Three tests that assert today's default or its defect need
   rewording. The lumped heat-exchanger channel stops converging and would need a diagnosis (or the key set to `averaged` in
   that case) first. The update below withdraws the diagnosis part of this option; the two tests would still need an absolute
   stationarity criterion.
3. Keep `averaged` but warn when a segregated kernel meets a symmetry-type boundary with the averaged diagonal. Implemented as
   `SV305` ([ADR 1385](adr/1385-f1223-registration-a-warning-for-the-averaged-diagonal-at-symmetry-planes.md), F-1223), from an
   estimate of the size, so that a coarse free-stream top stays silent. See
   [the rule](case-schema.md#sv305-the-averaged-diagonal-beside-symmetry-planes-f-1223-adr-1385).

## Update 2026-10-19 (wave 35B, ADR 0077 part D): the heat-exchanger channel is not a convergence regression

The `lumped` z4 channel has the exact solution u = (2, 0, 0) m/s, p = 0 (both walls `symmetry`, uniform inlet, a heat exchanger without pressure
loss, no buoyancy, constant properties). Measured with `crates/rcfd-api/tests/w35b_hx_corrected.rs` (the three z4 set-ups, 10 000 iterations):

| | `averaged` (default) | `corrected` |
|---|---|---|
| max abs(ux - 2) / U at iteration 1 500 | 9.4e-6 | 1.9e-13 (1.2e-13 to 1.5e-13 at 5 000 and 10 000) |
| max abs(p) / (U^2 / 2) at iteration 1 500 | 3.6e-4 | 7.5e-14 (3.2e-14 at 10 000) |
| change of ux / U, of p / (U^2 / 2) over 500 iterations | - | at most 2.5e-13, 1.3e-13 |
| ADR 0012 energy balance (enthalpy change vs duty, 1e-6; reported duty 1e-9; effectiveness rise vs duty 1e-6; duty vs eps C_min (T_sec - T_in) 1e-9) | met (ADR 0012) | met: 1.7e-12, 0, 5.6e-13 / 1.3e-12, 1.1e-15 / 0 |

The `corrected` setting reaches the exact plug flow to round-off and stays there. The `averaged` setting is stationary on a
solution that is off by the symmetry-plane sink of ADR 0010.

The "not stationary" verdict of the table in "Test suite with the default flipped" comes from the `run()` helper of `lumped.rs`,
which divides the change of p by `max(max|p|, 1e-12)`. With `corrected`, max|p| is about 6e-14 and the change over 300
iterations 1.8e-13, so the ratio reads 0.18 (reproduced: 0.177). It is a relative criterion applied to a round-off pressure
field, not a solver defect.

Option 2 above therefore needs no diagnosis of this channel. The two z4 tests would need an absolute (dynamic-pressure scaled)
stationarity criterion, or `averaged` set explicitly, if the default were changed. The default is unchanged (the user's
decision).

## Update 2026-11-14 (F-531, ADR 0455): oscillating flows next to a `Symmetry` plane in the transient kernel

ADR 0446 (F-421) found that the `Symmetry` planes of a one-cell-deep channel add 7 to 13 percent to the real part of an oscillating
channel's impedance, and ADR 0434 (F-401) a tip motion proportional to `nu` on a plug with `Symmetry` side walls. ADR 0455 located
both in the averaged diagonal of the PISO correctors (`HbyA_k = H_k/a_P`), not in the `Symmetry` coefficients, which give the
tangential momentum exactly zero flux through an axis-aligned plane. Measured with `crates/rcfd-post/tests/symmetry_flux_f531.rs`
and `symmetry_vs_f531.rs` (`PimpleSettings::component_diagonal` is the library form of the key):

| case | averaged (default) | corrected |
|------|--------------------|-----------|
| Stokes' second problem, `Symmetry` plane one Stokes depth from the wall (20 and 40 cells) | impedance +32 percent real, -51 percent imaginary; does not fall with the mesh; matches the exact model of the two averaged correctors to 2e-14 | implicit Euler to 1e-11; extrapolated impedance and wall shear within 2.5e-4 of the closed form |
| oscillating plane channel between two `Symmetry` planes (ADR 0446 QF and W5 set-ups) | +13 percent (QF), +7 percent (W5) of the real part | equal to the zero-gradient planes to 1e-5 (QF) and 2.4e-6 (W5, extrapolated); W5 within 8.3e-3 (real) and 1.6e-3 (imaginary) of the closed form |
| F-401's VS (plug, four `Symmetry` side walls, `nu` x 100) | 8.28e-5 U | 1.0e-10 U |

The default is unchanged (the maintainer's decision; options above). With the averaged diagonal a `Symmetry` plane acts on the
tangential velocity of the adjacent cell like part of a no-slip wall, and in a transient run this part grows as the cells next to the
plane get thinner.

## Update 2026-11-15 (F-538, ADR 0613): the relaxed PIMPLE loop

Under `PimpleSettings::pimple` (`alpha_u = 0.8`, `alpha_p = 0.5`, one corrector, 10 outer iterations) the channel of ADR 0455 QF
showed almost no `Symmetry` excess (`-0.0021` against `0.36` for the PISO step). ADR 0613 explains this with an exact linear model
of the relaxed step (`crates/rcfd-post/tests/relaxed_pimple_diagonal_f538.rs`): the defect is not removed but cancelled by
accident. The relaxed iterations converge to the own-component equation with a sink `lambda/alpha_u` and an anti-sink through
the neighbour links; the unrelaxed final iteration with one averaged corrector leaves the fraction

`sigma(alpha_u) = r - (1/alpha_u - 1)(1/r - 1)`, `r = (1/dt + 12 nu/h^2)/(1/dt + 2 nu/dy^2 + c_x)`

of the infinite-corrector sink, where `c_x` is the flow-direction Laplacian diagonal (it enters through the relaxation and `a_P`).
`sigma` changes sign at `1/alpha_0 = 1 + r^2/(1 - r)`, measured `0.805` at QF's `N = 100`; at `N = 50` the same `alpha_u = 0.8`
gives `sigma = -0.42` (the `Symmetry` channel's impedance per length 5.4 percent *below* the zero-gradient one). The model
(each flow-direction column with its own `c_x`) reproduces every measured per-length excess (`alpha_u = 0.6` to `1.0`, `N = 50`
and `100`) within `1e-5`. A relaxed transient result next to a `Symmetry` plane can therefore err in either direction; the
opt-in corrected split removes the effect in the relaxed loop as well (to `4e-6` of the zero-gradient run).

## Update 2026-11-16 (F-712, ADR 0650): one-cell-deep annuli with `symmetry` planes, and the flipped default re-measured

A uniform in-plane flow `U` on `annulus_3d_cylindrical_interface` or `annulus_3d` that is one cell deep, with `zmin` and
`zmax` set to `symmetry`, is not kept under the default `averaged`. The deviation is `2.4e-2` of `|U|` after one PISO step.
Because every cell touches both planes, the averaged diagonal acts as a uniform drag `k = 4 nu / (3 lz^2)` on the in-plane
components. The pressure balances the drag with the linear field `-k U . x` (measured to `5e-4`). The Green-Gauss cell
gradient of that field is wrong in the wall cells, and those cells then deviate by about `(1 - lambda)/2`. The defect is the
same on the frozen interface join and on the conformal annulus. With zero-gradient planes the flow is kept (`1.4e-15`), and
`corrected` keeps it to `8e-16` (`8e-15` through `[mesh.sliding]`).

ADR 0650 re-measured the flipped default on the tree of 2026-11-16:

- `baseline_hashes`: only `packed_bed` moves, as in wave 34C.
- A 3-D walls-only PISO box changes in its last bits (`1e-15`), because the transient split is not guarded where the
  component diagonals are equal.
- Of the 49 `rcfd-api` test files that name a component-specific condition, 11 tests change outcome. They are the five of
  wave 34C, plus `consistent_correctors_case_f301` c1 and c4 (the case tree refuses consistent correctors with
  `corrected`), `cosim_case_f444` k2 and k3 (the case-built solver against a hand-built one with the library default), and
  `film_gas_f292` d3 and d3b (recorded settings hashes).
- One heavy test was not run. The list is in ADR 0650 addendum 1.

## Update 2026-12-23 (F-738, ADR 1386): the guard is in, the flip measured on the whole gate

The transient kernel now applies the split only in cells whose component diagonals differ, so a case without a symmetry-type
condition gives the same bits with either value. The split also works on overset meshes, and the library accepts it in the
adaptive loop and with the consistent correctors on a moving mesh. On that day the default was still `averaged`.

The full Windows gate with the default flipped changes the outcome of 41 tests: 39 at a018fda6e and two that batch 19 added. All
pass again after edits, which are listed in ADR 1386 addenda 1 and 2; none shows a fault of `corrected`. What moves:

| what | size, `averaged` against `corrected` |
|------|--------------------------------------|
| `cases/packed_bed/packed_bed.toml` | 1700 iterations (stalled) against 16 (converged); velocity 1.3e-5 of the largest, pressure 6.8e-6 |
| `bench/speed/c11_sliding_annulus.toml`, 184 steps | in-plane velocity 29 percent, pressure 80 percent (root mean square) |
| sliding runs of the tests between `symmetry` planes one cell apart | 0.58 to 1.5 m/s in the velocity |
| every other file under `cases/` | the same bits (wave 34C; the first three steps again now); only the settings hash changes |

Correction to "Options" above: option 2 no longer moves one baseline and three tests, but the 41 tests of ADR 1386.

## Update 2026-12-24 (F-738, ADR 1386): the default is `corrected`

Option 2 is in place. `solver.component_diagonal` is `corrected` when a case does not write it, and `averaged` repeats a result
from before the change. The key now also works with `[mesh.adapt]`, and with the consistent correctors on periodic patches and
moving meshes. `SV305` stays for cases that write `averaged`.

Two registered checks are missed and stay on record: a steady flow with `averaged` depends on the consistent correctors, so the
change moves it by a different amount with and without them (up to 7.8e-4 of the largest velocity), and one overset plug whose
set-up is not exact with either value.
