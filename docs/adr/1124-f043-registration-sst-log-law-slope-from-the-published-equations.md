# ADR 1124: F-043 registration: the SST log-law slope from the published equations against the code, and the acceptance bands of the flat plate, y+ and step misses

Status: **REGISTERED 2026-12-16, written before any code of F-043 under this record and before any run of its checks.**
What was done before this text: reading (below), four pages of the NASA Turbulence Modeling Resource fetched to the
scratch folder and read, and the arithmetic of the section "Arithmetic done beforehand", by hand from numbers already in
ADR 0070. No test, no build and no run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f043-sst-plate-bfs-misses.md` ([the brief](briefs/f043-sst-plate-bfs-misses.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f043-sst-plate-bfs-misses`, at
the brief's commit cc9044dcd, the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f043-sst-plate-bfs-misses-scratch` (S below).

Size (agent): partial; 1; 0; 2; 250000

## The item and this part

Acceptance of F-043 (read from `docs/roadmap.json` by a script), unchanged: "Flat plate / BFS / NACA0012 validation
passes; y+~1 meshes stable". Clauses: **a1** flat plate, **a2** backward-facing step, **a3** NACA0012, **a4** y+ of
about 1 stable. This part is a1, a2 and a4 as the gap states them: the plate against White's 5 percent band (-7.36
percent at x = 0.97), the TMR theory curves and Karman-Schoenherr; the y+ spread 3.03 to 3.45 against 3 percent; the
wall-resolved step at 6.554 (SST) and 5.956 (BSL) against 6.16 to 6.36. a3 and the generalised k-omega belong to the
briefs `f043-naca0012` and `f043-generalised-komega-lowre`.

The brief's task for this part: explain the log-law slope 2.78 (kappa_eff 0.36), which the item's note calls
unexplained, from the model's equations as published against the code, term by term, on a channel where the answer is
known; fix a defect opt-in if one is found; if none is found, say what was excluded and put the acceptance's bands to
the maintainer with options.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The entry of F-043 (by a script).
In full: [ADR 0070](0070-wave33c-sst-near-wall-foundation.md) (wave 33C),
[ADR 0074](0074-wave34c-symmetry-and-sst-convergence.md) (wave 34C),
[ADR 0094](0094-wave39c-coarse-step-start-plate-y-plus-uniform-step-count.md); of
[ADR 0015](0015-turbulence-finishing.md) the lines on B5 and B5b; of
[ADR 0063](0063-wave31b-turbulence-wall-diagnosis.md) the lines on the slope;
`crates/rcfd-turb/src/sst.rs` lines 1 to 630; `crates/rcfd-turb/src/eddy.rs` lines 1 to 60; `green_gauss` and `gg_pass`
of `crates/rcfd-fv/src/gradient.rs`; `velocity_gradient` of `crates/rcfd-turb/src/kepsilon.rs`; `wall_distance` of
`crates/rcfd-turb/src/wall.rs`; `crates/rcfd-turb/tests/channel_sst.rs` and
`crates/rcfd-turb/tests/validation_w33c_sst_wall_layer.rs` in full; [the tolerance table](../process/tolerances.md);
`.github/workflows/gate.yml` to the test step; ADR 1101 for the form of a registration.

Published sources, fetched on 2026-12-16 with curl to S/src, tags stripped, the equations read through the alt text of
their images (the plots were not seen), each read in full:

* **[TMR-SST]** https://tmbwg.github.io/turbmodels/sst.html (NASA Turbulence Modeling Resource, "The Menter Shear Stress
  Transport Turbulence Model", last updated 10/04/2024). Sections "Standard Menter SST (SST) and (SSTm)" and "Menter SST
  Two-Equation Model from 2003 (SST-2003) and (SST-2003m)". The page numbers no equation; the places below are named by
  section and symbol.
* **[TMR-BSL]** https://tmbwg.github.io/turbmodels/bsl.html ("The Menter Baseline Turbulence Model", 10/04/2024),
  section "Standard Menter Baseline (BSL) and (BSLm)".
* **[TMR-BFS]** https://tmbwg.github.io/turbmodels/backstep_val.html (2DBFS, 11/18/2021) and **[TMR-BFS-SST]**
  https://tmbwg.github.io/turbmodels/backstep_val_sst.html (SSTm results, 03/12/2025).

Not read: Menter (1994), Menter, Kuntz and Langtry (2003), Driver and Seegmiller (1985). Everything attributed to them
is as the TMR pages transcribe it. The TMR channel data are those vendored by ADR 0070,
`validation-data/reference/w33c_tmr_sst_channel_km_cfl3d.csv` (CFL3D, 2DFDC, compressible, M = 0.2).

### What the reading shows, before any code

1. **The slope is not unexplained in the repository; the item's note is behind.** ADR 0070 (addendum 1) compared rcfd
   with the TMR results: the fit of u+ over y+ 50 to 300 is 2.7784 in the TMR CFL3D plate data and 2.8038 in rcfd (P2c,
   met); in a channel at Re_tau = 1e6 the Karman measure of rcfd is within 0.0098 of the TMR CFL3D data at five heights
   and reaches 0.404 only above y+ of about 1000 (P3a, P3b, met, by an ignored heavy test of six minutes). ADR 0074
   (H6c) then showed order 1.07 on the TMR grids. Neither record names F-043, so `git grep "F-043"` does not find them
   and the note still says "not explained". What neither did: derive the slope from the equations without the
   finite-volume code, and compare the code with them term by term.
