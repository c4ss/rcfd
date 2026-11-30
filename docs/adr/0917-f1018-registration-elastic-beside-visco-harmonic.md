# ADR 0917: F-1018 registration: the direct harmonic solve of an opted elastic Hex8 block beside a viscoelastic block, against the modal route

Status: **REGISTERED 2026-11-30, written before any code of F-1018 and before any run of its checks.** Before this text
nothing of F-1018 was written, compiled or run: the files under "What was read" were read and the arithmetic below was
done by hand. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1018-elastic-beside-visco-harmonic.md` ([the brief](briefs/f1018-elastic-beside-visco-harmonic.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1018-elastic-beside-visco-harmonic`, at the brief's commit 47f21af0 (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f1018-elastic-beside-visco-harmonic-scratch`. F-1018 comes from
[ADR 0903](0903-f588-registration-adr-0525-checks-run-unamended.md), question 2 and its answer: the mutation MU10 of that
registration, at the elastic-beside-viscoelastic branch of `viscoelastic_parts`, was caught by no test, because no test
builds that model.

## The item

The acceptance of F-1018 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The direct harmonic solve of a model with an elastic block on an opted Hex8 formulation beside a viscoelastic block agrees with the same model solved through the modal route or a closed form, at a limit fixed in advance; the elastic-beside-viscoelastic branch of viscoelastic_parts is reached and a mutation there is caught; no library change; every default unchanged.

Its clauses, as numbered here: **c1** the direct solve of the mixed model agrees with the modal route at a limit fixed in
advance; **c2** the branch is reached and a mutation there is caught; **c3** no library change; **c4** every default
unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0903 in full (its MU10 restatement, Amendment 1, the
results and the answers); the head of ADR 0906 for the form; the tolerance table [tolerances.md](../process/tolerances.md).
On 47f21af0: `crates/rcfd-fem/src/harmonic_direct.rs` lines 1 to 140 (the module text) and 461 to 640 (`Damping`,
`ViscoPart`, `shear_matrix`, `bulk_matrix`, `viscoelastic_parts`, the head of `DirectHarmonic::new`), line 1176
(`response`); `crates/rcfd-fem/src/hex8x.rs` lines 40 to 100 (`opted`, `refuse_incompatible_viscoelastic`,
`element_stiffness_for`); `crates/rcfd-fem/src/damped.rs` lines 1 to 80 (the module text), the public fields (lines 80 to
281) and lines 573 to 700 (`damped_modes`: the storage model, the loss factors beside a viscoelastic material, the modal
basis); `crates/rcfd-fem/src/modal.rs` lines 200 to 330; `crates/rcfd-linalg/src/eigen.rs` lines 855 to 880 (the subspace
size); `crates/rcfd-fem/src/mat_visco.rs` lines 272 to 301 (`complex_moduli`); `crates/rcfd-fem/src/mass.rs` (its public
functions); `crates/rcfd-fem/src/builders.rs` lines 80 to 155 (`hex_box`); `crates/rcfd-fem/src/mesh.rs` lines 550 to 640
(`SolidMesh::new`, `add_block`, `set_block_property`); `crates/rcfd-fem/tests/si_hex8x_linear.rs` lines 1 to 100 and 1090
to 1345 (the helpers, DM1 to DH3c); ADR 0903's mutation script
`w49i-work/f588-hex8-linear-paths-unamended-scratch/mutate.py` for the exact text of its MU10; the committed patch
`crates/rcfd-fem/tests/si_hex8x_linear.mutation.patch` for the form; the proposal `docs/roadmap/proposals/0903-F-588.json`.

## The branch

`viscoelastic_parts` (`harmonic_direct.rs` lines 537 to 600) builds one stiffness part per material of a model that has a
viscoelastic material. For a material that is not viscoelastic the part is `(None, damping[m])` (line 571), and the
closure takes `d = ctx.material.linear_elasticity_matrix()` (line 577) and the formulation's element stiffness
`crate::hex8x::element_stiffness_for(..., &d)` (line 579). That is the branch: an elastic block, with its own loss factor
`damping[m]`, beside a viscoelastic block. With the elastic block on `Full` the formulation's stiffness and the compatible
one are the same, so ADR 0903's MU10 (the compatible stiffness where `d` was `None`) changes nothing; with the elastic block
on an opted formulation it does. `refuse_incompatible_viscoelastic` (`hex8x.rs` line 69) refuses only an `Incompatible`
element whose own material is viscoelastic, so an `Incompatible` elastic block beside a viscoelastic `Full` block is taken.

