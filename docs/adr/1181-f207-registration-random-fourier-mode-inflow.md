# ADR 1181: F-207 registration: synthetic inflow from random Fourier modes with Reynolds-stress and spectrum targets (part P1)

Status: **REGISTERED 2026-12-16, written before any code of F-207's part P1 and before any run of its checks.** What was
done before this text: reading (below) and the arithmetic of the estimates in a scratch script (`S/estimate.py`, log
`S/estimate.log`), which evaluates closed forms and the expected values of the estimators only; it does not run the
generator and draws no random number. No code is written in the worktree. Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the F-207 controller. It answers the brief
`docs/adr/briefs/f207-synthetic-inflow.md` ([the brief](briefs/f207-synthetic-inflow.md)), part P1 of the scoping record
[ADR 1180](1180-f207-les-catalogue-scoping-record.md), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f207-synthetic-inflow`, at the brief's commit cfc9647a0
(`cfc9647a0bd359ef4c91e6459dbb186d4d274a51`, named B below). Scratch folder `E:/projects/cfd/w49i-work/f207-synthetic-inflow-scratch` (named S below).

Size (agent): done; 0; 0; 0; 70000

## The clause

F-207's acceptance (read from `docs/roadmap.json` by a script) has three clauses; this part answers the first only:
"Synthetic inflow reproduces prescribed Reynolds-stress and spectrum targets in a statistical test". The channel-LES and
decaying-turbulence clauses are parts P2 and P3 (ADR 1180) and are not covered here.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1180 and the brief, each in full, before any other work; the F-207 entry of
`docs/roadmap.json` (by a script); `crates/rcfd-turb/src/lib.rs`, `crates/rcfd-turb/Cargo.toml`,
`crates/rcfd-core/src/rng.rs` (lines 1 to 80), `docs/process/tolerances.md`, the head of
`crates/rcfd-turb/tests/sgs_taylor_green.rs`, the dispatch inputs of `.github/workflows/gate.yml`, ADR 1149 (the form of a
recent registration), lines 493 to 592 of `scripts/process_report.py` (what it reads of a registration). Bytes: about
60 000.

Published sources, fetched on 2026-12-16 into `S/src/` and read there:

- **[D]** L. Davidson, "Using isotropic synthetic fluctuations as inlet boundary conditions for unsteady simulations",
  Advances and Applications in Fluid Mechanics 1(1) (2007) 1-35, from the author's page
  `https://www.cfd-sweden.se/lada/projects/inlet-boundary-conditions/` (file
  `Using-Isotropic-Synthetic-Fluctuations-as-Inlet-Boundary-Conditions-for-Unsteady-Simulations.pdf`, 331 545 bytes, the
  journal's 10-page extract). Read: section 3, pp. 5 to 9: Eq. (3) the field of N random Fourier modes; Table 1 (p. 7) the
  distributions of the angles and phase; steps 2 to 7 (p. 7): `kappa_max = 2 pi/(2 Delta)`, `kappa_1 = kappa_e/p`,
  `kappa_e = alpha 9 pi/(55 L_t)`, `alpha = 1.453`, `p = 2`, N modes of equal size `Delta kappa`; step 7 (p. 8)
  `u^n = (E(|kappa^n|) Delta kappa)^(1/2)`; Eq. (4) (p. 8) the modified von Karman spectrum; Eq. (5) (pp. 8 to 9) the
  asymmetric time filter with `a = exp(-Delta t/T)`, `b = (1 - a^2)^(1/2)`, which keeps the variance.
- **[J]** L. Davidson, MTF270 lecture notes, appendix J "Computation of wavenumber vector and angles", pp. 192 to 193 (file
  `appendix_synt_inlet_bc.pdf` of the same page, 32 483 bytes): Eq. (J.1) the wavenumber direction, Table J.1 the
  distributions, Eq. (J.2) continuity, Eq. (J.3) the unit vector `sigma^n` orthogonal to `kappa^n`.
