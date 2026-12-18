# ADR 1167: F-041 registration: the SA flat plate against the power law, a mesh study and the two recorded deviations

Status: **REGISTERED 2026-12-16, written before any code of F-041 and before any run of its checks.** What was done
before this text: reading (below), two fetches of the NASA Turbulence Modeling Resource (TMR) and one data file, and the
arithmetic of "Estimates". No test, patch or mesh of this work exists yet, and nothing was built or run. Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f041-sa-flat-plate-mesh-study.md` ([the brief](briefs/f041-sa-flat-plate-mesh-study.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f041-sa-flat-plate-mesh-study`,
at the brief's commit 4e585de40 (`4e585de40eaba3e31b20f25f1bf06b3cb3b26c82`), the base B of this work. Scratch folder
`E:/projects/cfd/w49i-work/f041-sa-flat-plate-mesh-study-scratch` (S below).

Size (agent): partial; 0; 11; 1; 230000

## The item and this part of it

The acceptance of F-041 (read from `docs/roadmap.json` by a script), unchanged: "Flat plate Cf within 5 percent of
correlation". [ADR 0014](0014-sa-and-turbulence-interface.md) reads it as checks S1 (TMR CFL3D SA value 2.70565e-3 at
x = 0.97), S2 (power law `0.0576 Re_x^-0.2` at x = 0.4, 0.6, 1.0) and S3 (White `0.455/ln^2(0.06 Re_x)` at x = 0.4, 0.6,
0.97, 1.0), each within 5 percent, all three needed. S2 missed at x = 1.0 (+5.29 %, ignored
`sa_flat_plate_cf_vs_power_law_known_miss`), on 140 x 110 cells, with two disclosed deviations: the plate is turbulent from
x = 0 with no upstream symmetry segment, and the turbulence convection is first-order upwind.

The part of the brief: a mesh study and the two deviations, each removed in a registered run; no model constant tuned; new
opt-in tests only; the known-miss record and every existing test unchanged; and a plain statement whether the power law is
the weaker reference. The clauses of this part:

- **P1, upstream symmetry segment**: the ADR 0014 mesh with a symmetry run-up over [-1/3, 0] ahead of the plate (the TMR
  layout), all else as ADR 0014; S1, S2, S3 measured.
- **P2, second-order turbulence convection**: the ADR 0014 mesh and set-up with `SpalartAllmaras::convection =
  ConvScheme::LinearUpwind` (the field exists, `crates/rcfd-turb/src/sa.rs` line 421, used at lines 831 to 836; nothing in
  the model changes); S1, S2, S3 measured, and a check that the scheme acted.
- **P3, mesh study**: three exactly nested grids of the TMR family with the run-up (816, 3264, 13056 cells), first-order
  turbulence convection as the TMR codes used; convergence monotone, Richardson value, the finest grid against the TMR
  CFL3D value of the same grid; S1, S2, S3 on the finest grid and S2 on the Richardson value.
- **P4, both deviations removed with the mesh study**: P3 with linear-upwind turbulence convection.
- **P0, control**: the ADR 0014 set-up reproduced in a test the gate runs (the reference point of P1 and P2).

## What was read

- AGENTS.md, the rules (version 6) and the brief, in full, first.
- The F-041 entry of `docs/roadmap.json` (acceptance, gap, note) by a script.
- [ADR 0014](0014-sa-and-turbulence-interface.md) in full; `crates/rcfd-turb/tests/flat_plate_sa.rs` in full (the runner
  copied for P0, P1, P2: SIMPLEC, linear-upwind momentum, `alpha_u` 0.8, `relax_turb` 0.6, `nuTilde_inf = 3 nu`, Cf from the
  wall-face viscosity `2 (nu + nut_w) u_P / y_P` with U = 1, linear interpolation between wall-cell centres, converged when
  `max_du < 1e-9` and the nuTilde change `< 1e-6` after iteration 200).
