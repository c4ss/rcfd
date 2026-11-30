# ADR 0919: F-1013 registration: Dirlik's broadband fatigue formula of F-566 checked against a published statement that was read

Status: **REGISTERED 2026-11-30, written before any code of F-1013 and before any run of its checks.** Before this text
nothing of F-1013 was written, compiled or run: the files and sources under "What was read" were read, and one script of
plain Python evaluated the source's formulas on the spectra chosen below (disclosed under "Arithmetic before this
registration"). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1013-dirlik-source-read.md` ([the brief](briefs/f1013-dirlik-source-read.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1013-dirlik-source-read`, at
the brief's commit 1eb376be (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1013-dirlik-source-read-scratch`. The formula under check is that of F-566,
[ADR 0497](0497-f566-registration-broadband-fatigue-dirlik-from-spectral-moments.md), whose checks were run again
unamended by [ADR 0882](0882-f566-registration-adr-0497-checks-run-unamended.md).

## The item

The acceptance of F-1013 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A published statement of Dirlik's formula (the coefficients D1, D2, D3, Q and R and the density of ranges) is read, recorded in docs/reference-data.d/ with its source, and each coefficient of the broadband rate of F-566 is checked against it to 1e-12 on at least three spectra; a mismatch is a defect, fixed in its own commit with a test that fails before it; every default unchanged.

Its clauses: **a1** a published statement of the coefficients `D1, D2, D3, Q, R` and of the density is read and recorded
in `docs/reference-data.d/` with its source; **a2** each coefficient of the rate of F-566 agrees with it to `1e-12` on at
least three spectra; **a3** a mismatch is a defect, fixed in its own commit after a test that fails before it; **a4**
every default unchanged.

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full; the F-1013 and F-566 entries of the roadmap (by a script);
ADR 0882 (its registration, design, checks, mutations, size, decision rule and the head of Addendum 1, for the form);
`crates/rcfd-fem/src/fatigue.rs` lines 1 to 152 (the module head and the broadband section: `DirlikCoefficients`,
`amplitude_moment`, `density`, `dirlik_coefficients`, `broadband_damage_rate`, `broadband_damage_rate_curve`) and 1000 to
1016 (`ln_gamma`, `gamma`); the test file `crates/rcfd-fem/tests/sa_broadband_gamma_refusal_f566.rs` and its mutation
patch (for the form); rows 15 to 17 of [the tolerance table](../process/tolerances.md); the fragment
`docs/reference-data.d/0796-F-886.part` and the folder's `README.txt` (for the form of a fragment); the proposal file of
ADR 0882 (for the form).

### The sources (fetched and read in this conversation, 2026-11-30)

1. **Source 1 (governing).** H. Sun, Y. Qiu, J. Li, J. Bai, M. Peng, "Novel models for fatigue life prediction under
   wideband random loads based on machine learning", arXiv:2311.07114v1, https://arxiv.org/abs/2311.07114 (PDF fetched
   from https://arxiv.org/pdf/2311.07114 and its pages 5 to 7 read as images; SHA-256 of the file `4946c744...0529`).
   Section 2.1, p. 5: Eq. 1, `lambda_m = int_0^inf omega^m G_X(omega) d omega` (one-sided, angular frequency); Eq. 2,
   `lambda_0 = sigma_X^2`; Eq. 3, `nu_P = (1/(2 pi)) sqrt(lambda_4/lambda_2)`; Eq. 4, `alpha_2 = lambda_2/sqrt(lambda_0
   lambda_4)`. Section 2.3.1, pp. 6 and 7: Eq. 7, the density of the rainflow amplitude `S`,
   `p_RFC(S) = (1/sigma_X) [ D1/Q e^(-Z/Q) + D2 Z/R^2 e^(-Z^2/(2 R^2)) + D3 Z e^(-Z^2/2) ]`, `Z = S/sigma_X`; Eq. 8,
   `x_m = (lambda_1/lambda_0) (lambda_2/lambda_4)^(1/2)`, `D1 = 2 (x_m - alpha_2^2)/(1 + alpha_2^2)`,
   `D2 = (1 - alpha_2 - D1 + D1^2)/(1 - R)`, `D3 = 1 - D1 - D2`, `Q = 1.25 (alpha_2 - D3 - (D2 R))/D1`,
   `R = (alpha_2 - x_m - D1^2)/(1 - alpha_2 - D1 + D1^2)`; Eq. 9, the damage per unit time on `N S^k = C` (S the
   amplitude, Eq. 6), `D_RFC = (nu_p/C) sigma_X^k [ D1 Q^k Gamma(1 + k) + (sqrt 2)^k Gamma(1 + k/2) (D2 R^k + D3) ]`.
   The paper attributes the model to Dirlik's thesis (its reference 6). No licence is stated on the abstract page; the
   file is not kept in the repository.