- **[MKM]** Moser, Kim and Mansour, `chan180.reystress`, from
  `https://torroja.dmt.upm.es/turbdata/agard/chapter5/PCH10/chan180/profiles/chan180.reystress` (7 861 bytes; the
  directory the repository already cites for `chan180.means`, `docs/reference-data.d/0000-base.part` line 1270). Read:
  the header (Re_tau 178.12, normalisation u_tau, h) and line 49 of the file, the point y+ = 30.019 (y = 0.16853):
  `R_uu 4.9093, R_vv 0.53880, R_ww 1.1719, R_uv -0.72308, R_uw 1.0625e-2, R_vw 1.1431e-3`. The header says the `uw` and
  `vw` stresses are zero by the flow's symmetry and printed as an indication of the statistics' quality.

The transformation by a Cholesky factor is the one of Lund, Wu and Squires (J. Comput. Phys. 140 (1998) 233), which was
not read here; it is derived below from first principles and nothing else of that paper is used.

## Design

**D1. Module.** A new module `rcfd_turb::synthetic_inflow` (file `crates/rcfd-turb/src/synthetic_inflow.rs`) and the line
`pub mod synthetic_inflow;` in `crates/rcfd-turb/src/lib.rs`. Nothing else in the workspace changes; no existing code
path calls it. It uses `rcfd_core::rng::Rng` only (an existing dependency edge).

```text
pub struct InflowSpec { reynolds_stress: [[f64; 3]; 3], length_scale: f64, spacing: f64, modes: usize,
                        time_scale: f64, dt: f64, seed: u64 }
pub struct SyntheticInflow;   // SyntheticInflow::new(faces: &[[f64; 3]], spec: &InflowSpec) -> Result<Self, String>
                              // SyntheticInflow::step(&mut self) -> &[[f64; 3]]   (the fluctuation at each face)
```

**D2. One isotropic realization ([D] Eq. 3, steps 1 to 8; [J]).** For each step, N new modes: angles `phi, alpha, psi`
uniform in [0, 2 pi), `theta = arccos(1 - 2 xi)` with `xi` uniform in [0, 1) (which has the density `sin(theta)/2` of
Table 1); `kappa_hat` by (J.1), `sigma` by (J.3); fixed magnitudes `kappa_n = kappa_1 + (n - 1/2) Delta kappa`,
`Delta kappa = (kappa_max - kappa_1)/N`, `kappa_max = pi/Delta` (`Delta` = `spacing`), `kappa_1 = kappa_e/2`,
`kappa_e = 1.453 * 9 pi/(55 L_t)` (`L_t` = `length_scale`); `u'(x) = sum_n 2 u_n cos(kappa_n kappa_hat_n . x + psi_n)
sigma_n` at each face centre x. The spectrum is [D] Eq. (4) with `kappa_eta` infinite (the dissipative factor 1; the
fluctuations are cut at `kappa_max` instead): `E(kappa) proportional to (kappa/kappa_e)^4 / (1 + (kappa/kappa_e)^2)^(17/6)`.

**D3. Scaling to unit covariance (first principles).** With independent phases, `E[cos^2] = 1/2` and the cross terms of
two modes have mean zero; `sigma` is a unit vector uniform on the circle orthogonal to `kappa_hat`, and `kappa_hat` is
uniform on the sphere, so `sigma` is uniform on the sphere and `E[sigma_i sigma_j] = delta_ij/3`. Hence
`E[u'_i u'_j] = sum_n 4 u_n^2 (1/2) delta_ij/3 = (2/3) delta_ij sum_n u_n^2`. With `u_n^2 = (3/2) E(kappa_n) Delta kappa /
sum_m E(kappa_m) Delta kappa` (the amplitude of [D] step 7, normalised), `E[u' u'^T] = I` exactly, for any N.

**D4. Time correlation ([D] Eq. 5).** `W^0 = u'^0`, `W^m = a W^(m-1) + b u'^m`, `a = exp(-dt/T)`, `b = (1 - a^2)^(1/2)`.
Since the `u'^m` are independent with covariance I, `E[W^m W^m^T] = I` at every m (stationary from the first step), and
`Cov(W^m, W^(m+tau)) = a^tau Cov(W^m, W^m)`: the innovation after step m is independent of `W^m`.