- [ADR 0074](0074-wave34c-symmetry-and-sst-convergence.md), lines 70 to 110 (the TMR grid read from
  `flatplate_clust2.p2dfmt`: tensor product, x from -0.33333 to 2, plate from node 96, 96 run-up cells and 448 plate cells
  on 545 x 385) and `crates/rcfd-turb/tests/w34c_sst_plate_hypotheses.rs` in full: the mesh builder `mesh_from_axes` (the
  bottom faces with centre x < 0 form the patch `run_up`), `with_run_up` (n cells over [-1/3, 0], geometric, the cell next to
  x = 0 equal to the first plate cell), `tmr_axes` (every 2^level-th node of
  `validation-data/reference/w34c_tmr_flatplate_545x385_axes.csv`, 545 x and 385 y values, read), and its finding
  (amendment 1 of ADR 0074): a `Symmetry` run-up on wall-resolved cells needs `component_diag_correction = true`, otherwise
  it acts as a no-slip wall and the run does not converge. The SST analogues measured there: the run-up lowered Cf(x_ref)
  by 1.61 / 1.76 % (coarse / medium, H4c); linear-upwind k and omega moved the medium Cf by 0.09 % (H2).
- `crates/rcfd-turb/src/sa.rs` lines 84 to 90, 455 to 520, 826 to 840 (constructor: nuTilde fixed 0 on the named walls only;
  the wall distance from the named walls only; convection scheme field).
- [docs/reference-data.md](../reference-data.md) rows of the power law (CFD-Online, `5e5 < Re_x < 1e7`) and White (Jaffer,
  arXiv:1810.05743v12 eq. 8), and the Celik et al. row (not used: no GCI is registered here).
- [The tolerance table](../process/tolerances.md) in full.
- `.github/workflows/gate.yml` (one process per test, 3600 s per test in a sharded run; release).
- TMR pages fetched 2026-12-16: `flatplate_grids.html` ("Each coarser grid is exactly every-other-point of the next finer
  grid", 545 x 385 to 35 x 25, points on the plate 449, 225, 113, 57, 29); `flatplate.html` (plate x = 0 to 2, Re 5e6 per
  unit length, top at y = 1 of little influence); `flatplate_sa.html` (CFL3D and FUN3D, 5 grids, "both codes used
  first-order upwinding for the advective terms of the turbulence model", `nuTilde_farfield >= 3 nu`, apparent order 1.98
  (CFL3D) and 1.34 (FUN3D)).
- TMR data file `FlatPlate/SA/cf_convergence.dat` (https://tmbwg.github.io/turbmodels/FlatPlate/SA/cf_convergence.dat,
  fetched 2026-12-16, 653 bytes, sha256 `966a9f9c8036c3c6d8a1f2c4f1744b6a79f395f5986c8a2b37941803faf67695`, Last-Modified
  2026-09-02), "Convergence of Cf at x=0.970084071 with grid size": CFL3D 2.70562153e-3, 2.70673749e-3, 2.71115173e-3,
  2.72834697e-3, 2.79568508e-3 and FUN3D 2.70540473e-3, 2.70448475e-3, 2.70215403e-3, 2.69497594e-3, 2.66737774e-3 on
  208896, 52224, 13056, 3264, 816 cells. This settles ADR 0014's "unverified" grid of 2.70565e-3: the CFL3D file value at
  0.970084 equals the 545 x 385 value of this file to 6 digits. The values go into the new fragment
  `docs/reference-data.d/1167-F-041.part`.
- Gate runs read with `gh`: 49811001639 (head 0c0f3f895, an ancestor of B, all four shards success, no failed test) and the
  scheduled main runs at c7260ba40 (49802544622, 49646095945, both failure).

## A difference within the brief, and which is followed

The brief's decision names as base "the latest completed Windows gate of main at or before your brief's commit ...
(49811001639 had none)"; its task 4 names run 49646095945 at c7260ba40. 49811001639 tested 0c0f3f895, which is on B's first
parent history and later than c7260ba40, and it is green. This work takes **49811001639, failed set empty**, as the base:
the decision section is the later and more specific text, and the empty set is the stricter base. Taken on the maintainer's
standing instruction of 2026-11-11 (take the recommendation).

## Estimates (arithmetic done beforehand)

Correlations (script): power law at x = 0.4, 0.6, 0.97, 1.0 is 3.163854e-3, 2.917415e-3, 2.650172e-3, 2.634077e-3;
White is 3.326539e-3, 3.107345e-3, 2.874588e-3, 2.860720e-3; **White lies above the power law by 5.14, 6.51, 8.47 and
8.60 %**. Both S2 and S3 hold only where Cf is in `[0.95 White, 1.05 power]`: at x = 0.97 that window is [2.7309e-3,
2.7827e-3], at x = 0.4 [3.1602e-3, 3.3220e-3].

