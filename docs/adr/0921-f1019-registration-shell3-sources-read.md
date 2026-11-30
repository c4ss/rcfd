# ADR 0921: F-1019 registration: the sources of the Shell3 MITC3 tying and of its shear stabilisation, read and set against main's element line by line

Status: **REGISTERED 2026-11-30, written before any code of F-1019 and before any run of its checks.** Before this text
nothing of F-1019 was written, compiled or run in rcfd: the files and the open publications under "What was read" were
read (the publications fetched in this conversation into the scratch folder), and no arithmetic beyond the estimates of
the check table was done. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1019-shell3-sources-read.md` ([the brief](briefs/f1019-shell3-sources-read.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1019-shell3-sources-read`, at
the brief's commit 024216e7 (equal to `origin/main` as fetched in the worktree when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1019-shell3-sources-read-scratch`. Parents: [ADR 0454](0454-f419-registration-three-node-flat-shell.md)
(F-419, the element) and [ADR 0911](0911-f419-registration-adr-0454-checks-run-unamended.md) (its question 1, answered (b)).

## The item and the lead's decision

The acceptance of F-1019 (read from `docs/roadmap.json` by a script):

> The published papers behind the MITC3 tying points and the shear stabilisation factor (alpha = 0.1) of the three-node shell are found and read; a Sources read addendum to ADR 0454 cites each with what was read and states whether main's element agrees with it, line by line; any disagreement becomes its own registered item; no library change.

Its clauses: **c1** the papers are found and read; **c2** a Sources read addendum to ADR 0454 cites each with what was
read and states agreement line by line; **c3** each disagreement becomes its own item; **c4** no library change (and so
every default unchanged).

The lead's decision of 2026-11-30 (in the brief): ADR 0911's question 1 answered (b) on the maintainer's standing
instruction of 2026-11-26. Files owned: this ADR, an addendum appended to ADR 0454, new tests in `crates/rcfd-fem/tests/`
only where a stated property of a source can be checked, and `docs/roadmap/proposals/0921-F-1019.json`.

## What was read

In the repository: AGENTS.md, the rules (version 6, in full) and the brief (in full); ADR 0454 in full (in particular
"What was read", arithmetic 4, the limit L1, Addendum 1 and its question 1); ADR 0911 (its question 1 and the answer);
`crates/rcfd-fem/src/shell3.rs` lines 1 to 270 and 455 to 655 (the facet with `longest_edge`, `tying_coefficients`,
`shear_rows`, `stabilised_shear`, `local_stiffness_section`); `crates/rcfd-fem/src/shell.rs` (`TransverseShear`,
`SectionStiffness`, `ShearStiffness`, `homogeneous_section`, `SHEAR_FACTOR`); the heads of
`crates/rcfd-fem/tests/sa_shell3.rs` and its patch; the rows of `docs/reference-data.md` that name these sources (lines
1680, 1681, 1975, all marked NOT read); [the tolerance table](../process/tolerances.md); ADR 0918 and ADR 0588 (the
form of a registration and of a Sources read section); `scripts/process_report.py` (`checks_table`, `sec_r`).

Open publications fetched and read in this conversation (copies in the scratch folder, `src1`, `src2`, `src3`):

- **S1.** Y. Lee, P.-S. Lee, K.-J. Bathe, "The MITC3+ shell element and its performance", Comput. Struct. 138 (2014)
  12-23, the authors' copy at
  https://web.mit.edu/kjb/www/Principal_Publications/The_MITC3+_shell_element_and_its_performance.pdf . Read: section
  2.1 "The MITC3 shell finite element", Eqs. (1) to (5) and Fig. 2 (page 13, read as a rendered image of the page), Eqs.
  (9) and (10) (page 14), reference [1] (Lee and Bathe 2004). Eq. (5): `e_rt = e_rt^(1) + c s`, `e_st = e_st^(2) - c r`,
  `c = (e_rt^(3) - e_rt^(1)) - (e_st^(3) - e_st^(2))`; Fig. 2: tying point (1) on the edge `s = 0` at `r = 1/2`, (2) on
  the edge `r = 0` at `s = 1/2`, (3) on the edge `r + s = 1` at its mid-point with the component `e_qt`; "constant
  covariant transverse shear strain conditions along the edges"; interpolation `h_1 = 1 - r - s`, `h_2 = r`, `h_3 = s`.
