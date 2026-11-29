# ADR 0875: F-383 registration: ADR 0284's checks of the consistent mass matrix and the linear modal analysis, run as registered with C5 from the start and no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-383 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0284's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f383-mass-modal-unamended.md` ([the brief](briefs/f383-mass-modal-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f383-mass-modal-unamended`, at
the brief's commit 9fb2f053 (equal to `origin/main` when this was written, after a fetch). Scratch folder
`E:/projects/cfd/w49i-work/f383-mass-modal-unamended-scratch`. This is a further registration of roadmap item F-383; its
parent is [ADR 0284](0284-mass-matrix-and-modal-analysis.md), whose checks it runs again. The brief names the file
`0875-f-383-registration-<slug>.md`; the name here has `f383`, the form of rule 13 (`NNNN-fMMM-registration-...`) and of
ADRs 0855, 0856 and 0874.

## The item and the lead's decision

The acceptance of F-383 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Consistent mass matrix for Tet4, Hex8 and Tet10: for a box, the total mass, the centre of mass and the inertia tensor obtained from rigid motions r^T M r equal the closed forms within 1e-12. Modal analysis: a free box has six frequencies below 1e-6 of the seventh; a fixed-free bar with nu = 0 has f_n = (2n - 1) sqrt(E/rho)/(4 L), n = 1, 2, 3, within 0.5 percent on a registered mesh, and the error of f_1 falls at an observed order >= 1.8 with Hex8; a cantilever of slenderness 20 and square section has its first bending frequency within 1 percent of (1.8751)^2 sqrt(E I/(rho A L^4))/(2 pi) and its second (4.6941) within 2.5 percent with Tet10, the Euler-Bernoulli value less the shear and rotary-inertia correction estimated in the registration (0.15 and 0.9 percent); on a symmetric Hex8 mesh the two bending planes give the same frequency within 1e-6 relative; mode shapes are M-orthonormal within 1e-9.

Its gap: "All numbers are met; the item stays partial until the maintainer accepts amendment 2 (check C5 of the element
mass matrices, added after mutation M8 survived the registered checks)."

The lead's decision of 2026-11-29 (in the brief): ADR 0284's checks are run again on main, with C5 registered from the
start and M8 among the mutations with C5 as its catcher and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633
and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). ADR 0284's
clauses are kept: **a1** a consistent mass matrix for Tet4, Hex8, Tet10; on a box **a2** the total mass, **a3** the centre
of mass, **a4** the inertia tensor from `r^T M r`, each within `1e-12` of the closed form; **a5** a free box, six
frequencies below `1e-6` of the seventh; **a6** a fixed-free bar, `nu = 0`, `f_n = (2n - 1) c / (4 L)`, `n = 1, 2, 3`,
within 0.5 percent on a registered mesh; **a7** the error of `f_1` falls at an observed order `>= 1.8` with Hex8; **a8**,
**a9** a cantilever of `L / b = 20`, square section, Tet10: the first bending frequency within 1 percent and the second
within 2.5 percent of the Euler-Bernoulli value less the registered shear and rotary-inertia correction; **a10** on a
symmetric Hex8 mesh the two bending planes within `1e-6` relative; **a11** mode shapes M-orthonormal within `1e-9`. ADR
0284's readings are kept as it registered them: "slenderness 20" as `L / b = 20`, and the correction as the exact
Timoshenko one, `c_1 = 1.988e-3`, `c_2 = 1.3611e-2` (`kappa = 5/6`; ADR 0284 D6, its open point 4), with the pure
Euler-Bernoulli reading checked beside it (T1b).