The model's own reference: CFL3D SA on 545 x 385 (2.70562e-3 at x = 0.970084) is **+2.09 % against the power law and
-5.88 % against White**; FUN3D the same to 0.01 %. On the TMR grids of P3, CFL3D gives +5.49 / +2.95 / +2.30 % against the
power law and -2.74 / -5.09 / -5.68 % against White (816, 3264, 13056 cells). So the grid-converged SA solution of the TMR
codes passes S2 and misses S3; a rcfd solution that converges to it is expected to do the same. This is the statement the
brief asks for, put plainly in "Open questions".

ADR 0014 on 140 x 110: Cf(0.97) 2.786e-3 (+2.97 % against the TMR value), S2 +0.8 / +2.7 / +5.29 %, S3 -4.1 / -3.6 /
-3.1 / -3.0 %; Cf(1.0) 2.7734e-3 is -3.05 % against White.

Per configuration (estimate, from the SST analogues of ADR 0074 and the CFL3D same-grid values):

- P0: Cf(0.97) = 2.786e-3 to the printed digits (defaults are bit-identical by rule 3 since ADR 0014); S2 at x = 1.0
  +5.29 %.
- P1 (run-up, x-shift of the virtual origin): Cf lower by about 1.8 % at 0.97 and by more near the leading edge (2.5 % at
  x = 0.4): S1 +1.2 %; S2 -1.7 / +0.9 / +3.4 %; S3 -6.5 / -5.4 / -4.9 / -4.8 %: **S3 expected to miss at x = 0.4 and 0.6**.
- P2 (linear-upwind nuTilde): Cf change about 0.1 % (SST: 0.09 %): S2 at x = 1.0 about +5.2 %, **expected to miss**; the
  change of Cf(0.97) about 3e-6.
- P3, finest grid (13056 cells): Cf(0.970084) about 2.72e-3, within 0.5 % of CFL3D's 2.71115e-3; S1 +0.5 %; S2 about +2.5 %
  at x = 1.0; S3 about -5.4 % at 0.97 and 1.0, **expected to miss**; monotone convergence as in both TMR codes; Richardson
  value within 1 % of the finest, S2 on it about +2 %.
- P4: as P3 within 0.3 %.

Run time (not a check): ADR 0014's run converged in 2204 iterations on 15400 cells; ADR 1023 measured 23 s for 453
iterations on 38400 laminar cells (about 1.3 microseconds per cell and iteration; SA and SIMPLEC about twice that). P0 to P2:
about 60 to 120 s each; P3 and P4 run their three grids in parallel threads, about 60 to 150 s.

## Design

