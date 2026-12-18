# ADR 1182: F-207 registration (part P2): decaying isotropic turbulence against the Comte-Bellot and Corrsin spectra

Status: **REGISTERED 2026-12-16, written before any code of F-207 (part P2) and before any run of its checks.** What was
done before this text: reading (below), two downloads of published sources into the scratch folder, and one arithmetic
script on the published table (`pre/arith.py` in the scratch folder; its numbers are quoted below). No code is written in
the worktree and no check of this registration was run. Results go in addenda at the end; nothing above them is changed
after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the F-207 controller. It answers the brief
`docs/adr/briefs/f207-decaying-hit.md` ([the brief](briefs/f207-decaying-hit.md)), part P2 of the scoping record
[ADR 1180](1180-f207-les-catalogue-scoping-record.md), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f207-decaying-hit`, at the brief's commit cfc9647a0
(`cfc9647a0bd359ef4c91e6459dbb186d4d274a51`), named B below. Scratch folder
`E:/projects/cfd/w49i-work/f207-decaying-hit-scratch` (named S below).

Size (agent): partial; 0; 1; 1; 120000

## The clause

F-207's acceptance (read from `docs/roadmap.json` by a script): "Synthetic inflow reproduces prescribed Reynolds-stress and
spectrum targets in a statistical test; channel LES recovers the log law within 5 percent after a developing length;
decaying isotropic turbulence follows the published spectrum decay". This part takes the third clause only: **decaying
isotropic turbulence follows the published spectrum decay**. The other two are parts P1 and P3 (ADRs 1181, 1183).

## What was read

`AGENTS.md`, the rules (version 6), ADR 1180 and the brief, each in full, before any other work;
[the tolerance table](../process/tolerances.md) in full; the entry of F-207 in `docs/roadmap.json` (by a script);
`crates/rcfd-turb/tests/sgs_taylor_green.rs` in full (the library-level pattern); of `crates/rcfd-turb/src/les.rs` lines
30 to 100 (filter width `V^(1/3)`, `smagorinsky_nu`); `crates/rcfd-turb/tests/common/sgs.rs` (`ctx`); of
`crates/rcfd-fv/src/pimple.rs` `PimpleSettings` (lines 43 to 103), `piso` (1154 to 1200), the solver's fields (1350 to
1400), `step` and `kinetic_energy`; `box_mesh` and `box_2d` of `crates/rcfd-mesh/src/gen.rs`, `Mesh::set_periodic` and its
callers; `rcfd_core::rng` (its functions); the registration ADR 1149 (for the form); the check of registrations in
`scripts/process_report.py` (lines 455 to 600). Bytes read before this text: about 90 000.

Published sources, fetched on 2026-12-16 into `S/src` and read there:

- **[CBC]** `https://torroja.dmt.upm.es/turbdata/agard/chapter3/HOM00/Hom00.dat` (1272 bytes, sha256
  `88a4a2aeb83ad17f6834c884ff1bb054f4801826554074c152d27007119c4ba7`), headed "Table 3 from Comte-Bellot and Corrsin
  (J.F.M. 1971)": E(k,t) in cm3/s2 at tU0/M = 42, 98, 171 for k = 0.15 to 20 cm-1. The values are copied into
  `docs/reference-data.d/1182-F-207.part` and into the test.
