# ADR 0903: F-588 registration: ADR 0525's checks of the Hex8 formulations on the remaining linear paths, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-588 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of the addenda of ADR 0525 and ADR 0530, not measured again.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f588-hex8-linear-paths-unamended.md` ([the brief](briefs/f588-hex8-linear-paths-unamended.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f588-hex8-linear-paths-unamended`, at the brief's commit 874569a4 (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f588-hex8-linear-paths-unamended-scratch`. This is a further registration of
roadmap item F-588; its parent is
[ADR 0525](0525-f588-registration-hex8-formulations-on-the-remaining-linear-paths.md), whose checks it runs again, and it
takes the checks of [ADR 0530](0530-f614-registration-non-equilibrium-quadratic-displacement-test-for-the-estimate-samples.md)
(F-614, done) as the form of ES3b and as the catcher of the mutation MU12 that escaped ADR 0525. The file name follows
the form of ADR 0899.

## The item and the lead's decision

The acceptance of F-588 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The refusals of ADR 0493 D5 lifted with consistent arithmetic: the free thermal expansion of the distorted F-374 patch stress-free within 1e-10 with both formulations; an orthotropic patch within 1e-10; Euler buckling of a one-layer Incompatible strip within registered limits; the damped modes and the direct harmonic solve with the formulations' stiffness (the viscoelastic shear and bulk split refused for Incompatible, whose condensed stiffness is not linear in D); the patch recovery with the formulations' strain; defaults bit-identical.

Its gap: "ES3b control was missed (Full also recovers the bending box, 3.45e-13), later explained by F-614, and RF3 needed
one amendment. Equal-weight viscoelastic Incompatible is left as optional. The ADR stays partial for the record of its own
run; the open item is closed."

The lead's decision of 2026-11-29 (in the brief): ADR 0525's checks are run again on main, with ES3b registered from the
start in the form F-614 and ADR 0530 explain, RF3 on its amended set-up from the start, and the equal-weight viscoelastic
`Incompatible` arm left optional as ADR 0525 left it (its L2), with no amendment, on the maintainer's standing instruction
of 2026-11-26 (go with the recommended option always). Scope ADR 0525 names as not covered is not this work's.

ADR 0525's clauses are kept as it numbered them: **a1** the temperature load; **a2** per-point materials (orthotropic,
tabulated); **a3** the geometric stiffness (Euler buckling); **a4** the damped modes; **a5** the direct harmonic solve;
**a6** the patch recovery; **a7** the viscoelastic split refused for `Incompatible`; **a8** defaults bit-identical, no
case-file key. Its readings ("both formulations", "the distorted F-374 patch", "free", "stress-free", the strip) are kept.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0525 in full (readings, arithmetic, D1 to D5, the
checks, controls, MU1 to MU15, the decision rule, amendments 1 to 3, Addendum 1 and its roadmap entries); ADR 0530 in full
(findings 1 to 4, E0 to E6, MU12, MU12i, MU13, MU16, Addendum 1); ADR 0899 and ADR 0855's headings, for the form. On main
(874569a4): `crates/rcfd-fem/tests/si_hex8x_linear.rs` (lines 1 to 100, 300 to 373, the check calls of every test, 1037 to
1090 and 1336 to 1542); `crates/rcfd-fem/tests/si_hex8x_estimate.rs` (lines 1 to 12 and 314 to 401);
`crates/rcfd-fem/tests/si_hex8x_linear_bits.rs` (lines 1 to 47 and the check calls of its test); the RF test of
`crates/rcfd-fem/tests/si_eas.rs` (lines 1266 to 1457); the sites of ADR 0525's mutations in `crates/rcfd-fem/src/`
(`hex8x.rs` lines 69, 543, 554, 613, 643; `assemble.rs` lines 215 to 260; `recover.rs` line 109; `thermal.rs` line 229;
`geometric.rs` line 324; `damped.rs` lines 716 to 765 and 980 to 995; `harmonic_direct.rs` lines 540 to 585;
`estimate.rs` line 602); ADR 0525's mutation script `w49i-work/f588-scratch/mutate.py` and its log `mutations.log`, and
ADR 0530's `w49i-work/f614-scratch/mut.py`, for the exact texts; the tolerance table [tolerances.md](../process/tolerances.md);
the list of committed `*.mutation.patch` files (none beside the F-588 test files); the roadmap entries of F-588 and F-614 (by
a script).

No arithmetic was done for this registration beyond the margins of the check table.

## What main holds of ADR 0525's checks

Every test named below is on main and not ignored, unless stated. Each test ends in `Checks::finish`, the assertion
(`si_hex8x_linear.rs` line 72, `si_hex8x_estimate.rs` line 60, `si_eas.rs` line 75), which fails the test if any row printed
`MISSED`; the row's line is the call that compares it.

