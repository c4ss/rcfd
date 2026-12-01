# ADR 0982: F-1141 registration: the sources of the discrete-gradient and energy-momentum steps, read and recorded against ADR 0523

Status: **REGISTERED 2026-12-01, written before any code of F-1141 and before any run of its checks.** Before this text
nothing of F-1141 was written, compiled or run in the repository. The searches and readings under "What was read" were
made in this conversation before this text; no rcfd code was built or run. Results go in the addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1141-discrete-gradient-sources.md` ([the brief](briefs/f1141-discrete-gradient-sources.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1141-discrete-gradient-sources`
at the brief's commit 273d4ea3 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1141-discrete-gradient-sources-scratch`. Roadmap item F-1141 (deps F-607). The registrations
whose sources it reads are [ADR 0523](0523-f607-registration-energy-momentum-step-for-hyperelastic-materials.md) (F-607)
and [ADR 0514](0514-f570-registration-energy-momentum-conserving-step-for-nonlinear-transient-dynamics.md) (F-570); the
finding that they were not read is in [ADR 0971](0971-f607-registration-adr-0523-checks-run-unamended.md) and
[ADR 0973](0973-f570-registration-adr-0514-checks-run-unamended.md).

## The item

The acceptance of F-1141 (read from `docs/roadmap.json` by a script), binding:

> Every limit not stated here is registered in the ADR before the run. The published sources ADR 0523 cites for the discrete gradient of Gonzalez, the energy-momentum step and the neo-Hookean and Mooney-Rivlin energies are read, each recorded with its title, edition, page and the date it was read; a Sources read addendum states for each formula of the step whether it matches the source, or where it differs, how; a source that could not be read is listed as not read with the reason. No code, test or limit changes unless a registered check shows a formula differs from its source.

Clauses: (c1) every limit registered here before the run; (c2) each cited source read and recorded (title, edition or
venue, page or equation, URL, date read); (c3) a Sources read addendum, one row per formula of the step, matches or how it
differs; (c4) a source not read listed with the reason; (c5) no code, test or limit change unless a registered check shows a
difference.

## What was read (in this conversation, 2026-12-01)

In the repository (main 273d4ea3, read only): AGENTS.md, the rules (version 6), the brief, ADR 0523 (whole), ADR 0514
(the scheme and its conservation section, lines 41 to 150), the citation lines of ADRs 0544, 0971 and 0973,
`crates/rcfd-fem/src/nl_transient/dg.rs` (whole), `crates/rcfd-fem/src/mat_hyper.rs` (whole), the head and the stress
dispatch of `crates/rcfd-fem/src/nl_transient/emc.rs` (lines 1 to 13, 69, 105 to 125, 170 to 180), the test names of
`crates/rcfd-fem/tests/sa_dgm.rs`, the committed `crates/rcfd-fem/tests/sa_dg.mutation.patch`, the F-1141 entry of
`docs/roadmap.json` (by a script).

### The cited sources: bibliographic records checked, full texts not read

Each record below was checked against the Crossref metadata of its DOI (`https://api.crossref.org/works/<DOI>`, read
2026-12-01) and its open-access status against OpenAlex (`https://api.openalex.org/works/doi:<DOI>`, read 2026-12-01) and
Unpaywall (no record returned). None of the five full texts was read; the reason is given for each. Nothing in this ADR is
taken from them.

