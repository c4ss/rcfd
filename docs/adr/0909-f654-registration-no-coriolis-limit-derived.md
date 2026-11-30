# ADR 0909: F-654 registration: ADR 0908's checks again, with the no-Coriolis control on a limit derived before its run

Status: **REGISTERED 2026-11-30, written before any code of F-654 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the arithmetic below was done by hand and by a short Python calculation of the closed forms. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f654-no-coriolis-limit.md` ([the brief](briefs/f654-no-coriolis-limit.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f654-no-coriolis-limit`, at
the brief's commit 06fe2c50. Scratch folder `E:/projects/cfd/w49i-work/f654-no-coriolis-limit-scratch`. This is a
further registration of roadmap item F-654 under rule 13, on the answer to question 1 of
[ADR 0908](0908-f654-registration-adr-0569-checks-run-unamended.md) (option (a)); the parent is
[ADR 0569](0569-f654-registration-independent-whirl-reference-for-spinning-shells.md).

## The item and the lead's decision

The acceptance of F-654 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The forward and backward whirl frequencies of a spinning thin shell of revolution (a flat annular plate clamped at its inner radius, or a free thin ring) from RotatingSector::whirl_modes with Shell4 and Shell3 against a closed form derived or cited in the ADR, at three speeds up to half the first frequency: within the registered discretisation error at two meshes, the observed order within 0.5 of the expected one, and the split of each nodal-diameter pair within 1e-2 relative; models without shells keep their bits.

The lead's decision of 2026-11-29 (in the brief): ADR 0908's checks are run again on main, with the no-Coriolis check
registered from the start on a limit derived before its run from what it is for (the split without Coriolis negligible
beside the split with it, stated as a ratio and as an absolute bound with the dense solver's rounding estimated from the
model), ADR 0908's other rows and mutations as it registered them; no amendment, on the maintainer's standing instruction
of 2026-11-26 (go with the recommended option always). The rotary block's reference (F-657) and the scope ADR 0908 names
as not covered are not this work's.

ADR 0569's clause names are kept: a0 every limit registered, a1 the forward and backward whirl of the free thin ring from
`RotatingSector::whirl_modes` with Shell4 and Shell3, a2 against the closed form of its D3, a3 three speeds up to half the
first frequency, a4 within the registered discretisation error at two meshes, a5 the observed order, a6 the split of each
nodal-diameter pair, a7 models without shells keep their bits.

