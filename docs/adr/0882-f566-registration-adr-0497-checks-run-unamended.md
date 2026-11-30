# ADR 0882: F-566 registration: ADR 0497's checks of the broadband (Dirlik) fatigue rate from the spectral moments, run as registered with no amendment and a registered catcher of the gamma refusal

Status: **REGISTERED 2026-11-30, written before any code of F-566 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the numbers below are taken from ADR 0497's Addendum 1, not measured again (the arithmetic of G1 is
disclosed below). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f566-dirlik-fatigue-unamended.md` ([the brief](briefs/f566-dirlik-fatigue-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f566-dirlik-fatigue-unamended`,
at the brief's commit dc65b63b (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f566-dirlik-fatigue-unamended-scratch`. This is a further registration of roadmap item F-566;
its parent is [ADR 0497](0497-f566-registration-broadband-fatigue-dirlik-from-spectral-moments.md), whose checks it runs
again.

## The item and the lead's decision

The acceptance of F-566 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The broadband damage rate (formula registered from a cited source) reduces to the narrow-band rate of F-413 within 1 percent for a one-mode response at zeta = 0.01; for a two-mode response with well separated modes the counted damage of a synthesised Gaussian history (registered seed, 1e5 cycles, rainflow of F-413) lies within 10 percent of the broadband rate and the narrow-band rate is above it; the moments m0, m1, m2, m4 of RandomSolver feed it unchanged; a non-positive m0 or m2 is refused.

Its gap: "Mutation M10 (the gamma > 1 refusal) is not caught by any check. Checks C2 and C6 were met only after amendment
1, written after run 1 built the bar with all 40 modes. The ADR proposes done; the maintainer's call."

The lead's decision of 2026-11-29 (in the brief): ADR 0497's checks are run again on main, with C2 and C6 as its amendment
1 corrected them registered from the start, and M10 with a registered catcher: an existing refusal test on main if one
asserts that refusal, else a new test of that refusal registered as such before any run and with no amendment, as ADRs
0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the
recommended option always). ADR 0497's clauses are kept: **a1** the formula registered from a cited source; **a2** a
one-mode response at `zeta = 0.01`, broadband within 1 percent of narrow band; **a3** two well separated modes, the
counted damage of a synthesised Gaussian history (seed, `1e5` cycles, rainflow of F-413) within 10 percent of the
broadband rate; **a4** the narrow-band rate above it; **a5** the moments of `RandomSolver` feed it unchanged; **a6** a
non-positive `m0` or `m2` refused. What ADR 0497 lists as not covered is not this work's (the brief).

Disclosed: this run is not blind. ADR 0497's Addendum 1 gives the value of every check below on the same code (the
library of `fatigue.rs` and `random.rs` at the sites below is unchanged since; the later items F-589 and F-590 added
functions beside it), and it gives the cause of M10's survival. The point of this registration is that C2 and C6 run on
the one-mode basis from the start, and that M10 has a catcher named before the run.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0497 in full (the acceptance, the readings, the
method and the coefficients, the design and refusals, the arithmetic, the checks C1 to C9 and B1, the mutations M1 to M10,
the decision rule, amendment 1 and Addendum 1 with its diagnosis of M10); the test file on main
`crates/rcfd-fem/tests/sa_broadband.rs` in full (510 lines); the head and test names of
`crates/rcfd-fem/tests/sa_broadband_default_bits.rs` (93 lines); `crates/rcfd-fem/src/fatigue.rs` lines 28 to 152 (the
broadband section) and 252 to 258 (`positive`); `crates/rcfd-fem/src/random.rs` lines 216 to 256 (`Moments` and its
rate methods); the heads and the broadband calls of `sa_benasciutti_tovo.rs` (F-590, ADR 0524), `sa_random_stress_moments.rs`
and `sa_random_stress_default_bits.rs` (F-589, ADR 0516); [ADR 0878](0878-f671-registration-adr-0596-checks-run-unamended.md)
for the form; [the tolerance table](../process/tolerances.md); `verify_patch` of `scripts/push_main.py`; the list of the
96 committed `*.mutation.patch` files under `crates/*/tests/` (none for `sa_broadband`); the F-566 entry of the roadmap (by
a script).