| Source (as cited by ADR 0523 or ADR 0514) | Record checked | Status | Reason |
|---|---|---|---|
| O. Gonzalez, "Time integration and discrete Hamiltonian systems", J. Nonlinear Sci. 6 (5) (1996) 449-467, DOI 10.1007/BF02440162 | Crossref: title, volume 6, issue 5, pages 449-467, September 1996, as cited | not read | closed access (OpenAlex `closed`); the Springer page redirects to a sign-in; no open version by the author found (his Stanford PhD dissertation of 1996, cited by the later papers, has no open copy found) |
| O. Gonzalez, "Exact energy and momentum conserving algorithms for general models in nonlinear elasticity", Comput. Methods Appl. Mech. Engrg. 190 (13-14) (2000) 1763-1783, DOI 10.1016/S0045-7825(00)00189-4 | Crossref: as cited, December 2000 | not read | OpenAlex marks it free to read at the publisher (`bronze`), but `https://www.sciencedirect.com/science/article/pii/S0045782500001894` returned HTTP 403 to the fetch tool, and in a browser tab the site showed a captcha, which is not to be passed by an agent; a copy at `hal.science/hal-01363585` was deposited by a third party (HAL API, contributor not the author), not published by the author or the publisher, so it was not read |
| J. C. Simo and N. Tarnow, "The discrete energy-momentum method. Conserving algorithms for nonlinear elastodynamics", ZAMP 43 (5) (1992) 757-792, DOI 10.1007/BF00913408 | Crossref: as cited, September 1992 | not read | closed at the publisher (Springer sign-in); a copy at `hal.science/hal-01635171` was deposited by a third party in 2017 (HAL API), not by the authors, so it was not read |
| J. C. Simo and R. L. Taylor, "Quasi-incompressible finite elasticity in principal stretches. Continuum basis and numerical algorithms", Comput. Methods Appl. Mech. Engrg. 85 (3) (1991) 273-310, DOI 10.1016/0045-7825(91)90100-K | Crossref: as cited, February 1991; licence CC BY-NC-ND 4.0 on the published version from 2004-02-13 (the publisher's open archive) | not read | open by licence, but the publisher's page returned HTTP 403 to the fetch tool and a captcha in the browser; no other open host found (OpenAlex: no repository copy) |
| G. A. Holzapfel, Nonlinear Solid Mechanics. A Continuum Approach for Engineering, Wiley, 2000, chapter 6 | not checked (a book, no open edition) | not read | a commercial book with no open edition by the author found |

### Open sources by other authors that were read

Read in full where located below, both openly published by their authors; neither is a source ADR 0523 cites, so they do
not meet clause c2. They are read to give each formula of the step a published statement to be compared with (c3).

- **[HB07]** C. Hesch and P. Betsch, "On the energy-momentum conserving integration of large deformation contact problems",
  Multibody Dynamics 2007, ECCOMAS Thematic Conference, C. L. Bottasso, P. Masarati, L. Trainelli (eds.), Milano, 25-28
  June 2007, 18 pages (the copy hosted by the second author's institute). URL read:
  `https://www.ifm.kit.edu/download/eccomas2007.pdf`, 2026-12-01 (text extracted with `pdftotext`, kept as
  `text/kit_eccomas2007.txt` in the scratch folder). Used: section 2.1 eqs. (4) to (7) (`F`, `C = F^T F`, `S = 2 DW(C)`,
  `V_int = int W(C) dV`), section 3 eqs. (38), (39), (43) to (47) (the mid-point Galerkin step with the discrete gradient
  "in the sense of Gonzalez [9]", [9] being Gonzalez 1996 above), section 3.4 eqs. (58) to (61) (the discrete gradient of
  the strain energy at the quadrature points, "linked to the algorithmic constitutive relation" of Simo and Gonzalez 1994
  and of Gonzalez 2000), pages 8 to 12.
- **[SG18]** K. Sagiyama and K. Garikipati, "Unconditionally stable, second-order schemes for gradient-regularized,
  non-convex, finite-strain elasticity modeling martensitic phase transformations", arXiv:1709.03896v2 (20 April 2018).
  URL read: `https://arxiv.org/pdf/1709.03896`, 2026-12-01 (`text/arxiv1709.03896.txt`). Used: section 4.1 and 4.1.2,
  page 6 (a Gonzalez-type scheme citing Gonzalez 2000 as their [12]; the correction's numerator is of third order and the
  correction of second order). Its equations (19a), (19b) did not survive the text extraction; only the prose of page 6 is
  used.

Searches also returned two further open papers that restate a discrete gradient; their statements are for an
incompressible Ogden material and for a beam and plate setting, and neither is used or cited here.

### What [HB07] states, in this ADR's notation

- (H1) The step (46): `z_{n+1} = z_n + dt J DG H(z_n, z_{n+1})` with the discrete gradient of the Hamiltonian; for a
  function that is quadratic in its invariants, (47): the discrete gradient is the gradient at the mid-point `z_{n+1/2} =
  (z_n + z_{n+1})/2`. Applied to `H = p . M^{-1} p / 2 + V(q)`, the kinetic part is quadratic, so `q_{n+1} - q_n = dt M^{-1}
  p_{n+1/2}`: the kinematics of the mid-point step.
- (H2) (43), (61): the discrete gradient of `V_int` is `sum_m w_m D pi_m(q_{n+1/2})^T DG W(pi_m(q_n), pi_m(q_{n+1}))`, the
  derivative of the invariants (the components of `C`) taken at the mid-point configuration.
- (H3) (44): `DG W(pi_n, pi_{n+1}) = grad W(pi_{n+1/2}) + [(W(pi_{n+1}) - W(pi_n) - grad W(pi_{n+1/2}) . (pi_{n+1} -
  pi_n)) / abs(pi_{n+1} - pi_n)^2] (pi_{n+1} - pi_n)`, `pi_{n+1/2} = (pi_n + pi_{n+1})/2`, with the Euclidean norm of the
  vector of invariants; in the elastic application (59) that vector is the list of the independent components of `C` at a
  quadrature point (`C11`, `C22`, `C12` in their plane examples: the shear component once).
- (H4) (47): a quadratic `W` has the mid-point gradient as its discrete gradient.
- (H5) Nothing about the case `pi_{n+1} = pi_n`, a threshold, a rounding test or the Newton tangent.

## The comparison before any run (the formulas of the step, against [HB07])

The formulas of the step on main (ADR 0514 D1, ADR 0523 D1 to D3, ADR 0544 D1; code `emc.rs`, `dg.rs`, `mat_hyper.rs`):

- **F1 kinematics** `v_{n+1} = 2 Delta u/h - v_n`, i.e. `Delta u/h = v_m` (`emc.rs` line 4): matches H1.
- **F2 balance** `M (v_{n+1} - v_n)/h + C v_m + f_alg - f_m = 0` with loads averaged and damping `C v_m`: the inertia term is
  the mid-point gradient of the kinetic energy (H1, H4); [HB07] has neither loads nor damping, so the averaged load and the
  damping term are not compared.
- **F3 internal force** `f_alg = sum_q w B_NL(F_m)^T S_alg`, `F_m = I + (H_n + H_{n+1})/2` (`emc.rs` lines 6, 178): matches
  H2. With `pi` the components of `C`, `D pi(q_{n+1/2})^T` applied to `DG W` is `sum_a` of `F_{n+1/2} (2 DG W) g_a`, and
  `F_{n+1/2}` is `I + H_m` because `F` is linear in `q`.
- **F4 the algorithmic stress** `S_alg = S(E_m) + (nu / n2) t(de)`, `nu = W(E_{n+1}) - W(E_n) - S(E_m) . de`, with `n2 =
  de_1^2 + de_2^2 + de_3^2 + (de_4^2 + de_5^2 + de_6^2)/2` and `t(de) = [de_1, de_2, de_3, de_4/2, de_5/2, de_6/2]` (`dg.rs`
  lines 253 to 271; Voigt strains with engineering shear): the structure matches H3 (`S = 2 DW(C)`, mid-point gradient plus
  the scaled increment, the numerator `W_{n+1} - W_n - grad W(mid) . increment`). **It differs in the metric of the
  norm.** In tensor components (`C = I + 2E`), the code's `n2` is `dE : dE`, the Frobenius norm, which counts each
  off-diagonal component twice; H3 with the independent components of `C` as in (59) counts it once. Worked out from H3
  with `pi = (C11, C22, C33, C12, C23, C31)` (`grad_pi W = (S11/2, S22/2, S33/2, S12, S23, S31)`, `S_alg = 2 DG W` on the
  diagonal and `DG W` off it, `dC = 2 dE`, `de_4 = 2 dE12`): `S_alg = S(E_m) + (nu / n2') t'(de)` with `n2' = de_1^2 + de_2^2
  + de_3^2 + (de_4^2 + de_5^2 + de_6^2)/4` and `t'(de) = [de_1, de_2, de_3, de_4/4, de_5/4, de_6/4]`. Both satisfy `S_alg .
  de = W_{n+1} - W_n` exactly (`t . de = n2`, `t' . de = n2'`), both are symmetric, both correct by `O(abs(dE)^2)`. They are
  two members of one family; which one Gonzalez 2000 writes cannot be settled without reading it. Registered as check G1
  and the record G2 below.
- **F5 the branch** `S_alg = S(E_m)` when `sqrt(n2) <= 1e-12` or `abs(nu) <= 64 eps (m(W_n) + m(W_{n+1}) + sum abs(S_m,i
  de_i))` (`dg.rs` lines 260 to 262): not in [HB07] (H5); ADR 0523 D3's own.
- **F6 St. Venant-Kirchhoff** `nu = 0`, `S_alg = D E_m = (S_n + S_{n+1})/2`: matches H4. (Simo and Tarnow's statement of the
  average is not read.)
- **F7 the approximate tangent** (`CC(E_m)/2` and `S_alg/2`, the derivative of the correction left out, ADR 0523 D3):
  [HB07] says nothing (H5); [SG18] page 6 remarks that tangents of Gonzalez-type schemes are not symmetric, consistent with
  ADR 0523 calling its symmetric tangent approximate. Not compared further.
- **F8 the neo-Hookean energy** of `dg.rs` (`W = (mu/2)(J^{-2/3} I_1 - 3) + (kappa/2)(J - 1)^2`, lines 161 to 190) and of
  `mat_hyper.rs` (lines 160 to 183): cited to Simo and Taylor 1991 and Holzapfel 2000, not read; [HB07] uses a general
  `W(C)` only. Not compared; ADR 0523 derives the stress and tangent from this form (checked by P4 to P6 of its table).
- **F9 the Mooney-Rivlin energy** of `mat_hyper.rs` (`c10 (Ibar_1 - 3) + c01 (Ibar_2 - 3) + (kappa/2)(J - 1)^2`, ADR 0541):
  ADR 0523 cites no source for it; no source read. Not compared.

The second-order claim of ADR 0523 ("`nu = O(abs(dE)^3)`, correction `O(abs(dE)^2)`") matches [SG18] section 4.1.2 (numerator
of third order, denominator of second, the term of second order).

## Design

No library or test change is planned (c5). The one difference found (F4, the metric) is registered as a check run on a
scratch copy only: G1 applies [HB07]'s metric to `discrete_gradient` in a `git archive` copy of the branch head and runs the
checks of the discrete gradient that ADR 0523 and ADR 0544 registered (the identity, the branch, the second order, the
large-strain cubes); G2 records how far the two variants are apart at a point. If G1 meets its limits the difference is a
choice within the family that keeps every registered property, and no change follows; if a row of G1 misses, this work
stops after recording it and reports that a change may be needed (the brief).

Files: this ADR; `docs/roadmap/proposals/0982-F-1141.json`; the committed mutation
`crates/rcfd-fem/tests/sa_dgm.mutation.patch` (a new file beside an existing test; no existing file is edited).

## Checks

The registered run is made once, in the worktree with `CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1141-discrete-gradient-sources-scratch\target`
and `CARGO_BUILD_JOBS=8`, after the commit of the mutation patch:

1. `cargo test -p rcfd-fem --release --lib -- --test-threads=1` (S1, and the rows P1, Q1 to Q3 printed with
   `nl_transient::dg` filtered in command 2)
2. `cargo test -p rcfd-fem --release --lib nl_transient::dg -- --test-threads=1 --nocapture` (the numbers of the
   unmutated main for G1's comparison)
3. `cargo test -p rcfd-fem --release --test sa_dgm -- --test-threads=1 --nocapture` (the named test file of the patch,
   unmutated: K1n, K1r of main)
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B2); `git diff 273d4ea3 --stat` (S3)
5. G1 and G2 on the scratch copy (below).

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1 | this ADR is the first commit of the work, alone, before any run (`git log --reverse --stat origin/main..HEAD`) | first, alone | the acceptance of F-1141; rule 1 | as stated | 1 | code verification |
| R2 | c2 | of the five sources ADR 0523 and ADR 0514 cite (table above), the number read in full, each with title, edition, page, URL and date | 5 of 5 | the acceptance of F-1141 | 0 of 5 (all searched before this text) | 0 | code verification |
| R3 | c3 | the Sources read addendum has one row per formula F1 to F9, each with its source or none, the place in it, the date read and matches or how it differs | 9 of 9 rows | the acceptance of F-1141 | 9 of 9 | 1 | code verification |
| R4 | c4 | every source not read is listed with its reason | 5 of 5 not-read sources listed | the acceptance of F-1141 | 5 of 5 | 1 | code verification |
| R5 | c5 | `git diff 273d4ea3 --stat` lists only this ADR, `docs/roadmap/proposals/0982-F-1141.json` and `crates/rcfd-fem/tests/sa_dgm.mutation.patch` (no library, test or limit change) | as stated | the acceptance of F-1141 | as stated | 1 | unchanged default output |
| G1a | c3, c5 (F4) | the copy with [HB07]'s metric (`dg.rs` line 253 `0.5 *` becomes `0.25 *`, line 269 `c * 0.5 * de[i]` becomes `c * 0.25 * de[i]`): P1 of `nl_transient::dg::tests::p1_p2_identity_and_svk_reduction` and Q1 of `tests_adr0544::q1_q4_identity_and_magnitude_with_the_f425_energies` | `<= 1e-12` each | ADR 0523 P1; ADR 0544 Q1 | `~1e-16` (the identity holds exactly for either metric, rounding only; main measured P1 `7.86e-17`) | ~1e4 | code verification |
| G1b | c3, c5 (F4) | the same copy: P3a, P3b, P3c of `tests::p3_branch_at_small_changes` and Q2, Q3 of `tests_adr0544::q2_q3_branch_and_second_order_with_the_f425_energies` | exact; `<= 5` | ADR 0523 P3a to P3c; ADR 0544 Q2, Q3 | exact; P3c `~1.2` (main `1.19`; the correction's size changes by a factor between 1/2 and 2 with the metric) | 1; ~2 | code verification |
| G1c | c3, c5 (F4) | the same copy: `sa_dgm.rs` `k0n_k1n_k2n_neo_hookean_cube_with_the_f425_energy` and `k0r_k1r_k2r_mooney_rivlin_cube`, every row (K0 converged, K1 energy, K2 momenta) | K1 `<= 1e-7`; K2 `<= 1e-10`, `<= 1e-8` | ADR 0544 K1n, K2n, K1r, K2r | K1 `~3e-9` (ADR 0544 measured `2.8e-9` on main; the energy is kept by the identity, which G1a checks, up to the Newton residual) | ~30 | code verification |
| G2 | c3 (F4, record) | in the same copy, one scratch-only unit test beside the others in `dg.rs`: over the pairs of P3c (cube neo-Hookean, base `0.1` with `abs(dE)` in `1e-5, 1e-4, 1e-3` and base `1e-3` with `1e-6, 1e-5, 1e-4`, 100 pairs each, the seed of P3), `max abs(S_alg,tensor - S_alg,HB)_inf / abs(S(E_m))_inf / (abs(dE)^2/abs(E_m))` | `<= 10` | twice ADR 0523 P3c's limit 5 (each variant is within 5 of `S(E_m)` by P3c and G1b; the triangle inequality) | `~1` | ~10 | code verification |
| S1 | defaults | `rcfd-fem --lib` on the branch, unedited: 0 failed | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| S2 | defaults | `sa_dgm.rs` on the branch, unedited: 0 failed (K1n, K1r printed) | 0 failed | rule 7; ADR 0544 | 0 failed | 1 | unchanged default output |
| B2 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. G1 and G2 run on the scratch copy only;
the G2 test is not committed. Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem
--release --all-targets -- -D warnings` (the crate whose `tests/` gets the patch; no source of it changes), `cargo test -p
rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1143` on the proposal, `python
scripts/process_report.py --check`. Each is made once.

## Negative controls and planned mutations

Negative control: R2 is expected to miss (all five cited full texts were found unreadable before this text); it is
registered with its limit so that the miss is recorded, not argued away.

| Id | Mutation (site, main 273d4ea3) | Must be caught by (at least one) |
|---|---|---|
| MU4 (committed, rule 16) | the correction direction with engineering shear while `n2` keeps the tensor metric: `s[i] += c * 0.5 * de[i];` (`dg.rs` line 269) becomes `s[i] += c * de[i];` (breaks the identity H3 guarantees) | K1r or K1n (`sa_dgm.rs`), Q1, P1 |
| MU1 | the correction dropped: `let corrected = n2.sqrt() > DELTA && nu.abs() > beta;` (`dg.rs` line 262) becomes `let corrected = false;` | K1n or K1r, P1, Q1 |

MU4 is committed as `crates/rcfd-fem/tests/sa_dgm.mutation.patch` (made with `git diff`), first line `# expect-fail: cargo
test --release -p rcfd-fem --target-dir target/mutation --test sa_dgm k0r_k1r_k2r_mooney_rivlin_cube`. That test exists
(line 442), is not ignored and runs K1r (limit `1e-7`, line 430); ADR 0523 measured MU4 at `3.0e-4` on its neo-Hookean cube.
No `sa_dgm.mutation.patch` exists on main. The mutations and G1 are applied one at a time, by `git apply` or a script, to one
`git archive` copy of the branch head in the scratch folder, made a git repository so that `git diff --stat` is shown before
each run and after each restore, built in the copy's `target/mutation`; for each, the unit tests `nl_transient::dg` and
`sa_dgm` `k0n_k1n_k2n_neo_hookean_cube_with_the_f425_energy` and `k0r_k1r_k2r_mooney_rivlin_cube` are run once with
`--no-fail-fast`. G1's variant is not a mutation: it is expected to pass every row (G1a to G1c).

## Size

Size (agent): partial; 0; 0; 1; 250000

(Partial expected: R2 misses, the five cited texts being unreadable to an agent. No further registration expected unless
the maintainer supplies the texts. No heavy run: the cubes have 81 unknowns. One question. Bytes: the brief's 57119, the
code, the two open papers, about 250000.)

## Decision rule

- **done** for F-1141: every row R1 to R5, G1a to G1c, G2, S1, S2 and B2 holds in its one registered run with no amendment,
  the defaults are bit-identical (R5, S1, S2, B2), and MU4 and MU1 are each caught by a registered check.
- **partial**: otherwise, in particular R2 below 5 of 5 (a cited source not read), a row missed, a row met only after an
  amendment, a row not run, or a mutation not caught.
- **todo**: the checks could not be run, or a default bit changed.

## What is not covered

- The full texts of the five cited sources (R2); nothing here is taken from them.
- The loads and damping of the step, the branch, the tangent and the two energies have no published statement read to
  compare with (F2, F5, F7 to F9); ADR 0523 derives them and its checks P1 to P6 and ADR 0544's E1, Q1 to Q4 verify them
  against the energy itself.
- No case-file key, no change of the step.

## Open questions for the maintainer

1. **The cited texts.** Options: (a) the maintainer, or a person in a browser, opens Gonzalez 2000 and Simo and Taylor 1991
   at the publisher (both free to read there: bronze, and the CC BY-NC-ND open archive) and Gonzalez 1996 and Simo and Tarnow
   1992 through a library, and a further registration under F-1141 records them; (b) accept the third-party HAL deposits as
   sources; (c) leave F-1141 partial with the secondary comparison. Recommendation (a), with (c) until then; (b) not, since
   their deposits are not by the authors or publishers. Not taken here (rule 6: it needs papers that cannot be obtained by
   the agent).