**D5. Reynolds-stress target (first principles).** `R` symmetric positive definite; `A` its lower Cholesky factor,
`A A^T = R` (computed in closed form for 3 x 3; `new` returns `Err` when a pivot is not positive). The output
`U^m = A W^m` has `E[U U^T] = A I A^T = R`. Without this step (`A` replaced by `diag(R_ii^(1/2))`) the off-diagonal
stresses are zero.

**D6. The expected one-dimensional spectrum (first principles).** For a line of direction `e` in the plane and the
component `U.e` (longitudinal), one mode of magnitude `kappa` contributes `2 u_n^2 (sigma.e)^2` at the line wavenumber
`k = kappa |mu|`, `mu = kappa_hat.e` uniform in [-1, 1]; given `mu`, `E[(sigma.e)^2] = (1 - mu^2)/2`. The two-point
correlation along the line of the isotropic field with covariance `u_rms^2 I` is therefore
`R_L(r) = u_rms^2 sum_n u_n^2 g(kappa_n r)`, `g(s) = int_0^1 (1 - mu^2) cos(s mu) dmu = 2 (sin s - s cos s)/s^3`,
`g(0) = 2/3`; its continuum form, the target, is `R_L(r) = (3/2) u_rms^2 int E(k) g(k r) dk / int E(k) dk` over
`[kappa_1, kappa_max]`. The spectrum is measured by the periodogram of a windowed line, whose expected value follows from
`R_L` exactly (D7); so the target is the prescribed spectrum seen through the same estimator, without a leakage bias.

**D7. The estimators.** On the faces `x_p = (0, (j + 1/2) h, (k + 1/2) h)`, `j, k = 0..n-1`, over steps `m = 0..M-1`:

- stresses: `S_ij = (1/(M n^2)) sum_m sum_p U_i U_j`;
- spectrum: for each row j and step m, `X_q = sum_k w_k U_3(j, k) exp(-i k_q z_k)`, `z_k = (k + 1/2) h`, Hann weights
  `w_k = 1/2 - (1/2) cos(2 pi (k + 1/2)/n)`, `k_q = 2 pi q/(n h)`, `q = 1..n/2 - 1`; `P^_q` = the mean of `|X_q|^2` over
  rows and steps; expected `P_q = sum_k sum_l w_k w_l R_L(|z_k - z_l|) cos(k_q (z_k - z_l))`, with `R_L` from the
  continuum form by the composite Simpson rule, 20 000 intervals.

**D8. Sampling error (first principles; the limits).** Assumption, stated and not proved: the fields are jointly Gaussian
(each realization is a sum of N = 128 independent modes and the filter sums independent realizations, so the central limit
theorem applies; a random-phase cosine has kurtosis 1.5, below the Gaussian 3, so the Gaussian fourth moment is the larger
one). Isserlis's theorem then gives, for `X = U_i U_j` at any two faces and steps `tau` apart,
`|Cov| = |c_ii c_jj + c_ij c_ji| <= 2 a^(2 tau) R_ii R_jj`, using D4 and the Cauchy-Schwarz bound
`|c_kl| <= a^tau (R_kk R_ll)^(1/2)`. Summing over all pairs and steps, with no credit for the spatial averaging:
`Var(S_ij) <= 2 R_ii R_jj f/M`, `f = (1 + a^2)/(1 - a^2)`. For the periodogram, `Cov(|X|^2, |Y|^2) = |E[X Y*]|^2 +
|E[X Y]|^2 <= 2 a^(2 tau) P_q^2` for any two rows, so `Var(P^_q) <= 2 P_q^2 f/M`. Each limit is 4 of these standard
deviations (one-sided Gaussian tail 3.2e-5 per check). The spectrum limit adds 1e-3 for the quadrature of the modes against
the continuum (midpoint rule; estimated 7.6e-4 at N = 128 by `S/estimate.py`), the row "Agreement with a closed form ...
`<= 1e-3` where it is exact only for the continuum" of [the tolerance table](../process/tolerances.md).