2. **Source 2 (corroborating, the density of ranges).** "On long-term fatigue damage estimation for a floating offshore
   wind turbine using a surrogate model", arXiv:2311.15411 (v2 the latest at the fetch; DOI 10.1016/j.renene.2024.120238;
   CC BY 4.0), https://arxiv.org/abs/2311.15411 (PDF from https://arxiv.org/pdf/2311.15411, pages 11 and 12 read as
   images; SHA-256 `bf30523e...ab9e37`). Section 2.4, p. 11: Eq. 9, `m_j = int_0^inf f^j G(f) df` (Hz); Eq. 10, the
   density of the stress range `S`, `p(S) = (1/(2 sqrt m0)) [ G1/Q e^(-Z/Q) + G2 Z/R^2 e^(-Z^2/(2 R^2)) + G3 Z e^(-Z^2/2) ]`,
   `Z = S/(2 sqrt m0)`, with `G1, G2, G3, Q, x_m, alpha_2` printed as source 1's `D1, D2, D3, Q, x_m, alpha_2` (in Hz
   moments) and `R` printed as `(alpha_2 - x_m - G1^2) (1 - alpha_2 - G1 + G1^2)`, a product where source 1 has a quotient;
   p. 12, Eq. 11, the damage with `nu_p = sqrt(m4/m2)` and the term `G2 |R|^b + G3`.