## Design (the test only; no library change)

**Model.** `hex_box([0, 0, 0], [2.0, 0.1, 0.1], [10, 1, 1])` (the strip of `si_hex8x_linear.rs`), rebuilt as a mesh of two
Hex8 blocks with the same nodes and connectivity: block 0 the elements 0 to 4 (`x` in `[0, 1]`, element set `e`), block 1
the elements 5 to 9 (`x` in `[1, 2]`, set `v`); the node sets `xmin` and `xmax` copied from the box. Block 0 takes the
formulation under test, `BBar` or `Incompatible` (`set_block_property(0, BlockProperty::solid(f))`); block 1 stays `Full`.
Set `e`: steel, `E = 2e11`, `nu = 0.3`, `rho = 7850`, with the constant loss factor `eta = 0.05`. Set `v`: the viscoelastic
material on the same steel base with one Prony term of unequal weights, shear `0.3`, bulk `0.1`, `tau = 1/omega`, no
shift (unequal weights, so `viscoelastic_parts` makes a shear and a bulk part beside the elastic part). The `xmin` nodes
clamped in all three components; a force `[0, 0, -1e3]` on each `xmax` node. Frequency `omega = 50 rad/s`.

The viscoelastic block is kept on `Full` so that both routes take its stiffness through the same element: c1 is about the
elastic block's formulation.

**Direct route.** `DirectHarmonic::new(&m, &DirectHarmonicOptions::new().loss_factor("e", LossFactor::Constant(0.05)))`,
then `response(&HarmonicLoad::from_model(&m), omega)`: `X_d` on the model's `DofMap`.

**Modal route.** `damped_modes(&m, &DampedOptions::with_modal(ModalOptions::new(119).tolerance(1e-12)
.residual_test(Backward)).loss_factor("e", LossFactor::Constant(0.05)).viscoelastic_reference(omega, None))`. By its module
text (ADR 0495) the basis is the undamped modes of the model with the viscoelastic material replaced by the elastic
material of its storage moduli at `omega`, and the loss stiffness `int B^T D'' B` and the loss factor of set `e` are
projected on it; the roots `lambda_j` and the complex shapes `psi_j` are of `(lambda^2 M + K' + i H) x = 0` on that basis.
The direct route's operator at `omega` is `K' + i H - omega^2 M` with the same `K'` and `H`: the parts of `viscoelastic_parts`
are `(G*/G_0) K(2 G_0 I_dev) + (K*/K_0) K(K_0 1 (x) 1) + (1 + i eta) K_e`, and the stiffness is linear in `D` for `Full` and
for the elastic block (the elastic block is never split by modulus, so linearity in `D` is not needed for `Incompatible`).
With `mu_j = -lambda_j^2` and the complex symmetric pencil, the projected solution is the modal sum

`X_m = sum_j psi_j (psi_j^T F) / ((mu_j - omega^2) (psi_j^T M psi_j))` (plain transposes, no conjugate),

`F` the real load vector of `HarmonicLoad::from_model` and `M` the consistent mass of `rcfd_fem::mass::consistent`. This is
`Phi (Phi^T A Phi)^-1 Phi^T F` for the basis `Phi`, whatever the scaling of the shapes, because the projected eigenvectors
are orthogonal in `y_i^T M_r y_j`. The test computes it from the public results; it uses no library code for the sum.

**Arithmetic (by hand, before any run).**

1. Free unknowns: `11 x 2 x 2 = 44` nodes, 4 clamped, `nf = 3 x 40 = 120`. `modal_analysis` takes fewer modes than
   unknowns (`modal.rs` line 236), so the basis is `m = 119`. The subspace is `q = min(n, max(2 m, m + 8)) = 120 = n`
   (`eigen.rs` line 858): the Rayleigh-Ritz step is on the whole space and the 119 lowest pairs are exact to rounding.