Two set-ups that ADR 0284 reached by amendment are here the set-ups, named before the run, as ADR 0855 did with ADR 0611's
corrected set-up: the cantilever runs pass the residual tolerance `1e-7` to the eigensolver (ADR 0284 amendment 1, the
residual floor `c eps lambda_max / lambda_1` of a slender model; the tests on main that do so are
`s1_amended_...`, `t2_amended_...` and `t1_amended_...`), and C5 (ADR 0284 amendment 2) is a registered row. ADR 0284's
first cantilever runs at `1e-10` stay ignored records and are not run (rule 2).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0284 in full (the acceptance and its clauses a1 to a11,
D1 to D9, the arithmetic, the set-ups, the checks, the controls N1 and N2, the mutations M1 to M9, the decision rule,
amendments 1 and 2, Addendum 1 with its measured numbers, its remaining questions and roadmap entries);
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the form; the test file on main
`crates/rcfd-fem/tests/sb_modal.rs` in full (1015 lines); the head and test names of
`crates/rcfd-fem/tests/sb_modal_scale.rs` (ADR 0354, F-457); `crates/rcfd-fem/src/mass.rs` in full (165 lines);
`crates/rcfd-fem/src/modal.rs` lines 1 to 100 by search and 187 to 294 in full; `crates/rcfd-fem/src/element.rs` at the
mass rules of the four solid elements (lines 364, 400, 425, 454) and at `integration_points` (lines 231 to 239: the weight
is `w det J`); [the tolerance table](../process/tolerances.md); `verify_patch` of `scripts/push_main.py`; the table parser
of `scripts/process_report.py` (`checks_table`, `sec_r`); the list of committed `*.mutation.patch` files under
`crates/rcfd-fem/tests/` (none for `sb_modal`); the roadmap entry of F-383 (by a script). ADR 0354, ADR 0273 and ADR 0283
were not read again: the parts this work uses are quoted in ADR 0284 and the note of F-383.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0284's measured number,
or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0284 D1 to D9 (the consistent mass by the mass rules of ADR 0273, `tet_4`,
`gauss_3`, `tet_14`, through `assemble_with`; the rigid-motion mass properties; the elimination of zero constraints; the
eigen route of ADR 0283 and the shift rule of D4; the bar's 1-D chain bounds; the cantilever's Timoshenko reference; the
identification of modes by shape); the code is the library on main and the test files on main, none changed. No new test
is written: every clause of the acceptance has a test on main (the table below gives the assertion of each), and C5,
which ADR 0284 added by amendment 2, is on main as `c5_element_mass_closed_forms` (line 893) and is registered here from
the start.

### The models (named before the run)

As `sb_modal.rs` builds them (ADR 0284 "Set-ups"; steel `E = 2e11` Pa, `rho = 7850`, seed `0xF383_0284`): the mass box MB
(lines 25 to 27; 4 x 3 x 3 cells, interior nodes moved, tags 10 to 12) and the free box FB (lines 28 to 30; 3 x 2 x 2
cells, tags 20 to 22), built by `box_of` (line 125, Tet10 by `upgrade_to_tet10` of the moved Tet4 box); the bar `bar`
(line 479; `L = 1`, `b = 0.1`, `nu = 0`, rollers `u_x` on `xmin`, `u_y` on `ymin`, `u_z` on `zmin`) with Hex8 8, 16, 32,
Tet4 32 and Tet10 8 cells along; the cantilever `cantilever` (line 604; `L = 1`, `b = 0.05`, `nu = 0.3`, all components
held on `xmin`), Hex8 40 x 2 x 2, Tet10 40 x 2 x 2, Tet10 20 x 1 x 1 and 80 x 4 x 4, run by `run_cantilever_with`
(line 629, six modes, bending modes those with `e_y + e_z >= 0.02`, at least four asserted at line 663) with
`ModalOptions::new(6).tolerance(CANT_TOLERANCE)`, `CANT_TOLERANCE = 1e-7` (line 749); the references `bar_exact` (line
488), `bar_discrete` (line 493), `f_eb` (line 613) and `f_ref` (line 619, `TIMO_C` of line 39); the single tetrahedron and
the rectangular Hex8 element of C5 (lines 895 and 929 to 941).

### The tests of the run

The tests of `sb_modal.rs` that are not ignored:

- T-C `c1_to_c4_box_mass_properties_and_n1` (line 296): C1 to C4, N1.
- T-F `f1_to_f3_free_box_and_n2` (line 412): F1 to F3, N2.
- T-B `b1_to_b5_fixed_free_bar` (line 559): B1 to B5 and the bar's M-orthonormality.
- T-D `d1_modal_bit_identical_for_1_and_8_threads` (line 584): D1.
- T-S `s1_amended_symmetric_hex8_cantilever_bending_planes` (line 752): S1.
- T-T2 `t2_amended_tet10_cantilever_covering` (line 770): T2.
- T-C5 `c5_element_mass_closed_forms` (line 893): C5.
- T-X `x1_refusals` (line 974): X1.

and the heavy record T-T1 `t1_amended_tet10_cantilever_heavy` (line 788, `#[ignore]` as ADR 0284 registered it, about
39 000 unknowns, 2.9 s in ADR 0284's run): T1, T1b, run once by name with `--ignored --exact`. Not run: the ignored
records `s1_symmetric_hex8_cantilever_bending_planes` (line 689), `t2_tet10_cantilever_covering` (line 707) and
`t1_tet10_cantilever_heavy` (line 724) of ADR 0284 amendment 1 (rule 2). Each row prints its number and `met` or `MISSED`
(`Checks::at_most`, `at_least`, `holds`, lines 64 to 89) before the test's one assertion (`Checks::finish`, line 91), so
a miss of one row does not hide the others of its test; T-D asserts at lines 596 and 597.

## Checks

The registered run is, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

1. `cargo test -p rcfd-fem --release --test sb_modal --test sb_modal_scale --test sb_elements --test sb_loads --test sb_model --test sb_static -- --test-threads=1 --nocapture`
   (the last five files are row E1; their ignored tests are not run);
2. `cargo test -p rcfd-fem --release --test sb_modal t1_amended_tet10_cantilever_heavy -- --ignored --exact --test-threads=1 --nocapture` (T1, T1b);
3. `cargo test -p rcfd-fem --release --lib` (E1);
4. `cargo test -p rcfd-api --release --test baseline_hashes` (H1).

Every limit is ADR 0284's, unchanged. Estimates are ADR 0284's measured numbers of its registered runs (largest over the
rows of the check; for a lower bound the smallest); margins are limit over estimate, or estimate over limit for a lower
bound. The line is that of the call in `sb_modal.rs` that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1, a2 | MB, Tet4, Hex8, Tet10: translation block of `R^T M R` against `m I`, over `m` (T-C, line 319) | `<= 1e-12` | the acceptance of F-383 | `6.0e-16` | 1.7e3 | code verification |
| C2 | a1, a3 | MB, each kind: centre and translation-rotation block about the origin, relative (T-C, line 320) | `<= 1e-12` | the acceptance of F-383 | `5.4e-16` | 1.9e3 | code verification |
| C3 | a1, a4 | MB, each kind: rotation block about the origin against `I_O` (line 321); `mass_properties` mass, centre and inertia about the centre (lines 323, 329, 334) | `<= 1e-12` each | the acceptance of F-383 | `3.9e-15` | 2.6e2 | code verification |
| C4 | a1 (extension) | MB, each kind: largest entry of `M - M^T` (line 352); `M` for 1 and 8 threads (line 358) | `= 0`; bit for bit | ADR 0284 C4; tolerance table, "Bit-identity of default output" | 0; equal | 1 | code verification |
| C5 | a1 (extension, ADR 0284 amendment 2) | one straight Tet4 and Tet10 against `rho int N_a N_b dV` in barycentric monomials (T-C5, line 923); a rectangular Hex8 against the tensor product of the 1-D linear mass (line 955); largest entry difference over the largest entry | `<= 1e-13` | ADR 0284 amendment 2 (rounding of at most 27 terms per entry); tolerance table, "Same discrete problem by two routes" (`1e-12` where only rounding separates) | `1.4e-15` | 71 | code verification |
| F1 | a5, a11 | FB, each kind, default options: largest of the six lowest frequencies over `f_7` (T-F, line 425); M-orthonormality with the full `M` (line 427) | `<= 1e-6`; `<= 1e-9` | the acceptance of F-383 | `6.5e-8`; `8.9e-16` | 15; 1.1e6 | code verification |
| F2 | a5 (extension) | FB, each kind: M-norm of the part of modes 1 to 6 outside the rigid motions (T-F, line 448) | `<= 1e-8` | ADR 0284 F2 (D7) | `2.5e-15` | 4.0e6 | code verification |
| F3 | D4 (extension) | FB Hex8: the shift taken is `> 0` and `< 0.1 lambda_7` (T-F, line 456) | as stated | ADR 0284 F3 (D4) | `sigma / lambda_7 = 2.77e-3` | 36 | code verification |
| B1 | a6, a11 | BAR Hex8 32: relative errors of the first three axial frequencies against `(2n - 1) c / (4 L)` (T-B, line 565); M-orthonormality of every bar run (line 524) | `<= 5e-3`; `<= 1e-9` | the acceptance of F-383 | `2.512e-3`; `4.4e-16` | 2.0; 2.3e6 | solution verification |
| B2 | a7 | BAR Hex8 8, 16, 32: observed order of the error of `f_1`, `log2(e_16 / e_32)` (line 567) and `log2(e_8 / e_16)` (line 568) | `>= 1.8` both | the acceptance of F-383; tolerance table, "Observed order of accuracy" | 2.0001 | 1.11 | solution verification |
| B3 | a6 (extension, D5) | BAR Hex8 8, 16, 32: `f_n` against the discrete 1-D chain `sqrt(lambda_h) / (2 pi)` (line 542) | `<= 1e-9` relative | ADR 0284 B3; tolerance table, "Agreement with a closed form" (exact for the discrete problem) | `2.2e-14` | 4.5e4 | code verification |
| B4 | a6 (extension) | BAR Tet4 32 and Tet10 8: relative errors (lines 572, 578); lower bound `e_n >= -1e-12` (line 548); `e_n(Tet4) - e_n(Hex8 32) <= 1e-9` (line 573) | `<= 5e-3`; as stated | ADR 0284 B4 (D5, min-max bounds); the acceptance of F-383 for `5e-3` | `2.04e-3` (Tet4), `3.70e-4` (Tet10); positive; negative | 2.5; 13.5 | solution verification |
| B5 | D8 (extension) | BAR, every mesh: the first three modes are axial (`a_x >= 0.99`) and are modes 1, 2, 3 (line 532) | as stated | ADR 0284 B5 (D5, D8) | `a_x >= 0.99988` | 1.01 | code verification |
| T1 | a8, a9, a11 | CANT Tet10 80 x 4 x 4 (heavy record, run by name): both members of the first bending pair against `f_1^ref` (`<= 1e-2`) and of the second against `f_2^ref` (`<= 2.5e-2`) (T-T1, line 796); M-orthonormality (line 643) | `<= 1e-2`; `<= 2.5e-2`; `<= 1e-9` | the acceptance of F-383 | `2.72e-3`; `2.94e-3`; `6.0e-15` | 3.7; 8.5; 1.7e5 | solution verification |
| T1b | a8, a9 (the other reading) | the same pairs against the pure Euler-Bernoulli `f_n^EB` (T-T1, line 801) | `<= 1e-2`; `<= 2.5e-2` | the acceptance of F-383 | `7.2e-4`; `1.076e-2` | 14; 2.3 | solution verification |
| T2 | a8, a9 (covering, fast) | CANT Tet10 40 x 2 x 2: the same pairs against `f_n^ref` (T-T2, line 776); M-orthonormality (line 643) | `<= 3e-2`; `<= 6e-2`; `<= 1e-9` | ADR 0284 T2 (D6 with `h` doubled) | `3.81e-3`; `4.21e-3`; `4.2e-15` | 7.9; 14; 2.4e5 | solution verification |
| S1 | a10, a11 | CANT Hex8 40 x 2 x 2: relative split of the first bending pair (T-S, line 756) and of the second (line 761); M-orthonormality (line 643) | `<= 1e-6`; `<= 1e-6`; `<= 1e-9` | the acceptance of F-383 | `3.98e-11`; `1.02e-12`; `1.1e-15` | 2.5e4; 9.8e5; 9.1e5 | code verification |
| D1 | ADR 0270 2.2 (extension) | BAR Hex8 16 with 1 and 8 threads: iterations (line 596), eigenvalues and modes (line 597) | bit for bit | ADR 0284 D1; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| X1 | D2, D9 (extension) | `modes = 0` and `modes = 10000` (`InvalidValue "modes"`, lines 979, 982); a non-zero `u_x` on `xmin` (`"constraint"` naming the node, line 998); density 0 (`"density"` naming the node, line 1009) | as stated | ADR 0284 X1 | as stated | 1 | code verification |
| H1 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| E1 | defaults (ADR 0284 E1) | the existing tests unedited and passing: `sb_modal_scale` (ADR 0354), `sb_elements`, `sb_loads`, `sb_model`, `sb_static` (ADR 0284 E1), `rcfd-fem --lib` | pass | rule 3; ADR 0284 E1 | pass | 1 | unchanged default output |
| G1 | defaults | `git diff 9fb2f053 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sb_modal.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` (the batched `cargo fmt -p rcfd-fem --check`; if it stops
with os error 206, `rustfmt --check` on the files) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`
(the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test
docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0284's, each must show what it is there to show, so that the checks are not vacuous:

| Id | Set-up (test, line) | Limit | Source | Estimate | Margin |
|---|---|---|---|---|---|
| N1 | MB Tet4 with the one-point rule `tet_1` in `element_mass_with_rule`: the C3 error about the origin (T-C, line 377) | `> 1e-6` | ADR 0284 N1 | `7.3e-3` | 7.3e3 |
| N2 | FB Hex8 with `shift = Some(Shift::Value(0.0))`: an error of the eigensolver (T-F, line 466) | `Err(Solver)` | ADR 0284 N2 | refused | 1 |

The mutations are ADR 0284's nine, written now against the files on main (line numbers of 9fb2f053). M1 to M8 are the
mutations of the decision rule, each with the registered rows that must catch it; M8 is named with C5 only, which ADR
0284's Addendum 1 found to be the one row that sees it (B4 does not: the degree-2 mass of Tet10 is still positive definite
and its frequency error is of the order of the discretisation error). M9 is informative, as ADR 0284 registered it: on
the constrained models `Shift::Auto` accepts `sigma = 0`, which is the default's shift, so no row is required to catch it;
what it does is recorded.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| M1 | element mass weight `w` instead of `w det J`: `mass.rs` line 35 `let w = ip.weight;` -> `let w = ip.weight / ip.geometry.det_j;` | C1 |
| M2 | element mass on every component pair: `mass.rs` lines 50 to 53, the loop over `i` writes `(3a + i, 3b + j)` and `(3b + i, 3a + j)` for every `j` | C1 |
| M3 | density not applied: `mass.rs` line 49 `density * s[a * n + b]` -> `s[a * n + b]` | C1 |
| M4 | Hex8 mass with `gauss_2`: `element.rs` line 426 `quadrature::gauss_3()` -> `quadrature::gauss_2()` | C3 (Hex8) |
| M5 | `frequency` without the `2 pi`: `modal.rs` line 190, `/ (2.0 * std::f64::consts::PI)` removed | B1 |
| M6 | the shift rule always `Shift::Value(0.0)`: `modal.rs` line 256, `if rigid_free { Shift::Auto } else { Shift::Value(0.0) }` -> `Shift::Value(0.0)` | F1 |
| M7 | the prescribed entries of a mode 1 instead of 0: `modal.rs` line 275 `vec![0.0; k.n]` -> `vec![1.0; k.n]` | B1 (M-orthonormality with the full `M`) |
| M8 (committed, rule 16) | Tet10 mass with `tet_4` (degree 2): `element.rs` line 455 `quadrature::tet_14()` -> `quadrature::tet_4()` | C5 |
| M9 (informative) | the shift rule always `Shift::Auto`: `modal.rs` line 256 -> `Shift::Auto` | none required; recorded |

M8 is committed as `crates/rcfd-fem/tests/sb_modal.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sb_modal c5_element_mass_closed_forms`.
It is the mutation that ADR 0284's registered checks missed; committing it keeps the push script watching that C5 still
sees it.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored and compared by SHA-256 before the next, all built in the copy's
`target/mutation` (separate from the worktree's target, so no mutant binary meets an unpatched run). For each, the tests
of `sb_modal` that are not ignored are run once with `--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that
print `MISSED` (or a test that fails by an error) are recorded. M8 is applied in the copy by `git apply` of the committed
patch and its first line's command run there as well. Separately, every committed `crates/*/tests/*.mutation.patch` is
checked to still apply to the branch head (`git apply --check`), as the lead asked.

## Size

Size (agent): done; 0; 0; 0; 165000

(Expected done: the library and the test file are those of ADR 0284's runs with amendments 1 and 2, which met every row;
no amendment is expected here. No further registration. No heavy run on the shared machine: the longest test is T1, 2.9 s
and about 150 MB in ADR 0284's run; the mutation builds rebuild `rcfd-fem` in one copy, nine times. No question for the
maintainer expected. Bytes to read: ADR 0284 (60159), ADR 0874 (26921), the rules, the brief and AGENTS.md (about 21000),
`sb_modal.rs` (about 40000) and the sites of `mass.rs`, `modal.rs` and `element.rs`.)

## Decision rule

- **done** for F-383: every clause (a1 to a11: every row C1 to C5, F1 to F3, B1 to B5, T1, T1b, T2, S1, D1, X1,
  H1, E1, G1, and the controls N1, N2) holds in its registered run, with no amendment of this registration; the defaults
  are bit-identical (C4, D1, H1, E1, G1); and each of M1 to M8 is caught by at least one of the rows it must be caught by
  (M9 is informative).
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation M1 to M8 not caught by a row it must be caught by.
- **todo**: the test file could not be run, or no modal result at all.

## What is not covered

- What ADR 0284 lists under "Limits (what is not covered)": lumped mass, curved Tet10 integrated exactly, an eigensolver
  beyond ADR 0283's subspace iteration, non-zero or multi-point constraints, pre-stress and rotation effects, damping and
  response analyses. Several have since been items of their own (for example the transformation path of ADR 0384 and the
  scale-aware residual test of ADR 0354); they are not this work's (the brief).
- The library default of the residual tolerance for slender models (ADR 0284 remaining question 2), answered by ADR 0354.
- ADR 0284's three ignored records of amendment 1 (lines 689, 707, 724) are not run, as rule 2 holds them; the ignored
  tests of `sb_modal_scale.rs` and the other E1 files are not run.

## Addendum 1: results (2026-11-29)

Commits: the registration 956d8a56 (alone); the committed mutation M8, 010d7915 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs, each made once, at
010d7915 (logs in `f383-mass-modal-unamended-scratch`): run 1 (`run1.log`): `sb_modal` 8 passed, 0 failed, 4 ignored (the
three records of ADR 0284 amendment 1 and the heavy T1, not run in it); `sb_modal_scale` 3 passed; `sb_elements` 8,
`sb_loads` 7, `sb_model` 11, `sb_static` 9 passed; run 2 (`run2_t1.log`): `t1_amended_tet10_cantilever_heavy` 1 passed
(38 880 unknowns, 7 iterations, 8.66 s for the modal analysis under the machine's load); run 3 (`run3_lib.log`):
`rcfd-fem --lib` 17 passed, 1 ignored (its own); run 4 (`run4_bh.log`): `baseline_hashes` 3 passed, 1 ignored (its own,
unchanged). Every number below is the one these runs printed; each equals ADR 0284's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 (Tet4, Hex8, Tet10) | `<= 1e-12` | `1.21e-16`, `2.41e-16`, `6.03e-16` | yes |
| C2 | `<= 1e-12` | `2.33e-16`, `3.50e-16`, `5.37e-16` | yes |
| C3 about the origin; `mass_properties` mass, centre, inertia about the centre | `<= 1e-12` each | `4.19e-16`, `3.14e-16`, `7.32e-16`; mass `<= 6.03e-16`, centre `<= 8.59e-16`, inertia `3.26e-15`, `3.41e-15`, `3.86e-15` | yes |
| C4 | `= 0`; bit for bit | 0 (all kinds); bit for bit | yes |
| C5 (Tet4, Tet10, Hex8) | `<= 1e-13` | `4.46e-16`, `8.04e-16`, `1.43e-15` | yes |
| F1 ratio (Tet4, Hex8, Tet10); M-orthonormality | `<= 1e-6`; `<= 1e-9` | `3.23e-8`, `3.40e-8`, `6.47e-8`; `8.9e-16`, `4.4e-16`, `4.4e-16` | yes |
| F2 | `<= 1e-8` | `6.77e-16`, `8.05e-16`, `2.47e-15` | yes |
| F3 | `0 < sigma < 0.1 lambda_7` | `sigma / lambda_7 = 2.77e-3` (Sturm 7 = 7) | yes |
| B1 Hex8 32; M-orthonormality of every bar | `<= 5e-3`; `<= 1e-9` | `1.004e-4`, `9.038e-4`, `2.512e-3`; at most `8.9e-16` | yes |
| B2 order of `f_1`, 16 -> 32; 8 -> 16 | `>= 1.8` | 2.0001; 2.0005 | yes |
| B3 Hex8 8, 16, 32 | `<= 1e-9` | at most `2.18e-14` | yes |
| B4 Tet4 32; Tet10 8; lower bound; `e(Tet4) - e(Hex8 32)` | `<= 5e-3`; `>= -1e-12`; `<= 1e-9` | Tet4 `9.09e-5`, `7.89e-4`, `2.04e-3`; Tet10 `6.19e-7`, `4.94e-5`, `3.70e-4`; all positive; `-9.5e-6`, `-1.15e-4`, `-4.76e-4` | yes |
| B5 | modes 1, 2, 3 axial | modes 1 to 4 axial on every mesh | yes |
| T1 Tet10 80 x 4 x 4 against `f^ref`: first pair; second pair; M-orthonormality | `<= 1e-2`; `<= 2.5e-2`; `<= 1e-9` | `2.68e-3`, `2.72e-3`; `2.89e-3`, `2.94e-3`; `6.0e-15` | yes |
| T1b against `f^EB` | `<= 1e-2`; `<= 2.5e-2` | `6.83e-4`, `7.24e-4`; `1.076e-2`, `1.071e-2` | yes |
| T2 Tet10 40 x 2 x 2 | `<= 3e-2`; `<= 6e-2`; `<= 1e-9` | `3.60e-3`, `3.81e-3`; `3.91e-3`, `4.21e-3`; `4.2e-15` | yes |
| S1 Hex8 40 x 2 x 2: splits; M-orthonormality | `<= 1e-6`; `<= 1e-6`; `<= 1e-9` | `3.98e-11`; `1.02e-12`; `1.1e-15` | yes |
| D1 | bit for bit | equal (27 iterations each) | yes |
| X1 | as stated | `modes` 0 and 10000 of 20; non-zero `u_x` names node 0; density 0 names node 0 component 1 | yes |
| N1 | `> 1e-6` | `7.31e-3` | holds |
| N2 | `Err(Solver)` | refused: pivot `-7.6e-5` of row 14 fails the positive test | holds |
| H1 | pass | 3 passed, 1 ignored (its own) | yes |
| E1 | pass | `sb_modal_scale` 3, `sb_elements` 8, `sb_loads` 7, `sb_model` 11, `sb_static` 9, `--lib` 17 passed | yes |
| G1 | the patch file only | `git diff 9fb2f053 --stat -- crates`: `crates/rcfd-fem/tests/sb_modal.mutation.patch`, 14 lines | yes |

Records: Tet10 20 x 1 x 1 against `f^ref` `7.56e-3`, `8.65e-3`; `8.96e-3`, `1.09e-2`; Kuhn split of the first pair
`1.09e-3`, `2.09e-4`, `4.15e-5` as `h` halves; Hex8 40 x 2 x 2 is 7.0 and 7.2 percent stiff against `f^ref` (locking, not
limited); all as in ADR 0284.

`python scripts/fmt_check.py rcfd-fem`: 385 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 95 committed `crates/*/tests/*.mutation.patch` files apply to 010d7915 (`git
apply --check`).

**Mutations** (one `git archive` copy of 010d7915, `mutate.py`, target `target/mutation` in the copy, one `Compiling
rcfd-fem` per mutation; `mut_M*.log` in the scratch folder; each run once with `--no-fail-fast`, each source restored and
equal by SHA-256):

| Id | Must be caught by | Caught by (rows that printed `MISSED`, or a failing test) | As registered |
| --- | --- | --- | --- |
| M1 `w` without `det J` | C1 | C1 (36.5, 299, 36.5), C2, C3, C5 (Tet10, Hex8), B1 to B4 | yes |
| M2 every component pair | C1 | C1 (1.0), C2, C3, C5, B1, B2, B4, B5 | yes |
| M3 `rho = 1` | C1 | C1 (0.9999), C2, C3, C5, B1 to B3 | yes |
| M4 Hex8 mass with `gauss_2` | C3 (Hex8) | C3 Hex8 (`3.33e-8` about the origin, `1.89e-7` about the centre), alone | yes |
| M5 frequency without `2 pi` | B1 | B1 (5.28), B2, B3 | yes |
| M6 shift always `Value(0)` | F1 | T-F fails before F1's rows: the free box's modal analysis is refused (`unwrap` of `Solver`, line 421) | yes |
| M7 prescribed entries 1 | B1 | M-orthonormality of every bar (56 to 22) and of both cantilevers | yes |
| M8 Tet10 mass with `tet_4` | C5 | C5 Tet10 (`0.274`), alone; also the committed patch's own command in the copy (exit 101) | yes |
| M9 shift always `Auto` (informative) | none required | survived every row (exit 0): `Auto` accepts `sigma = 0` on the constrained models | recorded |

M8 survived B4 again (no B4 row printed `MISSED`), as ADR 0284's Addendum 1 found; it was not named as a catcher.

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. The file name has `f383`, not
the brief's `f-383` (said in the header above). `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed, and their results are in the report to the lead (an ADR is not edited after its commit).

What was not run: ADR 0284's three ignored records of amendment 1 (rule 2, as registered).

Size (actual): done; 0; 0; 0; 170000

**Decision by the registered rule: done.** Every row C1 to C5, F1 to F3, B1 to B5, T1, T1b, T2, S1, D1, X1, H1, E1, G1
and both controls hold in the registered runs, with no amendment of this registration; the defaults are bit-identical
(C4, D1, H1, E1, G1); each of M1 to M8 is caught by a row it had to be caught by, M8 by C5, which this time was registered
before the run. F-383's acceptance is met clause by clause: mass, centre and inertia from rigid motions within `3.86e-15`
(limit `1e-12`) for Tet4, Hex8 and Tet10; six rigid frequencies at most `6.47e-8` of the seventh (limit `1e-6`); the
fixed-free bar within `2.512e-3` (limit `5e-3`) at an observed order 2.0001 (limit 1.8); the Tet10 cantilever within
`2.72e-3` and `2.94e-3` of the corrected reference (limits 1 and 2.5 percent); the Hex8 bending planes equal within
`3.98e-11` (limit `1e-6`); modes M-orthonormal within `6.0e-15` (limit `1e-9`).

### Open questions for the maintainer

None. No question of scope came up: what ADR 0284 lists as not covered is not this work's (the brief), and the slender
default tolerance is ADR 0354's.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0875, 2026-11-29, done: ADR 0284's checks run again on main as registered, with C5 registered from the start, no amendment and no change of library or test; mass, centre and inertia from rigid motions within 3.86e-15 (limit 1e-12), free-box rigid frequencies at most 6.47e-8 of the seventh, fixed-free bar Hex8 32 within 2.51e-3 at observed order 2.0001, Tet10 cantilever within 2.72e-3 and 2.94e-3 of the corrected Euler-Bernoulli value, Hex8 bending planes equal within 3.98e-11, modes M-orthonormal within 6.0e-15, defaults bit-identical (baseline_hashes pass), eight of eight required mutations caught (M8 by C5, committed as a patch).