**What the limit may not use.** ADR 0908 is on the reading list, so its measured numbers of the old control NC1 and the
spectrum span ADR 0569 amendment 1 quotes were read. None of them enters the derivation below: the largest frequency is
bounded from the element matrices (D2), the multiplier of the rounding is the dimension of the solver's matrix (D3), and
the frequencies the bound is divided by come from the closed form (D4). The limit is fixed here as numbers.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0908 in full. On main (06fe2c50, where these files
are as ADR 0908 read them; their last change is older than ADR 0908's base): `crates/rcfd-fem/tests/sa_ring_whirl_shells.rs`
(485 lines, in full); `rotating/whirl.rs` lines 495 to 585 (`solve_dense`: the Cholesky factors of `M` and `K`, `B =
L_m^-1 L_k`, the skew matrix `[[G^, B], [-B^T, 0]]` of order `2 n`, `skew_tridiagonal`, `tql`) and 905 to 1060
(`whirl_modes`, `whirl_at`; `G` is `2.0 * omega * v` at line 1017 and the zero matrix `vec![0.0; nq * nq]` at line 1019
when the Coriolis option is off); `rotating/whirl.rs` lines 181 to 189 (`WhirlModes`: `frequencies_all` is every positive
frequency of the reduced problem with the dense solver, `unknowns` the reduced unknowns); `shell.rs` lines 1 to 60 (the
element: bilinear membrane, Reissner-Mindlin bending, MITC4 shear tied at the edge mid-points, the drilling penalty
`DRILLING_FACTOR = 1e-3`, `SHEAR_FACTOR = 5/6`, the rotary inertia `rho t^3 / 12`), 505 to 570
(`local_stiffness_section`, 2 x 2 Gauss), 611 to 635 (`local_mass`, consistent, 2 x 2 Gauss); `shell3.rs` lines 525 to
540 (`stabilised_shear`, the factor `t^2 / (t^2 + alpha h^2)`), 654 to 660 (`local_mass`). ADR 0908's scratch script
`f654-spinning-shell-whirl-unamended-scratch/mutate.py` (the texts and lines of MU1 to MU6). The LAPACK Users' Guide,
third edition, at netlib (fetched 2026-11-30): the page "Error Bounds for the Symmetric Eigenproblem"
(`https://www.netlib.org/lapack/lug/node89.html`: the approximate bound `EERRBD = EPSMCH * ANORM`, `ANORM` the largest
eigenvalue modulus) and the page "Further Details: Error Bounds for the Symmetric Eigenproblem"
(`https://www.netlib.org/lapack/lug/node90.html`: `|lambda^_i - lambda_i| <= p(n) epsilon ||A||_2`, "Here p(n) is a
modestly growing function of n", and the guide takes `p(n) = 1` in its code fragment). The roadmap entry of F-654 (by a
script). The list of committed `*.mutation.patch` files.

## What main holds, and what is new

ADR 0908's rows RF1, RF2, WF4, WF3, OD4, OD3, SP4, SP3, KA4, KA3, DI4 and DI3 are on main in
`crates/rcfd-fem/tests/sa_ring_whirl_shells.rs` at the lines ADR 0908 lists ("What main holds of ADR 0569's checks"),
run by `rf_reference_code`, `ring_shell4_whirl_after_amendment_1` and `ring_shell3_whirl_after_amendment_1`, with their
limits unchanged. The no-Coriolis control has on main only the ignored record `nc1_no_split_without_coriolis_known_miss`
(limit `1e-10`), which stays as it is and is not run: its limit is not this registration's. The control on the derived
limit has no test on main, so it is a **new test**, registered here: the file
`crates/rcfd-fem/tests/sa_ring_whirl_shells_no_coriolis.rs`, test `nc2_no_split_without_coriolis_derived_limit`. It
builds the same set-up as NC1 (its own copy of the ring constants and of the sector of the D2 of ADR 0569, coarse mesh
`n_c = 4`, `n_a = 1`, set S, the Coriolis option off, `Omega_3 = omega_1 / 2`, `k = 2, 3`, Shell4 and Shell3) and records
the rows NQ, NW, NA and NR below. No existing test or library file changes.

## Design: the derived limit

The control is for this: with the Coriolis matrix off, the two members of a nodal-diameter pair are an exact double
eigenvalue, so their computed split is rounding alone; it must be negligible beside the split the Coriolis matrix makes,
which SP checks to `1e-2` relative. Two bounds follow, each a row.

**D1. The ratio (NR).** SP allows the computed split `1e-2` relative error. The rounding is negligible when it uses at
most one hundredth of that budget: `|s_0| <= 1e-4 s_c`, where `s_0 = omega_hi / omega_lo - 1` without the Coriolis matrix
and `s_c = omega_b / omega_f - 1` the relative split with it, from the closed form. The inextensional form of ADR 0569 D3
(set S: `omega_0^2 = EI n^2 (n^2 - 1)^2 / (m R^4 (n^2 + 1))`, `b = 2 n Omega / (n^2 + 1)`, `d = (b^2 + omega_0^2 -
Omega^2)^(1/2)`, `omega_f = d - b`, `omega_b = d + b`) gives at `Omega_3`: `k = 2`: `omega_f = 108.29`, `omega_b =
264.68`, `s_c = 1.4442`; `k = 3`: `omega_f = 488.73`, `omega_b = 606.02`, `s_c = 0.2400` (rad/s; `EI = E t^3 / 12 =
2.0833`, `m = rho t = 3.925` per unit width, `omega_1 = 195.49`, `Omega_3 = 97.745`). The limits, rounded down: `1.44e-4`
(`k = 2`) and `2.4e-5` (`k = 3`). The inextensional form is within `1e-5` relative of the extensible root here (ADR 0569
RF2 checks that the two agree in the stiff limit; the membrane correction at this `R / t` is of order `(t / R)^2`),
which does not matter for a limit of this kind.

**D2. The largest frequency of the reduced problem, from the element matrices.** With `G = 0` the dense solver's skew
matrix `A = [[0, B], [-B^T, 0]]` has the singular values of `B = L_m^-1 L_k`, each twice, and `B B^T = L_m^-1 K L_m^-T`,
so `||A||_2 = omega_max`, the largest frequency of the reduced problem. A bound from first principles: for `K = sum_e
K_e`, `M = sum_e M_e` with each `M_e` positive definite on its element's unknowns, the Rayleigh quotient gives `lambda_max
<= max_e lambda_max(K_e, M_e)`, and for `K_e = sum_i K_i` a sum of semi-definite parts, `lambda_max(K_e, M_e) <= sum_i
lambda_max(K_i, M_e)`. The harmonic reduction restricts the quotient to a subspace (the doubled real form of the
Hermitian one), and the spin softening `- Omega^2 M_s` of set S only lowers it (`M_s` semi-definite). The Shell4 facets of
the band are exact rectangles (the two rows of nodes at the same angles), `a = 2 R sin(pi / 128) = 4.9082e-3`, `b = L =
5e-3`, no offsets, so the local matrices carry over by an orthogonal rotation. With `nu = 0`, `G = E / 2`, `kappa = 5/6`,
and the consistent mass on the bilinear functions (a 1D element of length `h` has `lambda_max = 12 / h^2` for the
stiffness of a derivative over the consistent mass):

- transverse shear `kappa G t int (gamma_w + gamma_theta)^2`: the rotation part. The tied `gamma_xz` takes `theta_y` at
  the mid-points of the two edges along `x` and is linear across; for a bilinear `theta = a(eta) + xi c(eta)`, `int
  theta(0, eta)^2 <= int theta^2`, so its quotient over the rotary mass `rho t^3 / 12` is at most `omega_ts^2 = 12 kappa
  G / (rho t^2) = 5.0955e14` (the uniform rotation reaches it); `gamma_yz` with `theta_x` the same. The deflection part:
  `12 kappa G / rho (1 / a^2 + 1 / b^2) = 1.0383e13`. By the Cauchy-Schwarz inequality the sum of the two parts has
  quotient at most the sum of the two: `5.2000e14`.
- membrane `t int E (u_x^2 + v_y^2) + (E / 2) (u_y + v_x)^2 <= t int E (u_x^2 + u_y^2 + v_x^2 + v_y^2)` over the mass
  `rho t`: `12 E / rho (1 / a^2 + 1 / b^2) = 2.4920e13`.
- bending, the same form with `E t^3 / 12` over `rho t^3 / 12`: `2.4920e13`.
- drilling `alpha G t int (theta_z - w_z)^2 <= 2 alpha G t int theta_z^2 + 2 alpha G t int w_z^2`, `w_z = (v_x - u_y) /
  2`, `alpha = 1e-3`: `24 alpha G / (rho t^2) + 12 alpha G / rho (1 / a^2 + 1 / b^2) = 1.2354e12`.

Sum: `5.7101e14`, so `omega_max <= 2.3896e7` rad/s; registered `omega_bar = 2.4e7` rad/s. For Shell3 the bound is not
derived term by term: its shear is the Shell4 shear times the stabilisation factor `t^2 / (t^2 + alpha h^2) <= 1` on the
same rotary inertia, which argues for a lower `omega_max`, but the tied field of the triangle and the smaller heights of
the triangles are not bounded here. So `omega_bar` is used for both kinds, and its premise is checked for each by the row
NW (the largest computed frequency at most `omega_bar`).

**D3. The rounding of the dense solver.** The dense solver reduces the real skew matrix `A` of order `mm = 2 n_q` by
orthogonal similarities (`skew_tridiagonal`) and finds the eigenvalues `+-i omega` of the tridiagonal (`tql`), a method of
the kind whose computed eigenvalues the LAPACK guide bounds by `|lambda^ - lambda| <= p(n) epsilon ||A||_2` for the
Hermitian matrix `i A` (page "Further Details: Error Bounds for the Symmetric Eigenproblem"). The forming of `B` (two
Cholesky factors and a triangular solve) adds errors of the same form: a congruence by a diagonal `D` scales both factors
to `D L` and leaves `B` unchanged, so its rounding is that of the problem scaled to a mass of unit diagonal, where the
stiffness has norm of order `omega_max^2` and the entries of `B` of order `omega_max`; a componentwise error of `n_q
epsilon` relative then moves a frequency by at most of order `n_q epsilon omega_max`. Registered: `p = mm`, the order of
`A`, which covers the reduction and the forming of `B` together (a linear growth, where the guide takes 1 in its
fragment), and `epsilon = 2^-52 = 2.2204e-16` (`f64::EPSILON`, twice the unit round-off). Each frequency is then within
`mm epsilon omega_bar` of its exact value, and the split of a double eigenvalue within twice that:

`|omega_hi - omega_lo| <= 2 mm epsilon omega_bar`.

The order: the coarse sector has `(n_c + 1)(n_a + 1) = 10` nodes with six unknowns, the two of the high side dependent on
the low side, doubled for a pair: `n_q = 2 * 6 * (10 - 2) = 96`, `mm = 192`, checked by the row NQ.

**D4. The absolute bound (NA).** Divided by the frequency the measure is relative to (`s_0 = omega_hi / omega_lo - 1`),
the closed form without the Coriolis matrix, set S: `omega_nc = (omega_0^2 - Omega_3^2)^(1/2)`, `169.30` (`k = 2`) and
`544.22` (`k = 3`) rad/s: `|s_0| <= 2 * 192 * 2.2204e-16 * 2.4e7 / omega_nc = 1.2087e-8` (`k = 2`) and `3.7602e-9` (`k =
3`); registered, rounded down, `1.2e-8` and `3.7e-9`, the same for both kinds. The estimate is the random-walk size
`(mm)^(1/2)` in place of `mm`: `8.7e-10` (`k = 2`) and `2.7e-10` (`k = 3`), margin `mm^(1/2) = 13.9`. NA is the tighter of
the two bounds; NR states the purpose (the split negligible beside the Coriolis split) and is met with room by any
rounding of the size D3 allows.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to
`E:\projects\cfd\w49i-work\f654-no-coriolis-limit-scratch\target` and `CARGO_BUILD_JOBS=8`, at the commit that adds the
mutation patch, by one script:

1. T-1: `cargo test -p rcfd-fem --release --test sa_ring_whirl_shells -- --nocapture --test-threads=1` (the three tests
   that are not ignored: ADR 0908's rows RF1 to DI3).
2. T-2: `cargo test -p rcfd-fem --release --test sa_ring_whirl_shells_no_coriolis -- --nocapture` (the new test: NQ, NW,
   NA, NR).
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

The rows of T-1 are ADR 0908's with its limits, sources, estimates and margins unchanged (its table, rows RF1 to DI3;
`Delta = 2 pi / (32 n_c)`): RF1 each `<= 1e-12`; RF2 each `<= 1e-8`; WF4 each `<= 0.25 (k Delta)^2`; WF3 each `<= 0.5 (k
Delta)^2`; OD4, OD3 each `abs(p - 2) <= 0.5`; SP4, SP3 each `<= 1e-2`; KA4, KA3 each `<= 1e-2` with amendment 1's backward
whirl number; DI4, DI3 as ADR 0908 states. The new rows and the rows of the defaults:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| NQ | a6 (control, premise of D3) | `unknowns` of each of the four whirl results | `== 96` | D3 (the count of the reduced unknowns) | `96` | 1 | code verification |
| NW | a6 (control, premise of D2) | the largest of `frequencies_all`, each of the four results | `<= 2.4e7` rad/s | D2 (the element bound `2.3896e7`, rounded up) | Shell4 at most `2.39e7`; Shell3 below it (D2) | `>= 1.004` | code verification |
| NA | a6 (control) | `abs(omega_hi / omega_lo - 1)` without the Coriolis matrix, both kinds | `<= 1.2e-8` (`k = 2`), `<= 3.7e-9` (`k = 3`) | LAPACK Users' Guide, "Further Details: Error Bounds for the Symmetric Eigenproblem" (`p(n) epsilon ||A||_2`), with `p = mm` (D3), `||A||_2 <= omega_bar` (D2), `omega_nc` (D4) | `8.7e-10`, `2.7e-10` | 13.9 | code verification |
| NR | a6 (control) | the same measure over the closed-form Coriolis split `s_c` | `<= 1.44e-4` (`k = 2`), `<= 2.4e-5` (`k = 3`) | the acceptance (split within `1e-2` relative), one hundredth of it (D1) | `6.0e-10`, `1.1e-9` relative to `s_c` | `1.7e5`, `2.2e4` | code verification |
| L | a7 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes | 1 | unchanged default output |
| G1 | a7 | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unchanged | passes | rule 3; ADR 0569 B2 | passes | 1 | unchanged default output |
| G2 | a7 | `cargo test -p rcfd-cli --release --test docs_site` | passes | rule 7; ADR 0569 B2 | passes | 1 | unchanged default output |
| S1 | a7 | `git diff 06fe2c50 --stat -- crates` at the end lists only the new test file and the new mutation patch | as stated | rule 3; tolerance table, "Bit-identity of default output" (no library byte changes) | as stated | 1 | unchanged default output |

The new test fails if any of NQ, NW, NA or NR misses, after printing every row (the `Record` form of the old file). No row
is of kind validation: the item claims no agreement with a measured case.

ADR 0569's B1 (every `rcfd-fem` test) is not run: rule 7 leaves the whole crate's integration tests to the lead's push
script and the full run. Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem`, `cargo clippy -p rcfd-fem
--release --all-targets -- -D warnings`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python
scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls: NQ, NW, NA and NR (the no-Coriolis control and its premises), RF1 and RF2 (the controls of the reference code).

MU1 to MU6 are ADR 0908's, with the texts and lines of its `mutate.py` (each an exact replacement of one occurrence on the
line named; the lines are those of 06fe2c50, the same as ADR 0908's) and the catchers it required:

| Id | Mutation (site) | Must be caught by (at least one of) |
|---|---|---|
| MU1 | `shell.rs` line 891: `[x, xw, wx, wxw]` becomes `[[[0.0; 3]; 3], xw, wx, wxw]` | SP, KA, DI |
| MU2 (committed by ADR 0908) | `shell.rs` line 891: the translation block negated (`sa_ring_whirl_shells.mutation.patch`) | DI |
| MU3 | `rotating/whirl.rs` line 1017: `2.0 * omega * v` becomes `omega * v` | SP, WF |
| MU4 | `shell.rs` line 755: `(density * t, density` becomes `(0.0 * density * t, 0.0 * density` | WF4 |
| MU5 | `shell.rs` line 677: `for c in 0..3 {` becomes `for c in 0..2 {` | WF4 (set F) |
| MU6 | `shell3.rs` line 779: `= mt * s * x[c][d];` becomes `= 0.5 * mt * s * x[c][d];` | SP3, KA3 |
| MU7 (new, committed) | `rotating/whirl.rs` line 1019: the zero `G` of the Coriolis option off, `vec![0.0; nq * nq]`, becomes the matrix of line 1017, every entry of `cd` times `2.0 * omega` (the option ignored) | NA, NR |

MU7 is the mutation the new control exists for: the Coriolis matrix present where it is asked to be absent. The new test
reaches line 1019 (Coriolis off, 96 unknowns, the dense branch, the default `WhirlSolver::Dense`). It is committed as
`crates/rcfd-fem/tests/sa_ring_whirl_shells_no_coriolis.mutation.patch` (made with `git diff`), first line `#
expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_ring_whirl_shells_no_coriolis
nc2_no_split_without_coriolis_derived_limit`. ADR 0908's committed patch (MU2) stays; both are checked to apply.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, with a git repository made there for `git diff --stat`, the source restored before the
next, all built in the copy's `target/mutation`; files written with `open(p, "w", newline="")`. The unmutated copy is
run first with ADR 0908's filter (`after_amendment_1`), as the harness control. MU1 to MU6 are run once each with
`cargo test -p rcfd-fem --release --target-dir target/mutation --test sa_ring_whirl_shells after_amendment_1 --
--nocapture --test-threads=1`; MU2 by `git apply` of its committed patch, and its first line's command as well. MU7 by
`git apply` of its committed patch, once with its first line's command run with `-- --nocapture`; its unmutated
counterpart is T-2. A mutation is caught by a row if that row prints `MISSED`, or if the test stops (a panic) inside the
computation of that row's measure before the row prints. A mutant that does not compile is not a run and is reported.
Every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 120000

(Expected done: every row of ADR 0908 held there on the same code, and the new rows have margins above 1 by D2 to D4.
No further registration expected. One heavy run: the first release build of `rcfd-fem`'s tests and of `rcfd-api` for G1
in a fresh target folder. No question. Bytes to read: the reading list 42000, the test file 20000, the library parts
40000, the netlib pages and the rest 18000.)

## Decision rule

- **done** for F-654: every row of T-1 (RF1 to DI3) and of T-2 (NQ, NW, NA, NR) holds in its single registered run with
  no amendment of this registration; the defaults bit-identical (L, G1, G2, S1); and each of MU1 to MU7 caught by at
  least one registered check as the mutation table requires.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 as an ignored
  `*_known_miss` record with its limit intact), a row met only after an amendment, a row not run, or a mutation not
  caught as required. A miss of NW or NQ is a miss of a premise of the limit and counts the same.