2. The one mode left out is the highest. Its share of the response, relative to the first mode's, is about
   `(phi_n^T F / phi_1^T F) (lambda_1 / lambda_n)` in the loaded entries. `lambda_1`: the first clamped-free root of the beam
   equation, `cos x cosh x = -1`, is `x = 1.875` (check: `cos 1.875 = -0.2995`, `cosh 1.875 = 3.337`, product `-0.9995`);
   `omega_1 = x^2 sqrt(E h^2 / (12 rho)) / L^2 = 3.516 x 145.7 / 4 = 128 rad/s`. `lambda_n`: at most the largest element
   eigenvalue, of order `(2 c_p / h)^2` with `c_p = sqrt((lambda + 2 mu) / rho) = sqrt(2.692e11 / 7850) = 5.86e3 m/s`,
   `h = 0.1`: `omega_n` about `1.2e5 rad/s`, `lambda_1 / lambda_n` about `1.1e-6`. A localised top mode has entries larger
   than the first mode's by up to the square root of the ratio of the strip's mass to an element's, so the shape factor is
   up to about 40: the truncation error, relative to `max |X|`, is estimated at `5e-5` or less.
3. `omega / omega_1 = 50 / 128 = 0.39` (the Full model; the opted block and the storage modulus of the viscoelastic half
   move `omega_1` by some per cent): far from resonance, dynamic amplification `1 / (1 - 0.15) = 1.18`.
4. `x = omega tau = 1`, so by `complex_moduli` (`mat_visco.rs` lines 291 to 301) `G* = G_0 (0.85 + 0.15 i)` and
   `K* = K_0 (0.95 + 0.05 i)`: the viscoelastic part is genuinely complex.
5. The loss factor of set `e` (control N2): the clamped half carries `int_0^1 (2 - x)^2 dx / int_0^2 (2 - x)^2 dx = (7/3) /
   (8/3) = 0.875` of the bending energy under a tip force, so dropping `eta = 0.05` there changes `X` by about
   `0.05 x 0.875 = 4e-2` of `max |X|`.
6. The formulation of block 0 (controls N1, N3): one Hex8 through the thickness of aspect 2 locks in shear on `Full`;
   ADR 0903's diagnostic MU10a (the compatible stiffness on the opted strip) changed the static-like response by `0.266`.
   With the locking only in the clamped half (0.875 of the energy), the difference between `Incompatible` and `Full` on
   block 0 is estimated at `0.2` of `max |X|`. For `BBar`, which does not remove the shear locking, it is small and is
   printed only.

## Checks

