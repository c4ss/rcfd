# ADR 1150: F-983 registration: the random response and the harmonic stress of shells

Status: **REGISTERED 2026-12-16, written before any code of F-983 and before any run of its checks.** Before this text
nothing of F-983 was written, compiled or run; the code and documents under "What was read" were read, and the arithmetic
under "Arithmetic before this registration" was done with one scratch script (`estimate.py` in the scratch folder, numpy,
no rcfd). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f983-shell-random-and-harmonic-stress.md` ([the brief](briefs/f983-shell-random-and-harmonic-stress.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f983-shell-random-and-harmonic-stress`, base `0f060bf39564766c0ab196215671c1075fe3beb2` (the brief's commit). Scratch
folder `E:/projects/cfd/w49i-work/f983-shell-random-and-harmonic-stress-scratch`, its `target` folder the cargo target of
this work alone. Parent: [ADR 0798](0798-f630-registration-shells-on-the-linear-dynamic-paths.md) (F-630), whose second
follow-up this item is; the random response is that of [ADR 0477](0477-f417-registration-random-vibration-by-modal-superposition.md) (F-417).

Size (agent): done; 0; 0; 1; 250000

## The item

The acceptance of F-983, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. RandomSolver takes Shell4 and Shell3, and the stress of a harmonic response of a shell is given by its resultants: a strip against the closed form of one mode under a flat spectrum, and the stresses against shell::stresses of the real and the imaginary part within 1e-12; models without shells keep their bits.

Clauses: **a0** every limit registered here; **a1** `RandomSolver` takes Shell4 and Shell3; **a2** a strip against the
closed form of one mode under a flat spectrum; **a3** the stress of a harmonic response of a shell is given by its
resultants, against `shell::stresses` of the real and of the imaginary part within 1e-12; **a4** models without shells
keep their bits. The entry's prerequisite F-630 is done; the item was issued on the maintainer's instruction of
2026-12-16 (the brief).

## What was read

In full: `AGENTS.md`, `docs/process/agent-rules.md` (version 6), the brief, ADR 0798. Of `crates/rcfd-fem/src`:
`random.rs` lines 920 to 1313 (`Excitation`, `RandomRequest`, `RandomResponse`, `RandomSolver`), `harmonic.rs` lines 380
to 610 (`HarmonicResponse`, `HarmonicResponse::stress`, `HarmonicStress`, `HarmonicOptions`, `HarmonicSolver::new`) and its
list of public functions, `shell.rs` lines 1790 to 1960 (`ShellStresses`, `stresses`), `recover.rs` lines 36 to 130 and
285 to 300 (the integration-point field and its element loop), `mass.rs` `rigid_motions`, `thermal.rs`
`temperature_field`. Of ADR 0477: lines 40 to 60 (the readings), 80 to 90 (one mode, force) and 128 to 134 (arithmetic 5),
and the rows S1x and M1 of its table. `docs/reference-data.d/0000-base.part` line 1915 (`I_0(10)`) and line 2126 (`s_1`,
as cited by ADR 0798). Of the tests: `sa_random.rs` lines 1 to 210 and 519 to 542; `sa_shells_linear_dynamics_f630.rs`
lines 1 to 60, 336 to 535 (the strip and its helpers) and 1690 to 1760 (its X3 rows of the random response and of the
stress of a response). The [tolerance table](../process/tolerances.md). The gate runs 49811001639 and 49646095945 by
`gh run view` (head and conclusion only).

## What is there now (at the base)

- `RandomSolver::new(model, basis, options)` refuses a model with a Shell4 or Shell3 block when `options.shells` is set,
  `NotYetSupported` naming "a follow-up of ADR 0798" (ADR 0798 D5). The refusal is asserted by the existing test
  `x3_refusals_with_the_option_corrected` of `sa_shells_linear_dynamics_f630.rs` (lines 1719 to 1724). Without the option
  it builds the `HarmonicSolver`, which refuses shells in its static correction and takes them without it.
- `HarmonicResponse::stress` and `DirectHarmonic::stress` recover the stress at integration points; for a shell the
  placeholder element refuses. The same X3 test asserts both refusals (lines 1725 to 1739).
- `shell::stresses(model, displacement)` gives the resultants and the surface stresses of every Shell4 and Shell3 element.
- The random stress (`RandomRequest::stress`) uses the integration-point field as well, so a shell model's stress request
  is refused there.

## Design

Both parts are additive: no existing function changes, so a call that does not ask for the new capability runs the same
lines (a4). The existing tests are not edited (rule 2), which is why the refusal of `RandomSolver::new` stays (open
question 1).

**D1 (the random response of shells).** `RandomSolver::with_shells(model, basis, options)` in `random.rs`: the solver of
`RandomSolver::new` without the refusal of ADR 0798 D5, its `HarmonicSolver` built with `options.clone().shells(true)` so
the static correction takes Shell4 and Shell3 by the check of ADR 0798 D1. `response` is unchanged: the modal channels of
ADR 0477 D6 do not depend on the element kind (the gains are `phi_r[e] (phi_r^T p)`, the residual that of the static
correction). The drilling rotations are unknowns like the others (ADR 0798 D6). A stress request on a model with shells
stays refused by the integration-point field (as for a harmonic response); a random covariance of the resultants is not
this registration (open question 2). The base excitation is taken by the same lines (`rigid_motions` gives the
translations of the shell nodes and zero rotations); it is not checked by a row here ("What is not covered").

**D2 (the harmonic stress of shells by their resultants).** `HarmonicResponse::shell_stresses(model)` in `harmonic.rs`,
returning `HarmonicShellStresses { re, im }`, each a `Vec<(usize, ShellStresses)>` in element order: for the real part
`shell::stresses(model, re)` less `shell::stresses(model, 0)`, component by component (membrane, bending, shear, top,
bottom; the element and its axes are those of the part), and the same for the imaginary part. This is the reading of
`HarmonicResponse::stress` ("the stress is affine in the displacement; a thermal strain of the model is removed") for the
resultants; for a model without a temperature field `shell::stresses(model, 0)` is zero and the parts are
`shell::stresses` of `re` and of `im` themselves. The resultant at a time is `Re((re + i im) e^{i omega t})` per component.
It serves both solvers, since `DirectHarmonic` and `HarmonicSolver` return the same `HarmonicResponse`.

Files: `crates/rcfd-fem/src/random.rs` (D1), `crates/rcfd-fem/src/harmonic.rs` (D2); new
`crates/rcfd-fem/tests/sa_shells_random_harmonic_stress_f983.rs` and its `.mutation.patch`; this ADR; the proposal
`docs/roadmap/proposals/1150-F-983.json`. No other file.

## Closed forms

**K1, one mode under a flat force spectrum** (ADR 0477, "One mode, force", lines 82 to 88). For a mass-normalised mode
`phi` with eigenvalue `lambda = omega_n^2`, modal damping ratio `zeta`, a load pattern `p` with a flat one-sided spectrum `G`
on `[0, R f_n]` and an output equation `e`, the response has the gain `a = phi[e] (phi^T p)` and
`m_0 = G f_n a^2 I_0(R)/lambda^2`, `I_0(R) = int_0^R dr/((1 - r^2)^2 + (2 zeta r)^2)`. `I_0(10) = 39.26957079652609` at
`zeta = 0.02` (`docs/reference-data.d/0000-base.part`, line 1915; ADR 0477 arithmetic 5). This is ADR 0477's row M1 with a
shell strip in place of the bar.

**K2, the same with the continuum mode.** The Euler-Bernoulli cantilever (ADR 0798 C1): `omega_1 = s_1^2 sqrt(E I/(rho A))/L^2`,
`s_1 = 1.875104068711961`, shape `W(x) = cosh bx - cos bx - c (sinh bx - sin bx)`, `c = (cosh s_1 + cos s_1)/(sinh s_1 + sin s_1)`,
`b = s_1/L`. The mass-normalised tip value is `phi_L^2 = W(L)^2/(rho A int_0^L W^2 dx)`; with the tip force `P` shared over
the tip edge and the deflection constant across the width (`nu = 0`), `a = phi_L^2 P`, so
`m_0 = G f_1 (P phi_L^2)^2 I_0(10)/omega_1^4`. The integral is computed in the test by composite Gauss-Legendre (40 points on
each of 50 intervals); the script gives `int W^2 = L` and `W(L) = 2` to rounding.

## The models

**Strip S(n)** of ADR 0798: `L = 1`, `b = 0.125`, `t = 0.01` m, `E = 2e11`, `nu = 0`, `rho = 7850`, `n x n/8` square cells, Shell4, or
Shell3 with each cell `(a, b, c, d)` cut into `(a, b, c)`, `(a, c, d)`; root edge clamped in six components; node sets `root`,
`tip`. The tip force `P = 1` N is shared over the tip edge in the ratio 1/2, 1, ..., 1, 1/2. The expansion coefficient of the
material is `1.2e-5` 1/K where a row says so (it has no effect without a temperature field). Modal options of ADR 0798
amendment 1, item 3 (`ResidualTest::Backward`, tolerance 1e-12, subspace 24, 1000 iterations).

**The sine load**: `f_j = sin(1.3 j + 0.2)` on every equation `j` of a node not in `root`, zero on the root's.

**Hex8 bar** (no shells): `hex_box([0; 3], [1, 0.1, 0.08], [16, 2, 2])`, `E = 2.1e11`, `nu = 0.3`, `rho = 7850`, `xmin` clamped in
three components, the load 1 in y at the node `(1, 0.1, 0.08)` (the model of `sa_random.rs`, `cantilever`).

## Arithmetic before this registration

`estimate.py` (numpy): the two-node Timoshenko beam with linear `w` and `theta`, one-point shear (factor 5/6), consistent mass
`rho A`, `rho I`, the estimate of ADR 0798 (for `nu = 0` the Shell4 strip has this beam as its solutions constant across the width;
Shell3 by the same beam with its shear divided by `1 + 0.1 l^2/t^2`, `l = sqrt(2) h`, an approximation). It reproduces the
measured `f_1` errors of ADR 0798 F1 (Shell4 4.09e-4, 5.33e-5, 3.60e-5). The error of `phi_L^4/omega_1^3` (to which `m_0` of K2 is
proportional) against Euler-Bernoulli:

| | n = 16 | n = 32 | n = 64 |
|---|---|---|---|
| Shell4: `f_1`; `phi_L^2`; `m_0` | 4.09e-4; 3.89e-4; -4.50e-4 | 5.33e-5; 3.72e-5; -8.55e-5 | -3.60e-5; -5.18e-5; 4.4e-6 |
| Shell3 (approximate): the same | 4.60e-5; 2.63e-5; -8.53e-5 | -3.75e-5; -5.35e-5; 5.5e-6 | -5.87e-5; -7.45e-5; 2.7e-5 |

The errors of `f_1` and `phi_L^2` partly cancel in `m_0`; without the cancellation the bound `3 |e_f| + 2 |e_phi|` is
2.4e-4 (Shell4) and 2.2e-4 (Shell3) at n = 32. That bound is the estimate of R2 below. The quadrature of the random response
on its grid has the error `-1.10e-7` of `I_0(10)` at refinement 1 (ADR 0477 arithmetic 4), the estimate of R1.

## Checks (limits fixed now)

"rel" of two complex or real vectors over a model is, as in ADR 0798, the largest absolute difference over the unknowns of
one kind (translations; rotations) divided by the largest value of the reference of that kind, the larger of the two. For
the resultants, "rel" is taken per group (membrane forces, moments, shear forces, top stresses, bottom stresses): the largest
absolute difference over the elements and the group's components divided by the largest absolute value of the reference in
that group, the largest over the groups; the element numbers and the axes must be equal bits. A NaN misses. Tolerance rows:
T-bit ("Bit-identity of default output"), T-two ("Same discrete problem by two routes"), T-closed ("Agreement with a closed
form").

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | a1, a2 | S(32), Shell4 and Shell3: `RandomSolver::with_shells` on a basis of one mode (`modal_analysis`), `ModalDamping::Ratio(0.02)`, static correction off; `Excitation::force` of the tip force with `Spectrum::flat(0, 10 f_1, 1)`, `f_1` of the basis; output the z translation of the first tip node: `m_0` against K1 with the basis's `lambda_1`, `phi_1`; relative | 1e-5 | ADR 0477 row M1 (the same check on a bar) | 1.1e-7 | 90 | code verification |
| R2 | a2 | the runs of R1: `m_0` against K2 (Euler-Bernoulli); relative | 1e-3 | T-closed (exact only for the continuum) | 2.4e-4 | 4 | code verification |
| R3 | a1 | S(16), Shell4 and Shell3: `with_shells` on a basis of four modes, `Ratio(0.02)`, the static correction on (the default); the sine load with `Spectrum::flat(0, 10 f_1, 1)`; every equation an output: the density `psd[e]` at each quadrature node `f` against `abs(x_e)^2` of a `HarmonicSolver` built separately on the same basis with `HarmonicOptions::new(Ratio(0.02)).shells(true)`, `x = response(sine load, 2 pi f)`; rel over the nodes (denominators the largest `abs(x)^2` of each kind over the nodes) | 1e-8 | T-two | 1e-13 | 1e5 | code verification |
| R4 | a1 | the solver of R3 with `RandomRequest::stress(true)`: refused (an error), as the stress of a harmonic response of a shell | an error | the design (D1); the X3 row of ADR 0798 for the harmonic stress | an error | n/a | code verification |
| H1 | a3 | S(16), Shell4 and Shell3: `DirectHarmonic` with `shells(true)` and `LossFactor::Constant(0.05)` on `all`, the sine load at `0.5 omega_1` of C1: `shell_stresses(model)` against `shell::stresses(model, re)` and `shell::stresses(model, im)`; rel per group, and the element numbers and axes equal | 1e-12 | acceptance of F-983 | 0 | n/a | code verification |
| H2 | a3 | the responses of H1 with the model given, after the solve, a temperature field `10 + 5 x` K (reference 0) and the expansion `1.2e-5`: `shell_stresses` against `shell::stresses(model, part) - shell::stresses(model, 0)` per component; rel per group | 1e-12 | acceptance of F-983 | 0 | n/a | code verification |
| H3 | a3 | the responses of H1 (no temperature field) at `omega t` = pi/6, pi/2, 2 pi/3, 5 pi/4: `re cos(omega t) - im sin(omega t)` of `shell_stresses` against `shell::stresses(model, x_re cos(omega t) - x_im sin(omega t))`; rel per group | 1e-12 | acceptance of F-983 | 1e-15 | 1000 | code verification |
| B1 | a4 | the existing tests in the registered gate run, unedited: every test of rcfd-fem and rcfd-api, among them `sa_random.rs`, `sa_random_cross.rs`, `sa_random_stress_moments.rs`, `sa_random_cross_default_bits.rs`, `sa_random_stress_default_bits.rs`, `sa_broadband.rs`, `sa_shells_linear_dynamics_f630.rs`, `sa_shells_linear_dynamics_bits_f630.rs`, `solid_case_part2_f435.rs` and `baseline_hashes` | pass (by rule G) | rule 3; T-bit | pass | n/a | unchanged default output |
| B2 | a4 | the Hex8 bar, a basis of three modes, `Ratio(0.02)`, static correction on: `RandomSolver::new` and `RandomSolver::with_shells`, the same force excitation (`Spectrum::flat(0, 10 f_1, 1)`), every translation of the loaded node an output and the stress requested: frequencies, weights, densities, moments and every stress covariance equal bits | equal bits | T-bit | equal | 1 | unchanged default output |
| N1 | controls | NC1 to NC3 below | as stated | tolerance table, the sentence on negative controls | as stated | n/a | code verification |
| G | all | the one registered full gate on GitHub on the final head (below) | rule G | the brief | met | n/a | code verification |
| Q | process | `cargo fmt -p rcfd-fem -- --check` (on Windows, if it cannot start for the length of the command line as in ADR 0798 amendment 1 item 6, `rustfmt --check` of each changed file, and the gate's fmt step); `cargo clippy -p rcfd-fem --all-targets -- -D warnings`; `python scripts/roadmap_proposals.py check --start 1199`; `python scripts/process_report.py --check`; the links of this ADR checked by a script | clean; only a generated file not current may fail the process report | rule 7 | clean | n/a | code verification |

No row is of kind validation: the acceptance claims no agreement with a measured case. Every new test is fast (the largest
model is S(32), 990 unknowns), and none is ignored. No check needs a timing.

**Rule G (the registered run).** After the local runs, on the final head, once:
`git push origin HEAD:refs/heads/gate/f983-shell-random-and-harmonic-stress`, then
`gh workflow run gate.yml --ref gate/f983-shell-random-and-harmonic-stress -f os=windows-latest -f shards=4`, waited for in
the background. The run is **met** when every test of `sa_shells_random_harmonic_stress_f983` is in its test log as ok and
its set of failed tests holds no test that is not failed in the base run. The base is run 49811001639 (Windows, shards 4,
on 0c0f3f89, an ancestor of this work's base, no failed test), as the brief's "What the lead decided" names it; the brief's
task 4 also names run 49646095945 at c7260ba40 (main, three shards failed), which is read beside it as the older base. A
failed test outside the base's failed set is this work's miss until shown otherwise, with the evidence. After the run is
read, `git push origin --delete gate/f983-shell-random-and-harmonic-stress`. If the push or the dispatch is denied, the
work stops there and reports the commands.

## Negative controls (in the test file)

- **NC1** K1 with `zeta = 0.025` in place of 0.02 (the integral `I_0` computed in the test by the same composite Gauss-Legendre
  rule on `[0, 10]`, 200 intervals of 4 points split at `r = 1`) differs from the `m_0` of R1 by more than 0.1 (expected about 0.2).
- **NC2** in H2, the largest `abs(N_xx)` of `shell::stresses(model, 0)` of the model with the temperature field is above
  `0.5 E t alpha 10 = 1.2e5` N/m: the subtraction of H2 removes a thermal part that is there.
- **NC3** the densities of R3 against a `HarmonicSolver` without the static correction differ by more than 1e-6 (rel as R3).

## Mutations (scratch copy of the code commit, target folder of their own, each alone; the unchanged copy is run too)

| Id | Change | Must fail |
|---|---|---|
| M1 | `with_shells` keeps the refusal of ADR 0798 D5 (calls `RandomSolver::new` with `shells(true)`) | R1, R3 |
| M2 | `shell_stresses` takes the imaginary part from `re` | H1 |
| M3 | `shell_stresses` without the subtraction of `shell::stresses(model, 0)` | H2 |
| M4 | `with_shells` without `shells(true)` on the harmonic options (the static correction refuses shells) | R3 |
| M5 | `with_shells` with the static correction off | R3 |
| M6 | `RandomSolver::new` without its refusal (the default changed) | the existing `x3_refusals_with_the_option_corrected` of `sa_shells_linear_dynamics_f630.rs`, run alone for this mutation |

Committed: M2 as `crates/rcfd-fem/tests/sa_shells_random_harmonic_stress_f983.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-fem --test sa_shells_random_harmonic_stress_f983`.

## Decision rule

**done** if every row (R1 to R4, H1 to H3, B1, B2, N1, Q) holds in the registered run (rule G) with no amendment, the
defaults are bit-identical and each mutation is caught; **partial** otherwise. (The brief's rule. A mutation that names
several rows is caught if one of them fails.) The proposal file says what F-983 still lacks; F-983 itself is done only when
its whole acceptance is met.

## What is not covered

- The refusal of `RandomSolver::new` with `HarmonicOptions::shells` stays (open question 1).
- The random stress of a shell model (a covariance of the resultants or of the surface stresses): refused, as now (open
  question 2).
- The base excitation of a shell model is taken by D1 but not checked by a row; the cross-spectral excitation likewise.
- `HarmonicResponse::stress` and `DirectHarmonic::stress` keep refusing shells; `shell_stresses` is the function for shells.
- Case-file keys, the Studio and `rcfd-api` (`solid_case.rs` calls `RandomSolver::new` and is not changed).

## Open questions for the maintainer

1. Whether `RandomSolver::new` with `HarmonicOptions::shells` should take shells itself. (a) Keep the separate constructor
   `with_shells` of D1 and the refusal of ADR 0798 D5; (b) lift the refusal, which restates the row "X3 V1/V2 random" of the
   existing test `x3_refusals_with_the_option_corrected` (`sa_shells_linear_dynamics_f630.rs` lines 1719 to 1724), an edit of an
   existing test. Recommendation: (b), with F-982 (shells on the linear dynamic paths by default), so that the option means the
   same on every path; not taken here, because it edits an existing test.
2. Whether the random response of a shell gives a stress. (a) Leave the stress request refused; (b) a new item: the covariance
   of the resultants (membrane forces, moments, shear forces) and of the surface stresses of `shell::stresses`, by the modal
   channels of ADR 0477 D6 with `group(8)` or `group(3)`. Recommendation: (b), as an item of its own; it is a question of scope.

## Addendum 1: results (2026-12-16)

Commits, in order: the registration fe1d5574a; the library change with the test file 05a2ffb8e; the test file formatted by
`rustfmt` (layout only, after the registered run) and the committed mutation M2 c733c9c3a; this addendum and the proposal
file. No amendment was written. Release profile, Windows x86_64, `CARGO_BUILD_JOBS=2`, the scratch folder's own target; the
logs are in the scratch folder (`run1.log`, `mut-*.log`, `clippy.log`, `fmt.log`).

Library change: `crates/rcfd-fem/src/random.rs` `RandomSolver::with_shells` (D1, a new function after `new`, which is
unchanged); `crates/rcfd-fem/src/harmonic.rs` `HarmonicResponse::shell_stresses` and the struct `HarmonicShellStresses`
(D2, new, after `HarmonicResponse::stress`, which is unchanged), and the import of `shell::ShellStresses`.

### The checks

The registered run of `sa_shells_random_harmonic_stress_f983` at 05a2ffb8e (`-- --nocapture --test-threads 1`), once: 3 of
4 tests passed; `h1_h2_h3_nc2_harmonic_resultants_of_the_strip` failed on its H3 rows of Shell4. The worst value of each row:

| Id | Limit | Measured (worst) | Met |
|---|---|---|---|
| R1 | 1e-5 | 1.1447e-7 (Shell4 and Shell3; `f_1` 8.1542 and 8.1535 Hz, 141 nodes) | met |
| R2 | 1e-3 | Shell4 -8.554e-5, Shell3 -4.189e-5 | met |
| R3 | 1e-8 | 6.06e-16 (306 equations, 219 nodes, each element) | met |
| R4 | an error | refused by the element routines of each element (`NotYetSupported`, packages of ADR 0432 and ADR 0454) | met |
| H1 | 1e-12 | 0 (real and imaginary parts, both elements; elements and axes equal) | met |
| H2 | 1e-12 | 0 (both parts, both elements) | met |
| H3 | 1e-12 | Shell4 4.09e-12, 2.98e-12, 1.84e-12, 2.36e-12 at the four phases; Shell3 at most 6.5e-13 | **missed** (Shell4) |
| B1 | pass (rule G) | Addendum 2 | Addendum 2 |
| B2 | equal bits | equal (270 nodes; frequencies, weights, densities, moments and stress covariances) | met |
| N1 | as stated | NC1 0.250 (> 0.1); NC2 3.56e5 and 3.58e5 N/m (> 1.2e5); NC3 7.0e-2 and 7.6e-2 (> 1e-6) | met |
| G | rule G | Addendum 2 | Addendum 2 |
| Q | clean | clippy `-p rcfd-fem --all-targets -D warnings` exit 0; `rustfmt --check` of the changed files exit 0 (`cargo fmt` os error 206); `roadmap_proposals.py check --start 1199` valid (F-983 to partial, F-1199 new); links checked by a script; `process_report.py --check` in the report | met |

**The miss of H3, diagnosed** (on the scratch copy, a print of the five groups added to the test there only, no limit or
row changed): the worst group is the Shell4 transverse shear force, a difference of 1.28e-9 N/m against its largest value
312 N/m (4.1e-12); membrane forces 7e-15, moments 1e-15, surface stresses 1e-15. The shear strain of the thin strip
(`t/L = 0.01`) is the small difference of the slope of `w` and the rotation, each about `L/t` times larger than it, so the
rounding of `re cos - im sin` before and after the element's linear map differs by that factor. The estimate (1e-15) left
the cancellation out; H1 and H2, which compare the same arithmetic, are exactly 0. `shell_stresses` itself is not at fault.
By rule 2 the limit stays; the row is a miss, and the test stays as run (not ignored, not edited).

### Mutations

On a scratch copy of 05a2ffb8e (`git archive`), target folder of its own, each alone; the unchanged copy gave the registered
run's values (H3 of Shell4 missed as above, every other row met).

| Id | Caught by |
|---|---|
| M1 | R1, R3 (the solver refused) |
| M2 | H1, H2, H3 (im 21 relative) |
| M3 | H2 (1.2e3 and above) |
| M4 | R3 (the static correction refused shells) |
| M5 | R3 (7.0e-2), NC3 and B2 |
| M6 | the existing `x3_refusals_with_the_option_corrected` ("X3 V1 random: taken", "X3 V2 random: taken") |

### Deviations and what was not run

- H3 missed on Shell4 (above). No amendment, no second run.
- The test file was reformatted by `rustfmt` after the registered run (layout only); `cargo fmt -p rcfd-fem -- --check`
  cannot start on this machine (os error 206, as in ADR 0798 amendment 1 item 6); `rustfmt --check` of the three changed
  files is clean, and the gate's fmt step is the crate-wide check.
- Not run locally (the brief, task 3): the existing tests of B1 and `baseline_hashes`; they are in the gate run.

Size (agent), actual: partial; 1; 0; 1; 260000

### Decision

**partial**: the row H3 missed its limit on Shell4 (4.1e-12 against 1e-12), diagnosed as rounding amplified by the
cancellation of the transverse shear strain; every other local row was met and each mutation was caught. The gate run of
rule G is read in Addendum 2.

## Open questions for the maintainer

1. `RandomSolver::new` with `HarmonicOptions::shells` (the registration's question 1). Options: (a) keep `with_shells` and
   the refusal of ADR 0798 D5; (b) lift the refusal, restating the row "X3 V1/V2 random" of the existing test
   `x3_refusals_with_the_option_corrected`. Recommendation: (b), with F-982, so that the option means the same on every path.
2. The random stress of shells (the registration's question 2). Options: (a) leave it refused; (b) the new item proposed
   below. Recommendation: (b).
3. The H3 miss. Options: (a) a registration under F-983 (rule 13) of a corrected row: the resultant at a time against
   `shell::stresses` with the shear group's limit derived from its cancellation (`L/t` times the 1e-15 of the others, that is
   1e-11 by a stated derivation), the old test kept as the record; (b) accept the miss as recorded and close F-983 on the other
   rows. Recommendation: (a), a short follow-up under F-983; until then the test fails, and the lead may turn it into an
   ignored `*_known_miss` record by rule 2 before the merge (an edit of this work's test that this work did not make).

## For the lead: roadmap entries

> Status: partial.

> Note: ADR 1150, 2026-12-16, partial: opt-in RandomSolver::with_shells takes Shell4 and Shell3 (the S(32) strip under a flat spectrum meets the one-mode closed form within 1.1e-7 and Euler-Bernoulli within 8.6e-5, the densities meet the harmonic solver within 6.1e-16) and HarmonicResponse::shell_stresses gives the resultants of the real and imaginary parts, equal to shell::stresses (0 difference); the resultant at a time missed 1e-12 on Shell4 (worst 4.1e-12, rounding of the combination), so partial.

> Gap: Missing: the H3 row of ADR 1150 (the Shell4 resultant at a time, Re((re + i im) e^{i omega t}), against shell::stresses of the combined displacement) missed 1e-12 with 4.1e-12 (diagnosed: rounding amplified by the cancellation of the thin shell's transverse shear strain; a corrected row under F-983 is ADR 1150 Q3). RandomSolver::new still refuses shells with HarmonicOptions::shells (ADR 1150 Q1), and the random stress of a shell model is refused (Q2).

> Follow-up: The random stress of shells by their resultants; deps F-983; acceptance: Every limit not stated here is registered in the ADR before the run. A random response of a model with Shell4 or Shell3 elements gives, as an opt-in, the covariance and the spectral moments of the membrane forces, moments, shear forces and surface stresses of shell::stresses at each element by the modal channels of ADR 0477 D6: the strip of ADR 1150 under a flat spectrum against the one-mode closed form of its root moment within a registered limit, and the densities against the harmonic resultants of ADR 1150 within 1e-8; models without shells keep their bits.

The same entries are in `docs/roadmap/proposals/1150-F-983.json`.

## Addendum 2: the gate run (2026-12-16)

The registered run of rule G, made once on 9fadaa3bb: run 49875187263 (`gate.yml`, windows-latest, shards 4), conclusion
failure. Shards 2, 3 and 4 passed; shard 1 failed. Its artifacts `gate-*` were read (scratch folder, `gate/`). The branch
`gate/f983-shell-random-and-harmonic-stress` was deleted from origin after the run was read.

- **Failed tests:** one, `rcfd-fem/sa_shells_random_harmonic_stress_f983::h1_h2_h3_nc2_harmonic_resultants_of_the_strip`
  (this work's H3 miss; the gate's re-run failed as well). Its log gives the H3 rows of Shell4 as registered and run
  locally: 4.0930e-12, 2.9821e-12, 1.8432e-12, 2.3556e-12 against 1e-12. The base run 49811001639 had no failed test, and
  49646095945 is not needed for the comparison: no failed test lies outside this work.
- **This work's other tests:** `b2_models_without_shells_keep_their_bits`, `r1_r2_r4_nc1_one_mode_of_the_strip_under_a_flat_spectrum`
  and `r3_nc3_densities_against_the_harmonic_solver` are ok in the test log.
- **B1:** every existing test of the run passed, among them the `sa_random*`, `sa_broadband`, `sa_shells_linear_dynamics*`,
  `solid_case_part2_f435` and `baseline_hashes` binaries (52 of the named binaries ran): met.
- **G:** not met. The run's failed set has no test outside the base's except this work's own test, which is not ok.
- The gate's process report lists failures of older ADRs only; none names ADR 1150 or F-983.

### Decision

**partial** by the registered rule: H3 missed on Shell4 (4.1e-12 against 1e-12; diagnosed in Addendum 1), so the clause
a3 does not hold in full and rule G is not met. Every other row (R1 to R4, H1, H2, B1, B2, N1, Q) was met, the defaults are
bit-identical, and the six mutations were caught. The roadmap entries of Addendum 1 stand as written.

## Amendment 1 (2026-12-16): the H3 miss of Shell4 as an ignored record

Written after the gate run of Addendum 2 and before any change to the test file, on the lead's instruction of
2026-12-16 under rule 2 and the maintainer's standing word for misses ("ignore is as known miss"). The item cannot be
merged while one of its tests fails. No limit, row, control or mutation changes.

1. **The old test.** `h1_h2_h3_nc2_harmonic_resultants_of_the_strip` keeps its name and its rows H1, H2 and NC2 for both
   elements and H3 for Shell3. The limits (1e-12; NC2 above 1.2e5) and the assertions are unchanged. Only its H3 rows of
   Shell4 move out.
2. **The new record.** `h3_shell4_resultant_at_a_time_known_miss`, `#[ignore]`, runs the H3 rows of Shell4 as registered:
   the same model, response, phases and limit 1e-12. Its doc comment records the measured values (4.0930e-12, 2.9821e-12,
   1.8432e-12, 2.3556e-12 at `omega t` = pi/6, pi/2, 2 pi/3, 5 pi/4) and the diagnosis of Addendum 1: the shear-force group,
   1.28e-9 N/m against its largest value of 312 N/m. It stays ignored until a registration under F-983 (open question 3)
   gives a corrected row.
3. **The run.** One local run of the test file (release, `-- --nocapture --test-threads 1`): every live test must pass and
   the record must be listed as ignored. The committed M2 patch must still apply and still be caught by
   `cargo test --release -p rcfd-fem --test sa_shells_random_harmonic_stress_f983` (it fails H1, which stays live). No
   gate run: the change is confined to this work's own new test file.
4. **The decision is unchanged:** partial (H3 of Shell4 missed).

## Addendum 3: the run of amendment 1 (2026-12-16)

The split is commit f7449d173, after amendment 1 (a8ee858dc). One local run of the test file there (release,
`-- --nocapture --test-threads 1`, log `run2.log` in the scratch folder): **4 passed, 0 failed, 1 ignored**. The tests
`b2_models_without_shells_keep_their_bits`, `h1_h2_h3_nc2_harmonic_resultants_of_the_strip`,
`r1_r2_r4_nc1_one_mode_of_the_strip_under_a_flat_spectrum` and `r3_nc3_densities_against_the_harmonic_solver` are ok, with
the values of Addendum 1: H1 and H2 0; H3 of Shell3 3.8e-13, 6.5e-13, 5.4e-13 and 4.6e-13. The test
`h3_shell4_resultant_at_a_time_known_miss` is listed as ignored ("known miss of ADR 1150: H3 of Shell4, 4.09e-12 against
1e-12").

The committed M2 patch applies to f7449d173 (scratch copy) and is still caught: the test file fails, and H1 of both
elements misses at 21 relative. `rustfmt --check` of the test file is clean, and clippy (`-p rcfd-fem --all-targets -D warnings`)
exits 0. No gate run, as amendment 1 says.

The decision is unchanged: **partial**. H3 of Shell4 stays a recorded miss, kept as the ignored record. A corrected row
with a derived limit remains open question 3 for the maintainer.

For the lead, the note entry replacing that of Addendum 1 (the proposal file has the same):

> Note: ADR 1150, 2026-12-16, partial: opt-in RandomSolver::with_shells takes Shell4 and Shell3 (the S(32) strip under a flat spectrum meets the one-mode closed form within 1.1e-7 and Euler-Bernoulli within 8.6e-5, the densities meet the harmonic solver within 6.1e-16) and HarmonicResponse::shell_stresses gives the resultants of the real and imaginary parts, equal to shell::stresses (0 difference); the resultant at a time missed 1e-12 on Shell4 (worst 4.1e-12, rounding of the combination; kept as the ignored record h3_shell4_resultant_at_a_time_known_miss), so partial.