2. **The code against [TMR-SST], by reading.** `sst.rs` writes: the k and omega equations of the SST section; `nu_t =
   a1 k / max(a1 omega, S F2)` with `S = sqrt(2 S_ij S_ij)` and `P~ = min(P, 10 beta* k omega)` in both equations and
   the floor 1e-10 in `CD_kw`, all of the SST-2003 section; `gamma_1 = 5/9`, `gamma_2 = 0.44` (SST-2003); `sigma_k1 =
   0.85`, `sigma_w1 = 0.5`, `beta_1 = 0.075`, `sigma_k2 = 1.0`, `sigma_w2 = 0.856`, `beta_2 = 0.0828`, `beta* = 0.09`,
   `a1 = 0.31`; `F1`, `arg1`, `F2`, `arg2` as printed; the wall values `omega_wall = 10 * 6 nu/(beta_1 (Delta d_1)^2)`,
   `k_wall = 0` (`SstWallMode::LowRe`; `Delta d_1` is read as the distance of the first cell centre, the page does not
   define it). `SstVariant::Bsl` against [TMR-BSL]: `nu_t = k/omega`, `sigma_k1 = 0.5`, `gamma_i = beta_i/beta* -
   sigma_wi kappa^2/sqrt(beta*)` with `kappa = 0.41`. One difference by reading: [TMR-BSL] prints the floor of `CD_kw`
   as 1e-20 and no production limiter for BSL; the code uses 1e-10 and the limiter 10 for both variants. In an
   equilibrium channel neither is active (P/eps stays below 10; the floor acts only where F1 is 1 to rounding); it is
   named here, not changed.
3. **[TMR-BFS-SST]** prints: "Reattachment is predicted by the SSTm model near x/H = 6.50", on the second-finest grid,
   run time-accurately because "the SSTm model does not converge readily to a steady-state result"; [TMR-BFS] prints
   the measured value "6.26 +- 0.10" (Driver and Seegmiller). The band 6.16 to 6.36 of ADR 0015 is the measured band.
   rcfd's 6.554 is 0.054 from the published SSTm value and 0.19 outside the measured band. This is a reading for the
   questions below, not a check: rcfd's BFS-C set-up is not the TMR grid or inflow.

## Arithmetic done beforehand

In a fully developed channel of half height h driven by a uniform force (u_tau = 1), the x-momentum equation integrates
once to `(nu + nu_t) du/dy = u_tau^2 (1 - y/h)`. In wall units the Karman measure of ADR 0070 is therefore an identity,

    KM = 1 / (y+ du+/dy+) = (1 + nu_t+) / (y+ (1 - y/h)),

so a slope is a statement about the model's eddy viscosity and nothing else. For y much less than h, a log law with
slope 1/kappa needs `nu_t+ = kappa y+ - 1`. The TMR CFL3D channel data (ADR 0070: KM 0.3664, 0.3948, 0.4060 at y+ 100,
316, 1000) give `nu_t+ = KM y+ - 1` = 35.6, 123.8, 405.0, against `0.41 y+ - 1` = 40.0, 128.6, 409.0. Written as
`nu_t+ = kappa (y+ - y0+)` with kappa = 0.41 this is y0+ = 13.1, 14.2, 12.2: the model's eddy viscosity grows with the
log-layer slope but from a displaced origin of about 13 wall units, because the k-omega sublayer has no damping function
and k rises only as y^3.23 below y+ of about 4 (ADR 0070, S2). Then `du+/d ln y+ = y+/(1 + kappa (y+ - y0+))`, which is
3.09, 2.73 and 2.53 at y+ 50, 100 and 300 for y0+ = 13 and tends to 1/kappa = 2.44 as y0+/y+ tends to 0. The expectation
to be checked: the published equations alone, solved in one dimension, give this (K3), and the code solves those
equations (K1).

## Design

No library code is planned. One new test file, `crates/rcfd-turb/tests/f043_sst_channel_replica.rs`, holds a second,
one-dimensional solution of the discrete problem the code solves in a fully developed channel (called the replica),
written from [TMR-SST] and [TMR-BSL] and not calling any function of `rcfd-turb`:

* Unknowns u, k, omega at the cell centres c_i of the y-nodes of the mesh, cells of height h_i; nu_t and the functions
  are evaluated at the centres. Face values by linear interpolation between the two centres; the gradient of a cell is
  the difference of its two face values over h_i (Green-Gauss), with the wall values u = 0, k = 0, `omega_w = 60
  nu/(beta_1 d_1^2)`, d_1 the distance of the first centre; face fluxes are (diffusivity at the face) times the
  difference of the two centres over their distance, at a wall the difference to the wall value over d_1. The
  diffusivity of a face is nu plus the linear interpolation of `sigma nu_t` of the two cells; on a wall face the
  momentum takes nu and the k and omega equations take nu plus `sigma nu_t` of the wall cell. These are the
  discretisation choices of `rcfd-fv` and `eddy.rs` as read; the model terms are those of the pages.
