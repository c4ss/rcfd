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