- **todo**: the checks could not be run (a test file does not compile).

## Open questions for the maintainer

None at registration.

## What is not covered

- What ADR 0569 lists under "Limits (what is not covered)" and ADR 0908 under "What is not covered": the rotary block and
  the layup coupling of the shell Coriolis matrix (F-657), the library's own centrifugal pre-stress of a free ring, `nu !=
  0`, the stationary frame, the sparse whirl solvers, split modes and whirl state with shells, the Shell4 ANDES membrane,
  warped facets.
- The ignored records of the old file (the two run-1 records of KA and `nc1_no_split_without_coriolis_known_miss`): kept,
  not run.
- A bound of `omega_max` for Shell3 term by term (D2): replaced by the row NW.
- ADR 0569's B1 (the whole crate): not run, as stated under "Checks".

## Addendum 1: results (2026-11-30)

Commits: the registration 7d0b6e5c (alone); the new test `sa_ring_whirl_shells_no_coriolis.rs`, ca5872a9; the committed
mutation MU7, 86220519 (the patch file only); this addendum with the proposal file. No library file and no existing test
changed, and nothing was amended. The registered runs T-1, T-2, L and G1, with fmt, clippy, S1 and the patch check, were
made once each at 86220519 by one script (log `f654-no-coriolis-limit-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| RF1 | each `<= 1e-12` | worst `2.2204e-16` | yes |
| RF2 | each `<= 1e-8` | worst `9.6034e-14` | yes |
| WF4 coarse | `2.41e-3` / `5.42e-3` (`k = 2` / `3`) | worst `2.0714e-3` / `2.8656e-3` | yes |
| WF4 fine | `6.02e-4` / `1.36e-3` | worst `5.0181e-4` / `6.9130e-4` | yes |
| WF3 coarse | `4.82e-3` / `1.08e-2` | worst `1.6943e-3` / `2.3485e-3` | yes |
| WF3 fine | `1.20e-3` / `2.71e-3` | worst `4.0857e-4` / `5.6431e-4` | yes |
| OD4 / OD3 | each `abs(p - 2) <= 0.5` | `p = 2.0439 .. 2.0515` / `2.0479 .. 2.0572` | yes |
| SP4 / SP3 | each `<= 1e-2` | worst `1.2703e-3` / `1.2678e-3` (coarse `k = 3`); fine `<= 3.08e-4` | yes |
| KA4 / KA3 | each `<= 1e-2` | worst `1.2703e-3` / `1.2679e-3`, both members | yes |
| DI4 / DI3 | as stated | every case `Forward` `tau = 1.000000`, `Backward` `tau = -1.000000`; `omega_3 / omega_b >= 2.036` / `1.9904` | yes |
| NQ4 / NQ3 | `== 96` | `96` in all four results | yes |
| NW4 | `<= 2.4e7` rad/s | `2.2804e7` (`k = 2`), `2.2803e7` (`k = 3`) | yes |
| NW3 | `<= 2.4e7` rad/s | `7.8890e6`, `7.9099e6` | yes |
| NA4 | `<= 1.2e-8` / `3.7e-9` | `8.8198e-10` / `1.9712e-10` | yes |
| NA3 | `<= 1.2e-8` / `3.7e-9` | `3.6067e-9` / `9.7049e-11` | yes |
| NR4 | `<= 1.44e-4` / `2.4e-5` | `8.8198e-10` / `1.9712e-10` | yes |
| NR3 | `<= 1.44e-4` / `2.4e-5` | `3.6067e-9` / `9.7049e-11` | yes |
| L | passes | `rcfd-fem --lib`: 17 passed, 1 ignored | yes |
| G1 | passes | `baseline_hashes`: 3 passed, 1 ignored (its own), the file unchanged | yes |
| S1 | the new test and patch only | `git diff 06fe2c50 --stat -- crates`: the two files, 194 insertions | yes |