**D9. The case (fixed here).** n = 32 (1024 faces, a plane `x = 0` of 32 h by 32 h), h = 1, `spacing` = 1
(`kappa_max = pi`), `length_scale` L_t = 4 (`kappa_e = 0.18674`, `kappa_1 = 0.093370`), N = 128 modes, dt = 1, T = 1
(`a = e^-1 = 0.367879`, `f = 1.313035`), M = 8000 steps; seed 1 unless named. Then `4 (2 f/M)^(1/2) = 0.072472`, so the
stress limit is `0.072472 (R_ii R_jj)^(1/2)` and the spectrum limit is a relative `0.073472` per q.

Targets: **anisotropic** `R^A` = [MKM] line 49 in u_tau^2: `R_uu 4.9093, R_vv 0.53880, R_ww 1.1719, R_uv -0.72308`,
`R_uw = R_vw = 0` (zero by symmetry, the file's header); eigenvalues 0.4223, 1.1719, 5.0258 (positive definite).
**Isotropic** `R^I = 2.25 I` (u_rms 1.5, the baseline amplitude of [D] Table 3, p. 11).

Expected wall time: about 1e9 evaluations of a cosine per run of 8000 steps, about 10 to 20 s per run in release on one
thread; four such runs (T1, T2 with T3, N1, N2) run as separate tests, under one minute together on 4 threads. No test is
expected above two minutes; none is ignored.

## Checks (rule 14)

The test file is `crates/rcfd-turb/tests/f207_synthetic_inflow.rs`, run as
`cargo test -p rcfd-turb --release --test f207_synthetic_inflow`. Its target values are computed by the test from the
formulas above, independently of the module (the test has its own spectrum and quadrature).

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | Reynolds-stress target (anisotropic) | `t1_anisotropic_stresses_match_chan180_row`: `R^A`, seed 1; the six `S_ij` against `R^A` | `abs(S_ij - R_ij) <= 0.072472 (R_ii R_jj)^(1/2)`: uu 0.35579, vv 0.039048, ww 0.084930, uv 0.11787, uw 0.17383, vw 0.057587 | D8, the sampling error derived for this sample (first principles) | the error at most 1/4 of each limit (the bound's sigma, without credit for spatial averaging) | 4 | code verification |
| T2 | Reynolds-stress target (isotropic) | `t2_isotropic_stresses_match_target`: `R^I`, seed 1; the six `S_ij` against `R^I` | `abs(S_ij - R_ij) <= 0.16306` each | D8 | as T1 | 4 | code verification |
| T3 | spectrum target | `t3_longitudinal_spectrum_matches_prescribed`: the run of T2 (repeated in this test), `P^_q` against `P_q` for q = 1 to 15 | `abs(P^_q/P_q - 1) <= 0.073472` for every q | D8 and the tolerance table's closed-form row (1e-3 for the continuum) | sigma 0.0181, bias 7.6e-4 | 4 | code verification |
| N1 | negative control: no Cholesky step | `n1_without_cholesky_misses_off_diagonal`: `A = diag(R^A_ii^(1/2))` (by passing `R^A` with its off-diagonal set to zero), seed 1; `S_uv` against `R^A_uv` | `abs(S_uv - R^A_uv) >= 0.11787` (the uv limit of T1, the other way round) | the tolerance table's note on negative controls; T1 | 0.723 | 6.1 | code verification |
| N2 | negative control: another seed | `n2_other_seed_changes_bits_not_statistics`: `R^A`, seed 2; the first step differs from seed 1's in at least one bit of one face, and the six `S_ij` meet T1's limits | as stated | T1 | holds | 4 | code verification |
| R1 | reproducible | `r1_same_seed_same_bits`: two generators of `R^A`, seed 1, 50 steps: every value equal bit for bit | exact | rule 3 (the brief: seeded and bit-reproducible) | holds | exact | code verification |
| R2 | input checked | `r2_rejects_a_tensor_that_is_not_positive_definite`: `new` with `R = diag(1, -1, 1)` and with `R_uv^2 > R_uu R_vv` returns `Err` | `Err` both | D5 | holds | exact | code verification |
| L1 | defaults unchanged | `git diff --name-only cfc9647a0 HEAD`: only the files the brief owns (the module, the `pub mod` line of `lib.rs`, the test, its patch, this ADR, the reference-data part, the proposal); no existing code path calls the module | as stated | rule 3; the brief's owned files | holds | exact | unchanged default output |
| L2 | - | `cargo test -p rcfd-turb --release --lib`; `cargo fmt -p rcfd-turb --check`; `cargo clippy -p rcfd-turb --all-targets -- -D warnings`; `python scripts/roadmap_proposals.py check --start 1209 docs/roadmap/proposals/1181-F-207.json`; `git apply --check` of the committed patch; every relative link of this ADR resolves | pass each | rules 7, 9, 16 | pass | exact | code verification |
| G | the registered run | one full gate on GitHub on the final head: `git push origin HEAD:refs/heads/gate/f207-synthetic-inflow`, `gh workflow run gate.yml --ref gate/f207-synthetic-inflow -f os=windows-latest -f shards=4`; base run 49811001639 at 0c0f3f895 (Windows, shards 4, no failed test) | met when every test of `f207_synthetic_inflow` (T1 to T3, N1, N2, R1, R2) is in its test log as ok and its set of failed tests holds no test that is not failed in the base run; a failed test outside the base's is this work's miss until shown otherwise | the brief | met | exact | code verification |
| P | - | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

No row is of kind validation: the clause is a statistical test of a generator against prescribed targets, not agreement
with a measured case. The [MKM] row is a target the generator is given, not a measurement it is compared with.
`baseline_hashes` is not run: no shared solver file is touched (L1). `docs_site` is not run locally (the brief allows
locally only check, fmt, clippy and the new test file); the gate runs it.

**Order.** `cargo check -p rcfd-turb --tests`; one local run of the new test file at the code commit (recorded; the
registered run is G); L2's `--lib`, fmt and clippy; the mutations; the committed patch; the addendum and the proposal; L1,
the rest of L2 and P at the head; then G, once, on the final head. A miss in the local run is recorded as a miss (rule 2)
and is not corrected without an amendment committed before the corrected run.

### Negative controls and mutations (rule 16)

Controls: N1 and N2. Mutations, each applied to a scratch copy (`S/mut`, a `git archive` copy of the code commit, built with
its own target folder under S) by a scratch script with a guard that the replaced text occurs once, then the named test, once:

| Id | Mutation | Must be caught by | Expected effect (`S/estimate.py` or D3) |
|---|---|---|---|
| M1 | the normalisation `3/2` of D3 replaced by 1 | T2 | stresses 2/3 of the target |
| M2 | the output `A^T W` in place of `A W` (committed) | T1 | `vv` 0.4323 against 0.5388 (limit 0.039), `uv` -0.2146 |
| M3 | `sigma` drawn uniform on the sphere independently of `kappa_hat` (continuity lost) | T3 | `P_q` +22 % at q = 3, up to +730 % at q = 15 |
| M4 | the amplitude `u_n^2` proportional to `(E Delta kappa)^2` in place of `E Delta kappa` | T3 | `P_q` -44 % at q = 3 |
| M5 | `theta` uniform in [0, pi) in place of `arccos(1 - 2 xi)` | T2 | `ww` 3/4 of the target (`E[sigma_3^2] = 1/4`) |
| M6 | `b = 1 - a` in place of `(1 - a^2)^(1/2)` | T2 | stationary variance 0.46 of the target |

M2 is committed as `crates/rcfd-turb/tests/f207_synthetic_inflow.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test -p rcfd-turb --release --target-dir target/mutation --test f207_synthetic_inflow t1_anisotropic_stresses_match_chan180_row`.

## Decision rule

**done** for P1 (the first clause of F-207) if T1, T2, T3, N1, N2, R1 and R2 hold in G with no amendment, G is met, L1,
L2 and P pass (the defaults bit-identical) and each of M1 to M6 is caught by its registered test; **partial** otherwise,
naming what missed or was not run. A check whose run was not made is not met. F-207 itself stays partial until its
channel-LES and decaying-turbulence clauses are met (parts P2, P3).

## Not covered

- The time scale is set by D4 and is not a registered statistic here (the clause names stresses and spectrum); the
  lag-1 correlation `a` is a parameter of the filter, checked only through D4's algebra.
- Non-homogeneous targets (a stress tensor or length scale varying over the plane): one tensor and one length scale for
  the whole plane. Davidson notes that scaling by a varying tensor modifies the spectrum ([D] p. 3 to 4).
- The dissipative factor of [D] Eq. (4) (`kappa_eta`): taken infinite.
- The mean velocity: the generator returns the fluctuation only; the caller adds the mean as in [D] Eq. (6) (P3's `Bc`
  adapter). Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): the brief lists a
  mean velocity among the inputs, but the method needs none, and the output the brief names is the fluctuation.
- A `Bc` adapter, `PimpleSolver` wiring and case-tree keys (P3 and a follow-up item, ADR 1180).

## Addendum 1: results of the local runs (2026-12-16)

Written after the local runs and before the registered run G; nothing above is changed. Written by Claude Opus 5.5
(`claude-opus-5-5`). Commits: 44e6e217b (this registration, alone), e65f47e5a (the module, the `pub mod` line, the test
and the reference-data part), b14a03b7e (the committed mutation M2), then this addendum with the proposal. Runs in
release, one at a time, `CARGO_BUILD_JOBS=2`, target folder under S: `cargo check -p rcfd-turb --tests` (clean); one run of
the new test file at e65f47e5a (`S/local_run.log`, 7 passed, 26.2 s with 4 test threads); `--lib`, fmt and clippy.

### Checks (local run at e65f47e5a; the registered run is G)

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | uu 0.35579, vv 0.039048, ww 0.084930, uv 0.11787, uw 0.17383, vw 0.057587 | errors uu 0.009457, vv 0.001081, ww 0.000902, uv 0.003706, uw 0.002523, vw 0.000021 (S: 4.918757, 0.537719, 1.170998, -0.726786, -0.002523, -0.000021) | yes |
| T2 | 0.16306 each | errors uu 0.004334, vv 0.010239, ww 0.001731, uv 0.003572, uw 0.002367, vw 0.001242 | yes |
| T3 | relative 0.073472 for q = 1 to 15 | largest 0.012782 (q = 15); q = 1 +0.007361, q = 4 -0.012369, q = 14 +0.012513 | yes |
| N1 | `abs(S_uv - R_uv) >= 0.11787` | S_uv -0.002582, error 0.720498 | yes |
| N2 | bits differ; T1's limits | the first steps differ; errors uu 0.005571, vv 0.001297, ww 0.002368, uv 0.003988, uw 0.000308, vw 0.001415 | yes |
| R1 | equal bits over 50 steps | equal | yes |
| R2 | `Err` both | `Err` both | yes |
| L2 (part) | `--lib`, fmt, clippy pass | `cargo test -p rcfd-turb --release --lib` 25 passed; `cargo fmt -p rcfd-turb --check` clean (after `cargo fmt` of the two new files before the code commit); `cargo clippy -p rcfd-turb --release --all-targets -- -D warnings` no warning | yes |

### Mutations

Each run once on `S/mut` (a `git archive` copy of e65f47e5a), by `S/mutate.py` (the replaced text found once), logs
`S/mutate_M*.log`:

| Id | Caught by | What failed |
|---|---|---|
| M1 | T2 | uu, vv, ww errors 0.747, 0.757, 0.751 (limit 0.163) |
| M2 (committed) | T1 | uv error 0.507 (limit 0.118), vv 0.108 (limit 0.039) |
| M3 | T3 | all 15 wavenumbers, -0.120 at q = 1 to +7.35 at q = 15 |
| M4 | T3 | all 15, +0.226 at q = 1 to -0.901 at q = 15 |
| M5 | T2 | ww error 0.565, uu 0.290, vv 0.284 |
| M6 | T2 | uu, vv, ww errors 1.208, 1.215, 1.211 |

Deviations: none. L1, the rest of L2 and P run at this addendum's commit, and G on it; their output is in the report and
in addendum 2.

## Addendum 2: the registered run G (2026-12-16)

Written after G was read; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`).

G: gate run 49893398603 (`gate.yml`, windows-latest, shards 4) on 350f9c8bb (`350f9c8bba77cb2fa474d8501204133805d5b1ca`),
dispatched once on the branch `gate/f207-synthetic-inflow`, conclusion success; the branch was deleted from origin after
the run was read. Every shard's `gate_test` line reads "0 failed"; the base run 49811001639 at 0c0f3f895 has no failed
test either, so the failed set holds no test outside the base's. The seven tests of this work, from the log:

| Test | Line |
|---|---|
| T1 | `ok 11.0s f207_synthetic_inflow::t1_anisotropic_stresses_match_chan180_row` |
| T2 | `ok 15.2s f207_synthetic_inflow::t2_isotropic_stresses_match_target` |
| T3 | `ok 12.9s f207_synthetic_inflow::t3_longitudinal_spectrum_matches_prescribed` |
| N1 | `ok 10.9s f207_synthetic_inflow::n1_without_cholesky_misses_off_diagonal` |
| N2 | `ok 15.5s f207_synthetic_inflow::n2_other_seed_changes_bits_not_statistics` |
| R1 | `ok 0.2s f207_synthetic_inflow::r1_same_seed_same_bits` |
| R2 | `ok 0.0s f207_synthetic_inflow::r2_rejects_a_tensor_that_is_not_positive_definite` |

G is met. At 350f9c8bb, L1 (only the owned files changed), L2 (proposal check, `git apply --check` of the patch, links)
passed; P gave two failures, both generated files that are only not current (`docs/adr/index.md`,
`docs/reference-data.md`), left to the lead (rule 7).

Actual size: done; 0; 0; 0; 75000.

Decision by the registered rule: **done for P1**: T1 to T3, N1, N2, R1 and R2 hold in G with no amendment, G is met, L1,
L2 and P as registered, the defaults bit-identical (a new module only), M1 to M6 caught. F-207 stays **partial**: its
channel-LES and decaying-turbulence clauses are parts P2 and P3.

### Open questions for the maintainer

None. The reading of the mean velocity (the caller adds it; "Not covered") was taken on the maintainer's standing
instruction of 2026-11-11 (take the recommendation).

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1181, 2026-12-16, partial (part P1 done): rcfd_turb::synthetic_inflow generates seeded inflow fluctuations from 128 random Fourier modes per step (Davidson 2007, modified von Karman spectrum), Davidson's time filter and a Cholesky map onto a target stress tensor; over 1024 faces and 8000 steps the six stresses of a chan180 row (y+ 30) and of 2.25 I and the windowed longitudinal spectrum at 15 wavenumbers met limits of 4 derived sampling deviations in gate run 49893398603, 6 of 6 mutations caught.

> Gap: Met: the synthetic-inflow clause (ADR 1181, statistical test of Reynolds stresses and spectrum). Missing: channel LES recovering the log law within 5 percent after a developing length (part P3, ADR 1183) and decaying isotropic turbulence following the Comte-Bellot and Corrsin spectrum decay (part P2, ADR 1182). Not delivered: the subgrid and hybrid variants the title lists, and case-tree keys for the synthetic inflow.

The same entries are `docs/roadmap/proposals/1181-F-207.json`.

## Addendum 3: the place of a citation in addendum 2 (2026-12-16)

The note of addendum 2 names "Davidson 2007" without its place. That source is [D]: Davidson 2007, Advances and
Applications in Fluid Mechanics 1(1) 1-35, section 3, pp. 5 to 9, Eqs. (3) to (5) and Table 1, as read and cited above.
Nothing else changes.

## Addendum 4: the same citation in the form the process report reads (2026-12-16)

Addendum 3 did not write the citation in the bracketed form the process report recognises. Written in that form: the
note of addendum 2 cites (Davidson 2007, section 3, pp. 5 to 9, Eqs. (3) to (5)), which is [D].