- **[AR-345]** J. Jimenez (ed.), *A selection of test cases for the validation of large-eddy simulations of turbulent
  flows*, AGARD Advisory Report 345 (1998), `https://torroja.dmt.upm.es/turbdata/agard/docs/AGARD-AR-345.pdf` (1 973 208
  bytes, sha256 `2bd5f0f6d71f22d41b3b95868207c70eb4ea7f642b850fd5ebe6aa2524a59d93`). Read: the HOM00 data sheet, printed
  pp. 59 to 60 (grid mesh M = 50.8 mm, U0 = 10.0 m/s near the grid, grid Reynolds number U0 M/nu = 34 000; spectra at
  tU0/M = 42, 98, 171; "Estimated uncertainty is a few percent at the lower and intermediate frequencies"); section 3.1.3,
  printed pp. 10 to 11 (`u'^2 = (2/3) int E(k) dk`, `eps = 2 nu int k^2 E(k) dk`; typical uncertainty 3 % of the turbulent
  kinetic energy; "the statistical uncertainty of large-scale properties, such as energy densities or Reynolds stresses,
  is of the order of 10 %" for a box about three integral lengths); chapter 1, printed p. 3 ("Mean first-order quantities
  should be accurate to a few percent, but second order quantities, intensities and correlations, may be off by 10 % or
  more", of numerical and experimental data alike); section 3.2, printed p. 12 (a random-phase initial field "does not
  dissipate energy significantly until the velocity develops short term correlations", and the initial transient is "one
  of the major causes of disagreement between experiments and simulations"); figure 2, printed p. 13 ("three-dimensional
  energy spectra ... Symbols represent measurements from HOM00"), which shows that the table is the three-dimensional
  spectrum E(k), not a one-dimensional one (the data sheet's item 8 says "one-dimensional"; the file and figure 2 say E(k);
  the file and figure are followed).

Nothing used here is cited without a source read in this work. The Smagorinsky constant 0.17 is the library's default
(ADR 0026, F-045), recorded in F-045's note as not checked against a published source; this part uses it as it is and
does not source it (ADR 1180, out of scope).

## Design

A library-level test file, `crates/rcfd-turb/tests/f207_decaying_hit.rs`, in the pattern of `sgs_taylor_green.rs`. No
library source changes; no case-tree key; no new dependency edge (the DFT is in the test file).

**Units and scales** (cm, s). M = 5.08 cm, U0 = 1000 cm/s [AR-345 p. 59]; nu = U0 M / 34 000 = 0.149412 cm2/s [AR-345 p.
59, the grid Reynolds number of the 50.8 mm grid]. The simulated time is `t = (tU0/M - 42) M/U0`: tU0/M = 98 is t =
0.28448 s, 171 is t = 0.65532 s.

**Box and mesh.** A cube of side L = 2 pi / k0 with k0 = 0.1 cm-1 (L = 62.832 cm), `box_mesh([32; 3], [L; 3], Uniform)`,
then `set_periodic` both ways on the pairs xmin/xmax, ymin/ymax, zmin/zmax: 32^3 = 32 768 cells, dx = 1.9635 cm. Choice of
k0, from first principles: the lowest shell (k = 0.1) lies below the lowest measured wavenumber (0.15), and the shells k =
n k0 fall on the measured points 0.2, 0.3, 0.4, 0.5, 0.7, 1.0 and 1.5 cm-1, so the comparison needs no interpolation of
the data. Nyquist wavenumber k_max = pi/dx = 1.6 cm-1.

**Shells and spectrum.** For the integer wave vector m (each component in -15..16, k = k0 m), shell n holds the modes with
`n - 1/2 <= |m| < n + 1/2`. With `u(x_j) = sum_m u^(m) exp(2 pi i m.j/N)` and `u^(m) = N^-3 sum_j u(x_j) exp(-2 pi i
m.j/N)` (index-based, separable 1D DFTs of length 32 in the test file), the mean kinetic energy is `sum_m |u^(m)|^2 / 2`
(Parseval) and the shell spectrum is `E(n k0) = sum_{m in shell n} |u^(m)|^2 / (2 k0)`, so `sum_n E(n k0) k0` is the energy
of the shells.

**Target spectrum.** `E_cbc(t, k)`: the table's value where k is a measured point; between two measured points, linear in
log E against log k; below the lowest measured point, `E proportional to k^4` from it (a choice for the one shell below
the data, k = 0.1; it holds 0.2 % of the shells' energy at tU0/M = 42; shell 1 is not compared). The shells n = 1..15 (k
up to 1.5, below k_max) are the resolved band; the shells' energy of the data is `K_cbc(t) = sum_{n=1}^{15} E_cbc(t, n k0)
k0` = 405.6, 151.6, 81.7 cm2/s2 at tU0/M = 42, 98, 171 (`pre/arith.py`; 52 %, 60 %, 67 % of the trapezoid integral of the
whole table).

**Initial field** (first principles: a solenoidal field is one whose Fourier coefficients are normal to their wave
vectors; a real field is one with Hermitian coefficients). Seed 207 of `rcfd_core::rng::Rng`. For each mode m of the half
space (first non-zero component of m positive) with shell 1 <= n <= 15: three complex components with real and imaginary
parts from `range(-1, 1)`; the projection `v - m (m.v)/|m|^2`; `u^(-m) = conj(u^(m))`. Every other mode is zero (so no
Nyquist mode is set). Each shell is then scaled by one real factor so that its energy is `E_cbc(42, n k0) k0`. The field is
the inverse DFT, given to the cell whose centre is `((i + 1/2) dx, (j + 1/2) dx, (l + 1/2) dx)`. Pressure zero.

**Solver.** `PimpleSettings::piso(nu)` with `convection = Central`, `time_scheme = Bdf2` (the first step is the solver's
Euler start; second order in time, so the time scheme's own damping does not compete with the subgrid dissipation as an
implicit-Euler step's would), `full_viscous_stress = true` (the brief's "viscous_stress full"); every other setting the
default. Smagorinsky through `create_model("smagorinsky", ctx(geom, nu, &[]))` with its defaults (Cs 0.17, filter width
`V^(1/3)` = dx, no wall), `m.update(&s.u, &s.phi); s.nu_face = Some(m.nu_face())` before every step, as in
`sgs_taylor_green.rs`.

**Time step** (Courant derivation). dt = M/U0 = 5.08e-3 s, one unit of tU0/M per step: 56 steps to 98, 129 steps to 171.
The resolved r.m.s. velocity at 42 is `u' = sqrt(2 K_cbc / 3)` = 16.4 cm/s [AR-345 p. 10 for the formula]; with a largest
`|u|+|v|+|w|` of about 7 u' = 115 cm/s over 32 768 cells, the largest Courant number is about 115 x 5.08e-3 / 1.9635 =
0.30, below the PISO-step value 1 that the explicit parts of the step need, and the step resolves the turnover time of the
smallest resolved shell `(k^3 E)^-1/2` at k = 1.5, 0.042 s, with 8 steps.

**Cut-off of the comparison** (derived before any run). The face interpolation of the central scheme is the second-order
central difference, whose modified wavenumber is `sin(k dx)/dx` and whose group velocity `cos(k dx)` falls to zero at `k
dx = pi/2` and changes sign above: above `kc = pi/(2 dx) = k_max/2 = 0.8 cm-1` the scheme transports the resolved waves
with the wrong group velocity, so the spectrum there is not compared with the data. The compared points are the measured
points below kc: k = 0.2, 0.3, 0.4, 0.5, 0.7 cm-1 (shells 2, 3, 4, 5, 7).

**Run length and wall time.** ADR 1180 estimates 2 to 5 min for this run on 4 threads. The long run is two runs of 129
steps (with the model and without it, the negative control). Rule of the timing probe, fixed here: F1 (below) is also the
timing probe, 20 steps with the model and 20 without, run once with `RAYON_NUM_THREADS=4` before the long run; `t_s` its
measured wall time per step. If `258 t_s <= 120 s`, the long-run tests C1, C2 and N1 are plain tests that the gate runs;
otherwise they are `#[ignore]`d heavy records, run once by this work locally, and the gate runs C3, C4 and F1 on the same
code path (rule 7). The probe's result and the class it gives are recorded in a dated note (an amendment) committed before
the long run; that note changes no limit, check or parameter and does not count as an amendment for the decision rule.
No 64^3 run is registered.

## Table of checks

| Id | Check (test in `crates/rcfd-turb/tests/f207_decaying_hit.rs`) | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | `c1_shell_spectrum_follows_the_published_decay`: at tU0/M = 98 and 171, at the 5 compared shells (k = 0.2, 0.3, 0.4, 0.5, 0.7 cm-1), `abs(E_les / E_cbc - 1)`, each of the 10 values | `<= 0.20` each | [AR-345] p. 3 (second-order quantities of experiments and of simulations off by 10 %) plus p. 11 (statistical uncertainty of energy densities in a box of a few integral lengths, of the order of 10 %): 10 % + 10 % | 0.15 | 1.3 | validation |
| C2 | `c2_resolved_energy_follows_the_published_decay`: `abs(K_les(t) / K_cbc(t) - 1)` at tU0/M = 98 and 171, `K_les = sum_{n=1}^{15} E_les(n k0) k0` | `<= 0.13` each | [AR-345] p. 11: 3 % (uncertainty of the turbulent kinetic energy) plus 10 % (statistical uncertainty of large-scale properties) | 0.10 | 1.3 | validation |
| C3 | `c3_initial_shell_spectrum_is_the_42_data`: initial field's shell spectrum from the test's forward DFT of the cell values against `E_cbc(42, n k0)`, n = 1..15, largest relative difference | `<= 1e-12` | tolerance table, row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates the two) | 1e-14 | 100 | code verification |
| C4 | `c4_initial_field_is_solenoidal`: over the modes of shells 1..15 of the forward DFT of the initial cell values, largest `abs(m.u^) / (abs(m) abs(u^))` | `<= 1e-12` | the same row | 1e-15 | 1000 | code verification |
| F1 | `f1_twenty_steps_with_and_without_the_model`: 20 steps from the initial field with the model and 20 without; every value finite, `K(20) < K(0)` for both, `K_smag(20) < K_none(20)` (K the solver's mean kinetic energy) | the three inequalities | first principles: no forcing and non-negative molecular and subgrid viscosity; the model adds dissipation | as stated | 1 | code verification |
| N1 | `n1_without_the_model_energy_piles_up_at_high_wavenumbers` (negative control, a prediction): at tU0/M = 171, at k = 1.0 and 1.5 cm-1 (shells 10, 15), the run without the model has `E_none >= 1.20 E_cbc` and `E_none > E_les` | `E_none / E_cbc >= 1.20` and `E_none > E_les`, each shell | C1's limit, the other way round (tolerance table, note on negative controls) | 2.0 | 1.7 | validation |
| G | the registered run: one full gate on GitHub (below) | every non-ignored test of this file ok in its test log, every ignored one listed as ignored; no failed test that is not failed in the base run 49811001639 | the brief | as stated | 1 | unchanged default output |
| D | defaults bit-identical: `git diff --stat B..HEAD` names only the files the brief lets this work own | only those files | rule 3; the brief | exact | 1 | unchanged default output |
| P | `python scripts/process_report.py --check`; `python scripts/roadmap_proposals.py check --start 1209`; `cargo fmt -p rcfd-turb --check`; `cargo clippy -p rcfd-turb --all-targets -- -D warnings` | 0 failures, except a generated file that is only not current (rule 7) | rules 7, 9; the brief | as stated | 1 | code verification |

Predictions recorded with the table (not limits): at tU0/M = 98 the LES is above the data at the compared shells (the
random-phase start dissipates little at first, [AR-345] p. 12), so a miss of C1 or C2 at 98 is expected on the high side;
without the model the central scheme, which removes almost no energy, lets energy collect near k_max (N1).

**The registered run** is one full gate on GitHub on the final head:
`git push origin HEAD:refs/heads/gate/f207-decaying-hit`, then
`gh workflow run gate.yml --ref gate/f207-decaying-hit -f os=windows-latest -f shards=4`. The base of its failed set is run
49811001639 at 0c0f3f895 (Windows, shards 4, no failed test), as the brief names. G is met when every test of this file
that is not ignored is in its test log as ok, each ignored heavy record is listed as ignored, and its failed tests hold no
test that is not failed in the base run; a failed test outside the base's is this work's miss until shown otherwise. The
branch is deleted from origin after the run is read. Locally, each test of the file is run once in release with
`CARGO_BUILD_JOBS=2` and `CARGO_TARGET_DIR` under S, one cargo at a time: C3, C4 and F1 (the probe), then the long run
(C1, C2, N1), then the mutations.

### Negative controls and mutations (rule 16)

N1 is the negative control. Mutations, each on a copy of the test file in a `git archive` copy of the code commit under
`S/mut`, each run once against the one test named:

| Id | Mutation | Must be caught by |
| --- | --- | --- |
| M1 | the projection normal to m removed from the initial field | C4 |
| M2 | each shell scaled to `E_cbc(42, n k0)` instead of `E_cbc(42, n k0) k0` | C3 |
| M3 | `u^(-m)` not set to the conjugate of `u^(m)` (left zero) and the real part of the inverse DFT taken | C3 |
| M4 | the model's face viscosity not given to the solver (`s.nu_face` left `None`) | F1 |

M1 is committed as `crates/rcfd-turb/tests/f207_decaying_hit.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test -p rcfd-turb --release --test f207_decaying_hit c4_initial_field_is_solenoidal`.

## Decision rule

**done** for P2 if C1, C2, C3, C4, F1 and N1 are met in their registered run, G, D and P are met, no amendment was made
other than the timing note, and M1 to M4 are each caught by the test named; **partial** otherwise, naming the check that
missed or was not run. A missed limit is recorded with its number and the test becomes a `*_known_miss` record (rule 2).
F-207 stays partial after this part in any case: its synthetic-inflow and channel clauses are parts P1 and P3.

## Not covered

- WALE, any other subgrid model, any 64^3 or finer run, a grid study.
- Shells above kc (k > 0.8 cm-1) against the data, except in N1's prediction.
- The decay exponent, the integral scale, the dissipation rate, the velocity-derivative skewness.
- Ensemble averaging over seeds: one seed (207); the statistical uncertainty is in C1's and C2's limits.
- Library source, case-tree keys, the synthetic inflow and the channel (parts P1, P3).

## Open questions for the maintainer

1. The tolerance table has no row for agreement with a measured case ("to be set by the maintainer per measured case").
   C1 and C2 take their limits from published uncertainty statements of AR-345 (pp. 3 and 11). (a) Keep them and add a
   row "decaying isotropic turbulence against a measured spectrum" with 20 % per compared point and 13 % on the shells'
   energy, sourced as here. (b) Set other values. Recommended: (a).

## Amendment 1: timing note (2026-12-16)

The timing note the registration provides for; it changes no limit, check or parameter. Code commit c78999878. F1, run
once with C3 and C4 (`RAYON_NUM_THREADS=4`, `--test-threads=1`, release) on the shared machine, measured `t_s` = 0.641 s
per step (40 steps; the case built before, in C3), so `258 t_s` = 165.5 s, above 120 s. By the registered rule, C1, C2 and
N1 are `#[ignore]`d heavy records (`#[ignore = "heavy record, ADR 1182"]`), run once by this work locally with `--ignored`
after this note; the gate runs C3, C4 and F1. Expected wall time of the long run: about 3 min on 4 threads.

## Addendum 1: results (2026-12-16)

Written after the local runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits:
c28faa8ca (this registration, alone), c78999878 (the test file and `docs/reference-data.d/1182-F-207.part`), d9e77aed8
(amendment 1, the timing note), 49bbe7b40 (C1, C2, N1 ignored as heavy records, by amendment 1), d5e6bf794 (C1 and C2
renamed `*_known_miss`, limits intact, rule 2), 73c357d5f (the committed mutation M1), then this addendum with the
proposal. Each check ran once, release, `RAYON_NUM_THREADS=4`, `CARGO_BUILD_JOBS=2`, target under S; logs in S
(`run_fast.log`, `run_long.log`, `mutate.log`, `mut_M1.log` to `mut_M4.log`, `clippy.log`).

### Checks

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | each of 10 values `<= 0.20` | at 98: +0.0208, +0.0069, +0.0931, **+0.2226** (k 0.5), +0.0580; at 171: -0.1339, **-0.2395** (k 0.3), -0.0328, +0.1917, -0.0742; largest 0.2395 | **missed** (2 of 10 points) |
| C2 | each `<= 0.13` | 98: K_les 174.251 against K_cbc 151.613 cm2/s2, **+0.1493**; 171: 81.623 against 81.676, -0.0006 | **missed** at 98, met at 171 |
| C3 | `<= 1e-12` | 3.775e-15 (shells' energy 405.6007) | met |
| C4 | `<= 1e-12` | 6.344e-15 | met |
| F1 | three inequalities | K(0) 405.6007; K(20) 308.8372 with the model, 374.4954 without; finite; largest Courant 0.292, 0.293 | met |
| N1 | `E_none/E_cbc >= 1.20` and `E_none > E_les` at k 1.0, 1.5 | 2.1594 (85.08 > 42.93), 5.9635 (143.72 > 33.04) | met |
| G | the gate rule | addendum 2 | pending |
| D | only owned files | `git diff --stat cfc9647a0..HEAD`: the test file, its patch, this ADR, the `.part` and the proposal | met |
| P | fmt, clippy, proposals, process report | `cargo fmt -p rcfd-turb --check` exit 0; `cargo clippy -p rcfd-turb --all-targets -- -D warnings` finished, no warning; `roadmap_proposals.py check --start 1209` passes (F-207 partial, F-1209 new); `process_report.py --check`: 2 failures, both generated files only not current (`docs/adr/index.md`, `docs/reference-data.md`), left to the lead | met |

Largest Courant over the long runs 0.292 (model) and 0.293 (none), as derived (0.30). Wall time of the long run 304.9 s
(two runs of 129 steps, on the loaded machine; the probe gave 165.5 s).

The misses go in the predicted directions: at tU0/M = 98 the LES holds more energy than the data (resolved energy
+14.9 %, the shells near the peak k 0.4 to 0.5 above), as the random-phase start, which dissipates little until its
phases correlate [AR-345 p. 12], predicts; by 171 the resolved energy agrees (-0.06 %) but the spectrum's shape differs,
low at k 0.2 to 0.3 and high at 0.5. Not diagnosed further here: the start transient, the single seed (shells 2 and 3
hold about 50 and 110 modes) and the resolution (52 % of the table's energy resolved at 42) are not separated (proposed
follow-up below).

### Mutations

| Id | Caught by | Measured |
| --- | --- | --- |
| M1 | C4 | 9.947e-1 against 1e-12, failed |
| M2 | C3 | 9.000 against 1e-12 (shells' energy 4056.0), failed |
| M3 | C3 | 0.500 (shells' energy 202.8), failed |
| M4 | F1 | K_smag(20) = K_none(20) = 374.4954, failed |

A first attempt at the mutations (on commit d5e6bf794) applied nothing: the scratch script used a keyword of
`Path.write_text` that this Python lacks; it was stopped before any test ran (its log is empty), the script was
corrected, and the four mutations were run once each on a `git archive` copy of the code commit c78999878.

### Deviations and what was not run

- C1, C2 and N1 are ignored heavy records (amendment 1), so the gate runs C3, C4 and F1 only; the clause was measured in
  the one local long run.
- No `--lib` run: no library source was touched (rule 7 asks it of the crates whose code changed). No `baseline_hashes`
  (no shared solver file). No `docs_site` (the brief allows locally only cargo check, fmt, clippy and the new test file).
- WALE, 64^3, seed averaging: not registered, not run.

Actual size: partial; 1 (the proposed diagnosis follow-up); 1; 1; about 150000.

### Decision

**partial**: C1 and C2 missed in their registered run; C3, C4, F1, N1, D and P met; M1 to M4 caught; G in addendum 2.

## Open questions for the maintainer (results)

1. As registration question 1: a tolerance row for a measured spectrum. (a) Add the row with 20 % per point and 13 % on
   the shells' energy (AR-345 pp. 3, 11); C1 and C2 stay missed under it. (b) Set other values, in a new registration.
   Recommended: (a).

## For the lead: roadmap entries

> status: partial

> note: ADR 1182, 2026-12-16, partial: a 32^3 triply periodic PISO LES (central, BDF2, Smagorinsky 0.17) started from a solenoidal random-phase field on the Comte-Bellot and Corrsin tU0/M = 42 spectrum misses the registered 20 % per point at k <= 0.7 cm-1 (largest 24 %, at 171, k 0.3) and the 13 % on the resolved energy at 98 (+14.9 %; at 171 -0.06 %); without the model energy piles up near k_max as predicted (2.2 and 6.0 times the data at k 1.0 and 1.5).

> gap: Missing: the synthetic-inflow clause (part P1, ADR 1181) and the channel log-law clause (part P3, ADR 1183); the decaying-turbulence clause missed its registered limits in ADR 1182 (spectrum 24 % against 20 % at one of ten points, resolved energy +14.9 % against 13 % at tU0/M 98), with no maintainer-set tolerance for a measured case; WALE, a 64^3 run and seed averaging not run.

> follow-up: "Diagnose the ADR 1182 miss of decaying isotropic turbulence against Comte-Bellot and Corrsin", deps F-207; acceptance: Every limit not stated here is registered in the ADR before the run. With the tolerance row for a measured spectrum that the maintainer sets (ADR 1182 question 1), the shell spectra at tU0/M 98 and 171 of the ADR 1182 case at k <= 0.7 cm-1 are within that row in a registered run that separates the random-phase start transient, the seed (an ensemble of at least 4 seeds) and the 64^3 resolution as causes of the ADR 1182 miss.

## Addendum 2: the gate run (2026-12-16)

Written after the run was read; nothing above is changed. The registered run: full gate run 49894544216 on GitHub, on
head ec20036de (`ec20036de5a0a2f9029b9e3124f00f693f4f58eb`), Windows, 4 shards, conclusion success (shards 1 to 4,
`complete`: success). The shard artifacts `times.tsv`: 6955 tests ok, 0 failed, 1939 ignored (per shard 1735, 1738, 1741
and 1741 run). This work's lines:

- `f207_decaying_hit::c3_initial_shell_spectrum_is_the_42_data` ok, 0.40 s (shard 1)
- `f207_decaying_hit::c4_initial_field_is_solenoidal` ok, 0.45 s (shard 3)
- `f207_decaying_hit::f1_twenty_steps_with_and_without_the_model` ok, 15.64 s (shard 4)
- `c1_shell_spectrum_follows_the_published_decay_known_miss`, `c2_resolved_energy_follows_the_published_decay_known_miss`
  and `n1_without_the_model_energy_piles_up_at_high_wavenumbers`: ignored.

The base run 49811001639 (0c0f3f895, success) failed no test; this run's failed set is empty, so it holds no test outside
the base's. **G is met.** The branch `gate/f207-decaying-hit` was deleted from origin after the run was read.

**Decision, by the registered rule: partial.** C1 and C2 missed in their registered run (addendum 1). Every other
registered check (C3, C4, F1, N1, G, D, P) is met, and M1 to M4 are caught. The roadmap entries of addendum 1 stand.