One new test file, `crates/rcfd-turb/tests/flat_plate_sa_f041_mesh_study.rs` (header names ADR 1167 and F-041, rule 12),
nine tests, none ignored, each one process in the gate, each building its own runs. No library file changes. The runner is
`flat_plate_sa.rs`'s `run` with three opt-in changes, all in the test: the mesh (from node coordinates as in
`w34c_sst_plate_hypotheses.rs`, or `box_2d_graded` for P0 exactly as ADR 0014), the run-up (`run_up` patch: velocity
`Symmetry`, nuTilde `ZeroGradient`, `flow.component_diag_correction = true`, walls for SA only `ymin`), and the
turbulence convection scheme. Fixed parameters (no environment variables): `alpha_u` 0.8, `relax_turb` 0.6, SA defaults
otherwise (wall mode `auto`), `nuTilde` 3 nu at the inlet and as start value, convergence `max_du < 1e-9` and nuTilde
change `< 1e-6` after iteration 200, at most 8000 iterations (P0, P2, as ADR 0014) or 14000 (P1, P3, P4: run-up, as the
run-up runs of ADR 0074). Cf at a station by linear interpolation between wall-cell centres (ADR 0014's `at`).

- P0 mesh: `box_2d_graded(140, 110, 2, 1, [Expansion(8), WallLayers{first from y+ 0.5 at x = 2, growth 1.1, 70 layers}])`.
- P1 mesh: the node coordinates of the P0 mesh (`axis_coords` of the same gradings) with `with_run_up(xs, 28)` (nx/5 as
  ADR 0074 H4), built by `mesh_from_axes`.
- P2: the P0 mesh and runner, `model.convection = ConvScheme::LinearUpwind`.
- P3: `tmr_axes(level)` for levels 4, 3, 2 (35 x 25, 69 x 49, 137 x 97 nodes; 816, 3264, 13056 cells; 6 / 12 / 24 run-up
  cells ahead of x = 0 on levels 4 / 3 / 2), run-up as P1, upwind nuTilde.
- P4: P3 with `model.convection = ConvScheme::LinearUpwind`.

Mesh study, from first principles (Taylor expansion of the discretisation error `f_h = f + C h^p + ...` on exactly nested
grids with ratio r = 2, coarse 3, medium 2, fine 1): `e21 = f2 - f1`, `e32 = f3 - f2`; convergence is monotone when
`e32 e21 > 0` and `|e21| < |e32|`; then `p = ln(e32/e21)/ln 2` and the Richardson value `f_R = f1 - e21/(2^p - 1)`.
Without monotone convergence no Richardson value is formed and its row is a miss.

## The registered runs

The gate run on GitHub, once, on the final head H: `git push origin HEAD:refs/heads/gate/f041-sa-flat-plate-mesh-study`,
`gh workflow run gate.yml --ref gate/f041-sa-flat-plate-mesh-study -f os=windows-latest -f shards=4`, read (jobs, `gate-*`
artifacts, logs), then `git push origin --delete gate/f041-sa-flat-plate-mesh-study`. Before it, locally (release,
`CARGO_BUILD_JOBS=2`, own `CARGO_TARGET_DIR`, one at a time): `cargo check`, fmt and clippy of `rcfd-turb`, the nine new
tests and the two mutations. A test that misses in the gate run becomes, in a commit after the run is read, an ignored
`*_known_miss` test with its limits intact and the measured numbers in its doc comment (rule 2); nothing else changes.

## Checks (rule 14)

Each row prints its number and `pass` or `MISS`; each test asserts once at its end that all its rows passed. "conv" is the
convergence criterion above; a run that does not converge decides nothing and makes every row of its test a miss.

| Row | Test | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S2-P1 (clause P1) | `f041_p1_run_up_s2_power_law` | conv; `|Cf/power - 1|` at x = 0.4, 0.6, 1.0 | `< 0.05` each | F-041 acceptance, ADR 0014 S2 | 1.7 / 0.9 / 3.4 % | 1.5 (worst) | validation |
| S13-P1 | `f041_p1_run_up_s1_s3` | conv; `|Cf(0.97)/2.70565e-3 - 1|`; `|Cf/White - 1|` at 0.4, 0.6, 0.97, 1.0 | `< 0.05` each | ADR 0014 S1, S3 | S1 1.2 %; S3 6.5 / 5.4 / 4.9 / 4.8 % | S3 0.77 (expected miss) | validation |
| S2-P2 (clause P2) | `f041_p2_linear_upwind_s2_power_law` | conv; S2 as above | `< 0.05` each | F-041 acceptance, ADR 0014 S2 | 0.8 / 2.7 / 5.2 % | 0.96 (expected miss) | validation |
| S13-P2 | `f041_p2_linear_upwind_s1_s3` | conv; the scheme acts: `|Cf(0.97) - 2.786e-3| > 5e-7`; S1; S3 | `> 5e-7`; `< 0.05` each | tolerance table, "Agreement with a published value" (the printed digits of ADR 0014); ADR 0014 S1, S3 | 3e-6; S1 2.9 %; S3 4.2 / 3.7 / 3.2 / 3.1 % | 6; 1.2 | solution verification; validation |
| S2-P3 (clause P3) | `f041_p3_tmr_grids_s2_power_law` | conv on all three grids; monotone at x = 0.970084 and 1.0; S2 on the finest grid; S2 at x = 1.0 on the Richardson value | as defined; `< 0.05` | first principles (Design); F-041 acceptance, ADR 0014 S2 | monotone; 2.5 % (finest, x = 1.0); 2 % (Richardson) | 2.0; 2.5 | solution verification; validation |
| S13-P3 | `f041_p3_tmr_grids_s1_s3` | conv; finest Cf(0.970084) against CFL3D on the same grid 2.71115173e-3; S1; S3 on the finest grid | `<= 0.01`; `< 0.05` each | ADR 0074 H6 rule (1 % against the TMR codes on the same grid); ADR 0014 S1, S3 | 0.5 %; S1 0.5 %; S3 5.4 % | 2; 0.93 (expected miss) | solution verification; validation |
| S2-P4 (clause P4) | `f041_p4_tmr_grids_linear_upwind_s2_power_law` | as S2-P3 with linear-upwind nuTilde | as S2-P3 | as S2-P3 | as P3 within 0.3 % | 2.0; 2.5 | solution verification; validation |
| S13-P4 | `f041_p4_tmr_grids_linear_upwind_s1_s3` | as S13-P3 with linear-upwind nuTilde | as S13-P3 | as S13-P3 | as P3 | 0.93 (expected miss) | solution verification; validation |
| R0 (control P0) | `f041_p0_adr0014_set_up_reproduced` | conv within 8000; `|Cf(0.97) - 2.786e-3| <= 5e-7` | as stated | tolerance table, "Agreement with a published value" (the same discrete problem: the published digits) | 0 | n/a (exact expected) | unchanged default output |
| NC1 (negative control) | `f041_p0_adr0014_set_up_reproduced` | the S2 check, applied to P0 at x = 1.0, reports a miss: `|Cf/power - 1| >= 0.05` | `>= 0.05` | ADR 0014 measured +5.29 % | 5.29 % | 1.06 | code verification |
| D | (git) | `git diff --stat B H -- crates/*/src crates/rcfd-api/tests/baseline_hashes.rs` and every golden and hash table | empty | rule 3; tolerance table, "Bit-identity of default output" | empty | exact | unchanged default output |
| G | the gate run | every test of this file in the test log as `ok`; the failed set holds no test outside the base's (empty) | as stated | the brief | three or more tests of this file expected to fail (S13-P1, S2-P2, S13-P3, S13-P4) | n/a | unchanged default output |

Reported, not asserted: Cf, first-cell y+ and the deviations from both correlations and the TMR value at x = 0.4, 0.6,
0.97, 1.0, 1.4, 1.99 for every run; iterations and seconds; for P3 and P4 the observed order at both stations and the
three grids against CFL3D and FUN3D of the same grid.

## Negative controls and mutations (rule 16)

Run on a `git archive` copy of the head in S with its own target folder, each against the one test named, then the copy
deleted.

| Name | Change | Must fail | Why |
| --- | --- | --- | --- |
| MA (committed as `crates/rcfd-turb/tests/flat_plate_sa_f041_mesh_study.mutation.patch`) | `cw1` times 1.05 in `crates/rcfd-turb/src/sa.rs` line 87 (`SaCoefficients::cw1`) | `f041_p0_adr0014_set_up_reproduced` (R0) | the destruction term scales with `cw1`; a 5 % stronger destruction lowers nuTilde in the outer layer and moves Cf(0.97) by far more than 5e-7 |
| MB | the nuTilde convection call forced to `ConvScheme::Upwind` (`sa.rs` line 836, the argument `self.convection`) | `f041_p2_linear_upwind_s1_s3` (the row "the scheme acts") | with the scheme ignored, P2 is P0 and Cf(0.97) is 2.786e-3 to the digit |
| NC1 | (no change) | its row, above | the check that decides S2 sees ADR 0014's own miss |

The committed patch's first line: `# expect-fail: cargo test -p rcfd-turb --release --test flat_plate_sa_f041_mesh_study
f041_p0_adr0014_set_up_reproduced`.

## Decision rule

Done for the registered part if every row of the table holds in the registered run with no amendment, the defaults are
bit-identical (row D) and each mutation is caught; partial otherwise. The estimates above expect **partial** (S3 misses
in P1, P3, P4 and S2 misses in P2). F-041 itself is done only when its whole acceptance is met; the proposal file says what
it still lacks.

## Not covered

- A grid finer than 13056 / 15400 cells: the TMR level 1 grid (52224 cells) would take far more than two minutes, so its
  test would be ignored, and the brief registers no check that needs an ignored test. The Richardson value of P3 / P4 is
  the estimate of the grid-converged Cf.
- The compressibility of the TMR runs (M = 0.2) against rcfd's incompressible solver; other validation cases of the gap
  (backward-facing step, aerofoil); the wall-function mesh (ADR 0014 S5) on the new set-ups.
- No model constant, limiter, wall treatment or default is changed; no golden, hash table or existing test is edited.

## Open questions for the maintainer

1. **The acceptance reading of ADR 0014 cannot be met by the model's own grid-converged solution.** The TMR codes' SA on
   545 x 385 is +2.09 % against the power law and -5.88 % against White at x = 0.97; the two correlations are 8.5 % apart
   at Re_x = 5e6. Against the model's reference solution the weaker of the two correlations is White, not the power law;
   the earlier S3 pass on 140 x 110 came with a Cf 3 % above that reference. Options: (a) keep "S1, S2 and S3 all within
   5 %" (F-041 stays partial whatever the mesh); (b) read the acceptance as S1 and S2 (the TMR value and the power law),
   with White reported; (c) as (b) with S1 against the TMR value of the same grid. Recommendation (b). Not taken: it
   changes the acceptance (rule 6).

## Amendment 1 (2026-12-16): the table of checks as `scripts/process_report.py` reads it

Written before the registered run (the gate run), after the local pre-runs of the nine tests and the two mutations
(their numbers go in Addendum 1 beside the gate's). **No limit, row, test or estimate changes.**

`python scripts/process_report.py --check` reads the table of checks above wrongly, in two ways. The absolute-value bars
`|...|` inside the cells of rows S2-P1, S13-P1, S13-P2, R0 and NC1 are read as cell separators, so the "kind" column of
those rows holds another cell. Rows S2-P3, S13-P3, S2-P4 and S13-P4 give two kinds in one cell. The registration cannot be
edited, and the script reads the first table that has a column "kind", so an amendment table cannot replace it. The kinds
as meant follow, with each row split by kind where it had two. The limits are those above, with `abs(...)` for `|...|`.

| Row | Kind as meant |
| --- | --- |
| S2-P1 (clause P1) | validation |
| S13-P1 | validation |
| S2-P2 (clause P2) | validation |
| S13-P2, row "the scheme acts" (`abs(Cf(0.97) - 2.786e-3) > 5e-7`) | solution verification |
| S13-P2, rows S1 and S3 | validation |
| S2-P3 (clause P3), rows conv and monotone | solution verification |
| S2-P3 (clause P3), S2 rows (finest grid and Richardson value) | validation |
| S13-P3, row "same grid" | solution verification |
| S13-P3, rows S1 and S3 | validation |
| S2-P4 (clause P4), as S2-P3 | solution verification; validation |
| S13-P4, as S13-P3 | solution verification; validation |
| R0 (control P0) | unchanged default output |
| NC1 (negative control) | code verification |

For the lead: the rows that `process_report.py --check` names as "kind ... is not one of the four" in this file are
`S2-P1 (clause P1)`, `S13-P1`, `S13-P2`, `S2-P3 (clause P3)`, `S13-P3`, `S2-P4 (clause P4)`, `S13-P4`, `R0 (control P0)` and
`NC1 (negative control)`. The fix is an entry in `docs/process/exceptions/registration-kind.txt` that cites this amendment,
as was done for ADR 0767 row T3. That file is the lead's.

## Addendum 1: results (2026-12-16)

The registered run: gate run 49899680203 (workflow_dispatch on `gate/f041-sa-flat-plate-mesh-study`, windows-latest,
four shards) at head H = b32beffec (`b32beffece4e357716f7aae5334b62198d43303f`). It concluded failure: 6930 passed,
6 failed, 1934 ignored. **The six failed tests are all in this work's file.** Each was failed again on the re-run, and
the run's attribution files name ADR 1167 for each. No other test failed, so the failed set holds no test outside this
file. The base, 49811001639, has an empty failed set. The two tests known to be flaky on main
(`runner_w47b::s1_concurrency_never_exceeds_max_runs`, `w49j_warnings::ls_cli_sv301_comes_from_the_settled_step`)
passed. The gate branch was deleted from origin after the run was read. The local pre-runs before the gate (release,
one at a time) printed the same numbers to every digit shown.

| Test (gate time) | Outcome |
| --- | --- |
| `f041_p0_adr0014_set_up_reproduced` (78.6 s) | ok |
| `f041_p1_run_up_s2_power_law` (171.8 s) | ok |
| `f041_p1_run_up_s1_s3` (181.8 s) | FAILED |
| `f041_p2_linear_upwind_s2_power_law` (80.9 s) | FAILED |
| `f041_p2_linear_upwind_s1_s3` (82.9 s) | ok |
| `f041_p3_tmr_grids_s2_power_law` (110.4 s) | FAILED |
| `f041_p3_tmr_grids_s1_s3` (128.6 s) | FAILED |
| `f041_p4_tmr_grids_linear_upwind_s2_power_law` (69.1 s) | FAILED |
| `f041_p4_tmr_grids_linear_upwind_s1_s3` (73.1 s) | FAILED |

Rows, as measured in the gate run:

| Row | Measured | Met |
| --- | --- | --- |
| R0 | converged in 2204 iterations; Cf(0.97) 2.7861332e-3 against 2.786e-3 (ADR 0014 reproduced) | yes |
| NC1 | S2 at x = 1.0 on P0: +5.294 %, reported as a miss | yes |
| S2-P1 | converged (2024 iterations); -1.427 / +0.677 / +3.605 % at x = 0.4 / 0.6 / 1.0 | yes |
| S13-P1 | S1 +1.300 %; S3 -6.247 / -5.477 / -4.653 / -4.603 % | S1 yes; **S3 no** (x = 0.4, 0.6) |
| S2-P2 | converged (2188 iterations); +0.916 / +2.773 / **+5.356 %** | **no** (x = 1.0) |
| S13-P2 | scheme acts: Cf(0.97) 2.7877959e-3, change 1.8e-6; S1 +3.036 %; S3 -4.019 / -3.509 / -3.019 / -2.991 % | yes |
| S2-P3 | 816 cells **not converged** (limit cycle, 14000 iterations, du 6.84e-4, nuTilde change 3.06e-2); 3264 and 13056 converged (1206, 2669 iterations); Cf(0.970084) 2.735235 / 2.732871 / 2.734063e-3, **not monotone**, so no Richardson value; finest S2 -1.763 / +0.373 / +3.353 % | **no** (conv, monotone, Richardson); finest S2 yes |
| S13-P3 | same grid +0.845 % against CFL3D (2.711152e-3); S1 +1.051 %; S3 -6.567 / -5.762 / -4.887 / -4.835 % | conv **no**; same grid yes; S1 yes; **S3 no** (0.4, 0.6) |
| S2-P4 | 816 cells **not converged** (du 6.83e-4); 3264, 13056 converged (1013, 2631 iterations); monotone, order 1.109 at x = 0.970084 and 1.079 at x = 1.0; Richardson value at x = 1.0 2.71754e-3, +3.168 % against the power law; finest S2 -1.716 / +0.397 / +3.332 % | conv **no**; the rest yes |
| S13-P4 | same grid +0.828 %; S1 +1.034 %; S3 -6.523 / -5.740 / -4.904 / -4.854 % | conv **no**; same grid yes; S1 yes; **S3 no** (0.4, 0.6) |
| D | `git diff --stat 4e585de40 b32beffec` on `crates/*/src`, `baseline_hashes.rs`, the roadmap and the ledger: empty. No golden or hash table touched | yes |
| G | the six tests above failed; no failure outside this file | **no** |

Mutations, run on a `git archive` copy of 6d5531878 in S, each against its one test (copy deleted after):

- MA (`cw1` times 1.05, the committed patch): `f041_p0_adr0014_set_up_reproduced` failed. Cf(0.97) was 2.7585458e-3, so
  R0 missed. Caught.
- MB (nuTilde convection forced to upwind): `f041_p2_linear_upwind_s1_s3` failed. Cf(0.97) was 2.7861332e-3, so "the
  scheme acts" missed. Caught.

Reading of the results:

- (a) The upstream symmetry segment removes the power-law miss. Cf(1.0) falls by 1.6 %, from +5.29 % to +3.61 %.
  Linear-upwind nuTilde moves Cf by 0.06 % and removes nothing. The TMR codes use first-order upwind for this term too,
  so it was never a deviation from the reference.
- (b) With the segment, every converged run lies 0.8 % above CFL3D on the same grid. S1 and S2 then hold everywhere. S3
  misses at x = 0.4 and 0.6, as the registration estimated: the model's grid-converged solution is 5.9 % below White.
- (c) The coarsest TMR grid (35 x 25 nodes) does not converge with the first-order or the linear-upwind nuTilde. It
  ends in a limit cycle. Its cause is not diagnosed here.
- (d) The first-order P3 sequence is flat within 0.09 %, so it is not monotone. The linear-upwind P4 sequence converges
  at order 1.1, with a Richardson value 0.6 % below its finest grid.

Deviations from the plan:

- Local run times were 85 to 762 s, above rule 7's two minutes, because the shared machine was loaded. Gate times were
  69 to 182 s.
- Amendment 1 recorded the kinds of the table of checks; no limit was changed.

Rule 2 was applied in commit 12b081f31, after the run was read: the six failed tests are now ignored `*_known_miss`
records, with their limits intact and their measured numbers in their doc comments.

Not run: the TMR grid of 52224 cells; the wall-function mesh on the new set-ups.

Size (agent), actual: partial; 0; 13; 1; 260000. That is 9 test runs, 2 mutation runs and 2 builds on the shared
machine, plus one gate.

**Decision by the registered rule: partial.** Rows S13-P1, S2-P2, S13-P3, S13-P4, the convergence rows of the coarsest
TMR grid, the monotone and Richardson rows of P3, and row G missed.

## Answers of the maintainer (2026-12-16)

The lead relayed this answer to this work on 2026-12-16 and recorded it here at the lead's request.

- Question 1 asked whether the acceptance reading of ADR 0014 should change. The lead recommended restating F-041's
  acceptance as "within 5 % of the power law and of the TMR reference, White's correlation reported only" (option (b)).
- The maintainer answered: "yes to all your recommendations on the open questions".

**Verdict under the new wording.** The acceptance clauses are S1 (TMR reference) and S2 (power law), each within 5 %.
S3 (White) is reported only.

- Every converged run with the upstream symmetry segment meets both clauses in the registered run:
  - P1: S1 +1.300 %; S2 -1.427 / +0.677 / +3.605 %.
  - P3 finest grid: S1 +1.051 %; S2 up to +3.353 %.
  - P4 finest grid: S1 +1.034 %; S2 up to +3.332 %.
  - P4 Richardson value: +3.168 % against the power law at x = 1.0.
- The registered part still misses rows that do not depend on White:
  - S2-P2 at x = 1.0 (+5.356 %). P2 keeps the plate without the segment, so it shows that nuTilde convection alone
    does not remove the miss.
  - The convergence of the coarsest TMR grid in P3 and P4.
  - The monotone and Richardson rows of P3.
  - Row G.
- **By the registered rule the part stays partial.** The acceptance values of F-041 under the new wording are met on
  converged runs. What is missing is a mesh study whose three grids all converge.

**Verdict under the old wording (S1, S2 and S3 all needed): partial.** S3 misses at x = 0.4 and 0.6 on every run with
the segment, and on the TMR grids. The model's grid-converged solution (CFL3D and FUN3D on 545 x 385) is itself 5.88 %
below White at x = 0.97, so F-041 could not have been done under that wording on any mesh.

## For the lead: roadmap entries

The same entries are in `docs/roadmap/proposals/1167-F-041.json`. The restated acceptance text is the lead's to apply.

> Status: partial.

> Note: ADR 1167, 2026-12-16, partial: in gate run 49899680203 the upstream symmetry segment removes the power-law miss (Cf(1.0) +3.61 % against 0.0576 Re_x^-0.2, S1 +1.30 %), linear-upwind nuTilde moves Cf by 0.06 % only, and on the nested TMR grids the finest converged grid is +0.85 % against CFL3D on the same grid with S1 +1.05 % and S2 up to +3.35 % (P4 Richardson +3.17 %), while White misses at x 0.4 and 0.6 and the 816-cell grid does not converge; under the maintainer's restated acceptance of that day (power law and TMR reference, White reported) the values hold, the mesh-study rows do not.

> Gap: Missing after ADR 1167: a mesh study whose three nested grids all converge (the 816-cell TMR grid ends in a limit cycle; the first-order sequence is flat, not monotone) with its Richardson value within 5 % of the power law and the TMR reference in a gate run; the acceptance text restated as the maintainer answered on 2026-12-16; other validation cases (BFS, aerofoil).

> Follow-up: SA flat plate: a mesh study that converges on every grid; deps F-041; acceptance: Every limit not stated here is registered in the ADR before the run. The SA flat plate with the TMR upstream symmetry segment on three nested grids converges on every grid (largest velocity change below 1e-9 and nuTilde change below 1e-6), converges monotonically at x = 0.97 and 1.0, and its Richardson value at x = 1.0 is within 5 % of 0.0576 Re_x^-0.2 and of the TMR CFL3D value 2.70565e-3 at x = 0.97, in a gate run; the limit cycle of the 816-cell TMR grid of ADR 1167 is diagnosed.

## Amendment 2 (lead, 2026-12-17): one kind a row, in the form the process report reads

It changes no check, limit, case or rule. Amendment 1's table "Row | Kind as meant" gives the kind of each part of
the rows that hold two; the process report reads one kind a row from a table "| Id | Kind |" (ADR 1145), so each such
row is given here the kind of its comparison with the reference, and the bracket names the part that is solution
verification, as Amendment 1 has it.

| Id | Kind |
| --- | --- |
| S13-P2 | validation (rows S1 and S3; the row "the scheme acts" is solution verification) |
| S2-P3 (clause P3) | validation (the S2 rows; the rows conv and monotone are solution verification) |
| S13-P3 | validation (rows S1 and S3; the row "same grid" is solution verification) |
| S2-P4 (clause P4) | validation (as S2-P3; the rows conv and monotone are solution verification) |
| S13-P4 | validation (as S13-P3; the row "same grid" is solution verification) |