- `si_hex8x_linear.rs`: T1 `th1_to_th3_free_thermal_expansion_of_the_distorted_patch` (line 340); T2
  `th4a_th4b_element_identities_with_a_non_uniform_temperature` (525); T3 `po1_po2_po3_orthotropic_patch_stress_and_element_algebra`
  (623); T4 `pp1a_pp1b_one_distorted_element_with_point_materials` (783); T5 `lin1_n_lin_additivity_of_the_stiffness_in_d`
  (822); T6 `gb1_gb2_n_gb_o_gb_euler_buckling_of_the_one_layer_strip` (860); T7 `sa1_strain_at_against_point_strains` (890);
  T8 `es1_patch_recovery_of_the_linear_field` (911); T9 `es2_patch_recovery_of_pure_bending` (1038, Amendment 1's set-up); T10
  `es3a_patch_recovery_of_pure_bending_on_a_graded_box_met_rows` (1049, Amendment 3's ES3a); T11 `dm1_loss_factor_damped_modes`
  (1142); T12 `dm2a_dm2b_dm2c_viscoelastic_damped_modes_of_bbar` (1174); T13 `dh1_dh2_direct_harmonic_with_loss_factors`
  (1259); T14 `dh3a_dh3b_dh3c_viscoelastic_static_limit_of_bbar` (1311).
- Ignored records on main, not run (rule 2): `es3_patch_recovery_of_pure_bending_on_a_graded_box_known_miss` (line 1067,
  ADR 0525's ES3b miss), `rf1_rf2_rf3_refusals_after_f588` (1371, RF3's defective set-up), `rf1_rf2_rf3_refusals_after_f588_amended`
  (1377, retired by ADR 0608 when F-596 took the `Incompatible` nonlinear rows).
- **RF1 to RF3 on the amended set-up:** T15 `rf1_rf2_rf3_refusals_after_f596` in `si_eas.rs` (line 1312), the copy ADR 0608
  made of ADR 0525's amended RF test: RF1 (lines 1314 to 1336), RF2 (1338 to 1366), RF3 (1372 to 1455) with the
  `estimate::recover` row on the `4 x 2 x 2` box of Amendment 2 (lines 1428 to 1438). Its two nonlinear rows (lines 1444 to
  1455) now assert "taken" for both formulations (ADR 0608 D6, F-596); they are outside F-588 (ADR 0525 L1) and are run as
  part of T15, not counted as clauses of F-588.
- **ES3b in the form of F-614:** T16 `e0_to_e6_estimate_samples_of_an_opted_hex8_on_a_quadratic_field` in
  `si_hex8x_estimate.rs` (line 315). ADR 0530 finding 3 explains the ES3b miss: the patch recovery samples Hex8 at the
  centroid only, where the enhanced strain of `Incompatible` is zero, so no field separates it from the compatible strain
  there, and on the axis-aligned bending boxes the parasitic shear of the compatible strain cancels in the symmetric fit. The
  control that ES3b meant (the formulation's sample differs from the compatible one, so a wrong sample is seen) is therefore
  registered as T16's rows E2, E2b, E3 and E4b on a non-equilibrium quadratic field on a distorted box, with E1, E4, E5 the
  positive rows. ADR 0525's ES3b row in its first form stays the ignored known miss above; it is not run again.
- **B1:** T17 `b1_the_default_paths_keep_their_bits` in `si_hex8x_linear_bits.rs` (line 177; assertion line 312, the 18
  digests of f168d994).

Main has a test for every clause, so no new test is written.

## Design

No design of its own. The design is ADR 0525 D1 to D5; the code is the library on main and the test files on main, none
changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. R-1: `cargo test -p rcfd-fem --release --test si_hex8x_linear --test si_hex8x_estimate --test si_hex8x_linear_bits --test
   si_hex8x_bits -- --nocapture --test-threads=1`.
2. R-2: `cargo test -p rcfd-fem --release --test si_eas -- rf1_rf2_rf3_refusals_after_f596 --exact --nocapture`.
3. R-3: `cargo test -p rcfd-fem --release --test si_fbar --test sa_damped_flag_default_bits --test
   sa_damped_residual_default_bits --test sa_damped_visco_default_bits --test sa_damped_visco_own_default_bits --test
   sa_damped_visco_own_pseudo_default_bits --test sa_harmonic_visco_default_bits --test sa_harmonic_visco_stress_default_bits`.
4. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0525's (with its amendments 1 and 3 for ES2 and ES3a) or, for T16, ADR 0530's, unchanged. Estimates are
the measured numbers of their Addendum 1; margins are limit over estimate (for a lower limit, estimate over limit), "exact"
for a bit or pass test. Lines are of `si_hex8x_linear.rs` unless named.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| N-TH | a1 (control) | T1 lines 351, 352: Full on the same harness, stress over `E alpha dT`, displacement error | `<= 1e-13` | ADR 0525 negative controls (N-TH) | `1.7e-14`, `1.4e-14` | 5.9 | code verification |
| TH1 | a1 | T1 lines 357, 358: both formulations, `nu = 0.3` and `0.4999`, free distorted patch, stress over `E alpha dT`; displacement error over `alpha dT L` | `<= 1e-10` | the acceptance ("stress-free within 1e-10 with both formulations"); ADR 0525 TH1 | worst `7.4e-11` (Incompatible, `nu = 0.4999`, stress) | 1.35 | code verification |
| TH2 | a1, a2 | T1 line 367: material O in rotated axes, stress over `s_0` | `<= 1e-10` | the acceptance; ADR 0525 TH2 | `3.5e-15` | 2.9e4 | code verification |
| TH3 | a1, a2 | T1 line 370: tabulated steel, stress over `E_0 alpha_0 dT` | `<= 1e-10` | the acceptance; ADR 0525 TH3 | `7.3e-15` | 1.4e4 | code verification |
| TH4a | a1 | T2 line 596: per element, the test's `sum w B^T sigma` against `K_e u_e - f_e`, both | `<= 1e-9` | ADR 0525 TH4a | `6.3e-16` | 1.6e6 | code verification |
| TH4b | a1 | T2 line 602: Incompatible, the modes' equilibrium `sum w G^T sigma` | `<= 1e-9` | ADR 0525 TH4b | `3.3e-16` | 3.0e6 | code verification |
| PO1 | a2 | T3 line 642: orthotropic patch (`0.1 h` and `0.25 h`), interior error, both | `<= 1e-10` | the acceptance ("an orthotropic patch within 1e-10"); ADR 0525 PO1 | `1.7e-14` | 5.9e3 | code verification |
| PO2 | a2 | T3 line 653: recovered stress against `D_O eps` | `<= 1e-10` | the acceptance; ADR 0525 PO2 | `1.7e-14` | 5.9e3 | code verification |
| PO3 | a2 | T3 lines 666, 678, 688: `element_stiffness_at([D; 8])` bit-equal `element_stiffness`; symmetry; rigid motions | bit-equal; `<= 1e-13`; `<= 1e-11` | ADR 0525 PO3 | bit-equal; `1.4e-16`; `2.8e-16` | exact; 710; 3.6e4 | code verification |
| PP1a | a2 | T4 lines 775, 779 (tag PP1a): one distorted element, cylindrical axes, against the dense reduction; field strains bit for bit | `<= 1e-9`; bit-equal | ADR 0525 PP1a | `1.3e-14`; bit-equal | 7.7e4; exact | code verification |
| PP1b | a1, a2 | T4 lines 775, 779 (tag PP1b): tabulated steel, non-uniform temperature | `<= 1e-9`; bit-equal | ADR 0525 PP1b | `3.5e-15`; bit-equal | 2.9e5; exact | code verification |
| LIN1 | a7 | T5 line 824: BBar, additivity of `K` in `D` | `<= 1e-13` | ADR 0525 LIN1 | `1.6e-16` | 625 | code verification |
| N-LIN | a7 (control) | T5 line 829: Incompatible, the same (not additive) | `> 1e-3` | ADR 0525 N-LIN | `7.6e-3` | 7.6 | code verification |
| GB1 | a3 | T6 line 863: Incompatible strip, `nu = 0`, `abs(lambda P / P_cr - 1)` | `<= 0.01` | the acceptance ("within registered limits"); ADR 0525 GB1 | `5.13e-4` | 19 | code verification |
| GB2 | a3 | T6 line 868: the same, `nu = 0.3` | `<= 0.02` | the acceptance; ADR 0525 GB2 | `3.06e-3` | 6.5 | code verification |
| N-GB | a3 (control) | T6 line 874: Full, `nu = 0` and `0.3`, `lambda P / P_cr` (shear locking) | `> 1.3` | ADR 0525 N-GB | `1.498`, `1.542` | 1.15 | code verification |
| O-GB | a3 | T6 line 879: BBar, printed | observation, no limit | ADR 0525 O-GB | `1.074`, `0.826` | none | code verification (observation) |
| SA1 | a6 | T7 line 905: `strain_at` at the eight points against `point_strains`, both | `<= 1e-12` | ADR 0525 SA1 | `0` | exact | code verification |
| ES1 | a6 | T8 lines 933, 934, 939: every interior node recovered; recovered stress against `D eps`; estimate over norm, both | present; `<= 1e-10`; `<= 1e-9` | ADR 0525 ES1 | present; `1.0e-15`; `1.4e-15` | exact; 1e5; 7e5 | code verification |
| ES2 | a6 | T9 lines 1041, 1042: Incompatible pure bending (Amendment 1's supports and couple), recovered stress; estimate over norm | `<= 1e-8`; `<= 1e-8` | ADR 0525 ES2 with Amendment 1 (limits unchanged by it) | `1.76e-12`; `6.8e-12` | 5.7e3; 1.5e3 | code verification |
| N-ES | a6 (control) | T9 line 1044: Full on the same box, printed | observation, no limit | ADR 0525 negative controls (N-ES) | `6.4e-13`, `0.84` | none | code verification (observation) |
| ES3a | a6 | T10 lines 1052, 1057: Incompatible on the graded box, recovered stress; estimate over norm | `<= 1e-8`; `<= 1e-8` | ADR 0525 Amendment 3 (ES3a) | `8.2e-13`; `4.5e-12` | 1.2e4; 2.2e3 | code verification |
| ES3b-E0 | a6 (control) | T16 line 325: the field is not an equilibrium solution, `abs(b) / E` | `> 1e-3` | ADR 0530 E0 | `1.4499e-2` | 14 | code verification |
| ES3b-E2 | a6 (control) | T16 lines 341, 346: the B-bar expectation against the compatible expectation, largest; smallest | `>= 1e-5`; `>= 1e-6` | ADR 0530 E2, E2b | `3.672e-4`; `1.833e-5` | 37; 18 | code verification |
| ES3b-E1 | a6 | T16 line 350: BBar library nodal stress against the B-bar expectation | `<= 1e-10` | ADR 0530 E1 | `4.53e-16` | 2.2e5 | code verification |
| ES3b-E3 | a6 (control) | T16 line 355: BBar library against the compatible expectation (sees MU12) | `>= 1e-5` | ADR 0530 E3 | `3.672e-4` | 37 | code verification |
| ES3b-E4 | a6 | T16 lines 363, 368: Incompatible library against the compatible expectation; against the B-bar expectation | `<= 1e-10`; `>= 1e-5` | ADR 0530 E4, E4b | `4.53e-16`; `3.672e-4` | 2.2e5; 37 | code verification |
| ES3b-E5 | a6 (control) | T16 line 376: Full library against the compatible expectation | `<= 1e-10` | ADR 0530 E5 | `4.53e-16` | 2.2e5 | code verification |
| ES3b-E6 | a6 | T16 lines 387, 394: Full norm finite and positive; BBar and Incompatible estimates differ from Full's over the norm | `> 0`; `> 1e-6` | ADR 0530 E6 | `4.336e3`; `9.05e-4`, `4.65e-5` | exact; 47 (the smaller) | code verification |
| DM1 | a4 | T11 lines 1151, 1163, 1164: two sets with loss factor `0.02`, four modes; `abs(eta / 0.02 - 1)`; storage ratio, both | four; `<= 1e-6`; `<= 1e-6` | ADR 0525 DM1 | four; `1e-12` | exact; 1e6 | code verification |
| DM2a | a4 | T12 lines 1194, 1195: BBar viscoelastic, equal weights, loss and storage ratios | `<= 1e-6` | ADR 0525 DM2a | `3e-12` | 3e5 | code verification |
| DM2b | a4 | T12 lines 1213, 1218: own frequency, four roots; ratio | four; `<= 1e-6` | ADR 0525 DM2b | four; `1.0e-11` | exact; 1e5 | code verification |
| DM2c | a4 | T12 line 1243: unequal weights, every mode within the bounds (slack `1e-9`) | holds | ADR 0525 DM2c | holds | exact | code verification |
| DH1 | a5 | T13 line 1270: two sets with loss factor, `omega = 0.1`, against the static solve, both | `<= 1e-6` | ADR 0525 DH1 | `5.9e-7` | 1.7 | code verification |
| DH2 | a5 | T13 lines 1285, 1293: response stress real and imaginary parts, both | `<= 1e-6`; `<= 1e-6` | ADR 0525 DH2 | `6.7e-7`; `1.3e-8` | 1.5; 77 | code verification |
| DH3a | a5 | T14 line 1324 (tag DH3a): BBar viscoelastic equal weights, static limit | `<= 1e-5` | ADR 0525 DH3a | `2.5e-7` | 40 | code verification |
| DH3b | a5 | T14 line 1324 (tag DH3b): unequal weights | `<= 1e-5` | ADR 0525 DH3b | `4.3e-7` | 23 | code verification |
| DH3c | a5 | T14 line 1333: the response stress against the relaxed static stress | `<= 1e-5` | ADR 0525 DH3c | `7.4e-12` | 1.4e6 | code verification |
| RF1 | a8 | T15 (`si_eas.rs`) lines 1331, 1336: the formulations on Tet4, Tet10, Hex20 refused; Full on Tet4 taken | exact | ADR 0525 RF1 | met | exact | code verification |
| RF2 | a7 | T15 lines 1349 to 1366: `Incompatible` with a viscoelastic material refused by `damped_modes` and `DirectHarmonic::new` (`NotYetSupported`, item "formulation", `FOLLOW_UP`); BBar taken | exact | the acceptance ("refused for Incompatible"); ADR 0525 RF2 | met | exact | code verification |
| RF3 | a1 to a6 | T15 line 1442: the lifted paths taken (`Ok`) with each formulation, the `estimate::recover` row on the box of Amendment 2 | exact | ADR 0525 RF3 with Amendment 2 (the set-up from the start) | met | exact | code verification |
| B1 | a8 | T17 (`si_hex8x_linear_bits.rs`) line 312: the 18 digests equal those of f168d994 | bit-identical | the acceptance ("defaults bit-identical"); tolerance table, "Bit-identity of default output" | bit-identical | exact | unchanged default output |
| B2 | a8 | R-1 `si_hex8x_bits`, R-3 (`si_fbar` and the seven default-bits files), L: every test not ignored passes | passes | ADR 0525 B2; rule 7 | passes | exact | unchanged default output |
| B3 | a8 | G1: `baseline_hashes` passes; the file unchanged | passes | ADR 0525 B3; rule 3 | passes | exact | unchanged default output |
| B4 | a8 | `git diff 874569a4 --stat -- crates` at the end lists only `crates/rcfd-fem/tests/si_hex8x_linear.mutation.patch`; no case-file key | as stated | rule 3; ADR 0525 a8 | as stated | exact | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

ADR 0525's B2 ran the whole `rcfd-fem` suite; rule 7 of version 6 asks for the named files only, so B2 is the files above
(the lead's push script and the full run run the rest). This narrowing is registered here, before the run.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls are ADR 0525's N-TH, N-LIN, N-GB, N-ES (observation) and, for ES3b, ADR 0530's E2, E2b, E3, E4b (the
formulations are distinguishable at the samples on that field) and E5 (the harness reproduces the compatible strain); all
are rows of the table above.

The mutations are ADR 0525's MU1 to MU15, with the replacement texts of its `mutate.py`, each an exact replacement of a
single occurrence in `crates/rcfd-fem/src/`. Two sites changed on main after ADR 0525 (F-630, ADR 0798 D2), and their
mutations are restated here for main, before any run:

- MU8 (the loss-factor closure of `damped_modes` takes the compatible stiffness): the closure now calls
  `crate::assemble::element_stiffness_of(model, ctx)` (`damped.rs` line 733); the mutation replaces that call by
  `crate::element::element_for(ctx.kind).stiffness(ctx.coords, &ctx.material.linear_elasticity_matrix()?)`.
- MU10 and MU11 (the multi-set and the viscoelastic-parts closures of `DirectHarmonic::new`): on main both are one closure
  (`harmonic_direct.rs` lines 575 to 579), whose `d` is `None` for a material with a loss factor and `Some` for a part of a
  viscoelastic material. MU10 takes `element_for(ctx.kind).stiffness(ctx.coords, &d)` where `d` was `None`; MU11 where it was
  `Some`. Each keeps the other branch unchanged.

| Id | Mutation (site on 874569a4) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | `hex8x.rs` line 554: the Incompatible thermal load without the condensation of `f_a` | TH4a (ADR 0525's catch); any of TH1 to TH3, PP1b also counts |
| MU2 | `hex8x.rs` line 613: `alpha` without `f_a` | TH4a, TH4b or PP1b |
| MU3 | `hex8x.rs` line 543: the BBar thermal load with `B` in place of `Bbar` | TH4a |
| MU4 | `assemble.rs` line 250: `D` of the first point at all points | PP1a or PP1b |
| MU5 | `recover.rs` line 109: `[D; 8]` and no thermal strain to `point_strains_at` | PP1a, PP1b or TH4a |
| MU6 | `thermal.rs` line 229: the opted dispatch dropped (Full thermal load) | PP1b or TH4a |
| MU7 | `geometric.rs` line 324: a zero geometric matrix for an opted element | GB1 or GB2 |
| MU8 | `damped.rs` line 733 (as restated) | DM1 |
| MU9 | `damped.rs` line 992: the own-frequency parts with the compatible stiffness | DM2b (or DM2a) |
| MU10 | `harmonic_direct.rs` line 579, `d` `None` (as restated) | DH1 or DH2 |
| MU11 | `harmonic_direct.rs` line 579, `d` `Some` (as restated) | DH3a, DH3b or DH3c |
| MU12 | `estimate.rs` line 602: `element_samples` with `element.strain_at` for an opted element | ES3b-E1 or ES3b-E3 (ADR 0530) |
| MU13 | `hex8x.rs` line 643: `strain_at` of BBar without the mean-dilatation correction | SA1 |
| MU14 | `hex8x.rs` line 69: `refuse_incompatible_viscoelastic` returns `Ok` | RF2 |
| MU15 | `assemble.rs` line 247: a Full Hex8 takes the BBar branch of the assembly | B1 (or `si_hex8x_bits`) |

ADR 0525 recorded catches that differ in part from its expected lists (MU1, MU2, MU6 by TH4a or PP1 only; MU10 and MU11
swapped against its table, which the restatement above resolves by the value of `d`). The rows here accept any of the
named rows; a mutation is caught if one of them misses.

MU1 is committed as `crates/rcfd-fem/tests/si_hex8x_linear.mutation.patch` (made with `git diff` on the scratch copy),
first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_hex8x_linear
th4a_th4b_element_identities_with_a_non_uniform_temperature`, on one line in the file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, with a git repository made in it; the source is restored before the next, and the change
checked with `git diff --stat` in the copy before each run; all are built in the copy's `target/mutation`. The unmutated
copy is run first. For each mutation, once: `cargo test -p rcfd-fem --release --target-dir target/mutation --no-fail-fast
--test si_hex8x_linear --test si_hex8x_estimate --test si_hex8x_linear_bits --test si_hex8x_bits -- --nocapture
--test-threads=1`, then `cargo test -p rcfd-fem --release --target-dir target/mutation --test si_eas --
rf1_rf2_rf3_refusals_after_f596 --exact --nocapture`. The rows that print `MISSED`, the failed assertions and the tests that
fail are recorded. A mutation is caught by a row if that row prints `MISSED`, or if the test stops (a panic, an `unwrap` of
a refused call) inside the computation of that row's measure before the row prints. MU1 is applied in the copy by `git
apply` of the committed patch, and its first line's command is run there as well. Each log is checked for a compile of
`rcfd-fem`; a mutant that does not compile is not a run and is reported. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 220000

(Expected done: the library and the test files are those whose runs met every row but ES3b's first form and RF3's first
set-up, and both are registered here in the form that was met; MU12's catcher is registered from the start. One heavy run:
the first release builds of `rcfd-fem` and `rcfd-api` in a fresh target folder, then fifteen mutant builds of `rcfd-fem`.
No question for the maintainer expected. Bytes to read: the reading list 55046, ADR 0530, the test files and the sites.)

## Decision rule

- **done** for F-588 (the brief's rule): every row of the check table holds in its single registered run with no amendment
  of this registration; the defaults bit-identical (B1 to B4); and each of MU1 to MU15 caught by a registered row as the
  mutation table requires.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught.
- **todo**: the checks could not be run (the test files do not compile on main).

## Open questions for the maintainer

None at registration. The scope questions of ADR 0525 (its open questions 2 and 3: the equal-weight viscoelastic
`Incompatible` arm, L2; the enhanced-gradient term of the geometric stiffness, L3) and ADR 0530's (sampling Hex8 at more than
the centroid) are outside the brief and are not reopened.

## What is not covered

- What ADR 0525 lists under "Limits (not covered)", L1 to L6, and ADR 0530's L1 to L3.
- ES3b in its first form (the Full control on the graded bending box) is not run: it stays the ignored known miss of ADR
  0525, and its purpose is served by ADR 0530's rows on a field where the formulations' samples differ.

## Amendment 1 (2026-11-30, written and committed after the registered mutation runs and before the one diagnostic run below)

The registered mutation runs (log `f588-hex8-linear-paths-unamended-scratch/mutations.log`) caught every mutation but MU10,
which no row caught (DH1 `2.99e-7` and `5.85e-7`, DH2 as unmutated). The cause is in this registration, not in the code:
its restatement of MU10 and MU11 says that on main the multi-set and the viscoelastic-parts closures of
`DirectHarmonic::new` are one closure (`harmonic_direct.rs` lines 575 to 579). That is wrong. Lines 575 to 579 are in
`viscoelastic_parts`, which is called only when the model has a viscoelastic material; its `d = None` branch is a
non-viscoelastic material beside a viscoelastic one, which no registered test builds. The multi-set closure of a model
without a viscoelastic material is a separate closure, `harmonic_direct.rs` line 764, which F-630 (ADR 0798 D2) changed to
`crate::assemble::element_stiffness_of(model, ctx)`, as it did with MU8's site in `damped.rs`. So the registered MU10 is a
defective set-up. MU11 (the `Some` branch) is the viscoelastic-parts closure that ADR 0525 meant, and it was caught (DH3a to
DH3c).

The registered result stands: MU10 not caught, and by the decision rule the verdict is **partial**. That cannot change. For
the record of the code only, one diagnostic run is registered here and made once: MU10a, the multi-set closure at
`harmonic_direct.rs` line 764 calling `crate::element::element_for(ctx.kind).stiffness(ctx.coords,
&ctx.material.linear_elasticity_matrix()?)` (the form of MU8), on the same copy and target, with the same two commands;
expected to be caught by DH1 or DH2. No limit, test or other mutation is changed or run again.

## Addendum 1: results (2026-11-30)

Commits: the registration 1224e60c (alone); the committed mutation MU1, 99b6034f (the patch file only); Amendment 1,
009da8a2 (written after the registered mutation runs, before the one diagnostic run); this addendum with the proposal file.
No library or test file changed. The registered runs R-1, R-2, R-3, L and G1, with fmt and clippy, were made once each at
99b6034f by one script (log `f588-hex8-linear-paths-unamended-scratch/run1.log`). Every row of the check table was met in
that run, with no amendment of a check.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| N-TH | `<= 1e-13` | `1.72e-14`, `1.36e-14` | yes |
| TH1 | `<= 1e-10` | BBar `1.26e-14`, `1.34e-14` (`nu = 0.3`), `2.34e-11`, `3.94e-11` (`0.4999`); Incompatible `2.20e-14`, `1.67e-14`, `7.35e-11`, `7.39e-12` | yes |
| TH2 | `<= 1e-10` | `3.51e-15`, `7.28e-16` | yes |
| TH3 | `<= 1e-10` | `7.32e-15`, `6.96e-15` | yes |
| TH4a | `<= 1e-9` | `6.19e-16`, `6.33e-16` | yes |
| TH4b | `<= 1e-9` | `3.27e-16` | yes |
| PO1 | `<= 1e-10` | largest `1.84e-15` | yes |
| PO2 | `<= 1e-10` | largest `1.69e-14` | yes |
| PO3 | bit-equal; `<= 1e-13`; `<= 1e-11` | bit-equal; `1.39e-16`; `2.77e-16` | yes |
| PP1a | `<= 1e-9`; bit-equal | `1.34e-14`, `1.42e-15`; bit-equal | yes |
| PP1b | `<= 1e-9`; bit-equal | `4.15e-15`, `3.51e-15`; bit-equal | yes |
| LIN1 | `<= 1e-13` | `1.64e-16` | yes |
| N-LIN | `> 1e-3` | `7.58e-3` | yes |
| GB1 | `<= 0.01` | `5.13e-4` | yes |
| GB2 | `<= 0.02` | `3.06e-3` | yes |
| N-GB | `> 1.3` | `1.4985`, `1.5420` | yes |
| O-GB | observation | `1.0740`, `0.8262` | observation |
| SA1 | `<= 1e-12` | `0`, `0` | yes |
| ES1 | present; `<= 1e-10`; `<= 1e-9` | present; `1.02e-15`; `1.41e-15`, `1.48e-15` | yes |
| ES2 | `<= 1e-8`; `<= 1e-8` | `1.76e-12`; `6.84e-12` | yes |
| N-ES | observation | `6.45e-13`, `0.842` | observation |
| ES3a | `<= 1e-8`; `<= 1e-8` | `8.24e-13`; `4.46e-12` | yes |
| ES3b-E0 | `> 1e-3` | `1.4499e-2` | yes |
| ES3b-E2 | `>= 1e-5`; `>= 1e-6` | `3.6720e-4`; `1.8330e-5` | yes |
| ES3b-E1 | `<= 1e-10` | `4.53e-16` | yes |
| ES3b-E3 | `>= 1e-5` | `3.6720e-4` | yes |
| ES3b-E4 | `<= 1e-10`; `>= 1e-5` | `4.53e-16`; `3.6720e-4` | yes |
| ES3b-E5 | `<= 1e-10` | `4.53e-16` | yes |
| ES3b-E6 | `> 0`; `> 1e-6` | `4.3362e3`; `9.05e-4`, `4.65e-5` | yes |
| DM1 | four; `<= 1e-6` | four; `1.19e-12`, `9.17e-12`, `1.68e-12`, `5.62e-12` | yes |
| DM2a | `<= 1e-6` | `2.56e-12`, `3.48e-12` | yes |
| DM2b | four; `<= 1e-6` | four; `1.02e-11` | yes |
| DM2c | holds | holds | yes |
| DH1 | `<= 1e-6` | `2.99e-7`, `5.85e-7` | yes |
| DH2 | `<= 1e-6` | real `3.47e-7`, `6.69e-7`; imaginary `6.94e-9`, `1.34e-8` | yes |
| DH3a | `<= 1e-5` | `2.50e-7` | yes |
| DH3b | `<= 1e-5` | `4.29e-7` | yes |
| DH3c | `<= 1e-5` | `7.35e-12` | yes |
| RF1 | exact | six refused (`UnsupportedKind`, "a Hex8 formulation"), Full on Tet4 taken | yes |
| RF2 | exact | Incompatible refused by both (`NotYetSupported`, "formulation", `FOLLOW_UP`); BBar taken by both | yes |
| RF3 | exact | every lifted path `Ok` for both, `estimate::recover` on the box included; the two nonlinear rows `Ok` (ADR 0608) | yes |
| B1 | bit-identical | the 18 digests equal | yes |
| B2 | passes | `si_hex8x_bits` 1 passed; `si_hex8x_linear` 14 passed, 3 ignored (the records above); `si_hex8x_estimate` 1; `si_hex8x_linear_bits` 1; `si_fbar` 10 passed, 8 ignored (its records); the seven default-bits files 8 passed, 1 ignored (its known miss); `--lib` 17 passed, 1 ignored (its known miss) | yes |
| B3 | passes | `baseline_hashes` 3 passed, 1 ignored (its own); the file unchanged | yes |
| B4 | the patch file only | `git diff 874569a4 --stat -- crates`: `crates/rcfd-fem/tests/si_hex8x_linear.mutation.patch`, 14 lines | yes |

`python scripts/fmt_check.py rcfd-fem`: 386 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: exit 0. All 117 committed `*.mutation.patch` files apply to the branch head (`git apply
--check`), the new one included.

**Mutations** (one `git archive` copy of 99b6034f with a git repository made in it; `mutate.py` in the scratch folder;
target `target/mutation` in the copy; `git diff --stat` showed the one changed file before each run; `rcfd-fem` compiled in
each log `mut_*.log`, no mutant failed to compile; the unmutated copy passed both commands first; each run once; the copy
restored after each and its `target/mutation` deleted at the end):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 (committed) | TH4a (or TH1 to TH3, PP1b) | TH4a Incompatible `9.81e-2`; the patch's own command failed (exit 101) | yes |
| MU2 | TH4a, TH4b or PP1b | TH4a `1.05e-1`, TH4b `0.345` | yes |
| MU3 | TH4a | TH4a BBar `0.256` | yes |
| MU4 | PP1a or PP1b | PP1a `0.139`, `2.96e-2`; PP1b `5.27e-3`, `9.43e-3` | yes |
| MU5 | PP1a, PP1b or TH4a | PP1a, PP1b field strains not bit-equal (Incompatible); TH4a `0.105`, TH4b `0.345` | yes |
| MU6 | PP1b or TH4a | PP1b `3.68`, `0.494` | yes |
| MU7 | GB1 or GB2 | T6 stopped inside `strip_buckling` (line 852, the factors of the opted strip) before GB1 printed | yes |
| MU8 | DM1 | DM1 `0.659`, `1.68` | yes |
| MU9 | DM2b (or DM2a) | DM2b `0.658` | yes |
| MU10 | DH1 or DH2 | **not caught**: DH1 `2.99e-7`, `5.85e-7`, every row as unmutated (the site was restated wrongly, Amendment 1) | **no** |
| MU11 | DH3a to DH3c | DH3a `0.266`, DH3b `0.294`, DH3c `0.334` | yes |
| MU12 | ES3b-E1 or ES3b-E3 | E1 `3.672e-4`, E3 `4.53e-16` | yes |
| MU13 | SA1 | SA1 `0.103`; also E1, E3, E6 | yes |
| MU14 | RF2 | RF2: Incompatible taken by `damped_modes`, and `DirectHarmonic::new` fails on a zero pivot of the modes in place of the refusal | yes |
| MU15 | B1 (or `si_hex8x_bits`) | B1 (line 312) and `si_hex8x_bits` (line 328); also N-GB (`1.074`, `0.826`) | yes |

Diagnostic run of Amendment 1 (once, `mut_MU10a.log`): MU10a, the multi-set closure at `harmonic_direct.rs` line 764 with
the compatible stiffness, is caught by DH1 (`0.266`, `0.626`) and the real part of DH2 (`0.306`, `0.623`). So the registered
rows do see the code of the multi-set closure. The registered MU10 escaped only because this registration put it at a branch
no registered test reaches (a non-viscoelastic material beside a viscoelastic one in `viscoelastic_parts`).

**Deviations.** Amendment 1 was written after the registered mutation runs. It records MU10's wrong site and adds one
diagnostic run; it changes no limit, test or registered result. The first attempt to start the diagnostic script failed on
a Python syntax error in its own text before any file was changed or built; it was corrected and the run made once. No
check was run more than once; no limit, test or golden was changed.

What was not run: the ignored records named under "What main holds" (rule 2). `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this
addendum is committed, and their results are in the report to the lead.

Size (actual): partial; 0; 1; 0; 230000

**Decision by the registered rule: partial.** Every row of the check table holds in its single registered run with no
amendment of a check, and the defaults are bit-identical (B1 to B4). But one of the fifteen registered mutations, MU10, was
not caught, because the registration restated its site wrongly. The other fourteen are caught as required, and the corrected
site (MU10a, a diagnostic run after Amendment 1) is caught by DH1 and DH2. The rule names a mutation not caught, so the
verdict is partial.

### Open questions for the maintainer

1. F-588 is partial again only because this registration got a mutation site wrong. Every check of the item was met
   unamended on main, and the corrected site is caught. Options: (a) close F-588 as done on the evidence of this ADR's rows
   plus the diagnostic run; (b) keep it partial and issue one more registration that runs MU10 at line 764 from the start
   (one mutant build, no new test); (c) keep it partial with no further work. Recommendation: (b). The rules do not let a
   diagnostic run after an amendment count toward done, and (b) is cheap. The question is about the item's status, so rule
   6 leaves it open.
2. No test reaches an opted, non-viscoelastic block beside a viscoelastic one in the direct harmonic solve (the branch of
   the registered MU10). Options: (a) a follow-up test of that mixed model with BBar; (b) leave it. Recommendation: (a),
   small, but outside this brief's scope; it is named here and not proposed as an item.

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 0903, 2026-11-30, partial: ADR 0525's checks run again on main with no change of library or test, ES3b in ADR 0530's form and RF3 on its amended set-up from the start; every row met unamended (free thermal expansion worst 7.35e-11 against 1e-10, orthotropic patch 1.7e-14, Euler strip 5.1e-4, damped and direct harmonic paths, Incompatible viscoelastic refused, patch recovery 1.8e-12), defaults bit-identical and baseline_hashes pass; 14 of 15 mutations caught, MU10 not, because the registration restated its site wrongly (the corrected site, run once after Amendment 1, is caught by DH1).

> Gap: Every check of ADR 0525 was met unamended on main (ADR 0903), but its mutation MU10 (the multi-set closure of the direct harmonic solve with the compatible stiffness) was registered at the wrong site and not caught; the right site (harmonic_direct.rs, the element_stiffness_of call of the multi-set closure) is caught by DH1 in a diagnostic run only. Equal-weight viscoelastic Incompatible is left as optional.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (b), one short registration runs MU10 at its real site from the start. Question 2: F-1018 adds the direct harmonic test of an elastic block beside a viscoelastic one.

Merged at 1139fc4a.