A search of `crates/` for a test that asserts the gamma refusal itself: the only call that meets it is C7b's
(`sa_broadband.rs` line 482), which requires the substring `gamma` only; the coefficient-range refusal (`fatigue.rs`
lines 96 to 101) also prints `gamma`, which is why M10 survived. No test on main asserts the text `exceeds 1` of the
broadband key (the `exceeds 1` of `fatigue.rs` line 186 is the Benasciutti-Tovo key). So a new test is registered below
(G1), as the brief provides.

### Arithmetic before this registration (disclosed)

One script (`g.py` in the scratch folder, plain Python, not the library) evaluated ADR 0497's coefficient formulas, as
written in its "Formulas", on the moment sets of G1 with the gamma test absent (the state under M10):
`(m0, m1, m2, m4) = (4e-7, 4e-5, 5e-3, 1e-3)`: `gamma = 250`, `D1 = -1.99` (so the D1 refusal would fire, with the message
"Dirlik coefficient D1 ... (x_m ..., gamma ...)"); `m4 = m2^2/(m0 (1 + 1e-9)^2)` with the same `m0, m1, m2`: `gamma =
1.000000001`, `D1 = -0.1056` (likewise). So under M10 both sets are still refused, by a message that contains `gamma` but
not `exceeds 1`: G1 separates the two refusals by the text, and also by the absence of `Dirlik coefficient`. No other
number was computed.

## Design

No library change. The design is ADR 0497's (the Dirlik coefficients, `E[Z^m]`, the rate `sqrt(m4/m2) m0^(m/2) E[Z^m]/c`,
the methods of `Moments`, the refusals); the code is the library on main and the test files on main, none changed.

### The one new test (G1), registered as such

Every clause of the acceptance has a test on main (the table below gives the assertion of each). The refusal of
`gamma > 1` (ADR 0497 design, "`m1` or `m4` such that `gamma > 1 + 1e-12`") has none that tells it from the
coefficient-range refusal. A new test file `crates/rcfd-fem/tests/sa_broadband_gamma_refusal_f566.rs` (header `F-566
(ADR 0882)`, rule 12), using only the public API of main, with one test `g1_gamma_refusal_names_the_cauchy_schwarz_bound`
in the `Checks` form of `sa_broadband.rs` (each row printed with `met` or `MISSED`, one assertion at the end). A row
"refused by the gamma test" means: the call returns `Err(FemError::InvalidValue { key: "broadband", .. })` whose text
contains `gamma = m2/sqrt(m0 m4)` and `exceeds 1` and does not contain `Dirlik coefficient`. Its rows:

- G1a: `broadband_damage_rate(4e-7, 4e-5, 5e-3, 1e-3, 3.0, 1.0)` (`gamma = 250`, C7b's set) refused by the gamma test.
- G1b: the same moments refused by the gamma test through `dirlik_coefficients`, through `broadband_damage_rate_curve`
  on `SnCurve::power(3.0, 1.0)`, and through `Moments::broadband_damage_rate(3.0, 1.0)` of a `Moments::default()` whose
  four fields are set to them.
- G1c: `m4 = m2^2/(m0 (1 + 1e-9)^2)` with `m0, m1, m2 = 4e-7, 4e-5, 5e-3` (`gamma = 1 + 1e-9`, above the bound's
  `1 + 1e-12`) refused by the gamma test through `broadband_damage_rate`.
- G1d (positive control): the base moments of C7, `(4e-7, 4e-5, 5e-3, 116.0)` (`gamma = 0.734`), accepted by
  `broadband_damage_rate` with a finite positive rate, so that the test does not pass by refusing everything.

The test is written and committed after this registration and before any run; it is run first in the registered run.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`, after the
commits of the new test and of the mutation patch:

`cargo test -p rcfd-fem --release --test sa_broadband_gamma_refusal_f566 --test sa_broadband --test sa_broadband_default_bits -- --test-threads=1 --nocapture`

then once, together, the existing files that call the broadband rate (B2):

`cargo test -p rcfd-fem --release --test sa_benasciutti_tovo --test sa_random_stress_moments --test sa_random_stress_default_bits -- --test-threads=1`

and once each `cargo test -p rcfd-fem --release --lib` (B2) and `cargo test -p rcfd-api --release --test baseline_hashes`
(B1). Ignored tests are not run (rule 2 holds them): in `sa_broadband.rs` the record `c2_c6_solver_moments_feed_it_unchanged`
of ADR 0497 amendment 1 (the all-mode basis), in `sa_broadband_default_bits.rs` `print_base_digests`.

Every limit is ADR 0497's, unchanged; G1's are by construction (a refusal and its text). Estimates are ADR 0497's measured
numbers of its registered runs; margins are limit over estimate, or estimate over limit for a lower bound. The line is
that of the call that records the row in `sa_broadband.rs` (tests: T1 `c1_one_mode_reduces_to_narrow_band` line 180, T2
`c2_c6_one_mode_solver_moments_after_amendment_1` line 275, T3 `c2b_c3_c9_coefficients_and_density` line 346, T4
`c4_c5_two_mode_synthesised_history` line 394, T5 `c7_c8_refusals_and_scaling` line 452).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a2 | S (one mode, `zeta = 0.01`), `m = 3`: `rel(broadband, narrow band)` (T1, line 190) | `<= 1e-2` | the acceptance of F-566 | `6.60e-3` | 1.5 | code verification |
| C1b | a2 | the same, `m = 5` (T1, line 190) | `<= 1e-2` | the acceptance of F-566 | `6.99e-3` | 1.4 | code verification |
| C1x | a1, a2 | S: the ratio against `0.9933984349739842` (T1, line 192) | rel `<= 1e-5` | ADR 0497 C1x (its arithmetic 1) | `1.3e-10` | 7.7e4 | code verification |
| C2 | a1, a5 | bar B with the one-mode basis (`modal_analysis` with `ModalOptions::new(1)`, `ModalBasis::from_result`, `zeta = 0.02`) through `RandomSolver`: the ratio against `0.9888264677733556` (T2, line 315) | rel `<= 1e-5` | ADR 0497 C2 (its arithmetic 1, the integrals of ADR 0477) | `1.5e-10` | 6.7e4 | code verification |
| C2b | a1 | S at `zeta = 0.05` (negative `R`): the ratio against `0.9748167797070537` (T3, line 351) | rel `<= 1e-5` | ADR 0497 C2b | `5.3e-10` | 1.9e4 | code verification |
| C3 | a1 | Simpson (`2e5` intervals on `[0, 60]`) of `p` and of `Z^m p`, `m = 3, 5`, at S `zeta = 0.02`, against 1 and `amplitude_moment` (T3, lines 377 and 382) | rel `<= 1e-8` | ADR 0497 C3 | `3.7e-13` | 2.7e4 | code verification |
| C4 | a3 | T (50 and 150 Hz, `zeta = 0.02`): counted rate of the periodic synthesis (seed 20261114, `fs = 6000`, `N = 2^23`, `rainflow_periodic`, `miner`) against the broadband rate (T4, line 437) | rel `<= 1e-1` | the acceptance of F-566 | `6.21e-2` | 1.6 | code verification (a synthesised history) |
| C4b | a3 | closed cycles counted (T4, line 438) | `>= 1e5` | the acceptance of F-566 | `212925` | 2.1 | code verification |
| C5 | a4 | T: narrow band over broadband (T4, line 443) | `> 1` | the acceptance of F-566 | `1.195901` | 1.20 | code verification |
| C5b | a4 | T: narrow band over counted (T4, line 444) | `> 1` | ADR 0497 C5b | `1.125974` | 1.13 | code verification |
| C5c | neg. | T: narrow band over broadband minus 1 (T4, line 445) | `>= 0.10` | ADR 0497 C5c | `0.195901` | 1.96 | code verification |
| C6 | a5 | bar B one-mode moments: `Moments::broadband_damage_rate` and `narrow_band_damage_rate` bit-equal to the free functions on the fields (T2, lines 324 and 329) | equal bits | the acceptance of F-566 ("unchanged"); tolerance table, "Bit-identity of default output" | equal | 1 | code verification |
| C6b | a5 | T channel moments: the same for the broadband rate (T2, line 337) | equal bits | as C6 | equal | 1 | code verification |
| C7 | a6 | `m0` in `{0, -1, NaN, inf}`, `m2` in `{0, -1, NaN}`, `Moments::default()` refused, key `"broadband"`, the text naming the moment (T5, lines 457 to 475) | all | the acceptance of F-566 | all | 1 | code verification |
| C7b | a6 (wider) | `m4 <= 0`, `m1 < 0`, `m2^2 > m0 m4` (text `gamma`), `m = 0`, `c = 0`, a table curve, an endurance limit refused (T5, lines 476 to 499) | all | ADR 0497 C7b | all | 1 | code verification |
| G1 | a6 (wider) | the new test above: G1a, G1b, G1c refused by the gamma test, G1d accepted (`sa_broadband_gamma_refusal_f566`) | all | ADR 0497 design (the refusal `gamma > 1 + 1e-12`) | all | 1 | code verification |
| C8 | a1 | amplitude scaling `m_k -> k^2 m_k` gives `k^m`; frequency scaling `m_k -> s^k m_k` gives `s` (T5, lines 505 and 508) | rel `<= 1e-12` | ADR 0497 C8; tolerance table, "Same discrete problem by two routes" (rounding only) | `2.2e-16` | 4.5e3 | code verification |
| C9 | a1 | `D1 + D2 + D3 - 1` at S (`zeta = 0.02`) and T (T3, lines 359 and 367) | `<= 1e-15` | ADR 0497 C9 | 0 | unbounded | code verification |
| B1 | defaults | `sa_broadband_default_bits::b1_default_paths_unchanged` (line 89): the twelve digests of ADR 0497 B1; and `cargo test -p rcfd-api --release --test baseline_hashes` | equal; pass | rule 3; tolerance table, "Bit-identity of default output" | equal; pass | 1 | unchanged default output |
| B2 | defaults | the existing tests unedited and passing: `sa_benasciutti_tovo`, `sa_random_stress_moments`, `sa_random_stress_default_bits` and `rcfd-fem --lib` | pass | rule 3 | pass | 1 | unchanged default output |
| B3 | defaults | `git diff dc65b63b --stat -- crates` lists only the new test file and its mutation patch | as stated | rule 3 | as stated | 1 | unchanged default output |

Every aggregate is tested finite before its limit (`Checks::at_most`, `above`, `at_least`, lines 28 to 59). No row is of
kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the new file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls inside the tests, ADR 0497's: C5c (the broadband rate is resolved from the narrow-band one for T), C2b and C1b
(the sign of a negative `R`, the exponent 5); and G1d (the gamma test does not refuse admissible moments).

The mutations are ADR 0497's ten, written now against main (line numbers of dc65b63b). "Caught" means that a row it must
be caught by prints `MISSED`, or that the test holding such a row fails at an `unwrap` of the mutated call before the row
prints (recorded as such, with the line). ADR 0497's Addendum 1 found C3 blind to M5 (it integrates the coefficients it
tests) and C7b blind to M10 (both refusals print `gamma`); the lists below take those findings.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| M1 | `x_m` with `m0` for `m1`: `fatigue.rs` line 82 `m1 / m0` to `m0 / m0` | C1x, C2, C2b |
| M2 | cycle rate `sqrt(m2/m0)` for `sqrt(m4/m2)`: line 140 `(m4 / m2).sqrt()` to `(m2 / m0).sqrt()` | C1x, C2, C2b, C4, C5 |
| M3 | `R^m` for `abs(R)^m`: line 61 `self.r.abs().powf(m)` to `self.r.powf(m)` | C2b |
| M4 | `Gamma(1 + m)` in the Rayleigh terms: line 61 `gamma(1.0 + 0.5 * m)` to `gamma(1.0 + m)` | C1, C1x, C3, C4 |
| M5 | the factor 1.25 of `Q` dropped: line 95 `1.25 * ` removed | C1x, C2, C2b |
| M6 | `Moments::broadband_damage_rate` passes `m2` as `m1`: `random.rs` line 250 `self.m1` to `self.m2` | C6, C6b, C1, C2, C2b, C4 |
| M7 | the refusal of `m2` weakened to `m2 < 0`: line 77 replaced by `if !(m2.is_finite() && m2 >= 0.0) { return Err(invalid(BROADBAND, format!("moment m2 {m2:e} must be finite and >= 0"))); }` | C7 |
| M8 | `2^m` for `(sqrt 2)^m`: line 61 `std::f64::consts::SQRT_2.powf(m)` to `2f64.powf(m)` | C1, C1x, C3, C4 |
| M9 | `D3 = 1 - D1`: line 94 `1.0 - d1 - d2` to `1.0 - d1` | C3, C9 |
| M10 (committed, rule 16) | the Cauchy-Schwarz test removed: lines 84 to 89 (the block that refuses a non-finite `gamma` or `gamma > 1 + 1e-12`) removed | G1 |

M10 is committed as `crates/rcfd-fem/tests/sa_broadband_gamma_refusal_f566.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_broadband_gamma_refusal_f566
g1_gamma_refusal_names_the_cauchy_schwarz_bound`. It is the mutation ADR 0497's checks missed; committing it keeps the
push script watching that G1 still sees it.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). For each, `sa_broadband` and
`sa_broadband_gamma_refusal_f566` are run once with `--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that
print `MISSED` and the tests that fail are recorded. M10 is applied in the copy by `git apply` of the committed patch and
its first line's command run there as well. A mutant that does not compile is reported as not run, not as caught.
Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply
--check`).

## Size

Size (agent): done; 0; 0; 0; 80000

(Expected done: the library and `sa_broadband.rs` are those of ADR 0497's runs, whose corrected set-up met every row; G1
is a refusal by construction. No further registration. No heavy run: the test files ran in seconds in release; the
mutation builds rebuild `rcfd-fem` in one copy, ten times. No question for the maintainer expected beyond scope notes.
Bytes to read: the brief's 42415, the test file (about 20000), the library sites and ADR 0878.)

## Decision rule

- **done** for F-566: every clause (a1 to a6: every row C1 to B3, G1 included) holds in its registered run, with no
  amendment of this registration; the defaults are bit-identical (B1 to B3); and each of M1 to M10 is caught by at least
  one of the rows it must be caught by (M10 by G1).
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only
  after an amendment, a row not run, or a mutation not caught by a row it must be caught by (a mutant that does not
  compile counts as not caught).
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0497 lists under "Limits (not covered)": Gaussian stationary zero-mean stress, no mean-stress or non-Gaussian
  correction, the power-law curve only, no case-file key; the moments of a stress component (since added by F-589, ADR
  0516) and Benasciutti-Tovo (F-590, ADR 0524), whose files are run here only as part of B2.
- The recalled form of the Dirlik coefficients: ADR 0497 cites the thesis from memory, its details unverified, and
  corroborates the form by C1, C3 and C4 only. Checking the form against a published statement that was read is not this
  work's (a question of scope, for the addendum).

## Addendum 1: results (2026-11-30)

Commits: the registration 42401f14 (alone); the new test G1, e60a4e38 (the test file only, written after the registration
and before any run); the committed mutation M10, 0778821f (the patch file only); this addendum with the proposal file. No
library file and no existing test changed, and nothing was amended. The registered run, made once, at 0778821f (log
`f566-dirlik-fatigue-unamended-scratch/run1.log`): `sa_broadband` 5 passed, 0 failed, 1 ignored (the record of ADR 0497
amendment 1, not run); `sa_broadband_default_bits` 1 passed, 1 ignored (`print_base_digests`, not run);
`sa_broadband_gamma_refusal_f566` 1 passed. Every number below is the one that run printed; each of C1 to C9 equals ADR
0497's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | `<= 1e-2` | `6.601565e-3` (ratio `0.993398435`) | yes |
| C1b | `<= 1e-2` | `6.987945e-3` (ratio `0.993012055`) | yes |
| C1x | `<= 1e-5` | `1.302853e-10` | yes |
| C2 | `<= 1e-5` | `1.519707e-10` (one-mode basis, `f_1 = 1261.967247` Hz, ratio `0.988826467623`) | yes |
| C2b | `<= 1e-5` | `5.308017e-10` (ratio `0.974816779190`) | yes |
| C3 | `<= 1e-8` | `int p` `3.723688e-13`; `Z^3` `3.508305e-14`; `Z^5` `2.375877e-14` | yes |
| C4 | `<= 1e-1` | `6.210364e-2` (counted `9.527921724e-8`, broadband `8.970802210e-8`, variance over `m0` `0.99864`) | yes |
| C4b | `>= 1e5` | `212925` | yes |
| C5 | `> 1` | `1.195901` | yes |
| C5b | `> 1` | `1.125974` | yes |
| C5c | `>= 0.10` | `0.1959006` | yes |
| C6 | equal bits | broadband `3.442692942377065e-18` both; narrow band `3.48159465295516e-18` both | yes |
| C6b | equal bits | `8.970802210458567e-8` both | yes |
| C7 | all | all eight refused with key `broadband` and the moment named; the base moments accepted | yes |
| C7b | all | all eight refused as registered (`m2^2 > m0 m4` by the gamma text) | yes |
| G1 | all | G1a, the three G1b entries and G1c (`gamma = 1.000000001`) refused with `gamma = m2/sqrt(m0 m4) = ... exceeds 1`; G1d accepted, rate `9.226065629451279e-8` | yes |
| C8 | `<= 1e-12` | `1.110223e-16`; `2.220446e-16` | yes |
| C9 | `<= 1e-15` | 0; 0 | yes |
| B1 | equal; pass | `b1_default_paths_unchanged` passed; `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| B2 | pass | `sa_benasciutti_tovo` 5 passed (2 ignored records not run), `sa_random_stress_moments` 6, `sa_random_stress_default_bits` 1 (1 ignored); `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff dc65b63b --stat -- crates`: the new test file (71 lines) and its patch (18 lines) only | yes |

`python scripts/fmt_check.py rcfd-fem`: 386 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 97 committed `crates/*/tests/*.mutation.patch` files apply to 0778821f (`git
apply --check`).

**Mutations** (one `git archive` copy of 0778821f, `mutate.py`, target `target/mutation` in the copy, one `Compiling
rcfd-fem` per mutation in each log, so every mutant compiled; `mut_M*.log` in the scratch folder; each run once with
`--no-fail-fast`; the copy's source clean after the last):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| M1 | C1x, C2, C2b | T1, T2, T3 fail at the `unwrap` of the mutated rate (lines 184, 312, 349: the coefficients are refused); also T4, T5 (C7 base accepted `MISSED`), G1d | yes |
| M2 | C1x, C2, C2b, C4, C5 | C1x `5.81e-2`, C2 `0.107`, C2b `0.218`, C4 `0.455`; also C1, C1b | yes |
| M3 | C2b | C2b `9.00e-4`, alone | yes |
| M4 | C1, C1x, C3, C4 | C1 `3.48`, C1x `3.51`, C3 `0.778` and `0.972`, C4 `0.764`; also C1b, C2, C2b, C5, C5c | yes |
| M5 | C1x, C2, C2b | C1x `1.216e-5`, C2 `1.41e-4`, C2b `2.31e-3` (C3 blind, as ADR 0497 found) | yes |
| M6 | C6, C6b, C1, C2, C2b, C4 | T2 (C6, C6b) fails at the `unwrap` of the mutated method (line 312); T1, T3, T4 likewise (lines 184, 349, 398) | yes |
| M7 | C7 | C7 `m2 = 0` (refused instead by `Dirlik coefficient Q = NaN`), alone | yes |
| M8 | C1, C1x, C3, C4 | C1 `1.81`, C1x `1.83`, C3 `0.646` and `0.823`, C4 `0.624`; also C1b, C2, C2b, C5, C5c | yes |
| M9 | C3, C9 | T3 (C3, C9) fails at the `unwrap` of the mutated rate (line 349) before its rows; also T1, T2, T4, T5, G1d | yes |
| M10 | G1 | G1a, G1b (three), G1c `MISSED` (refused instead by `Dirlik coefficient D1 ... out of range`), alone; `sa_broadband` passes (C7b blind, as ADR 0497 found); the committed patch's own command in the copy exits 101 | yes |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`
are run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after
its commit).

What was not run: the ignored records of the files above (rule 2, as registered).

Size (actual): done; 0; 0; 0; 85000

**Decision by the registered rule: done.** Every row C1 to B3, G1 included, holds in the one registered run, with no
amendment of this registration; C2 and C6 ran on the one-mode basis from the start; the defaults are bit-identical (B1 to
B3); each of M1 to M10 is caught by a row it had to be caught by, M10 by G1, which this time was registered before the
run. F-566's acceptance is met clause by clause: one mode at `zeta = 0.01`, broadband within `6.60e-3` of narrow band
(limit `1e-2`); two modes, the counted damage of the synthesised history (seed 20261114, 212925 cycles) `6.21` percent
above the broadband rate (limit 10) and the narrow-band rate `19.6` percent above it; the `RandomSolver` moments feed it
in every bit; a non-positive `m0` or `m2` refused.

### Open questions for the maintainer

- Q1 (scope). ADR 0497 registered the Dirlik coefficients from a citation made from memory (T. Dirlik, PhD thesis,
  Warwick, 1985, details unverified); C1, C3 and C4 corroborate the form but do not verify it against a text that was
  read. Options: (a) leave it as ADR 0497 records it; (b) a follow-up item that reads a published statement of Dirlik's
  density (the thesis or an open review that restates it), records it with its locator in `docs/reference-data.d/`, and
  checks the coefficients of S and T against it; (c) reopen F-566. Recommended (b): the acceptance's "formula registered
  from a cited source" is met as ADR 0497 read it, and a source check is new work, not a gap of this item. Not taken
  here (rule 6: it changes scope).

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0882, 2026-11-30, done: ADR 0497's checks run again on main as registered, with C2 and C6 on the one-mode basis from the start and a new test G1 registered before the run as the catcher of mutation M10 (the gamma > 1 refusal), no amendment and no library change; one mode at zeta = 0.01, broadband over narrow band 0.99340 (m = 3) and 0.99301 (m = 5); two modes, the counted damage of the synthesised history (seed 20261114, 212925 cycles) 6.21 percent above the broadband rate and the narrow-band rate 19.6 percent above it; the RandomSolver and channel moments feed it in every bit; non-positive m0 or m2 refused; defaults bit-identical (baseline_hashes pass); ten of ten mutations caught (M10 by G1, committed as a patch).

## Sources read (2026-11-30)

Written by Claude Opus 5.5 after Addendum 1, because `python scripts/process_report.py --check` (section e) counted this
ADR among those that cite from memory; nothing above this heading was changed. This ADR makes no citation from memory of
its own: each place where it says "from memory" quotes ADR 0497's citation of the Dirlik thesis, and every value it uses
comes from ADR 0497's Addendum 1, its registered constants or the plain arithmetic disclosed above.

| citation | status | where | finding |
| --- | --- | --- | --- |
| T. Dirlik, PhD thesis, University of Warwick, 1985, as ADR 0497 names it (the coefficients `D1, D2, D3, R, Q` and the density `p(Z)`), quoted here only to say what ADR 0497 did | not a source | not opened in this work: this ADR takes no value from it, and the check of the form against a text that was read is open question Q1, option (b) | none: no value of this ADR rests on it; ADR 0497 has no "Sources read" addendum of its own |

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. The open question of scope: option (b). F-1013 reads a published statement of Dirlik's formula, records it in
   `docs/reference-data.d/` and checks the coefficients against it.

Merged at 383add34.