* Equations per cell: momentum, flux difference plus `h_i` = 0; k, flux difference plus `(P~ - beta* omega k) h_i` = 0;
  omega, flux difference plus `(gamma P~/nu_t - beta omega^2 + (1 - F1) 2 sigma_w2 k' omega'/omega) h_i` = 0; with `S =
  |u'|`, `P~ = min(nu_t S^2, 10 beta* k omega)`, F1, F2, the blended constants and nu_t as in [TMR-SST] (SST-2003) or
  [TMR-BSL] with the code's floor and limiter (reading 2); d the distance to the nearer wall.
* Solution: sweeps of implicit tridiagonal solves with under-relaxation from the code's initial state, until the
  largest relative change of any unknown in a sweep is below 1e-13 or 1 000 000 sweeps.

The code side is the run of `channel_sst.rs` with `SstWallMode::LowRe` (the wall values of the page): SIMPLEC, alpha_u
0.9, `h_from_solution`, body force 1, 4 periodic cells in x, initial U = 17, k = 1, omega = 1/(10 nu); stopped when
`max_du < 1e-12` and the nu_t change is below 1e-12, or after 30 000 iterations; the state reached is compared whatever
stopped the run, and the two numbers are printed.

Meshes, fixed now: **M395**, `box_2d_graded(4, 60, 1.0, 2.0, [Uniform, WallLayers { first: 2/395, growth: 1.1, layers:
16, both: true }], true, false)`, nu = 1/395 (the wall-resolved mesh of `channel_sst.rs`, first centre at y+ = 1);
**M1e6**, the same call with 300 cells, `first: 2e-6`, `layers: 100`, nu = 1e-6 (the mesh of ADR 0070's corrected P3);
**M1e6/2**, M1e6 with every cell halved in y.

## Checks

The limits are fixed here. The registered run is the gate of G1; the local runs the brief allows (the new test file,
each mutation against it) come first and whatever they show is recorded as it came out.

| id | clause | check (test in `f043_sst_channel_replica.rs`) | limit | source of the limit | estimate | margin | kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| a1 | a1 flat plate | no new check: the recorded state stands (met against the TMR CFL3D values in the gate by `sst_flat_plate_cf`; missed against White, the theory curves and Karman-Schoenherr, ignored `*_known_miss` records); question Q1 | - | acceptance of F-043 | not met | - | validation |
| a2 | a2 step | no new check: 6.554 and 5.956 against 6.16 to 6.36 stand (ADR 0015 B5b); question Q1 | - | acceptance of F-043 | not met | - | validation |
| a4 | a4 y+ stable | no new check: spread 3.03 to 3.45 percent against 3 stands (ADR 0015 B4); question Q1 | - | acceptance of F-043 | not met | - | validation |
| K0 | slope, the replica solves its equations | in each of K1, K3: for each of the three equations the largest cell residual over the sum of the absolute values of that cell's terms | `<= 1e-10` | tolerance table, "Linear and eigenvalue solver residual" | 1e-13 | 1000 | code verification |
| K1s | slope, the code solves the published equations (SST) | `k1_sst_low_re_channel_equals_the_replica`: M395, SST, LowRe; for each of u, k, omega, nu_t the largest over the 60 cells of the column of smallest x of `abs(code - replica)/max(abs(code), abs(replica))` | `<= 1e-8` each | tolerance table, "Same discrete problem by two routes" | 1e-9 | 10 | code verification |
| K1b | the same for BSL | `k1_bsl_low_re_channel_equals_the_replica`: as K1s with `SstVariant::Bsl` | `<= 1e-8` each | the same row | 1e-9 | 10 | code verification |
| N1 | negative control of K1s | `n1_replica_with_another_beta_star_differs_from_the_code`: the replica with beta* = 0.0901 against the K1s code run, the K1 number of u | `>= 1e-6` (100 times the limit it controls) | the row of K1, the other way round | 1e-4 | 100 | code verification |
| K3a | slope, the published equations give it | `k3_published_equations_give_the_tmr_karman_measure_and_slopes`: replica alone, SST, M1e6, initial U = 20, k = 1, omega = 1/(10 nu); KM from central differences of u+ in ln y+ over the centres of the lower half, interpolated linearly in ln y+, against the vendored TMR CFL3D table interpolated linearly in log10 y+, at y+ = 100, 316, 1000, 3000, 10000 | within 0.02 absolute at each | ADR 0070 P3a (the limit the code's own channel was held to); no row of the tolerance table covers a model against a published profile: question Q2 | 0.010 (ADR 0070: -0.0098 to -0.0054 with the code) | 2 | solution verification |
| K3b | the same | in the same test: least-squares slope of u+ against ln y+ over the centres with y+ in [50, 300] against 2.693, and in [1000, 10000] against 2.443 (the fits of the TMR table registered in ADR 0070) | within 4.0 percent; within 3.0 percent | ADR 0070 P3b; question Q2 | +2.6 percent; +1.3 percent (ADR 0070 with the code) | 1.5; 2.3 | solution verification |
| K4 | reported, no limit | in the K3 test, printed: on M1e6 and M1e6/2 the slope over 50 to 300, KM at the five heights, nu_t+ at y+ 100, 316, 1000 and the least-squares line `nu_t+ = kappa_fit (y+ - y0+)` over the centres with y+ in [100, 1000]; M1e6/2 not converged in 1 000 000 sweeps is printed as such and asserts nothing | - | - | y0+ 8 to 14 | - | solution verification |
| U1 | defaults' bits | `git diff --stat cc9044dcd HEAD` with this ADR, the proposal file `docs/roadmap/proposals/1124-F-043.json`, the new test file and its patch file excluded prints nothing: no source, case, golden, hash table or existing test is changed | exact | tolerance table, "Bit-identity of default output"; rule 3 | empty | - | unchanged default output |
| G1 | the registered run | one full gate on GitHub on the final head (`gate.yml`, `os=windows-latest`, `shards=8`, pushed as `gate/f043-sst-plate-bfs-misses`; the brief says `shards=4`, and the lead's message of 2026-12-16 to this agent, on the maintainer's instruction of that day "use more shards to speed up the gates", sets 8, received before this record was committed): every test of the new file is in its test log as ok, and its set of failed tests holds no test that is not failed in the base run 49646095945 (c7260ba40) | as stated | the brief, task 4 | met | - | unchanged default output |

K1 is on the wall mode of the page. The default mode (`Automatic`: Spalding wall shear and production, omega of the wall
cell fixed above y+ 5) is not replicated; ADR 0063 measured its effect at y+ of about 1 as below 0.2 percent of Cf.

If K1 misses, the cell and the quantity of the largest difference are printed, and the miss is diagnosed term by term
by the replica's residuals evaluated on the code's fields (each equation's residual on the code's u, k, omega). A
difference that is a defect of the code against the pages is fixed opt-in under an amendment written before the fix; a
difference that is a discretisation choice I replicated wrongly is a defective set-up of mine and gets a corrected test
by an amendment written before the corrected run, the first test staying as the ignored record (rule 2).

## Mutations (rule 16) and the negative control

Each on a copy of the tree in S, one at a time, against `cargo test --release -p rcfd-turb --test
f043_sst_channel_replica`; caught means that command fails. All are in `crates/rcfd-turb/src/sst.rs`.

| id | mutation | expected to fail |
| --- | --- | --- |
| M1 (committed as `f043_sst_channel_replica.mutation.patch`) | `cross_diffusion`: the factor `2.0 * SIGMA_W[1]` becomes `1.0 * SIGMA_W[1]` | K1s, K1b |
| M2 | `SIGMA_K`: `[0.85, 1.0]` becomes `[0.5, 1.0]` (the BSL value in SST) | K1s |
| M3 | `wall_omega`: `10.0 * 6.0` becomes `6.0` | K1s, K1b |
| M4 | `bsl_gamma`: `0.41f64` becomes `0.40f64` | K1b |
| M5 | `limited_production`: `10.0 * BETA_STAR` becomes `1.0 * BETA_STAR` | K1s, K1b |

N1 (table above) shows that the K1 number sees a change of 0.1 percent in one constant.

## Decision rule

**Done for the registered part** if K0, K1s, K1b, N1, K3a, K3b, U1 and G1 hold in the registered run with no amendment
and M1 to M5 are each caught; **partial** otherwise. In either case F-043 stays partial and the proposal file says so:
a1, a2 and a4 are not met by any check of this record (rule 14: no passing row of kind validation), and their bands are
put to the maintainer (Q1). The finding on the slope is then: explained, if K1 and K3 hold (the code solves the
published equations and those equations give the slope); a located difference, if K1 misses; not shown, if K3 misses.

## Open questions planned for the addendum (rule 6: they change the acceptance, so they are not taken)

* **Q1** the bands of a1, a2 and a4, each with options and a recommendation, with what this record and ADRs 0063, 0070
  and 0074 excluded.
* **Q2** a row of the tolerance table for a turbulence model against a published profile of the same model (K3 takes
  the limits of ADR 0070).

## Not covered

The flat plate, the step and the y+ sequence are not run. The `Automatic` wall mode, the transient form, roughness and
the convection of k and omega are not replicated. The papers behind the TMR pages were not read. The compressibility of
the TMR channel data (M = 0.2) against the incompressible replica is not separated. NACA0012, the generalised k-omega,
EARSM and the low-Re toggle of the schema belong to the two other briefs of F-043.

## Amendment 1 (2026-12-16, written and committed before the corrected test's code and before its run; no limit changed)

**The first local run** of the new test file at 33a268ea4 (the file as registered; `cargo test --release -p rcfd-turb
--test f043_sst_channel_replica -- --nocapture --test-threads 1`, log `local-run-1.log` in S), as it came out:

| id | measured | limit | result |
| --- | --- | --- | --- |
| K0 on M395, SST; BSL | momentum 6.78e-14, k 4.61e-13, omega 1.08e-13; 3.94e-14, 1.86e-13, 1.16e-13 (358 and 373 sweeps) | `<= 1e-10` | met |
| K1s | u 3.882e-11, k 1.064e-10, omega 1.882e-11, nu_t 1.067e-10 (code: 7088 iterations, max_du 9.95e-13, nu_t change 9.55e-14) | `<= 1e-8` | met |
| K1b | u 3.850e-11, k 1.051e-10, omega 1.844e-11, nu_t 1.053e-10 (code: 7737 iterations, max_du 9.95e-13, change 6.33e-14) | `<= 1e-8` | met |
| N1 | 1.529e-3 | `>= 1e-6` | met |
| K0 on M1e6 | momentum 1.54e-11, k 1.286e-10 (cell 149, the centre), omega 2.18e-12, after 16621 sweeps | `<= 1e-10` | **missed** |
| K3a, K3b, K4 | not evaluated: the K0 assertion of the same test stopped it first; no Karman measure, slope or eddy viscosity of M1e6 was computed into any output | | not run |

**Diagnosis of the K0 miss** (one run on a copy of the tree in S, not a check; it printed only sweeps, the change and
the three K0 residuals, no quantity of K3 or K4): the replica on M1e6 with the stop rule off, residuals after a fixed
number of sweeps:

| sweeps | largest relative change of the sweep | momentum | k | omega |
| --- | --- | --- | --- | --- |
| 16621 | 9.97e-14 | 1.54e-11 | 1.29e-10 | 2.18e-12 |
| 20000 | 7.82e-13 | 1.67e-11 | 1.66e-12 | 3.33e-13 |
| 30000 | 1.13e-12 | 6.38e-12 | 6.31e-13 | 5.08e-13 |
| 50000 | 2.64e-13 | 6.35e-12 | 4.38e-13 | 1.47e-13 |
| 100000 | 4.21e-13 | 1.64e-11 | 2.68e-13 | 1.53e-13 |
| 200000 | 4.85e-13 | 8.39e-12 | 5.31e-13 | 3.07e-13 |

The k residual was still falling when the run stopped (1.29e-10 at 16621, 1.66e-12 at 20000) and levels near 5e-13;
the change of a sweep on this mesh never settles below 1e-13 (2.6e-13 to 1.1e-12 from 20000 sweeps on), so the
registered stop rule fired at sweep 16621 on a fluctuation, 3400 sweeps early, and would otherwise not fire at all. The
cause is the stop rule of the replica that I registered, a defective set-up of mine: a change per sweep does not bound
a residual. It is not a property of the model or of the code (the code is not in this check). The momentum residual
levels at 0.6e-11 to 1.7e-11, a margin of 6 to 16 under the K0 limit, not the 1000 estimated.

**Corrected set-up, registered now** (rule 2). The registered test stays in the file, unchanged in its limits and its
stop rule, as the ignored record `k3_published_equations_give_the_tmr_karman_measure_and_slopes_known_miss` with the
measured 1.286e-10. A new test `k3c_published_equations_give_the_tmr_karman_measure_and_slopes` is the same check with
one change: on M1e6 and M1e6/2 the replica is swept until all three K0 residuals, evaluated every 1000 sweeps, are at
most 5e-11, or 200 000 sweeps. K0 (`<= 1e-10`), K3a (0.02), K3b (4.0 and 3.0 percent) and K4 (printed; not converged
printed as such) are as registered. The stop value 5e-11 and the cap were chosen after the table above was seen; no
number of K3 or K4 has been seen. The replica on M395 (K1s, K1b, N1) keeps the registered rule.

Consequences: the row K0/K3a/K3b of the table of checks is now read on `k3c_...`; G1 counts the tests of the new file
that are not ignored (K1s, K1b, N1, K3c) and lists the ignored record as ignored. By the registered decision rule the
verdict of this part can no longer be done: it asks for "no amendment".

## Amendment 2 (2026-12-16, written and committed before the gate run; no limit changed)

Row G1 of the registration names `shards=8`, from the lead's first message of 2026-12-16. The lead's second message of
the same day, on the maintainer's later word "keep four shards for the pending runs", withdraws it: the one registered
gate run is dispatched with `-f shards=4`, as the brief says. Nothing else of G1 changes. No run had been dispatched
when either message arrived.

## Addendum 1: results (2026-12-16, written before the gate run; the gate's result is addendum 2)

Outcome in short: no defect was found. In a fully developed channel with the wall values of the page the code's SST
and BSL solutions equal an independent solution of the published equations to 1.1e-10 (limit 1e-8), and those
equations alone give the Karman measure and the slopes of the TMR CFL3D data within the limits of ADR 0070. One
registered check missed in its first run through a defective set-up of mine (the replica's stop rule, amendment 1), so
the verdict of this part is partial by the registered rule. The acceptance bands of the plate, the step and y+ are
unchanged and are put to the maintainer below.

### Checks (local runs, release profile; the tests of the new file only, as the brief allows)

Run 1 is at 33a268ea4 (amendment 1 has its table). Run 2 is at 5bf419346, after amendment 1 (`cargo test --release -p
rcfd-turb --test f043_sst_channel_replica -- --nocapture --test-threads 1`, 14.5 s, log `local-run-2.log` in S): 4
passed, 0 failed, 1 ignored. Cargo ran the whole file, so K1s, K1b and N1 ran a second time; their numbers are those of
run 1 to every printed digit.

| id | limit | measured | result |
| --- | --- | --- | --- |
| a1, a2, a4 | the acceptance's bands | not run; the recorded misses stand | not met |
| K0 on M395 (SST; BSL) | `<= 1e-10` | 4.61e-13; 1.86e-13 (the largest of the three equations) | met |
| K1s | `<= 1e-8` each | u 3.882e-11, k 1.064e-10, omega 1.882e-11, nu_t 1.067e-10 | met |
| K1b | `<= 1e-8` each | u 3.850e-11, k 1.051e-10, omega 1.844e-11, nu_t 1.053e-10 | met |
| N1 | `>= 1e-6` | 1.529e-3 | met |
| K0 on M1e6, as registered | `<= 1e-10` | 1.286e-10 (run 1) | **missed**, defective set-up, ignored record `..._known_miss` |
| K0 on M1e6, corrected (K3c) | `<= 1e-10` | momentum 1.40e-11, k 1.91e-11, omega 3.02e-13 (18000 sweeps) | met |
| K3a (K3c) | within 0.02 at each height | -0.0097, -0.0067, -0.0057, -0.0054, -0.0054 at y+ 100, 316, 1000, 3000, 10000 (KM 0.3567, 0.3881, 0.4004, 0.4043, 0.4040 against TMR 0.3664, 0.3948, 0.4060, 0.4097, 0.4094) | met |
| K3b (K3c) | 4.0 percent; 3.0 percent | 2.7624 against 2.693 (+2.58 percent); 2.4759 against 2.443 (+1.35 percent) | met |
| K4 | none | M1e6: nu_t+ 34.80, 121.86, 399.95 at y+ 100, 316, 1000; line `nu_t+ = 0.4055 (y+ - 15.26)`. M1e6/2 (converged): slope 50 to 300 2.7414, 1000 to 10000 2.4742; KM 0.3599, 0.3893, 0.4009, 0.4045, 0.4042; nu_t+ 35.01, 122.08, 399.65; line `nu_t+ = 0.4053 (y+ - 14.50)` | reported |
| U1 | exact | see addendum 2 (taken on the final head) | - |
| G1 | as registered | see addendum 2 | - |

The replica on M1e6 reproduces the code's own numbers of ADR 0070 (P3: KM differences -0.0098 to -0.0054, slopes 2.7628
and 2.4759, by the finite-volume code in the `Automatic` mode after 58532 iterations) to the fourth digit, in 18000
one-dimensional sweeps.

### The slope, explained

1. The code solves the published equations: K1s and K1b, to 1.1e-10 in u, k, omega and nu_t over all 60 cells, for both
   variants; the replica's residuals evaluated on the code's fields are at most 1.7e-11.
2. The published equations give the slope: K3. In them the eddy viscosity of the log layer is `nu_t+ = 0.405 (y+ -
   y0+)` with y0+ of 14.5 to 15.3 (K4; 13 was estimated from the TMR data beforehand), so by the identity `KM = (1 +
   nu_t+)/(y+ (1 - y/h))` the Karman measure is 0.357 at y+ 100, 0.388 at 316 and reaches 0.404 only above y+ of about
   3000. A fit of u+ over y+ 50 to 300 therefore has the slope 2.74 to 2.76 in a channel (kappa_eff 0.36), where 1/0.41
   = 2.44 holds only for y+ above about 1000. The slope 2.78 of the plate is this, plus 3 percent between plate and
   channel that the TMR data show too (ADR 0070: 2.7784 against 2.693).
3. Mesh part: halving every cell moves the slope over 50 to 300 from 2.7624 to 2.7414 (-0.8 percent) and KM at y+ 100
   from 0.3567 to 0.3599, towards the TMR values 2.693 and 0.3664; the rest of the difference (compressible CFL3D on
   its own grid against the incompressible replica) is not separated.

### Mutations (on the copy in S, each against the whole test file; logs `mut-M*.log` in S)

| id | caught by | K1 numbers with the mutation |
| --- | --- | --- |
| M1 cross-diffusion factor 2 to 1 (committed patch) | K1s and K1b fail | SST: u 1.407e-7, k 8.859e-7, omega 1.902e-6, nu_t 2.271e-6; BSL: u 8.730e-4, omega 1.681e-2 |
| M2 `sigma_k1` 0.85 to 0.5 | K1s fails (K1b passes, as expected) | u 9.574e-3, k 2.254e-1 |
| M3 wall omega factor 10 to 1 | K1s and K1b fail | u 9.5e-2 and 9.7e-2 |
| M4 kappa of the BSL gamma 0.41 to 0.40 | K1b fails (K1s passes, as expected) | u 1.639e-2 |
| M5 production limiter 10 to 1 | K1s and K1b fail | u 0.86 and 0.80 |
| control, no mutation | 4 passed, 1 ignored | - |

5 of 5 caught. M1 on SST is caught with the least room (14 to 227 times the limit): at Re_tau 395 the cross-diffusion
term acts only where F1 is below 1, near the centre.

### What was excluded, and what was not

Excluded as a cause of the slope, and as a defect of the code against the pages in a channel: the constants of both
sets, the blending of them, F1 and F2, the cross-diffusion term and its floor, the production and its limiter, the eddy
viscosity with the a1 limiter, the diffusion terms with their coefficients, the wall values of k and omega, the
gradients and the wall distance (K1, with M1 to M5 showing that the check sees each of five of them). Earlier records
excluded, on the plate: the streamwise resolution and the convection scheme of k and omega (ADR 0061), the `Automatic`
additions, the limiter, the strain form, the wall distance (ADR 0063, below 0.2 percent), the symmetry top and the
leading edge (ADR 0074 H1, H4c); and ADR 0074 H6c measured order 1.07 on the TMR grids.

Not excluded: a defect in the convection of k and omega or in the `Automatic` wall mode that a channel cannot show; the
constant 0.8 percent by which rcfd lies below the three incompressible TMR codes on the TMR grids, and which part of
the TMR grid family restores the order (ADR 0074, open (a) and (b)); the step's set-up against the TMR case.

One difference by reading stands (reading 2): the code's BSL keeps the floor 1e-10 of `CD_kw` and the production
limiter 10 of SST-2003, where [TMR-BSL] prints 1e-20 and no limiter. It is inactive in the channel (K1b is met with the
replica written the code's way); it was not changed (question Q3).

### Deviations, and what was not run

1. Amendment 1: the K0 miss on M1e6, the diagnostic run on the copy, the corrected test K3c. The stop value of K3c was
   chosen after the diagnostic's residuals were seen.
2. The gate's shards: the registration says 8 by the lead's first message, amendment 2 returns them to the brief's 4
   by the lead's second.
3. K1s, K1b and N1 ran twice locally (runs 1 and 2) and once more as the unmutated control; the numbers are the same.
4. Not run locally, as the brief asks: the unit tests of the crate, the existing test files, `baseline_hashes`,
   `docs_site`. No source file is changed; they run in the gate.
5. The backward-step value of [TMR-BFS-SST] (6.50) is cited for Q1 only; it is not a reference value of a check and no
   file under `docs/reference-data.d/` was added. A registration that uses it adds the fragment.

Local `cargo fmt -p rcfd-turb --check`: no output, exit 0. `cargo clippy -p rcfd-turb --all-targets -- -D warnings`:
finished, exit 0.

Size (agent), actual: partial; 1; 0; 3; 260000

### Decision by the registered rule

**Partial** for this part: K0 on M1e6 missed in its registered form and K3 was read on the corrected test of amendment
1, where the rule asks for no amendment. Every other registered check that has run is met and M1 to M5 are caught; U1
and G1 are in addendum 2. F-043 stays partial: a1, a2 and a4 are not met, a3 and the rest belong to the other briefs.

## Open questions for the maintainer

**Q1. The bands of the flat plate, the step and y+ (the acceptance of F-043).** No defect was found, so the misses are
of the bands, not of the code.

* **Q1a, flat plate.** White's formula lies 6.4 percent above the TMR CFL3D SST value itself (ADR 0015); rcfd is
  -7.36 percent from White, -0.67 percent from the mean of the three incompressible TMR codes at x = 0.97 (ADR 0070
  P2a) and -2.4 to -1.8 percent from Karman-Schoenherr at the momentum-integral Re_theta (ADR 0070 P2e). Options: (a)
  keep White's 5 percent band, the theory curves and the registered Karman-Schoenherr measurement: a1 then stays
  missed, since the published model does not meet them at this Reynolds number; (b) read "flat plate validation
  passes" as Cf(x = 0.97) within 2 percent of the mean of the incompressible TMR codes and within 5 percent of
  Karman-Schoenherr at the momentum-integral Re_theta, both under a new registration; (c) move the plate to its own
  item. Recommendation: (b).
* **Q1b, backward-facing step.** The band 6.16 to 6.36 is the measurement (6.26 +- 0.10, [TMR-BFS]); the published SSTm
  result is "near x/H = 6.50" ([TMR-BFS-SST]); rcfd gives 6.554 (SST) and 5.956 (BSL) on its own set-up. Options: (a)
  keep the measured band for SST and BSL: a2 then stays missed for SST as a model; (b) for SST, x_r/H within 0.10 of
  6.50 on the TMR 2DBFS grid and conditions under a new registration, the measured band reported beside it; BSL
  reported only, since no published BSL value was read; (c) leave a2 as it is and close F-043 without it. Recommendation:
  (b).
* **Q1c, y+ of about 1 stable.** All runs at y+ 2, 1 and 0.5 converge; the miss is the registered spread of Cf, 3.03 to
  3.45 percent against 3, which is the first-order sensitivity to the wall value of omega of the page (ADR 0063) on
  rcfd's own mesh family; on the TMR grids the order is 1.07 and the grid convergence index 0.82 percent (ADR 0074
  H6c). Options: (a) keep 3 percent on rcfd's meshes; (b) read the clause as: the runs at y+ 2, 1 and 0.5 converge, and
  on the TMR nested grids the observed order is at least 0.8 with a grid convergence index of at most 3 percent (the
  limits of ADR 0070 P2f, met by H6c as a heavy ignored test); (c) widen the spread to 5 percent. Recommendation: (b).

**Q2. A row of the tolerance table for a turbulence model against a published profile of the same model.** K3 takes its
limits from ADR 0070 P3 (Karman measure within 0.02 absolute; log-law slope within 3 to 4 percent); the table says such
rows are missing. Options: (a) add the row "A model against a published profile of the same model from another code,
solution verification: Karman measure within 0.02; fitted slope within 4 percent", seen in ADR 0070 and ADR 1124; (b)
leave it, K3's limits keeping ADR 0070 as their source. Recommendation: (a).

**Q3. The BSL variant against its page.** The code's BSL uses the `CD_kw` floor 1e-10 and the production limiter 10 of
SST-2003; [TMR-BSL] prints the floor 1e-20 and no limiter in the equations (it calls a limiter of 20 in the k equation
"generally recommended"). BSL is a library option only (the schema rejects `sst_variant`), so no case's bits depend on
it. Options: (a) leave the code, and say so in the doc comment of `SstVariant::Bsl` under the next registration; (b) an
opt-in exact form of the page; (c) change BSL to the page. Recommendation: (a), and measure the limiter's share of the
BSL step result (5.956) if Q1b leads to a step registration.

## For the lead: roadmap entries

Status proposed for F-043: partial.

Note:

> ADR 1124, 2026-12-16, partial: the log-law slope 2.78 is explained and no defect was found. In a Re_tau 395 channel with the wall values of the TMR page the code's SST and BSL solutions equal an independent one-dimensional solution of the published equations to 1.1e-10 (limit 1e-8; 5 of 5 mutations caught), and those equations alone give the Karman measure of the TMR CFL3D channel data within 0.0097 (limit 0.02) and the slopes within 2.58 and 1.35 percent: the model's eddy viscosity is 0.405 (y+ - 15), so 1/0.41 holds only above y+ of about 1000; ADRs 0070 and 0074 had shown the same against the TMR data. One check missed as registered through the replica's stop rule and was corrected by amendment 1. The bands of the plate, the step and y+ are with the maintainer (Q1).

Gap:

> Flat plate misses White's 5% band (-7.36% at x=0.97), the TMR theory curves and Karman-Schoenherr as registered; y+ spread 3.03 to 3.45% vs 3%; wall-resolved BFS misses 6.16 to 6.36 (SST 6.554, BSL 5.956; published SSTm value near 6.50). No model defect: the code equals the published equations to 1.1e-10 in a channel (ADR 1124); the bands wait for the maintainer (ADR 1124 Q1). NACA0012, generalised k-omega/EARSM and the low-Re toggle not done.

Follow-up items: none. A registration of the bands the maintainer chooses is a follow-up of a miss under F-043 (rule 13).

## Addendum 2: the registered run (2026-12-16, after the gate; nothing above is changed)

**U1**, on the gated head 791007f39: `git diff --stat cc9044dcd HEAD` with the four files of this work excluded printed
nothing. Met. The whole difference is 4 files, 1126 insertions: this ADR, the proposal file, the test file and its
patch.

**G1**, the one full gate: run 49816597674 of `gate.yml` on 791007f39 (`gate/f043-sst-plate-bfs-misses`,
`os=windows-latest`, `shards=4`), dispatched once, not run again. In every shard fmt and clippy succeeded and the test
step failed, as in three of the four shards of the base run 49646095945 (c7260ba40). From the `times.tsv` of the four
`gate-windows-latest-*` artifacts: 6851 ok, 5 failed, 1918 ignored (base: 6848 ok, 4 failed, 1917 ignored).

The tests of this work, each in the test log of its shard:

| test of `f043_sst_channel_replica` | shard | outcome | seconds |
| --- | --- | --- | --- |
| `k1_sst_low_re_channel_equals_the_replica` | 1 | ok | 4.81 |
| `k1_bsl_low_re_channel_equals_the_replica` | 3 | ok | 5.26 |
| `n1_replica_with_another_beta_star_differs_from_the_code` | 4 | ok | 3.05 |
| `k3c_published_equations_give_the_tmr_karman_measure_and_slopes` | 2 | ok | 4.71 |
| `k3_published_equations_give_the_tmr_karman_measure_and_slopes_known_miss` | 1 | ignored (the record of amendment 1) | 0 |

So K0, K1s, K1b, N1, K3a and K3b (on K3c) are met in the registered run. `baseline_hashes`: 3 ok, 1 ignored;
`docs_site`: 2 ok.

The failed tests, against the base's:

| failed test | in the base run |
| --- | --- |
| `feature_registry_f1112::z3c_solid_files_accepted_and_no_violation` | failed |
| `feature_registry_f1113::z3c_solid_files_accepted_and_no_violation` | failed |
| `rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` | failed |
| `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` | failed |
| `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` | **ok** (1.05 s) |

G1's first half (every test added is ok) is met. Its second half is **not met as registered**: one failed test is not
in the base's set. By the registered rule it is this work's miss until shown otherwise; the evidence that it is not
this work's: (1) U1: no file but the four of this work differs from the base, and the test is in `rcfd-project`, whose
only workspace dependency is `rcfd-core`, so no byte it builds from or reads changed; (2) the test is a negative
control on a race (ADR 0834 N3: readers hammer a file while a plain write creates it, and at least one partial read is
required); its output in shard 1 was `Counts { full: 108, partial: 0, sharing: 0, absent: 1159, other: 0 }`, that is,
on this runner the 1267 reads never met the write half-way. The run was not repeated to see it pass (one gate, as
registered); whether the evidence is enough is the lead's to judge. No other failure is outside the base's set, and no
test failed in the base passes here.

After the run was read the branch was deleted from origin (`git push origin --delete gate/f043-sst-plate-bfs-misses`).
Nothing else was pushed.

`python scripts/roadmap_proposals.py check --start 1185 docs/roadmap/proposals/1124-F-043.json`: "F-043: partial ->
partial; gap set; note + 780 characters", exit 0. `python scripts/process_report.py --check`: one failure, "generated
file is not current: docs/adr/index.md", left to the lead (rule 9).

**Decision by the registered rule: partial.** Reasons: amendment 1 (K0 on the Re_tau 1e6 mesh missed as registered and
was corrected), and G1's second half (one failed test outside the base's set, with the evidence above). All other
registered checks are met in the registered run, the defaults are unchanged (U1) and M1 to M5 are caught. The roadmap
entries of addendum 1 stand as written.