3. Not read: Dirlik's thesis (Warwick, 1985; no open copy found) and T. Dirlik and D. Benasciutti, "Dirlik and
   Tovo-Benasciutti spectral methods in vibration fatigue: a review with a historical perspective", Metals 11 (2021) 1333
   (open access, but the publisher's server refused the fetch, "Access Denied"). Nothing of either is used.

What the reading gives (from first principles, the change of variable): source 1's moments in `omega` are `lambda_k =
(2 pi)^k m_k` with source 2's (and the repository's) moments in Hz, so `x_m` and `alpha_2` are the same numbers in either
unit and `nu_P = sqrt(m4/m2)`. Source 2's range density is source 1's amplitude density under `S_range = 2 S_amplitude`
(`Z` is the same number). Source 1's `R` (a quotient) is used; source 2's printed product is recorded as a misprint, not
used. Where `R < 0`, source 1's term `D2 R^k` is not the moment of its own density (which depends on `R^2` only: `int_0^inf
Z^k (Z/R^2) e^(-Z^2/(2 R^2)) dZ = |R|^k (sqrt 2)^k Gamma(1 + k/2)`); source 2 prints `|R|^b`; the repository's
`amplitude_moment` uses `|R|^m` (ADR 0497). So the rate is checked against source 1's Eq. 9 where `R > 0` and against the
same equation with `|R|^k` where `R < 0` (row C5), and the difference of the literal `R^k` is shown by a control (X1).

Reading the code against source 1 symbol by symbol (before any run): `x_m`, `gamma` (= `alpha_2`), `D1`, the denominator
`den = 1 - gamma - D1 + D1^2`, `R = (gamma - x_m - D1^2)/den`, `D2 = den/(1 - R)`, `D3 = 1 - D1 - D2`, `Q = 1.25 (gamma -
D3 - D2 R)/D1` (`fatigue.rs` lines 82 to 95) are source 1's Eq. 8; `density` (lines 66 to 68) is the bracket of Eq. 7;
`broadband_damage_rate` (line 140) is Eq. 9 with `nu_P = sqrt(m4/m2)`, `sigma_X^k = m0^(k/2)`, `C = c`. No mismatch is
expected; the checks below decide it.

### Arithmetic before this registration (disclosed)

One script (`scripts/pre.py` in the scratch folder, plain Python, not the library) evaluated source 1's Eq. 8 on block
spectra (a one-sided `G(f)` constant `A` on `[f1, f2]` Hz, so `m_k = A (f2^(k+1) - f1^(k+1))/(k + 1)` summed over the
blocks), to choose five spectra that the library accepts (every coefficient in its range) and one with `R < 0`:

| Spectrum | Blocks `(f1, f2, A)` | `x_m` | `alpha_2` | `D1` | `D2` | `D3` | `Q` | `R` |
|---|---|---|---|---|---|---|---|---|
| P1 | `(10, 20, 1)` | 0.920203 | 0.937089 | 0.044797 | 0.077236 | 0.877967 | 0.055996 | 0.739489 |
| P2 | `(1, 100, 1)` | 0.651952 | 0.749110 | 0.116305 | 0.340214 | 0.543481 | 0.145381 | 0.564652 |
| P3 | `(10, 12, 1)`, `(90, 100, 0.05)` | 0.299590 | 0.470204 | 0.128572 | 0.661880 | 0.209549 | 0.160714 | 0.368835 |
| P4 | `(5, 6, 1)`, `(30, 33, 0.2)`, `(200, 220, 0.002)` | 0.110221 | 0.210448 | 0.126273 | 0.775446 | 0.098281 | 0.157841 | 0.124086 |
| P5 | `(10, 11, 1)`, `(30, 31, 0.01)` | 0.810009 | 0.824058 | 0.155963 | 0.035962 | 0.808075 | 0.194954 | -0.231934 |

Seven narrower candidates were evaluated in the same script to find P5 (all others had `R > 0`). No other number was
computed, and the library was not run.

## Design

No library change is expected. A new test file `crates/rcfd-fem/tests/sa_dirlik_source_f1013.rs` (header `F-1013 (ADR
0919)`, rule 12) uses only the public API of `rcfd_fem::fatigue`. It writes source 1's equations as the test's own
functions (transcribed from the page, not from the library), computes the moments of P1 to P5 by the block formula in
`f64`, and feeds the same four moments to both routes. `Gamma` on the test side is in closed form for the exponents used
(`Gamma(4) = 6`, `Gamma(6) = 120`, `Gamma(5/2) = 3 sqrt(pi)/4`, `Gamma(7/2) = 15 sqrt(pi)/8`), not the library's.
Each row is printed with its number and `met` or `MISSED`; one assertion at the end of each test (the `Checks` form of
`sa_broadband_gamma_refusal_f566.rs`). `rel(a, b) = |a - b|/|b|`, tested finite before its limit.

Two tests:

- `s1_coefficients_against_the_source`: rows C1 (below) and the control N1.
- `s2_density_moment_and_rate_against_the_source`: rows C2 to C5 and the control X1.

The reference values (the equations and their places in the sources) go in the new fragment
`docs/reference-data.d/0919-F-1013.part` (rule 4).

**If a row of C1 to C5 misses because the library differs from source 1** (a defect by clause a3), the registered path
is: the failing run is the run that fails before; the library fix is its own commit, in `fatigue.rs` only, changing only
the expression that differs; then the same registered command is run once more (run 2), and the decision is taken on run
2 with the run-1 miss recorded. This path is registered here and is not an amendment. A miss caused by the test's own
set-up is a miss (rule 2): recorded with its number, held as a `*_known_miss` record by an amendment, and the item partial.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`, after the
commits of the test file and of the mutation patch:

`cargo test -p rcfd-fem --release --test sa_dirlik_source_f1013 --test sa_broadband --test sa_broadband_gamma_refusal_f566 --test sa_broadband_default_bits -- --test-threads=1 --nocapture`

then once each `cargo test -p rcfd-fem --release --lib` and `cargo test -p rcfd-api --release --test baseline_hashes`.
Ignored tests are not run (rule 2 holds them).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a2 | P1 to P5: `x_m`, `gamma`, `D1`, `D2`, `D3`, `Q`, `R` of `dirlik_coefficients` against source 1 Eq. 8 (35 rows, `s1`) | `rel <= 1e-12` each | the acceptance of F-1013 | `<= 1e-15` (same operations in the same order) | `>= 1e3` | code verification |
| C2 | a1, a2 | P1 to P5: `density(z)/sqrt(m0)` against source 1 Eq. 7 at `S = z sqrt(m0)`, `z` in `{0.1, 0.5, 1, 2, 3, 5}` (30 rows, `s2`) | `rel <= 1e-12` each | the acceptance of F-1013; tolerance table, "Same discrete problem by two routes" (`1e-12` where only rounding separates) | `1e-15` | `1e3` | code verification |
| C3 | a1 | P1 to P5: the range density of source 2 Eq. 10 at `S = 2 z sqrt(m0)` (its `G1, G2, G3, Q` by its own printed formulas; `R` by source 1 Eq. 8) times 2 against `density(z)/sqrt(m0)`, the same `z` (30 rows, `s2`) | `rel <= 1e-12` each | as C2 | `1e-15` | `1e3` | code verification |
| C4 | a2 | P1 to P4 (`R > 0`), `k = 3, 5`: `amplitude_moment(k)` against the bracket of source 1 Eq. 9, and `broadband_damage_rate(m0, m1, m2, m4, k, c)` with `c = 1e12` against Eq. 9 with `nu_p = sqrt(m4/m2)`, `sigma_X = sqrt(m0)` (16 rows, `s2`) | `rel <= 1e-12` each | as C2 | `1e-14` (library `gamma` against the closed form) | `1e2` | code verification |
| C5 | a2 | P5 (`R < 0`), `k = 3, 5`: the same two against Eq. 9 with `abs(R)^k` for `R^k` (the derivation above; source 2 Eq. 11) (4 rows, `s2`) | `rel <= 1e-12` each | as C2 | `1e-14` | `1e2` | code verification |
| N1 | control | P1 to P5: source 1's `Q` with `1.25` replaced by `1.25 (1 + 1e-9)` differs from the library's `Q` (5 rows, `s1`) | `rel >= 1e-10` each | the construction (a change of `1e-9` must be seen by a `1e-12` check) | `1e-9` | 10 | code verification |
| X1 | control | P5, `k = 3`: the literal `D2 R^k` of source 1 Eq. 9 differs from the library's rate (1 row, `s2`) | `rel >= 1e-6` | the derivation above (with `R = -0.23`, `D2 = 0.036` the term changes sign) | `> 1e-3` | `> 1e3` | code verification |
| B1 | a4 | `sa_broadband_default_bits::b1_default_paths_unchanged` and `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | a4 | existing `sa_broadband`, `sa_broadband_gamma_refusal_f566` and `rcfd-fem --lib` unedited and passing | pass | rule 3 | pass | 1 | unchanged default output |
| B3 | a3, a4 | `git diff 1eb376be --stat -- crates` lists only the new test file and its mutation patch (or, on the defect path, also the `fatigue.rs` lines of the fix) | as stated | rule 3; the brief's owned files | as stated | 1 | unchanged default output |

The row of clause a1 that is not a test: the fragment `docs/reference-data.d/0919-F-1013.part` exists, names both
sources with their addresses and equation numbers, and states the coefficients as read (checked by reading it in the
addendum and by `docs_site`). No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` on the
proposal file, and `python scripts/process_report.py --check`. Each is made once; an output already shown is not made
again.

## Negative controls and planned mutations

Controls in the tests: N1 (the coefficient check sees a change of `1e-9`) and X1 (the rate check tells `|R|^k` from
`R^k`). Mutations, against `fatigue.rs` at 1eb376be; "caught" means a row it must be caught by prints `MISSED` or the
test holding it fails at an `unwrap` of the mutated call:

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| M1 (committed, rule 16) | `Q`'s factor: line 95 `1.25 *` to `1.3 *` | C1 |
| M2 | `R`'s denominator: line 91 `1.0 - g - d1 + d1 * d1` to `1.0 - g + d1 + d1 * d1` | C1 |
| M3 | `abs(R)^m` to `R^m`: line 61 `self.r.abs().powf(m)` to `self.r.powf(m)` | C5 |
| M4 | the Rayleigh term of scale 1: line 68 `(-0.5 * z * z).exp()` to `(-z * z).exp()` | C2, C3 |
| M5 | `x_m` without the square root: line 82 `(m2 / m4).sqrt()` to `(m2 / m4)` | C1 |

M1 is committed as `crates/rcfd-fem/tests/sa_dirlik_source_f1013.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_dirlik_source_f1013
s1_coefficients_against_the_source`. The mutations are applied by a script, one at a time, to one `git archive` copy of
the branch head in the scratch folder, the source restored before the next and `git diff --stat` shown before each
build, all built in the copy's `target/mutation`. For each, `sa_dirlik_source_f1013` is run once with `--no-fail-fast --
--test-threads=1 --nocapture`, and the rows that print `MISSED` and the tests that fail are recorded. M1 is also applied
by `git apply` of the committed patch and its first line's command run there. A mutant that does not compile is reported
as not run, not as caught. Every committed `crates/*/tests/*.mutation.patch` is checked to still apply (`git apply
--check`).

## Size

Size (agent): done; 0; 0; 1; 60000

(Expected done: the code was read against source 1 symbol by symbol and agrees. No further registration; no heavy run;
one question of scope expected, whether a secondary published statement suffices where Dirlik's thesis and the review of
2021 could not be read. Bytes: the rules, AGENTS.md, the brief, ADR 0882, the library section, two source pages each.)

## Decision rule

- **done** for F-1013: every clause holds in its registered run (C1 to C5, N1, X1, B1 to B3, and the fragment of a1),
  with no amendment of this registration (the defect path above is registered, not an amendment); the defaults are
  bit-identical (B1, B2, and B3 with no library change; on the defect path, B1 and B2 on run 2); and each of M1 to M5 is
  caught by a row it must be caught by.
- **partial**: otherwise: a row missed for a cause other than a library defect, a row met only after an amendment, a row
  not run, a mutation not caught (a mutant that does not compile counts as not caught), or a default that changed.
- **todo**: the test file could not be run.

## What is not covered

- Dirlik's own text (the thesis of 1985) and the review of 2021: not read (above). The check is against a published
  secondary statement; whether that meets "a published statement of Dirlik's formula" is put to the maintainer.
- The accuracy of Dirlik's model against counted damage (F-566's C4, ADR 0882) and the Benasciutti-Tovo rate (F-590).
- The library's `gamma` beyond the four closed forms used.

## Addendum 1: results (2026-11-30)

Commits: the registration 71a942d8 (alone); the test file 842707ae (written after the registration, compiled with
`--no-run` and not run before the registered run); the fragment `docs/reference-data.d/0919-F-1013.part` 2a46fd6f; the
committed mutation M1 0146db6c (the patch file only); after the run, 1bf3ad57, a type alias in the test file for
clippy (below); this addendum with the proposal file. No library file and no existing test changed; nothing was amended.

The registered run, made once at 0146db6c (log `run1.log` in the scratch folder): `sa_dirlik_source_f1013` 2 passed;
`sa_broadband` 5 passed, 1 ignored (the record of ADR 0497 amendment 1, not run); `sa_broadband_gamma_refusal_f566` 1
passed; `sa_broadband_default_bits` 1 passed, 1 ignored (`print_base_digests`, not run). 162 rows printed `met`, none
`MISSED`. No library defect was found, so the defect path of the design was not taken.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | `rel <= 1e-12` (35 rows) | 0 in all 35: the library's `x_m`, `gamma`, `D1`, `D2`, `D3`, `Q`, `R` equal source 1 Eq. 8 in every bit on P1 to P5 (e.g. P5 `R = -2.31934169668740947e-1`, `Q = 1.94954262627016817e-1`) | yes |
| C2 | `rel <= 1e-12` (30 rows) | max `1.964e-16` | yes |
| C3 | `rel <= 1e-12` (30 rows) | max `1.964e-16` | yes |
| C4 | `rel <= 1e-12` (16 rows) | max `3.078e-16` (e.g. P2 rate `k = 3`: `1.73652142120357516e-7` against `1.73652142120357543e-7`) | yes |
| C5 | `rel <= 1e-12` (4 rows) | max `5.025e-16` (P5, `abs(R)^k`) | yes |
| N1 | `rel >= 1e-10` (5 rows) | `1.000e-9` in all five | yes |
| X1 | `rel >= 1e-6` | `1.109e-3` (source 1's literal `R^3` on P5) | yes |
| B1 | pass | `b1_default_paths_unchanged` passed; `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| B2 | pass | `sa_broadband` 5, `sa_broadband_gamma_refusal_f566` 1 (as above); `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff 1eb376be --stat -- crates`: the new test file (204 lines at the run) and its patch (14 lines) only | yes |
| a1 (fragment) | exists, sources named | `docs/reference-data.d/0919-F-1013.part`: both sources with address, equation and page, the coefficients as read, source 2's misprinted `R` and source 1's `R^k` recorded | yes |

Rule 7 checks: `python scripts/fmt_check.py rcfd-fem` exit 0 (391 files). `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: **failed** at the first run with one lint, `clippy::type_complexity` on the type of
`SPECTRA` in the new test file (line 42). Corrected in 1bf3ad57 by `type Block = (f64, f64, f64)` (no other change);
clippy run again on 1bf3ad57: clean; fmt again: exit 0. The tests were not run again after 1bf3ad57: the alias does not
change any value. `cargo test -p rcfd-cli --release --test docs_site` (made at 0146db6c, before this addendum, which adds no
link): 2 passed. All 132 committed `crates/*/tests/*.mutation.patch` files apply to 0146db6c (`git apply --check`).

**Mutations** (one `git archive` copy of 0146db6c, `scripts/mutate.py`, target `target/mutation` in the copy; `git diff
--stat` showed `fatigue.rs | 2 +-` before each build and one `Compiling rcfd-fem` in each log, so every mutant compiled;
the copy clean after the last; logs `mut_M*.log`):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| M1 | C1 | C1 `Q` on P1 to P5, rel `4.000e-2` each; also C2 to C5 (79 rows `MISSED`) | yes |
| M2 | C1 | C1 `D2`, `D3`, `Q`, `R` (P1 `Q` rel `44.65`); both tests fail (40 rows `MISSED`, then a refused coefficient) | yes |
| M3 | C5 | C5 on P5, rel `1.107e-3` (`k = 3`) and `5.971e-5` (`k = 5`); X1 also `MISSED` (`1.6e-16`), as it should | yes |
| M4 | C2, C3 | C2 and C3, 30 rows each (P1 `z = 1` rel `0.356`) | yes |
| M5 | C1 | `s1` fails at the `unwrap` of `dirlik_coefficients` (line 134): `D1 = -0.875` refused on P1; `s2` likewise (line 154) | yes |

The committed patch applied by `git apply` in the copy, its `# expect-fail:` command run there: `s1` failed (5 rows
`MISSED`, exit 101), as required.

Deviations: the clippy fix after the run (above), a commit that changes no value and no limit. Not run: nothing
registered was left out. Size (agent), actual: done; 0; 0; 1; 70000.

**Decision by the registered rule: done.** Every row of C1 to C5, N1, X1 and B1 to B3 held in its one registered run,
with no amendment; the library is unchanged, so the defaults are bit-identical; M1 to M5 were each caught by a row they
must be caught by. The clippy correction is recorded above for the lead's judgement; it does not touch a registered row.

### Open questions for the maintainer

1. **Is a secondary published statement enough for "a published statement of Dirlik's formula"?** Dirlik's thesis has
   no open copy and the publisher refused the fetch of the review of 2021; the check is against Sun et al. (arXiv, 2023),
   corroborated by a second paper. Options: (a) accept it and close F-1013 as done; (b) hold F-1013 partial until the
   review of 2021 (open access) is read by someone who can fetch it, and run the same test against it; (c) ask for the
   thesis through a library. Recommendation: (a); the review can be added later as a further fragment without code, since
   the coefficients agree to every bit with a statement that was read. Not taken under rule 6, because it is a question
   of scope.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 0919, 2026-11-30, done: Dirlik's coefficients x_m, gamma, D1, D2, D3, Q, R of F-566 equal, in every bit on five block spectra, Eq. 8 of a published statement that was read (Sun et al., arXiv:2311.07114v1, pp. 5 to 7), and the density, E[Z^k] and rate agree with its Eqs. 7 and 9 and with the range density of arXiv:2311.15411 Eq. 10 to 5.1e-16 (abs(R)^k where R < 0, where the printed R^k is not the moment of the density); recorded in docs/reference-data.d/0919-F-1013.part; no defect, no library change; defaults bit-identical; five of five mutations caught (M1 committed).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the open question: option (a). The secondary published statements that were read suffice for done.

Merged at 6fd50e5c.
