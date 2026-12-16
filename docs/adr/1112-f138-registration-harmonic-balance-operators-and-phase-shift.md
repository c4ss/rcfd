# ADR 1112: F-138 registration: harmonic balance operators, the phase shift between passages and a Fourier phase-lag store, on a model problem

Status: **REGISTERED 2026-12-16, written before any code of F-138 and before any run of its checks.** Before this text
nothing of F-138 was written, compiled or run. Results go in the addenda at the end; nothing above them is changed after a
run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f138-harmonic-balance.md` ([the brief](briefs/f138-harmonic-balance.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f138-harmonic-balance`, base
`862fa34c492c8c331d1fed5177f596577d149643` (the brief's commit). Scratch folder
`E:/projects/cfd/w49i-work/f138-harmonic-balance-scratch`, cargo target folder `target` in it, used by this work alone.
This is a first registration of F-138; no ADR registered a check of F-138 before it (ADR 0757 names the item only).

Size (agent): partial; 2; 0; 2; 250000

## The item

The entry of F-138, read from `docs/roadmap.json` with a script (the item's record only). Status todo, deps F-126 and
F-060. Acceptance:

> A single-stage unsteady case reproduces the full-annulus time-accurate result within tolerance at a fraction of the cost

and, from the note ("Acceptance addition"):

> an oscillating flat-plate cascade gives aerodynamic damping versus interblade phase angle within 10 percent of published curves.

Clauses: **c1** a single-stage unsteady case reproduces the full-annulus time-accurate result within tolerance at a
fraction of the cost; **c2** an oscillating flat-plate cascade gives aerodynamic damping versus interblade phase angle
within 10 percent of published curves. The note's scope also lists aerodamping versus nodal diameter, generalised-force
outputs, interblade phase angle and phase-shifted methods.

**What this registration covers.** Neither clause can be run today: c1 needs a rotor and a stator joined by a transient
interface (F-126, in work at once in four parts, one of them the interfaces on the transient solver), and c2 needs an
unsteady flow solve about moving blades with phase-shifted pitchwise boundaries. This registration covers the parts that
need neither: the time-spectral operators of the harmonic balance scheme, the phase shift between passages in the
frequency and in the time domain (the Fourier method), and a pseudo-time driver, as one new module that nothing calls,
checked on closed forms and on a model problem (a scalar advected through an annulus of passages by a travelling
disturbance) that has the structure of c1: one passage with a phase-shifted boundary against the whole annulus marched in
time. It registers c1 and c2 themselves with their sources and limits (rows C1 and C2), not run here. By the brief's
rule the expected outcome is partial for F-138.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The entry of F-138 by a script. ADR 1087
in full (the form of a recent registration) and its proposal file; a partial proposal file (1094); the
[tolerance table](../process/tolerances.md) in full; `docs/reference-data.d/README.txt` and the fragment 0919;
`crates/rcfd-fv/src/lib.rs` (the module list, lines 5 to 62) and `crates/rcfd-fv/Cargo.toml`; the head of
`crates/rcfd-fv/tests/vof_dambreak_amg.rs` and its mutation patch (the form of a patch); the step names of
`.github/workflows/gate.yml`; `scripts/process_report.py`, section r. `rotor_interface.rs` and `mixing_plane.rs` were not
read: this work calls neither and changes neither.

## Sources read

Each was fetched on 2026-12-16 into the scratch folder (`src/`) and the places named were read from images of the pages.
None is a vendor's documentation. No copy is kept in the repository.

- **S1**: A. K. Gopinath and A. Jameson, "Time Spectral Method for Periodic Unsteady Computations over Two- and
  Three-Dimensional Bodies", AIAA Paper 2005-1220, 43rd AIAA Aerospace Sciences Meeting, Reno, January 2005 (the authors'
  copy at `aero-comlab.stanford.edu/Papers/gopinath.aiaa.05-1220.pdf`). Places used, section II.C, pages 4 and 5: the
  discrete Fourier transform of the `N` time levels of a period and its inverse, Eq. (4); the pseudo-spectral form
  `V D_t w^n + R(w^n) = 0`, Eq. (5); the definition of `D_t w^n` as the derivative of the Fourier sum (the unnumbered
  equation below Eq. (5)), its form as a matrix `d_n^j` acting on the time levels (printed for even `N`, with `cot`); the
  pseudo-time form `V dw^n/dt* + V D_t w^n + R(w^n) = 0` marched to a periodic steady state by an explicit multistage
  Runge-Kutta scheme (pages 4 and 5).
- **S2**: R. Srivastava, M. A. Bakhle, T. G. Keith Jr. and G. L. Stefko, "Phase-Lagged Boundary Condition Methods for
  Aeroelastic Analysis of Turbomachines - A Comparative Study", ASME Paper 99-GT-19, 1999, as reprinted in the final
  report of NASA grant NCC3-596 (NTRS document 20010038236, PDF pages 5 and 6, the paper's pages 1 and 2). Places used:
  the direct-store method of Erdos et al. (1977), which stores the flow at the passage boundary over an oscillation cycle
  and applies it with the lag of the interblade phase angle; the time-inclined method of Giles (1988); the
  shape-correction method of He (1989), in which "the variation of fluid properties over an oscillation cycle is
  decomposed into its Fourier coefficients and only the coefficients are stored" and "used later to regenerate the fluid
  properties as required"; the Fourier decomposition method of the paper, "based on the method proposed by He". The paper
  gives these in words, with no equation; the formulas of D3 and D5 below are derived here.
- **S3**: D. S. Whitehead, "Force and Moment Coefficients for Vibrating Aerofoils in Cascade", Aeronautical Research
  Council Reports and Memoranda No. 3254, HMSO, 1962 (the scan of `naca.central.cranfield.ac.uk/reports/arc/rm/3254.pdf`,
  from the Internet Archive's copy of 2007-07-14). Places used: the cases and the upwash, Eqs. (12) to (14), page 6 (pure
  translational motion of the blades normal to the chord with velocity `q e^(i omega t)`); the force
  `F = pi rho U c (q C_Fq + alpha U C_Falpha - w C_Fw)`, Eq. (21), page 8; the notation, pages 12 and 13 (`beta` the phase
  angle between adjacent blades, `lambda = omega c / U` the frequency parameter, `s` the spacing, `xi` the stagger, `F`
  positive upwards); section 5, page 11 (the tables were computed with `n = 6`, "the computational error does not exceed
  one unit in the fourth decimal place"); section 6, page 11 (bending flutter is controlled by the real part of `C_Fq`,
  the component of the force in phase with the velocity; the tables show it always negative, bending always damped);
  Table 2d, page 28 (`s/c = 1`, `xi = 45 deg`), the block `lambda = 1.0`.

Opened and not used as a source: NASA TM 103250 (Buffum and Fleeter, a measured oscillating cascade of biconvex
aerofoils; its flat-plate comparisons are figures); NACA TN 3263 (Mendelson and Carroll, the unstaggered cascade); ARC
R&M 3709 (Smith, the compressible flat-plate cascade; fetched, not read); the ASME paper GT2011-46367 (fetched, not read:
two of its authors are a vendor's staff, and nothing here needs it). Hall, Thomas and Clark (AIAA Journal 40(5), 2002,
doi:10.2514/3.15137), He (1990) and Giles (1988) could not be fetched (no open copy found); nothing is cited from them.

Classical four-stage Runge-Kutta is used for marching in time and in pseudo-time. No source for it was fetched; it is
cited from memory (rule 4: no source read), and what is used is stated in full: for `y' = f(t, y)` and a step `h`,
`k1 = f(t, y)`, `k2 = f(t + h/2, y + h k1/2)`, `k3 = f(t + h/2, y + h k2/2)`, `k4 = f(t + h, y + h k3)`,
`y+ = y + h (k1 + 2 k2 + 2 k3 + k4)/6`. Its amplification factor for `y' = z y / h` is
`g(z) = 1 + z + z^2/2 + z^3/6 + z^4/24`, the Taylor polynomial of `e^z`, so its error per step is `z^5/120` to leading
order; on the imaginary axis `|g(iy)|^2 = 1 - y^6/72 + y^8/576 <= 1` for `y^2 <= 8`. No check below rests on a stability
limit: a pseudo-time march that does not converge fails its test.

## Design

One new file `crates/rcfd-fv/src/harmonic_balance.rs` and one added line `pub mod harmonic_balance;` in
`crates/rcfd-fv/src/lib.rs` (between `pub mod gradient;` and `pub mod hx;`; the only change to an existing file of code;
without it the file is not part of the crate). Nothing that exists calls the module, no case key reaches it, no schema,
golden or hash table changes. The opt-in is the call of its public functions. Plain `f64` and `Vec`; no new crate, no
unsafe code. Errors are `Result<_, String>`.

**D1, time levels.** `HarmonicBalance::new(harmonics, omega)` with `K = harmonics >= 1` and `omega > 0` finite, else an
error. `N = 2K + 1` levels at `t_n = n T / N`, `T = 2 pi / omega`, `n = 0 .. N-1` (S1 Eq. (4) with odd `N`, so that the
harmonics `-K .. K` are all resolved and none is its own alias).

**D2, the time-derivative operator.** From S1 Eq. (4) and the definition of `D_t`: with
`w_hat_k = (1/N) sum_j w^j e^(-i k omega t_j)` and `w(t) = sum_{k=-K..K} w_hat_k e^(i k omega t)`,
`dw/dt(t_n) = sum_j w^j (1/N) sum_{k=-K..K} i k omega e^(i k theta_nj)`, `theta_nj = omega (t_n - t_j) = 2 pi (n - j)/N`.
The terms `k` and `-k` add to `i k omega (e^(i k theta) - e^(-i k theta)) = -2 k omega sin(k theta)`, so

    D_nj = -(2 omega / N) sum_{k=1..K} k sin(2 pi k (n - j) / N).

`derivative_matrix()` returns it, computed by this sum (S1 prints the closed form for even `N` only; the sum is its
definition and holds for odd `N`). It is exact for every signal whose harmonics are at most `K` (H1) and not for harmonic
`K + 1`: on the levels `cos((K+1) omega t_n) = cos(K omega t_n)` because `(K+1) 2 pi n/N = 2 pi n - K 2 pi n/N`, so `D`
gives `-K omega sin(K omega t_n)` where the derivative is `-(K+1) omega sin((K+1) omega t_n) = (K+1) omega sin(K omega
t_n)`; the difference is `(2K+1) omega sin(K omega t_n)`, `(2K+1)/(K+1)` times the largest derivative on the levels
(H1n: 1.75 for `K = 3`).

**D3, the phase shift.** The same Fourier sum evaluated with each harmonic `k` advanced in phase by `k sigma`,
`w_sigma(t_n) = sum_k w_hat_k e^(i k (omega t_n + sigma)) = w(t_n + sigma/omega)`, is, by the same pairing,

    S_nj(sigma) = (1/N) [1 + 2 sum_{k=1..K} cos(k (2 pi (n - j)/N + sigma))].

`shift_matrix(sigma)` returns it. Use: where the flow in the passage one pitch `P` further on is the flow here delayed by
the interblade phase angle `sigma`, `u(x, y + P, t) = u(x, y, t - sigma/omega)` (the phase-lagged condition of S2, page
1, written for a signal periodic in time), the value needed from below a passage's lower boundary is
`u(x, y - P, t) = u(x, y, t + sigma/omega)`: `S(sigma)` applied to the levels of the passage's own top row. Harmonic `k`
has the interblade phase angle `k sigma`.

**D4, coefficients.** `coefficients(w)` gives `a_0 = (1/N) sum_j w^j` and, for `k = 1..K`,
`a_k = (2/N) sum_j w^j cos(k omega t_j)`, `b_k = (2/N) sum_j w^j sin(k omega t_j)`, so that
`w(t) = a_0 + sum_k a_k cos(k omega t) + b_k sin(k omega t)` (S1 Eq. (4) in real form); `evaluate(coefficients, t)`.

**D5, the Fourier phase-lag store, for a march in time** (S2 pages 1 and 2: He's shape correction, the Fourier
decomposition method with one update per oscillation cycle). `FourierPhaseLag::new(harmonics, omega, values)` holds, for
each of `values` boundary values, the coefficients `a_0, a_k, b_k` in use (zero at first) and the sums of the period in
progress. `accumulate(t, dt, &values)` adds `v dt`, `v cos(k omega t) dt` and `v sin(k omega t) dt`;
`finish_period()` sets `a_0 = sum/T`, `a_k = 2 sum_c/T`, `b_k = 2 sum_s/T` and clears the sums (the rectangle rule over
one period, which for a periodic signal sampled at `M` equal steps is exact for harmonics below `M/2`);
`value(i, t, sigma) = a_0 + sum_k a_k cos(k (omega t + sigma)) + b_k sin(k (omega t + sigma))`, the stored signal at
`t + sigma/omega`. The time-inclined method of Giles and the direct store of Erdos are not written (not covered).

**D6, the pseudo-time driver** (S1 pages 4 and 5). `solve_pseudo_time(residual, u0, dtau, tolerance, max_iterations)`:
the unknown is `N` levels of `m` values; `residual(&levels)` returns `R` for all levels at once (so a boundary value may
depend on every level, as D3 needs); the driver marches `dU/dtau = -(D U + R(U))` by classical Runge-Kutta with the
fixed step `dtau` until the largest absolute entry of `D U + R(U)` is at most `tolerance`, and returns the levels, the
iteration count and that residual; an error if a value is not finite or `max_iterations` is reached.

**D7, the model problem**, written in the test file (it is not library code). A scalar `u` on `x in [0, 1]`, `y`
around a circumference 1 of `B = 4` passages of pitch `P = 1/4`: `u_t + cx u_x + cy u_y = 0`, `cx = 1`, `cy = 0.5`,
first-order upwind on `nx = 12` by `ny = 6` cells per passage (`hx = 1/12`, `hy = 1/24`):
`du_ij/dt = -cx (u_ij - u_(i-1)j)/hx - cy (u_ij - u_i(j-1))/hy`, the value left of the first column the inflow
`g(y_j, t) = cos(phi) + 0.4 cos(2 phi + 0.3)`, `phi = omega t - 2 pi m y`, `omega = 2 pi`, `m = 1` nodal diameter, so
`sigma = 2 pi m / B = pi/2` and `g(y + P, t) = g(y, t - sigma/omega)`. The annulus is periodic in `y` over its 24 rows.
The single passage has 6 rows and takes the row below its first from D3 (harmonic balance) or D5 (march in time).
`K = 2`: the problem is linear and its periodic state has the harmonics 1 and 2 of the inflow only. Four routes:

- **annulus, marched in time**: Runge-Kutta, `dt = T/8000`, 20 periods from `u = 0`, `g` at the stage times; sampled in
  the last period at the 5 level times (`8000/5 = 1600` steps apart). The transient of the semi-discrete system decays
  at the rate `cx/hx = 12` per unit time or faster (the upwind operator in `x` is lower bidiagonal with the diagonal
  `-cx/hx`, the operator in `y` is circulant with eigenvalues of real part at most 0, and the two commute), so after 20
  periods it is below rounding. Time error: the largest eigenvalue is `2 (cx/hx + cy/hy) = 48`, `48 dt = 0.006`, and the
  relative error of the periodic response is of the order `(0.006)^4/120 = 1e-11`, times a factor of order 1 to 10.
- **annulus, harmonic balance**: D6 on 288 cells by 5 levels, `dtau = 1/(K omega + 2 (cx/hx + cy/hy)) = 0.0165`,
  tolerance `1e-12`, at most 20000 iterations, from zero.
- **passage, harmonic balance**: D6 on 72 cells by 5 levels with D3, the same `dtau`, tolerance and cap.
- **passage, marched in time with D5**: Runge-Kutta, `dt = T/8000`, 20 periods from zero, the row below from
  `value(i, t, sigma)` at every stage, the top row accumulated at the start of each step, `finish_period` each 8000
  steps. Convergence of the store: a wrong stored value enters the first row and reaches the top row through 6 rows,
  each of which passes `(cy/hy)/(cx/hx + cy/hy) = 0.5` of it or less in the periodic state, so one update shrinks the
  error of a column by `0.5^6 = 1/64`, and a column depends only on the columns upstream of it; 20 updates leave nothing
  above rounding.

**D8, reference values of c2.** The block of S3's Table 2d read above goes in the new file
`docs/reference-data.d/1112-F-138.part` (rule 4): `C_Fq` for `s/c = 1`, `xi = 45 deg`, `lambda = 1.0` at
`beta/2 pi = 0.0 (0.1) 0.9`, real and imaginary parts as printed. Read from the image of the page: real parts -0.4261,
-0.5918, -0.7318, -0.8317, -0.8734, -0.8458, -0.7503, -0.6037, -0.4446, -0.3484; imaginary parts -0.2267, -0.2035,
-0.1558, -0.0913, -0.0232, 0.0345, 0.0662, 0.0559, -0.0118, -0.1368.

## Checks

New test file `crates/rcfd-fv/tests/harmonic_balance_f138.rs` (header naming ADR 1112 and F-138); each test prints its
numbers and `met` or `MISSED` before one assertion. No test is ignored and none is timed. "Relative" means the largest
absolute difference over all compared values divided by the largest absolute reference value.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | part (D2) | `h1_derivative_is_exact_for_resolved_harmonics`: `K = 3`, `omega = 2.5`, the signal `a_0 = 0.7`, `a = (1.0, -0.5, 0.25)`, `b = (0.3, 0.8, -0.6)`; `D w` against the derivative of the signal at the 7 levels | relative `<= 1e-9` | the tolerance table, row "Agreement with a closed form" (exact for the discrete problem) | 1e-14 | 1e5 | code verification |
| H1n | part (D2), negative control | `h1n_unresolved_harmonic_is_not_differentiated`: `K = 3`, `omega = 2.5`, `w = cos(4 omega t)`; `D w` against the derivative at the 7 levels | relative `>= 1.0` | the tolerance table, the rule of a negative control under its rows, with H1's row; D2 (the difference is 1.75) | 1.75 | 1.75 | code verification |
| H2 | part (D6) | `h2_linear_ode_closed_form`: `u' + a u = cos(omega t)`, `a = 3`, `omega = 2`, `K = 1`, `dtau = 0.1`, tolerance `1e-12`, cap 20000, from zero; against `(a cos(omega t) + omega sin(omega t))/(a^2 + omega^2)` at the levels | relative `<= 1e-9` | the tolerance table, row "Agreement with a closed form" (exact for the discrete problem) | 1e-12 | 1e3 | code verification |
| H3 | part (D6) | `h3_nonlinear_manufactured_solution`: `u' + u + u^3 = f`, `f` the left side of `u = 0.8 sin(omega t) + 0.3 cos(2 omega t)`, `omega = 1.5`, `K = 2`, `dtau = 0.1`, tolerance `1e-12`, cap 20000, from zero; against that `u` at the levels (it solves the collocated equations exactly; `u + u^3` is monotone, so they have one solution) | relative `<= 1e-9` | the tolerance table, row "Agreement with a closed form" (exact for the discrete problem) | 1e-12 | 1e3 | code verification |
| H4 | part (D6) | `h4_upwind_advection_closed_form`: `du_i/dt = -c (u_i - u_(i-1))/h`, 20 cells, `c = 1`, `h = 0.05`, inflow `cos(omega t)`, `omega = 2 pi`, `K = 1`, `dtau = 0.02`, tolerance `1e-12`, cap 20000, from zero; against `Re(r^(i+1) e^(i omega t_n))`, `r = (c/h)/(c/h + i omega)` | relative `<= 1e-9` | the tolerance table, row "Agreement with a closed form" (exact for the discrete problem) | 1e-12 | 1e3 | code verification |
| P1 | part (D3) | `p1_shift_advances_each_harmonic_by_its_phase`: H1's signal, `sigma = 0.9`; `S(sigma) w` against the signal at `t_n + sigma/omega` | relative `<= 1e-9` | the tolerance table, row "Agreement with a closed form" (exact for the discrete problem) | 1e-14 | 1e5 | code verification |
| A1 | part (D3, D6; the structure of c1) | `a1_passage_with_phase_shift_is_the_annulus`: D7, passage by harmonic balance against annulus by harmonic balance: passage 0 of the annulus, and passages 1 to 3 against `S(-p sigma)` of the passage's levels | relative `<= 1e-8` | the tolerance table, row "Same discrete problem by two routes" | 1e-11 | 1e3 | code verification |
| T1 | part (D2, D3, D6; the structure of c1) | `t1_passage_harmonic_balance_matches_time_accurate_annulus`: D7, passage by harmonic balance against passage 0 of the annulus marched in time, at the 5 level times of the last period | relative `<= 1e-8` | the tolerance table, row "Same discrete problem by two routes" (the same semi-discrete problem, the time error of the march below the limit by D7) | 1e-10 | 1e2 | code verification |
| F1 | part (D5; the structure of c1) | `f1_fourier_phase_lag_passage_matches_time_accurate_annulus`: D7, passage marched in time with the store against passage 0 of the annulus marched in time, at the 5 level times of the last period | relative `<= 1e-8` | the tolerance table, row "Same discrete problem by two routes" | 1e-11 | 1e3 | code verification |
| E1 | part (D1) | `e1_bad_arguments_are_refused`: `harmonics = 0`; `omega = 0`, negative, infinite, NaN; a level count other than `N` given to the driver | 6 of 6 errors | rule 1 (the design, D1 and D6) | 6 of 6 | 1 | code verification |
| G1 | defaults | `git diff --name-status 862fa34c492c8c331d1fed5177f596577d149643 <head>` names only: `crates/rcfd-fv/src/harmonic_balance.rs` (A), `crates/rcfd-fv/src/lib.rs` (M; `git diff` of it shows one added line and none removed), the test file and its mutation patch (A), `docs/reference-data.d/1112-F-138.part` (A), this ADR (A) and `docs/roadmap/proposals/1112-F-138.json` (A) | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |
| R1 | defaults; every row above | the one full gate run on GitHub of the brief (below): every test this work added is in its test logs as `ok`, and its set of failed tests holds no test that is not failed in the base run 49646095945 (at c7260ba40); `baseline_hashes` among the tests so judged | as stated | the brief (the registered rule of the run); rule 3; the tolerance table, row "Bit-identity of default output" | as stated | 1 | unchanged default output |
| C1 | c1 | not run in this registration. A single passage of each row of a single-stage case (the stage of F-126's public compressor case) by harmonic balance with phase-shifted pitchwise boundaries and a transient rotor-stator interface, against the same case on the full annulus marched in time to its periodic state: the time mean and the amplitude and phase of the first blade-passing harmonic of the blade force of each row and of the mass flow; cost as cell-levels times iterations against cells times steps | relative `<= 2 %` of each; cost ratio `<= 0.5` | the tolerance table, rows "Agreement with a result on a known front or optimum" and "Run time or memory, as a budget" (a ratio where a speed-up is the claim); open question 1 | not made | not made | solution verification |
| C2 | c2 | not run in this registration. Flat plates, `s/c = 1`, `xi = 45 deg`, bending normal to the chord at `lambda = omega c/U = 1.0`, incompressible limit, one passage with the phase shift `beta`: the aerodynamic damping `-Re(C_Fq)`, `C_Fq = F/(pi rho U c q)`, at `beta/2 pi = 0.0 (0.1) 0.9` against S3 Table 2d (D8) | relative `<= 10 %` at each of the 10 angles | the acceptance (c2); S3 Table 2d, page 28 | not made | not made | solution verification |

C1 and C2 are registered so that their sources and limits stand before any run; the registration that runs them repeats
them with its case and may only tighten them. A row of kind validation (rule 14) is not claimed: S3 is a computed
table, not a measurement, and c2 says "published curves".

**The registered run.** Locally only `cargo check`, fmt and clippy of `rcfd-fv`, the new test file, and each mutation
against its named test, with `CARGO_BUILD_JOBS=2` and the scratch `target`; these local runs are not the registered run
and their numbers are reported as local. The registered run is one full gate on GitHub, made once on the final head:
`git push origin HEAD:refs/heads/gate/f138-harmonic-balance`, `gh workflow run gate.yml --ref
gate/f138-harmonic-balance -f os=windows-latest -f shards=4`, waited for, its jobs, `gate-*` artifacts and logs read, then
`git push origin --delete gate/f138-harmonic-balance`. The measured numbers of H1 to F1 and E1 are the lines the tests
print in the gate's log if it keeps them, else `ok` or `FAILED` from the gate with the numbers of the local run named
as local. The rule of R1 is the brief's: a failed test outside the base's set is this work's miss until shown otherwise,
with the evidence.

Then: `python scripts/fmt_check.py rcfd-fv` (or `cargo fmt -p rcfd-fv --check`), `cargo clippy -p rcfd-fv --all-targets
-- -D warnings`, `python scripts/roadmap_proposals.py check --start 1184`, `python scripts/process_report.py --check`
(only a generated file that is not current may fail it), and a script that checks every link of this ADR.

## Negative controls and mutations (rule 16)

Negative controls: H1n and E1.

Mutations, each on its own copy of the head in the scratch folder (`mut1112/<id>/`), applied by a script with a guard
that the mutated text is present once, then one run of the named test. **Caught** means: the test compiled and its line
`test <name> ... FAILED` is in the output with a non-zero exit.

| Id | Mutation (in `harmonic_balance.rs`) | Named catcher |
|---|---|---|
| M1 | D2: the factor `k` left out of the sum of `derivative_matrix` | H1 `h1_derivative_is_exact_for_resolved_harmonics` |
| M2 | D3: `sigma` not multiplied by `k` in `shift_matrix` (`cos(k theta + sigma)`) | P1 `p1_shift_advances_each_harmonic_by_its_phase` |
| M3 | D5: `finish_period` sets `a_k` and `b_k` to `sum/T`, not `2 sum/T` | F1 `f1_fourier_phase_lag_passage_matches_time_accurate_annulus` |
| M4 | D6: the term `D U` left out of the pseudo-time residual | H2 `h2_linear_ode_closed_form` |

M2 is committed as `crates/rcfd-fv/tests/harmonic_balance_f138.mutation.patch` (made with `git diff`), its first line
`# expect-fail: cargo test --release -p rcfd-fv --test harmonic_balance_f138 -- p1_shift_advances_each_harmonic_by_its_phase`.

## Decision rule

Done for the registered part if every clause of the part holds in the registered run with no amendment (H1, H1n, H2, H3,
H4, P1, A1, T1, F1, E1 `ok` in the gate's log), the defaults are bit-identical (G1, R1) and each of M1 to M4 is caught
by its named catcher; partial otherwise. F-138 itself stays partial whatever this part gives, since C1 and C2 are not
run: it is done only when its whole acceptance is met. The verdict of this registration for F-138 is therefore partial,
and the addendum says whether the registered part is done by this rule.

## Not covered

- c1 and c2 themselves (rows C1 and C2): a harmonic balance or phase-shifted solve of the flow equations of any solver
  of the repository; the coupling of blade rows of different pitch (the frequencies a row sees from its neighbour, the
  interface between rows in the frequency domain); non-reflecting inlets and outlets.
- The time-inclined method of Giles and the direct store of Erdos; more than one base frequency; an even number of time
  levels; a store updated more than once per period.
- Aerodamping versus nodal diameter, generalised-force outputs and work per cycle (the note's scope): they need c2's
  solve.
- A case key, a CLI or MCP option, the schema: nothing reaches the module but a call. Cost: no timing is registered.
- A measured case (rule 14, kind validation).

## Open questions for the maintainer

1. **The tolerance of c1** ("within tolerance", no number in the acceptance). Options: (a) 2 % on the time mean and the
   first-harmonic amplitude and phase of blade force and mass flow, cost ratio at most 0.5 in cell-levels times
   iterations (row C1; the tolerance table's rows for a known result and for a speed-up); (b) 1 %; (c) a limit per
   quantity set by the maintainer when F-126's case exists. Recommendation: (a), fixed again by the registration that
   runs it. Not taken here, since nothing of C1 is run and the choice sets the scope of the item's acceptance (rule 6).
2. **The published curves of c2.** Options: (a) Whitehead's incompressible table, S3 Table 2d, bending, `lambda = 1`
   (row C2, D8): open, tabulated to four places, read; (b) the compressible flat-plate cascade of Smith (R&M 3709),
   which needs a compressible phase-shifted solve and a Mach number to fix; (c) both. Recommendation: (a) first, (b) as
   a later row once the compressible solver carries the method. Not taken as a change of the acceptance: C2 registers
   (a) as the comparison this item will run unless the maintainer says otherwise.
3. **The added line in `crates/rcfd-fv/src/lib.rs`** (`pub mod harmonic_balance;`). The brief gives this work new files;
   a new module cannot be part of the crate without that line. It is registered here (G1) and named in the report as
   the one shared file changed; the lead may place it differently at the merge.

## Addendum 1 (2026-12-16): results

The code is commit `be1f8beb4`, the committed mutation `5f2494cada16b9d843b1177ab1547e8e1a9712d0`. The registered run is
the full gate run **49806774205** on GitHub at `5f2494cad` (windows-latest, 4 shards), made once; its `gate-*` artifacts
were read and the branch `gate/f138-harmonic-balance` was deleted from origin afterwards. The gate's log keeps only `ok` or
`FAILED` for a passing test, so the numbers below are those of the one local run of the test file (release, before the
gate, on `be1f8beb4`'s tree) and are named local.

| Id | Limit | Gate run 49806774205 | Local number | Met |
|---|---|---|---|---|
| H1 | relative `<= 1e-9` | ok | 3.858e-16 | met |
| H1n | relative `>= 1.0` | ok | 1.750 | met |
| H2 | relative `<= 1e-9` | ok | 1.133e-12 (92 pseudo-time steps) | met |
| H3 | relative `<= 1e-9` | ok | 2.047e-13 (145 steps) | met |
| H4 | relative `<= 1e-9` | ok | 6.325e-14 (182 steps) | met |
| P1 | relative `<= 1e-9` | ok | 9.032e-16 | met |
| A1 | relative `<= 1e-8` | ok | 7.129e-16 (360 against 1440 unknowns, 277 steps each) | met |
| T1 | relative `<= 1e-8` | ok | 7.239e-14 | met |
| F1 | relative `<= 1e-8` | ok | 4.303e-11 | met |
| E1 | 6 of 6 errors | ok | 6 of 6 | met |
| G1 | the named paths only | not a gate check | against the base at `5f2494cad`: `harmonic_balance.rs` (A), `lib.rs` (M, 1 line added, 0 removed), the test file and its patch (A), the `.part` (A), this ADR (A); the proposal follows with this addendum | met |
| R1 | every added test `ok`; no failed test outside the base's | 10 of 10 added tests `ok`; 6857 passed, 5 failed lines, 4 distinct failed tests; three are the base's (`b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`, `z3c_solid_files_accepted_and_no_violation`); one is not: `rcfd-project` `write_new_f998` `n3_negative_control_a_shared_plain_write_is_read_partially`; `baseline_hashes` `cavity_paths_match_registered_hashes` ok | | **missed** as written (one failed test outside the base's set) |
| C1 | 2 %, cost ratio 0.5 | not run | | not run |
| C2 | 10 % at 10 angles | not run | | not run |

**The failed test outside the base's set.** `n3` (ADR 0834, F-998) is a negative control of a race on Windows: readers
hammer a file while a plain write creates it and at least one must read it partially; in this run
`Counts { full: 102, partial: 0, sharing: 0, absent: 209, other: 0 }`, no partial read in 311. It passed in the base run.
Evidence that it is not this work's: `rcfd-project` depends on `rcfd-core` alone (`cargo tree -p rcfd-project` holds no
`rcfd-fv`), the test file uses `rcfd_project` and `std` only, and this work changes no file outside `rcfd-fv` and `docs`
(G1). It was not run again. By the registered rule it is recorded as a miss of R1, with this evidence that it is a race of
that test and not an effect of this work; the lead decides whether R1 is thereby shown otherwise.

**Mutations**, each on its own `git archive` copy of `5f2494cad` in the scratch folder (`mut1112/<id>/`), one run each:

| Id | Named catcher | Result |
|---|---|---|
| M1 | H1 | caught: `h1_derivative_is_exact_for_resolved_harmonics ... FAILED`, exit 101, relative 4.762e-1 |
| M2 | P1 | caught: `p1_shift_advances_each_harmonic_by_its_phase ... FAILED`, exit 101, relative 9.318e-1 |
| M3 | F1 | caught: `f1_fourier_phase_lag_passage_matches_time_accurate_annulus ... FAILED`, exit 101, relative 3.634e-1 |
| M4 | H2 | caught: `h2_linear_ode_closed_form ... FAILED`, exit 101, relative 7.422e-1 |

Local: `cargo fmt -p rcfd-fv --check` clean and `cargo clippy -p rcfd-fv --all-targets -- -D warnings` clean (a first
run of each failed before the code's commit: line breaks, and four public items without a doc comment; corrected before
the commit). `roadmap_proposals.py check` and `process_report.py --check` are run after this addendum and reported.

Deviations: (1) M4 was applied as a factor `0.0` on the `D U` term, not as a removal of the loop (the same effect);
(2) the copies of the mutations shared the scratch `target`; (3) the head after the gate differs from the gate's head by
this addendum and the proposal file only (documents). Not run: C1, C2; `docs_site` locally (the gate ran it before this
addendum; the links of this ADR were checked by a script).

Size (actual): partial; 2; 0; 3; 260000.

**Decision by the registered rule.** Every clause of the part held in the registered run (H1 to E1 `ok`), G1 is met and
each of the four mutations was caught, but R1 is missed as written, so the registered part is **partial** by the letter
of the rule; if the lead takes the evidence on `n3` as showing otherwise, the part is done. F-138 is **partial** in
either case: C1 and C2 are not run.

## Open questions for the maintainer

Questions 1 to 3 above stand as written (the tolerance of c1, recommendation 2 % and a cost ratio of 0.5; the curves of
c2, recommendation Whitehead's Table 2d first; the added line in `lib.rs`, recommendation keep it). No further question.

## For the lead: roadmap entries

> Status of F-138: partial.

> Note: ADR 1112, 2026-12-16, partial: rcfd_fv::harmonic_balance (new, nothing calls it) gives the time-spectral derivative and phase-shift operators, a pseudo-time driver and a Fourier phase-lag store; on a model annulus of 4 passages one passage with the phase shift equals the annulus (7e-16) and the annulus marched in time (7e-14 by harmonic balance, 4e-11 by the store), 10 of 10 tests ok in gate run 49806774205, 4 of 4 mutations caught, one failed test outside the base's set (rcfd-project n3, a race); the acceptance's two comparisons are registered with sources and not run.

> Gap: Missing: both acceptance comparisons. ADR 1112 holds the operators, the phase shift and the Fourier store on a scalar model problem only. Not yet: a harmonic balance or phase-shifted solve of the flow equations; blade rows of different pitch across a transient interface (needs F-126); the single-stage case against the full annulus (C1, 2 % proposed, tolerance open); the flat-plate cascade damping against Whitehead R&M 3254 Table 2d within 10 % (C2); aerodamping outputs; a case key.

## Sources read (2026-12-16)

Added after the results, because `python scripts/process_report.py --check` names an ADR that cites from memory without
this addendum. It changes no check, limit, code or result. The classical Runge-Kutta scheme, cited from memory in the
registration, was then read in an open source: NIST Digital Library of Mathematical Functions, section 3.7(v),
"Runge-Kutta Method", first-order equations (`https://dlmf.nist.gov/3.7`, fetched 2026-12-16), Eq. (3.7.18)
`w_(n+1) = w_n + (k_1 + 2 k_2 + 2 k_3 + k_4)/6 + O(h^5)` and Eq. (3.7.19) `k_1 = h f(z_n, w_n)`,
`k_2 = h f(z_n + h/2, w_n + k_1/2)`, `k_3 = h f(z_n + h/2, w_n + k_2/2)`, `k_4 = h f(z_n + h, w_n + k_3)`. These are the
formulas stated in the registration (there with `k` not multiplied by `h`) and the ones the code and the tests use. The
page was read through a fetch tool's text of it, not from an image.