- **S2.** Y. Lee, H.-M. Jeon, P.-S. Lee, K.-J. Bathe, "The modal behavior of the MITC3+ triangular shell element",
  Comput. Struct. 153 (2015) 148-164, at
  https://web.mit.edu/kjb/www/Principal_Publications/The_modal_behavior_of_the_MITC3_plus_triangular_shell_element.pdf .
  Read: section 2.2 "The MITC3 shell element", Eq. (5) and Fig. 2 (page 150, as an image); the same field, with `c`
  printed as `e_rt^(3) - e_rt^(1) - e_st^(3) + e_st^(2)`; "The MITC3 shell element passes the basic tests: zero energy
  mode, isotropy and patch tests" and "as the thickness decreases, some locking occurs in bending-dominated problems".
- **S3.** M. Lyly and R. Stenberg, "Stabilized finite element methods for Reissner-Mindlin plates", Forschungsbericht
  4-1999, Institut fur Mathematik und Geometrie, Universitat Innsbruck (draft of September 26, 2000), at
  https://math.aalto.fi/~rstenber/Publications/report-4-99.ps (PostScript, converted to PDF and read as rendered page
  images, its text not being extractable). Read: pages 1 to 9, 12 to 19, 24 to 27 and the references (30 to 32). In
  particular: (2.1) the plate model `G t^3 a(beta, eta) + G kappa t (grad w - beta, grad v - eta)`, page 4 "we will
  assume that `kappa = 1`" and the scaled form (2.7) with `t^-2`; (2.21) "`h_K` denotes the diameter of `K`"; section 4,
  Method 4.1 with the form (4.6) and the shear (4.7); Element 4.1 (page 16): for a triangle `R_k = P_k` and
  `S_k = [P_(k-1)]^2 + (eta, -xi) P~_(k-1)` (the rotated Raviart-Thomas space), the reduction operator `R_K` defined by
  (4.9), the edge mean of the tangential component, and the covariant map (4.3), (4.4); Remark 4.1 (page 17): for
  `k = 1` the form is `a(phi, eta) + sum_K (t^2 + alpha_K h_K^2)^-1 (R_K(grad z - phi), R_K(grad v - eta))_K`, "the
  linear element introduced and analyzed in [13]" (Brezzi, Fortin and Stenberg, M3AS 1 (1991) 125-151); section 5 (page
  26): "For the linear elements with `k = 1`, we choose the value of the stabilization factor as `alpha_K = 0.1` when `K`
  is a quadrilateral and `alpha_K = 0.2` when `K` is a triangle"; reference [30], Lyly, Stenberg and Vihinen 1993 (the
  bilinear element).
- **S4.** J. Schoberl and R. Stenberg, "Multigrid methods for a stabilized Reissner-Mindlin plate formulation", Helsinki
  University of Technology, Institute of Mathematics, Research Reports A512 (2006), at https://math.aalto.fi/reports/a512.pdf .
  Read: sections 1 and 2 (pages 1 to 7) and the numerical section 4: "`h_K` denotes the diameter of `K`"; Method 2.1;
  Remark 2.1, (2.27): for triangles with `k = 1` the form `a(phi, eta) + sum_K (t^2 + alpha h_K^2)^-1 (grad z - phi,
  grad v - eta)_K`, "there is no upper limit for the parameter alpha", first proposed by Fried and Yang and analysed by
  Pitkaranta. No value of alpha is stated.
- **S5.** R. Stenberg, "A new finite element formulation for the plate bending problem", in Asymptotic Methods for
  Elastic Structures (1995) 209-221, at https://math.aalto.fi/~rstenber/Publications/anewrm.ps . Read: pages 1 and 2 only
  (the model and the scaling with `kappa = 1`, as S3).

Tried and not obtained:

- P.-S. Lee and K.-J. Bathe, "Development of MITC isotropic triangular shell finite elements", Comput. Struct. 82
  (2004) 945-962 (doi 10.1016/j.compstruc.2004.02.004): the authors' folder at
  `https://web.mit.edu/kjb/www/Principal_Publications/Development_of_MITC_isotropic_triangular_shell_finite_elements.pdf`
  gave 404; the publisher's copy is not open. P.-S. Lee's thesis "On triangular finite elements for general shell
  structures" (MIT, 2004, http://hdl.handle.net/1721.1/28303) was found; its PDF bitstream gave 429 (too many requests)
  twice.
- M. Lyly, R. Stenberg and T. Vihinen, "A stable bilinear element for the Reissner-Mindlin plate model", Comput. Methods
  Appl. Mech. Engrg. 110 (1993) 343-357: no open copy found by search; publisher's copy not open.
- K.-U. Bletzinger, M. Bischoff and E. Ramm, Comput. Struct. 75 (2000) 321-334 (DSG3): no open copy found. A search hit
  on a conference site of a software vendor was not used (rule 4).
- `https://core.ac.uk/download/29181767.pdf` and `https://core.ac.uk/download/35457948.pdf` (search hits on stabilised
  plate elements): 403. arXiv 1306.4811 (a CS-DSG3 paper) was read in its section 2 and states no stabilisation; not a
  source here.

## Design

No library change (c4). The work is the reading above, the line-by-line comparison (written as the Sources read
addendum of ADR 0454 and repeated in Addendum 1 here), one new test file that checks the stated properties of S1 and S3
against main's element, and the follow-up item for each disagreement.

### The comparison, as found on reading (the claims the test checks are marked T)