New test file `crates/rcfd-fem/tests/si_harmonic_elastic_beside_visco.rs` (header: ADR 0917, F-1018), one test
`c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route`, in the style of `si_hex8x_linear.rs`: every
value printed with its limit and `met` or `MISSED`, the test failing at the end if any row missed, a value that is not
finite missing. The relative difference of two responses is `max_i |X_i - Y_i| / max_i |Y_i|` over all unknowns, complex
modulus, `Y` the reference.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1-I | c1 | block 0 `Incompatible`: `X_d` against `X_m`, relative | `<= 1e-3` | the acceptance (a limit fixed in advance, handed to this registration); tolerance table, "Agreement with a closed form", `<= 1e-3` where the reference is not exact for the discrete problem (here the one mode of the 120 left out of the basis) | `5e-5` | 20 | code verification |
| A1-B | c1 | block 0 `BBar`: the same | `<= 1e-3` | as A1-I | `5e-5` | 20 | code verification |
| A2 | c1 (set-up) | each of the two modal routes: basis `119`, 119 modes reported, none non-oscillating | exact | arithmetic 1 | as stated | exact | code verification |
| A0 | c1 (set-up) | each formulation: `omega / sqrt(lambda_1) < 0.6`, `lambda_1` the first eigenvalue of the basis | `< 0.6` | arithmetic 3 (far from resonance) | `0.39` | 1.5 | code verification |
| N3 | c2 | `X_d` with block 0 `Incompatible` against `X_d` with block 0 `Full` (the branch takes the formulation's stiffness), relative | `> 1e-2` | the tolerance table's note on controls: ten times A1's limit | `0.2` | 20 | code verification |
| N1 | c1 (control) | `X_d` with block 0 `Incompatible` against `X_m` of the model with block 0 `Full` (A1 sees the formulation) | `> 1e-2` | as N3 | `0.2` | 20 | code verification |
| N2 | c1 (control) | `X_d` with block 0 `Incompatible` against `X_m` of the same model without the loss factor of set `e` (A1 sees the branch's damping) | `> 5e-3` | the tolerance table's note on controls: five times A1's limit | `4e-2` | 8 | code verification |
| O-B | (observation) | `X_d` with block 0 `BBar` against `X_d` with block 0 `Full`, printed | none | arithmetic 6 | small | none | code verification (observation) |
| M | c2 | the mutations below caught as their table says | caught | the acceptance ("a mutation there is caught"); rule 16 | caught | exact | code verification |
| B1 | c4 | G1: `baseline_hashes` passes; the file unchanged | passes | rule 3; tolerance table, "Bit-identity of default output" | passes | exact | unchanged default output |
| B2 | c4 | R-2 and L: every test not ignored passes | passes | rule 7 | passes | exact | unchanged default output |
| B3 | c3, c4 | `git diff 47f21af0 --stat -- crates` at the end lists only the new test file and its mutation patch | as stated | the acceptance ("no library change"); rule 3 | as stated | exact | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the test and the patch, by one script:

1. R-1: `cargo test -p rcfd-fem --release --test si_harmonic_elastic_beside_visco -- --nocapture`.
2. R-2: `cargo test -p rcfd-fem --release --test si_hex8x_linear --test sa_harmonic_visco_default_bits --test
   sa_harmonic_visco_stress_default_bits` (the direct harmonic rows of F-588 and the default bits of the viscoelastic
   harmonic paths).
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.
4. `python scripts/fmt_check.py rcfd-fem`; `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`.

Then `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file
and `python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls are N1, N2 and N3 of the table: the check A1 can see the formulation of the elastic block and its loss factor,
and the direct solve of the mixed model does take the formulation's stiffness in the branch.

| Id | Mutation (site on 47f21af0) | Must be caught by |
|---|---|---|
| M1 (committed, rule 16) | ADR 0903's first MU10, its exact text: `harmonic_direct.rs` lines 576 to 579, the closure of `viscoelastic_parts` takes `crate::element::element_for(ctx.kind).stiffness(ctx.coords, &d)` where `d` was `None` (the elastic-beside-viscoelastic branch), the other branch unchanged | A1-I |
| M2 | `harmonic_direct.rs` line 571: the part of a non-viscoelastic material beside a viscoelastic one without its damping, `vec![(None, Damping::None)]` (with `let _ = &damping;`) | A1-I or A1-B |

M1 is committed as `crates/rcfd-fem/tests/si_harmonic_elastic_beside_visco.mutation.patch` (made with `git diff` on the
scratch copy), first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test
si_harmonic_elastic_beside_visco c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route`, on one line
in the file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the commit
of the test and the patch) in the scratch folder, with a git repository made in it; the change is checked with `git diff
--stat` in the copy before each run and the source restored after it; all are built in the copy's `target/mutation`. The
unmutated copy is run first. For each, once: `cargo test -p rcfd-fem --release --target-dir target/mutation --test
si_harmonic_elastic_beside_visco -- --nocapture`. M1 is applied by `git apply` of the committed patch and its first line's
command is run there as well. A mutation is caught by a row if that row prints `MISSED`, or if the test stops inside the
computation of that row's measure before the row prints. Each log is checked for a compile of `rcfd-fem`; a mutant that
does not compile is not a run and is reported. Every committed `crates/*/tests/*.mutation.patch` is checked to still apply
to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 140000

(Expected done: the routes solve the same operator but for one mode of 120, and the estimates leave a margin of 20. One
heavy run: the first release builds of `rcfd-fem`, `rcfd-api` and `rcfd-cli` in a fresh target folder, and two mutant
builds. No question for the maintainer expected beyond the scope question below. Bytes: the reading list 53104 and the
source read above.)

## Decision rule

- **done** for F-1018 (the brief's rule): every row of the check table holds in its single registered run with no
  amendment; the defaults bit-identical (B1 to B3); and each of M1 and M2 caught by a registered row as the mutation table
  requires.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught.
- **todo**: the new test could not be run (it does not compile against the library on main).

## Open questions for the maintainer

1. The acceptance asks for agreement with "the modal route or a closed form". The modal route on main cannot take all the
   modes (`modal_analysis` takes fewer than the unknowns), so the agreement here is with a basis of all modes but the
   highest, at `1e-3`, not with the same discrete problem at `1e-8`. Options: (a) accept the modal route with one mode left
   out, as registered; (b) a later item adds a check of the same operator by a second exact route (for example the elastic
   block's direct solve beside an equivalent loss-factor table at the one frequency, the multi-set closure), at the
   two-route row `1e-8`; (c) a later item lets `modal_analysis` return all modes by a dense path. Recommendation: (a); the
   mutation of the branch changes the response by about `0.2`, far above both limits, so (b) would add rigour but no
   catch. It is a question of scope, so rule 6 leaves it open.

## What is not covered

- An `Incompatible` block with a viscoelastic material (refused, ADR 0525 D2) and a `BBar` viscoelastic block beside the
  elastic one (the viscoelastic block is `Full` here).
- Shifted materials (`temperature`), the stress of the response, modulus tables on the elastic set, the transformation
  path, base motion, and a model with more than one elastic material beside the viscoelastic one.
- The multi-set closure without a viscoelastic material (ADR 0906's MU10 site).

## Amendment 1 (2026-11-30, written and committed after the registered run and before any corrected code or run)

**What the registered run gave** (log `f1018-elastic-beside-visco-harmonic-scratch/run1.log`, at 1ab5e4a4, once). R-1:
the test stopped before any row printed, at the first `damped_modes` call (`unwrap` at line 142 of the test file):
`Solver { solver: "lowest_eigenpairs", reason: "the iterated subspace lost rank at iteration 1 (reduced mass matrix not
positive definite)" }`. So A0, A1-I, A1-B, A2, N1, N2, N3 and O-B were **not run**: the set-up is defective. Its cause
is arithmetic 1 of this registration. A basis of 119 modes of 120 unknowns forces the subspace to the whole space
(`q = n`). After one inverse iteration the columns of `K^-1 M X` are dominated by the lowest modes, the reduced mass of
the iterated subspace is singular to working precision (its condition is about `(lambda_n / lambda_1)^2`, near `1e12`), and
the subspace iteration refuses it. The library behaves as documented; the mistake is the registration's choice of basis.
R-2, L and G1 passed (`si_hex8x_linear` 14 passed and 3 ignored, the two default-bits files 1 each, `--lib` 17 passed and
1 ignored, `baseline_hashes` 3 passed and 1 ignored). `python scripts/fmt_check.py rcfd-fem` **missed**: the new test file
was not formatted at one call (`ch.below(...)` of A0). Clippy passed. The mutation runs (`mutations.log`) did not decide:
the unmutated copy stopped at the same `unwrap`, so the stops of M1 and M2 there are not catches.

**Correction.** The modal route of A1 is taken on the complete basis of the dense eigensolution,
`rcfd_fem::harmonic::ModalBasis::all_modes` (`harmonic.rs` lines 165 to 228: the reduced `K` and `M` by Cholesky of `M` and
Jacobi, every mode, at most 600 unknowns, here 120). The damped modes are not used. The basis and the loss stiffness are
built from two auxiliary elastic models with the mesh of the mixed model (the same blocks and formulations):

- the storage model `S`: set `e` steel; set `v` the isotropic elastic material of the storage moduli `G' = Re G*(omega)`,
  `K' = Re K*(omega)` of `complex_moduli` (`E' = 9 K' G' / (3 K' + G')`, `nu' = (3 K' - 2 G') / (2 (3 K' + G'))`), density
  7850. Its stiffness is the `K'` of the direct route (the elastic block's stiffness, and the stiffness of `D'` on the
  Full block, which is linear in `D`);
- the loss model `L(eta_e)`: set `e` steel with `E` multiplied by `eta_e` (`nu = 0.3`); set `v` the elastic material of the
  loss moduli `G'' = Im G*`, `K'' = Im K*` (by arithmetic 4, `G'' = 0.15 G_0`, `K'' = 0.05 K_0`, so `nu'' = 0.026`, a valid
  material). The stiffness `H = stiffness(L(eta))` (`rcfd_fem::assemble::stiffness`, `assemble.rs` line 177) is the loss
  stiffness of the direct route. For the `Incompatible` block it equals `eta K_e`, because the condensed stiffness is
  homogeneous of degree one in a scalar multiple of `D`; the block is never split by modulus.

With `Phi` the M-orthonormal modes of `S` and `Lambda` their eigenvalues, the modal route solves
`(Lambda + i Phi^T H Phi - omega^2 I) y = Phi^T F` by dense complex Gaussian elimination with partial pivoting in the test,
and `X_m = Phi y`. This is the same discrete problem as the direct route, with no truncation. `assemble::stiffness` takes
the formulation through `assemble_stiffness` (`assemble.rs` lines 233 to 260), a path apart from `viscoelastic_parts`, so
the mutations of the branch do not reach the reference.

The rows, with their limits unchanged:

- **A1-I, A1-B**: as registered, `X_m` of the corrected route; limit `<= 1e-3`, unchanged. The estimate becomes rounding
  of a dense solve of 120 unknowns with a condition near `lambda_n / lambda_1`, about `1e6`: `1e-9` (margin `1e6`).
- **A2** (set-up): the basis of `S` has 120 modes (every free unknown); exact.
- **A0**: `omega / sqrt(lambda_1) < 0.6`, `lambda_1` the first eigenvalue of the basis of `S`; unchanged.
- **N1**: `X_d` with block 0 `Incompatible` against `X_m` of the corrected route with block 0 `Full`; `> 1e-2`, unchanged.
- **N2**: against `X_m` of the corrected route without the loss factor of set `e`, whose loss stiffness is
  `2 H(eta) - H(2 eta)` (the stiffness is linear in the scale of `D`; a zero modulus is not a valid material); `> 5e-3`,
  unchanged.
- **N3, O-B, M, B1 to B3**: unchanged. B3 now lists the test file and the mutation patch as before.

**Test.** The registered test `c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route` stays in the
file as an ignored record (rule 2), with only `#[ignore]` added and its reason naming this amendment. A new test
`c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route_amended` in the same file carries the
corrected rows. The file is formatted. The committed patch keeps its diff (M1) and its first line names the new test:
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_harmonic_elastic_beside_visco
c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route_amended`.

**Corrected runs**, each once, by one script at the commit of the corrected test: R-1a, `cargo test -p rcfd-fem --release
--test si_harmonic_elastic_beside_visco -- --nocapture` (the ignored record is not run); `python scripts/fmt_check.py
rcfd-fem`; `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`. R-2, L and G1 are not run again: no file they
build changed except this test file, which they do not build. The mutations M1 and M2 are run once each, as registered, on
a new `git archive` copy of that commit (the unmutated copy first), with R-1a's command.

**Decision.** By the registered rule the verdict cannot be done: the rows of c1 and c2 can at best be met only after this
amendment. This amendment changes no limit and no registered result.

## Addendum 1: results (2026-11-30)

Commits: the registration 7a13df82 (alone); the test 03612e88; the committed mutation M1, 1ab5e4a4; Amendment 1, 81f46a8a
(alone, after the registered run, before any corrected code); the corrected test with the patch's first line naming it,
be3405a2; this addendum with the proposal file. No library file changed.

**The registered run** (`run1.log`, at 1ab5e4a4, once): R-1 stopped at set-up (Amendment 1), so A0, A1-I, A1-B, A2, N1,
N2, N3 and O-B were not run. R-2, L and G1 passed. fmt missed (one call not formatted); clippy passed. Its mutation runs
did not decide (the unmutated copy stopped the same way).

**The corrected run** of Amendment 1 (`run2.log`, at be3405a2, once):

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A2 | 120 modes | `Incompatible` 120, `BBar` 120 | yes, after Amendment 1 |
| A0 | `< 0.6` | `0.3823` (`Incompatible`), `0.2763` (`BBar`) | yes, after Amendment 1 |
| A1-I | `<= 1e-3` | `8.04e-10` | yes, after Amendment 1 |
| A1-B | `<= 1e-3` | `2.70e-10` | yes, after Amendment 1 |
| N3 | `> 1e-2` | `1.688` | yes, after Amendment 1 |
| N1 | `> 1e-2` | `1.688` | yes, after Amendment 1 |
| N2 | `> 5e-3` | `5.53e-2` | yes, after Amendment 1 |
| O-B | observation | `0.337` | observation |
| B1 | passes | `baseline_hashes` 3 passed, 1 ignored (its own); the file unchanged | yes |
| B2 | passes | `si_hex8x_linear` 14 passed, 3 ignored; `sa_harmonic_visco_default_bits` 1; `sa_harmonic_visco_stress_default_bits` 1; `--lib` 17 passed, 1 ignored | yes |
| B3 | the test file and the patch only | `git diff 47f21af0 --stat -- crates`: the two files, 476 lines added | yes |

The new test file: 1 passed (the amended test), 1 ignored (the registered test, the record of rule 2). `python
scripts/fmt_check.py rcfd-fem`: exit 0. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: exit 0. All 130
committed `*.mutation.patch` files apply to the branch head (`git apply --check`), the new one included.

The estimates of arithmetic 6 were low: `Incompatible` and `Full` on block 0 differ by `1.69` of `max |X|`, not `0.2`, and
`BBar` and `Full` by `0.34`, not "small". Both are above their limits, and neither is a limit.

**Mutations** (a `git archive` copy of be3405a2 with a git repository made in it; `mutate.py` in the scratch folder; target
`target/mutation` in the copy, deleted at the end; `git diff --stat` showed one changed file, `harmonic_direct.rs`, before
each run; `rcfd-fem` compiled in each log `mut_*.log`; the unmutated copy passed first; each run once):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| M1 (committed; ADR 0903's MU10) | A1-I | A1-I `0.628`, A1-B `0.252`; N3 `0` and N1 `1.2e-10` (the opted block is now assembled as Full); the patch's own command failed (exit 101) | yes, after Amendment 1 |
| M2 | A1-I or A1-B | A1-I `5.53e-2`, A1-B `4.86e-2`; N2 `8.1e-10` | yes, after Amendment 1 |

So the branch of `viscoelastic_parts` that ADR 0903's MU10 mutated is reached, and that mutation is caught.

**Deviations.** Amendment 1, after the registered run. The first attempt to write the corrected test with a shell heredoc
failed in the shell before any file changed; it was written again with the editor. No check was run more than once at
one commit; no limit, existing test or golden was changed.

What was not run: the ignored record (rule 2). R-2, L and G1 were not run again after Amendment 1: they do not build the
changed test file. `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and
`python scripts/process_report.py --check` are run after this addendum is committed, and their results are in the report
to the lead.

Size (actual): partial; 1; 1; 1; 150000

**Decision by the registered rule: partial.** The registered run of c1 and c2 did not decide: it stopped at a defective
set-up of the modal route. After Amendment 1 every row is met (the direct and modal routes agree to `8.0e-10` and
`2.7e-10` against `1e-3`), the defaults are bit-identical, and both mutations are caught, ADR 0903's MU10 included. But
the rule names a row met only after an amendment, so the verdict is partial.

### Open questions for the maintainer

1. F-1018 is partial only because the registered modal route could not take 119 of 120 modes. Every row was met on the
   corrected route. Options: (a) close F-1018 as done on this ADR's corrected run; (b) one short registration runs the
   amended test from the start, with no new code (one build, two mutant builds); (c) keep it partial with no further work.
   Recommendation: (b), as ADR 0903's question 1 was answered. It is a question of the item's status, so rule 6 leaves it
   open.
2. The registration's question 1 (the modal route with one mode left out) no longer applies: Amendment 1 uses every mode,
   and the agreement is at the level of the two-route row of the tolerance table. Recommendation: close it with no action.

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 0917, 2026-11-30, partial: the direct harmonic solve of a strip with an Incompatible or BBar elastic block (loss factor 0.05) beside a viscoelastic Full block agrees with the modal route on every mode to 8.0e-10 and 2.7e-10 (limit 1e-3), defaults bit-identical, and ADR 0903's MU10 at the elastic-beside-viscoelastic branch of viscoelastic_parts is caught (0.63), as is a second mutation there; met only after Amendment 1, because the registered basis of 119 of 120 modes stopped the subspace iteration at set-up.

> Gap: The checks of ADR 0917 were met only after its Amendment 1 (the modal route on the complete dense basis, not 119 of 120 modes, which stopped the subspace iteration at set-up); the amended test si_harmonic_elastic_beside_visco and its mutation patch are on main, and a run of them from the start, with no amendment, is what is missing.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (b), one short registration runs the amended test from the start with no new code. Question 2: closed with no action, as recommended.

Merged at fcfc1dbb.