T-1: 3 passed, 3 ignored (the records, not run); no row printed `MISSED`. T-2: 1 passed, 0.22 s. The Shell4 largest
frequency `2.280e7` is below the element bound `2.3896e7` of D2, as the bound requires (the thickness-shear term
`omega_ts = 2.257e7` alone is within 1 % of it). Shell3's largest frequency is about a third of Shell4's, as the
stabilisation factor of D2 suggested. The measured splits are below the bound of D4 by `3.3` (Shell3 `k = 2`) to `38`
(Shell3 `k = 3`); they are the same numbers as ADR 0908's run of the old record, on the same code, as expected. The
estimate of D4 (`8.7e-10`, `2.7e-10`) was low by a factor `4.1` for Shell3 `k = 2` and high elsewhere: the random-walk
size of D3 is not a bound; the registered limit is the bound. `python scripts/fmt_check.py rcfd-fem`: 387 target files
in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: exit 0. All 125 committed
`*.mutation.patch` files apply to the branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 86220519 with a git repository made in it, `mutate.py` in the scratch folder,
target `target/mutation` in the copy; `git diff --stat` showed the one changed file before each run; every mutant
compiled; the unmutated copy passed first, 2 passed; each run once; logs `mut_*.log`; the copy's `target` deleted
afterwards). Counts are the rows that printed `MISSED`:

| Id | Must be caught by (one of) | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 translation block zero | SP, KA, DI | WF, SP (`1.0`), KA (`1.0`), DI, OD, both kinds, every case | yes |
| MU2 translation block negated (committed, ADR 0908) | DI | DI4 and DI3, 24 cases each; nothing else moved; the patch's own command failed (exit 101) | yes |
| MU3 `G = Omega C` | SP, WF | WF (`0.244`), SP (`0.49996`), OD, both kinds; KA not (as ADR 0569 found) | yes |
| MU4 Shell4 spin softening zero | WF4 | WF4 (44 rows, `0.223`), OD4; Shell3 passed | yes |
| MU5 Shell4 geometric stiffness without the normal | WF4 (set F) | WF4 (24 rows, `0.277`), OD4; Shell3 passed | yes |
| MU6 Shell3 Coriolis halved | SP3, KA3 | WF3 (`0.244`), SP3 (`0.49996`), KA3 (`0.49996`), OD3; Shell4 passed | yes |
| MU7 Coriolis matrix kept with the option off (committed) | NA, NR | NA and NR, both kinds, both harmonics (`1.44` at `k = 2`, `0.240` at `k = 3`, the Coriolis split); NQ and NW unchanged; the patch's own command failed (exit 101) | yes |

**Deviations.** None in the runs. No check was run more than once; no limit, test or golden was changed. The unmutated
copy was run with ADR 0908's filter only, as registered; MU7's unmutated counterpart is T-2. G2 (`docs_site`) is run once
after this addendum is committed, so that it checks this file's final links; its result, with `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, is in the report to the lead.