| Line | Main (`shell3.rs`, ADR 0454) | Source, place | Finding |
|---|---|---|---|
| L1 | the assumed shear in the lowest-order edge space `gamma = (a1 - b Y, a2 + b X)` (lines 457 to 483, 513 to 518) | S1 Eq. (5), S2 Eq. (5): covariant `e_rt = e1 + c s`, `e_st = e2 - c r`; S3 Element 4.1, (4.8) with `k = 1`: `[P_0]^2 + (eta, -xi) P_0` | agrees (T). With `x = x_0 + g_r r + g_s s`, the covariant components `gamma . g_r`, `gamma . g_s` of main's field are a constant plus `b J (s, -r)`, `J = g_r x g_s`: the same three-parameter space. |
| L2 | tying of the tangential shear at the three edge mid-points (lines 463 to 476) | S1 Fig. 2: (1) at `(1/2, 0)`, (2) at `(0, 1/2)`, (3) at `(1/2, 1/2)`; S3 (4.9): the edge mean of the tangential component | agrees (T). A covariant component along an edge is the edge length times the tangential component; for linear `w` and `beta` the mid-point value is the edge mean. |
| L3 | the tied value `g_e = (w_j - w_i) / l_e + (beta_i + beta_j) / 2 . t_e` (lines 469 to 475) | S1 Eqs. (2), (3): the displacement-based covariant strain at the tying point, linear `h_i` | agrees (T): the chord rule is exact for linear `w`; the average is the value of linear `beta` at the mid-point. |
| L4 | the three coefficients by a 3 x 3 solve (lines 477 to 483) | S1 Eq. (5) gives `c` in closed form; S2 the same with the bracket opened | agrees (T): both fix the one field of L1 by the same three conditions. Only the combination `e_rt^(3) - e_st^(3)` (the hypotenuse component of Fig. 2) enters `c`. |
| L5 | the shear energy by the three mid-edge points (lines 618 to 646), exact for the quadratic integrand | S3 (4.6), (4.12): the exact integral over `K` | agrees (T). |
| L6 | the factor `t^2 / (t^2 + alpha h^2)` on `H` (lines 531 to 540) | S3 Remark 4.1, (4.12); S4 (2.27): `(t^2 + alpha_K h_K^2)^-1` in the form scaled by `G t^3` with `kappa = 1` | agrees for `kappa = 1` (T). For `kappa != 1` main uses `kappa G t^3 / (t^2 + alpha h^2)`; S3 and S5 scale with `kappa = 1` and are silent on where `kappa` goes. Not a disagreement; recorded (question 2). |
| L7 | `h` the longest edge (`Facet3::longest_edge`, lines 212 to 223, 534) | S3 (2.21) and S4 page 5: `h_K` the diameter of `K` | agrees (T): the diameter of a triangle is its longest edge. |
| L8 | `alpha = SHEAR_STABILISATION = 0.1` (line 48), for triangles | S3 page 26: `alpha_K = 0.2` for triangles and `0.1` for quadrilaterals, `k = 1`; S3 Remark 3.2 and S4 Remark 2.1: any `alpha > 0` is stable for linear triangles | **disagrees** in its provenance: the read source's value for triangles is 0.2; 0.1 is its value for quadrilaterals. Main's 0.1 is admissible (stable) but is not "the value of those papers" for a triangle, as ADR 0454 arithmetic 4 says. Becomes a follow-up item (c3). |
| L9 | the shear force reported from `H_e` and the tied strain (ADR 0454 arithmetic 4) | S3 (4.7) with `k = 1`: `q_h = (t^2 + alpha_K h_K^2)^-1 R_K(grad w_h - beta_h)` | agrees (with `kappa = 1`); not tested here (the resultants are ADR 0454's checks). |

### The new test (T): `crates/rcfd-fem/tests/sa_shell3_sources.rs`

An independent construction of the shear stiffness from S1 Eqs. (1) to (5), Fig. 2, and S3 (4.12), (2.21), written in
the test from the sources' statements and not from `shell3.rs`:

- natural coordinates `(r, s)` with `h_1 = 1 - r - s`, `h_2 = r`, `h_3 = s` on the facet's local node coordinates
  (`shell3::facet(..).local`), `g_r = P_2 - P_1`, `g_s = P_3 - P_1` (S1 Eq. (4) restricted to the flat mid-surface);
- for each of the 18 local unknowns the displacement-based covariant shear `gamma_r = w_,r + beta . g_r`, `gamma_s =
  w_,s + beta . g_s` at the four tying evaluations of Fig. 2, with `beta = (theta_y, -theta_x)` (the rotation convention
  of the repository, ADR 0432 arithmetic 3) interpolated by `h_i`;
- `c` by S1 Eq. (5), the field `(gamma_r^(1) + c s, gamma_s^(2) - c r)`, mapped to Cartesian components by `J^-T`;
- `H = kappa G t t^2 / (t^2 + alpha h^2)`, `h` the diameter (the largest of the three edge lengths);
- the energy integrated by the interior three-point rule `(1/6, 1/6), (2/3, 1/6), (1/6, 2/3)`, weights `A/3` (exact for
  quadratics; a different rule from main's mid-edge rule).

Main's shear part is isolated without touching private code: `D_main = K(alpha = 0.1) - K(alpha = 0)` from
`shell3::local_stiffness_section` with `Shell3Options::default()` and `Shell3Options::default().stabilisation(0.0)`
(membrane, bending and drilling do not depend on `alpha` and cancel); `D_src = S(0.1) - S(0)` from the construction.
Section `shell::homogeneous_section(steel, t)`, `E = 2e11`, `nu = 0.3`.

Geometries: G1, the scalene triangle `(0.1, 0.2, 0.0), (1.3, 0.35, 0.2), (0.45, 0.9, 0.5)` in all six orderings of its
nodes (so the longest edge is first, second and third, and each orientation occurs); G2, the right triangle `(0, 0,
0), (1, 0, 0), (0, 1, 0)` (S2 Fig. 5) in all six orderings; each at `t = 0.1` and `t = 0.01`: 24 cases.

## Checks

The registered runs are made once each, in the worktree, `CARGO_TARGET_DIR` set to the scratch folder's `target`,
`CARGO_BUILD_JOBS=8`, at the commit of the test (after this registration):

- R-1: `cargo test -p rcfd-fem --release --test sa_shell3_sources -- --nocapture`.
- R-2: `cargo test -p rcfd-fem --release --test sa_shell3_bits` (the default digests of Shell3).
- L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.
- F: `python scripts/fmt_check.py rcfd-fem`; C: `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`
  (before R-1).

Estimates: SR1 only rounding separates the two routes; the matrices are of size up to `E t ~ 2e10` (membrane) and the
shear difference of size `kappa G t (1 - s) ~ 5e9` at `t = 0.1`, `h ~ 1.3`; the cancellation of the `alpha`-free parts
leaves about `1e-16 x 2e10 x 10 = 2e-5` absolute, `~ 1e-14` relative. N1: the displacement shear differs from the tied
shear at order one (ADR 0454 N5 measured a factor 300 in the plate deflection). N2: on G1 the first edge and the
diameter differ by tens of percent, so the factor differs at order `1e-1`.

| Id | Clause | Check (test, name) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1a | c1 | each of the two devices (the MITC3 tying; the stabilisation form, `h` and `alpha`) is read in at least one open publication of its originating authors and located by equation, figure or page in this ADR | located, each | the acceptance ("found and read"); rule 4 (a source read and located) | S1, S2 for the tying; S3, S4 for the stabilisation | 1 | code verification (of the record) |
| C1b | c1 | the three papers ADR 0454 named for these devices (Lee and Bathe 2004; Lyly, Stenberg and Vihinen 1993; Bletzinger, Bischoff and Ramm 2000) are themselves read | all three read | the acceptance, read strictly ("the published papers behind") | 0 of 3 (not obtained at the time of writing; one further attempt at the 2004 thesis before the addendum) | 0 | code verification (of the record) |
| C2 | c2 | the Sources read addendum is appended to ADR 0454, nothing above it changed (`git diff` of that file shows only added lines at its end), each source with address and what was read, each of L1 to L9 with agree or disagree | present, complete | the acceptance | present | 1 | code verification (of the record) |
| SR1 | c2 (L1 to L7) | `sa_shell3_sources::sr1_shear_stiffness_is_mitc3_of_lee_bathe_with_lyly_stenberg_factor`: `max abs(D_main - D_src) / max abs(D_src)` over the 24 cases | `<= 1e-12` | tolerance table, "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates) | `1e-14` | 100 | code verification |
| N1 | c2 (control) | `sa_shell3_sources::n1_displacement_shear_is_not_the_source_field`: as SR1 with main's `TransverseShear::FullIntegration`, the smallest over the 24 cases | `>= 1e-3` | the tolerance table's note on negative controls (from SR1's row, raised to a size no rounding reaches) | `~ 1` | 1000 | code verification |
| N2 | c2 (control) | `sa_shell3_sources::n2_first_edge_in_place_of_the_diameter_is_seen`: as SR1 with the construction's `h` the first edge, the smallest over the G1 cases whose first edge is not the longest | `>= 1e-3` | as N1 | `~ 1e-1` | 100 | code verification |
| D1 | c3 | each "disagrees" of the comparison has its own follow-up item in `docs/roadmap/proposals/0921-F-1019.json`, and `python scripts/roadmap_proposals.py check --start 1020` on that file exits 0 | one per disagreement; exit 0 | the acceptance ("its own registered item"); rule 9 | one (L8); exit 0 | 1 | code verification (of the record) |
| B1 | c4 | G1: `baseline_hashes` passes; the file unchanged | passes | rule 3; tolerance table, "Bit-identity of default output" | passes | 1 | unchanged default output |
| B2 | c4 | R-2 and L pass | passes | rule 7; tolerance table, "Bit-identity of default output" | passes | 1 | unchanged default output |
| B3 | c4 | `git diff --stat 024216e7 -- crates/*/src` at the end is empty | empty | the acceptance ("no library change") | empty | 1 | unchanged default output |
| M | c2 | MU1 to MU4 below each caught by SR1 | caught | rule 16 | caught | 1 | code verification |
| F | (rule 7) | F: exit 0 | exit 0 | rule 7 | exit 0 | 1 | code verification |
| C | (rule 7) | C: exit 0 | exit 0 | rule 7 | exit 0 | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case. L8 has no test: the disagreement is in
the value's provenance, which no run of main can show; it is a row of the comparison and the follow-up's subject. L9 is
not tested (ADR 0454's checks cover the resultants).

Beside these, by rule 7, after the addendum: `cargo test -p rcfd-cli --release --test docs_site`, the proposal check
(D1) and `python scripts/process_report.py --check`. Each is made once.

## Negative controls and planned mutations

N1 and N2 are in the table. Mutations, each on a scratch copy made by `git archive` of the test commit, built with
`--target-dir target/mutation`, `git diff --stat` shown before each run; each must make SR1 fail:

| Id | Mutation in `crates/rcfd-fem/src/shell3.rs` | Must be caught by |
|---|---|---|
| MU1 | `stabilised_shear`: `t * t / (t * t + alpha * h * h)` to `t * t / (t * t + alpha * h)` (L6) | SR1 |
| MU2 | `stabilised_shear`: `let h = f.longest_edge;` to the length of the first edge (L7) | SR1 (the orderings whose first edge is not the longest) |
| MU3 | `tying_coefficients`: the rotation average over `[i, j]` to `[i, i]` (one-sided tying, L3) | SR1 |
| MU4 | `shear_rows`: the linear part dropped, `coef[0][q] - coef[2][q] * p[1]` to `coef[0][q]` and `coef[1][q] + coef[2][q] * p[0]` to `coef[1][q]` (L1) | SR1 |

MU1 is committed as `crates/rcfd-fem/tests/sa_shell3_sources.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_shell3_sources sr1_shear_stiffness_is_mitc3_of_lee_bathe_with_lyly_stenberg_factor`.

## Size

Size (agent): partial; 0; 0; 3; 260000

Expected outcome partial: C1b is known not met at the time of writing (the three papers could not be obtained), and the
rule below reads the acceptance strictly. Bytes to read: the repository files above (about 110 kB) and the five
publications (about 150 kB of their text read).

## Decision rule

Done for F-1019 if every row of the table holds in its registered run with no amendment (C1a, C1b, C2, SR1, N1, N2,
D1, B1 to B3, M, F, C), the defaults are bit-identical and each mutation is caught by a registered check; partial
otherwise. A miss is recorded with its number and cause, not run again.

## Open questions for the maintainer

1. **C1b: the originals not obtained.** The 2004 MITC3 paper and the 1993 stabilisation paper are not open; their
   devices were read in the same authors' later publications (S1, S2; S3). Options: (a) accept S1 to S3 as the sources
   and record F-1019 done on the next registration that reads nothing more; (b) keep F-1019 partial until the 2004 paper
   (or Lee's 2004 thesis, open at MIT but refused with 429 here) and the 1993 paper are read, by a library copy the
   maintainer supplies; (c) drop C1b's strict reading. Recommendation: (b) for the thesis only, which is open and holds
   the 2004 work, and (a) for the 1993 paper, which is the bilinear element and not the triangle's source (S3 names [13],
   Brezzi, Fortin and Stenberg 1991, for the stabilised linear triangle). Not taken: it bears on the item's scope (rule 6).
2. **L6: where `kappa` goes.** S3 and S5 set `kappa = 1`; main multiplies the stabilised factor by `kappa = 5/6`
   (`kappa G t^3 / (t^2 + alpha h^2)`); the other reading is `G t^3 / (t^2 / kappa + alpha h^2)`, which equals main's
   with `alpha` replaced by `kappa alpha`. Options: (a) keep main's, as an admissible reading; (b) fold it into the
   follow-up of L8. Recommendation: (b), since both change only the effective `alpha`.
3. **L8: alpha 0.1 for triangles.** Options: (a) a follow-up item that sets main's value against S3's 0.2 on ADR
   0454's plate checks (SS1, SS2, CY1) and decides by a limit fixed in its registration, opt-in and the default kept;
   (b) leave 0.1 with the corrected provenance only. Recommendation: (a), proposed as the follow-up (c3). Changing the
   default would change Shell3 results and goldens, so it is not taken here (rule 6).

## What is not covered

The shear resultants (L9) and every other part of Shell3 (membrane, bending, drilling, mass, loads), which ADR 0454 and
ADR 0911 check. The MITC3+ element of S1 and S2. The 2004 paper's own text, the 1993 paper and the DSG3 paper (not
obtained). No reference-data fragment is written: the brief does not list one among the owned files; the rows of
`docs/reference-data.md` that mark these sources NOT read are named in Addendum 1 for the lead.

## Amendment 1 (2026-11-30): N2's set-up, written after its registered run and before the corrected run

The registered run R-1 (at 90cc74a5, log `run.log` in the scratch folder) **missed N2**: `2.3115e-4` over the 8 G1 cases
whose first edge is not the longest, limit `>= 1e-3`. SR1 (`7.07e-16`, limit `1e-12`) and N1 (`1.541e-1`, limit
`>= 1e-3`) were met. The miss is kept as it is: the test is renamed
`n2_first_edge_in_place_of_the_diameter_is_seen_known_miss`, ignored, its limit `1e-3` and the measured `2.3115e-4` in its
ignore reason and comment (rule 2).

Diagnosis (arithmetic after the run, from the edge lengths of G1, `1.2258`, `1.0559`, `0.9287`): the compared quantity is
`D = K(0.1) - K(0) = (s - 1) S_0`, `s = t^2 / (t^2 + alpha h^2)`. Changing `h` changes `D` by `abs(s - s') / (1 - s)`
relative. At `t = 0.01`, `s = 6.6e-4`, so the `-1` dominates and the change is `2.311e-4` (first edge `1.0559`) and
`4.93e-4` (`0.9287`): the smallest, `2.311e-4`, is the measured value. At `t = 0.1` it is `2.12e-2` and `4.43e-2`. The
registration's estimate (`~ 1e-1`) ignored the `-1`: a defect of the set-up, not of main or of the construction. The
control's purpose (that the construction's `h` is seen by the comparison) is unchanged.

Corrected check, registered here before its run:

| Id | Clause | Check (test, name) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| N2b | c2 (control) | `sa_shell3_sources::n2b_first_edge_in_place_of_the_diameter_is_seen_at_t_0_1`: as N2 on the 4 G1 cases at `t = 0.1` whose first edge is not the longest, the smallest | `>= 1e-3` | as N2 (the tolerance table's note on negative controls) | `2.12e-2` | 21 | code verification |

Run R-1b, once: `cargo test -p rcfd-fem --release --test sa_shell3_sources n2b_ -- --nocapture`. By the decision rule
the item is partial on this amendment alone (and on C1b). Nothing else of the registration changes.

## Addendum 1: results (2026-11-30)

Commits: 6a52afa0 (this registration, alone), 90cc74a5 (the test), 1728272f (Amendment 1, alone), 38f37d9b (N2 kept as
a known-miss record, N2b), then the commit of this addendum, the ADR 0454 addendum, the mutation patch and the proposal.
Logs in the scratch folder: `run.log` (R-1, R-2, L, G1 at 90cc74a5), `run1b.log` (R-1b at 38f37d9b), `mut.log`,
`clippy.log`.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1a | located, each | tying: S1 Eq. (5), Fig. 2; S2 Eq. (5), Fig. 2. Stabilisation: S3 (2.21), (4.12), page 26; S4 (2.27) | yes |
| C1b | all three read | 0 of 3: Lee and Bathe 2004 (thesis PDF refused with 429 a third time, after the registration), Lyly, Stenberg and Vihinen 1993, Bletzinger, Bischoff and Ramm 2000 not obtained | **no** |
| C2 | present, complete | the Sources read section appended to ADR 0454 (39 added lines, nothing else changed in that file), five sources with addresses, L1 to L9 | yes |
| SR1 | `<= 1e-12` | `7.07e-16` (largest of the 24 cases, G1 order `[1, 2, 0]` at `t = 0.01`) | yes |
| N1 | `>= 1e-3` | `1.541e-1` | yes |
| N2 | `>= 1e-3` | `2.3115e-4` (set-up defect, Amendment 1); kept as `..._known_miss`, ignored | **no** |
| N2b | `>= 1e-3` (Amendment 1) | `2.1687e-2` over 4 cases | yes, after amendment |
| D1 | one per disagreement; exit 0 | one follow-up (L8) in `0921-F-1019.json`, read by the check as F-1020 (new, deps F-1019); `roadmap_proposals.py check --start 1020` exit 0 | yes |
| B1 | passes | 3 passed, 1 ignored (the existing ignored record); the file unchanged | yes |
| B2 | passes | R-2: 1 passed; L: 17 passed, 1 ignored | yes |
| B3 | empty | `git diff --stat 024216e7 -- crates/*/src` empty | yes |
| M | caught | MU1 to MU4 each caught by SR1 (MU1 `1.93e-2`, MU3 `3.54e-1`, MU4 `2.78e-2`; MU2 failed SR1, its number not captured by the log filter, and also N2b at `2.1e-16`) | yes |
| F | exit 0 | exit 0 (the first call showed a rustfmt diff in the new test, formatted before any run) | yes |
| C | exit 0 | exit 0 (before R-1, and again after the test change of 38f37d9b) | yes |

Mutations: on a `git archive` copy of 90cc74a5 with the test of 38f37d9b, `--target-dir target/mutation`, `git diff
--stat` shown before and after each; every mutant is on the path of `local_stiffness_section` that SR1 calls. MU1 is
committed as `crates/rcfd-fem/tests/sa_shell3_sources.mutation.patch`; every committed `*.mutation.patch` of
`crates/*/tests` still applies (`git apply --check`).

Deviations: N2 missed on its set-up and was replaced by N2b through Amendment 1. Not run: `npm test` (no Studio file);
the whole suite (the lead's). Actual size: partial; 0 further registrations; 0 heavy runs; 3 questions; about 280000
bytes read (the five publications as page images and text).

**Decision: partial**, by the registered rule: C1b is not met (the three original papers were not obtained), and N2 was
met only as N2b after an amendment. Every other row holds, the defaults are bit-identical and every mutation is caught.

### Open questions for the maintainer

The three questions of the registration stand as written, with their recommendations: 1 (C1b: read Lee's 2004 thesis
when MIT serves it, and accept S3 in place of the 1993 bilinear paper), 2 (`kappa` folded into the follow-up), 3 (the
follow-up for alpha on triangles). Not taken (rule 6).

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 0921, 2026-11-30, partial: the MITC3 tying (Lee, Lee and Bathe 2014 and 2015, Eq. (5), Fig. 2) and the stabilisation (Lyly and Stenberg report 4-1999, (2.21), (4.12), page 26; Schoberl and Stenberg A512) read from open copies and set against main line by line in a Sources read addendum to ADR 0454; main's shear stiffness equals the sources' construction within 7.1e-16 (limit 1e-12) on 24 triangles, four mutations caught, no library change, defaults unchanged; one disagreement (alpha 0.1, the source's quadrilateral value; 0.2 for triangles) proposed as its own item; the 2004 and 1993 originals not obtained, and N2 met only as N2b after amendment 1.

> Gap: The 2004 MITC3 paper of Lee and Bathe (or Lee's MIT thesis of 2004, open but refused with 429), the 1993 paper of Lyly, Stenberg and Vihinen and the DSG3 paper of 2000 were not obtained and read (ADR 0921 C1b); the negative control N2 was met only as N2b after amendment 1.

> Follow-up: Shell3 shear stabilisation factor against the triangle value of Lyly and Stenberg (deps F-1019). Acceptance: Every limit not stated here is registered in the ADR before the run. An opt-in Shell3 option takes the stabilisation factor alpha = 0.2, the value Lyly and Stenberg (report 4-1999, section 5, page 26) use for linear triangles, and the factor kappa placed as a registered reading of their scaling with kappa = 1; ADR 0454's plate and shell checks SS1, SS2 and CY1 are run with 0.1 and 0.2 and the registration decides by a limit fixed in advance whether the default should change, as a question for the maintainer; models that do not ask for the option keep their bits.

The same entries are in `docs/roadmap/proposals/0921-F-1019.json`.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: read Lee's 2004 thesis once MIT serves it, and accept the Lyly and Stenberg report in place of the 1993 paper. Question 2: kappa's place is folded into F-1020. Question 3: an opt-in study under F-1020; the default stays alpha = 0.1.

Merged at ad1ca285.