What was not run: the ignored records of the old file (as registered); ADR 0569's B1, as stated under "Checks".

Size (actual): done; 0; 1; 0; 125000

**Decision by the registered rule: done.** Every row of T-1 (RF1 to DI3) and of T-2 (NQ, NW, NA, NR) holds in its single
registered run with no amendment; the defaults are bit-identical (L, G1, S1; G2 in the report); each of MU1 to MU7 is
caught as required. The old record `nc1_no_split_without_coriolis_known_miss` stays ignored with its limit `1e-10`
intact, as rule 2 holds a record.

### Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0909, 2026-11-30, done: ADR 0908's checks run again on main with no amendment, and the no-Coriolis control on limits derived before its run from the element matrices and the dense solver's rounding (largest frequency at most 2.4e7 rad/s, split at most 2 x 192 x eps x 2.4e7 / omega, 1.2e-8 and 3.7e-9, and 1e-4 of the Coriolis split); measured 3.6e-9 worst (Shell3 k = 2), largest frequency 2.28e7; every other row as in ADR 0908; baseline_hashes pass; seven of seven mutations caught (MU7 committed).

## Addendum 2: a defect of the table of checks (2026-11-30)

Found by `python scripts/process_report.py --check` after addendum 1, which reported "kind '' is not one of the four" for
the row NA. The source cell of row NA holds the norm bars of `p(n) epsilon ||A||_2` inside a code span, and those bars
split the table's cells, so the row is read with its source, estimate, margin and kind shifted. The row as meant, written
out here without a table: source, the LAPACK Users' Guide page "Further Details: Error Bounds for the Symmetric
Eigenproblem" (the bound `p(n) epsilon` times the 2-norm of `A`) with `p = mm` (D3), the 2-norm of `A` at most
`omega_bar` (D2) and `omega_nc` (D4); estimate `8.7e-10`, `2.7e-10`; margin `13.9`; kind code verification. The limits
of NA (`1.2e-8`, `3.7e-9`) are stated in their own cell and are unchanged; the run of addendum 1 used them as registered.
Nothing above this addendum is changed. For the lead: the line
`0909-f654-registration-no-coriolis-limit-derived.md: NA` in `docs/process/exceptions/registration-kind.txt`, as for
ADRs 0767 and 0806.
