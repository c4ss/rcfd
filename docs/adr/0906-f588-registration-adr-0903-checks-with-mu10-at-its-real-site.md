# ADR 0906: F-588 registration: ADR 0903's checks of the Hex8 formulations on the remaining linear paths, run again with MU10 at its real site

Status: **REGISTERED 2026-11-30, written before any code of F-588 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are those of ADR 0903's check table (the measured numbers of the addenda of ADR 0525
and ADR 0530), not measured again. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f588-mu10-real-site.md` ([the brief](briefs/f588-mu10-real-site.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f588-mu10-real-site`, at the
brief's commit 1837464f (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f588-mu10-real-site-scratch`. This is a further registration of roadmap item F-588; its parent
is [ADR 0525](0525-f588-registration-hex8-formulations-on-the-remaining-linear-paths.md), and it runs again the checks of
[ADR 0903](0903-f588-registration-adr-0525-checks-run-unamended.md), which took the form of ES3b and the catcher of MU12
from [ADR 0530](0530-f614-registration-non-equilibrium-quadratic-displacement-test-for-the-estimate-samples.md) (F-614,
done).

## The item and the lead's decision

The acceptance of F-588 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The refusals of ADR 0493 D5 lifted with consistent arithmetic: the free thermal expansion of the distorted F-374 patch stress-free within 1e-10 with both formulations; an orthotropic patch within 1e-10; Euler buckling of a one-layer Incompatible strip within registered limits; the damped modes and the direct harmonic solve with the formulations' stiffness (the viscoelastic shear and bulk split refused for Incompatible, whose condensed stiffness is not linear in D); the patch recovery with the formulations' strain; defaults bit-identical.

Its status is partial, and its gap: "Every check of ADR 0525 was met unamended on main (ADR 0903), but its mutation MU10
(the multi-set closure of the direct harmonic solve with the compatible stiffness) was registered at the wrong site and
not caught; the right site (harmonic_direct.rs, the element_stiffness_of call of the multi-set closure) is caught by DH1
in a diagnostic run only. Equal-weight viscoelastic Incompatible is left as optional."

The lead's decision of 2026-11-29 (in the brief), on ADR 0903's question 1, option (b), taken on the maintainer's standing
instruction of 2026-11-26 (go with the recommended option always): ADR 0903's checks are run again on main, with MU10
registered from the start at the multi-set closure of `harmonic_direct.rs` and DH1 and DH2 as its catchers, and ADR 0903's
other rows and mutations as ADR 0903 registered them. The test of an elastic block beside a viscoelastic one (the branch
where ADR 0903 put MU10) is F-1018's, not this work's. Scope ADR 0903 names as not covered is not this work's.

The clauses are numbered as ADR 0525 and ADR 0903 numbered them: **a1** the temperature load; **a2** per-point materials
(orthotropic, tabulated); **a3** the geometric stiffness (Euler buckling); **a4** the damped modes; **a5** the direct
harmonic solve; **a6** the patch recovery; **a7** the viscoelastic split refused for `Incompatible`; **a8** defaults
bit-identical, no case-file key.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0903 in full (its check table, mutations, Amendment 1,
Addendum 1 and the answers of the maintainer). On main (1837464f): `git diff 874569a4 1837464f --stat -- crates/rcfd-fem
crates/rcfd-api/tests/baseline_hashes.rs` lists only six `*.mutation.patch` files of other items and ADR 0903's
`si_hex8x_linear.mutation.patch`, so every library and test file of ADR 0903's table is byte-for-byte the one ADR 0903 ran,
and its file and line references hold; checked again at HEAD: `harmonic_direct.rs` line 764 (the one occurrence of
`crate::assemble::element_stiffness_of(model, ctx)` in that file, inside the per-material `assemble_with` closure of
`DirectHarmonic::new` for a model with more than one material and no viscoelastic one, lines 751 to 769), lines 570 to 580
(the closure of `viscoelastic_parts`), `si_hex8x_linear.rs` lines 1259, 1270, 1285, 1293 (T13, DH1, DH2),
`si_hex8x_linear_bits.rs` line 312 (B1) and `si_eas.rs` line 1312 (T15). ADR 0903's scratch scripts `mutate.py` and
`mu10a.py` and its `run1.sh` (in `w49i-work/f588-hex8-linear-paths-unamended-scratch`), for the exact mutation texts and
commands; the list of committed `*.mutation.patch` files (ADR 0903's `si_hex8x_linear.mutation.patch` is on main); the
roadmap entry of F-588 (by a script).

No arithmetic was done for this registration beyond what ADR 0903's table holds.

## What main holds of the checks

As ADR 0903 states it, section "What main holds of ADR 0525's checks": T1 to T14 in `crates/rcfd-fem/tests/si_hex8x_linear.rs`,
T15 `rf1_rf2_rf3_refusals_after_f596` in `si_eas.rs`, T16 `e0_to_e6_estimate_samples_of_an_opted_hex8_on_a_quadratic_field`
in `si_hex8x_estimate.rs`, T17 `b1_the_default_paths_keep_their_bits` in `si_hex8x_linear_bits.rs`, each ending in
`Checks::finish` (`si_hex8x_linear.rs` line 72, `si_hex8x_estimate.rs` line 60, `si_eas.rs` line 75), which fails the test
if a row printed `MISSED`. The ignored records ADR 0903 names (`es3_patch_recovery_of_pure_bending_on_a_graded_box_known_miss`,
`rf1_rf2_rf3_refusals_after_f588`, `rf1_rf2_rf3_refusals_after_f588_amended`) stay ignored and are not run (rule 2). Main
has a test for every clause, so no new test is written.

## Design

No design of its own. The design is ADR 0525 D1 to D5; the code is the library and the test files on main, none changed.
No file under `crates/` changes: the committed mutation patch of rule 16 is ADR 0903's, already on main.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit of this registration, by one script:

1. R-1: `cargo test -p rcfd-fem --release --test si_hex8x_linear --test si_hex8x_estimate --test si_hex8x_linear_bits --test
   si_hex8x_bits -- --nocapture --test-threads=1`.
2. R-2: `cargo test -p rcfd-fem --release --test si_eas -- rf1_rf2_rf3_refusals_after_f596 --exact --nocapture`.
3. R-3: `cargo test -p rcfd-fem --release --test si_fbar --test sa_damped_flag_default_bits --test
   sa_damped_residual_default_bits --test sa_damped_visco_default_bits --test sa_damped_visco_own_default_bits --test
   sa_damped_visco_own_pseudo_default_bits --test sa_harmonic_visco_default_bits --test sa_harmonic_visco_stress_default_bits`.
4. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every row, limit and source is ADR 0903's, unchanged (ADR 0525's limits with its amendments 1 and 3 for ES2 and ES3a, and
ADR 0530's for T16); only B4's base commit is this branch's. Estimates and margins are ADR 0903's. Lines are of
`si_hex8x_linear.rs` unless named.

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
| B4 | a8 | `git diff 1837464f --stat -- crates` at the end is empty: no file under `crates/` changed; no case-file key | as stated | rule 3; ADR 0525 a8; ADR 0903 B4 | as stated | exact | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

B2 is the named files above, as ADR 0903 narrowed it by rule 7 of version 6 (the lead's push script and the full run run
the rest of the `rcfd-fem` suite).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose checks are run; no file of it changes), `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`. Each is
made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls are ADR 0903's: N-TH, N-LIN, N-GB, N-ES (observation), and for ES3b ADR 0530's E0, E2, E2b, E3, E4b and E5;
all are rows of the table above.

The mutations are ADR 0903's MU1 to MU15 with the replacement texts of its `mutate.py` (ADR 0525's, with MU8, MU10 and MU11
restated for main as ADR 0903 restated them), each an exact replacement of a single occurrence in `crates/rcfd-fem/src/`,
except MU10, which is registered here at its real site from the start:

- **MU10** (the multi-set closure of `DirectHarmonic::new` takes the compatible stiffness): `harmonic_direct.rs` line 764,
  the text `crate::assemble::element_stiffness_of(model, ctx)` (with its 24 spaces of indent and its line end, one
  occurrence in the file) replaced by `crate::element::element_for(ctx.kind).stiffness(ctx.coords,
  &ctx.material.linear_elasticity_matrix()?)`. This is the text of ADR 0903's diagnostic MU10a, now the registered MU10. T13
  builds two material sets with a loss factor and no viscoelastic material, so `materials.len() == 2` and DH1 and DH2 are
  computed through this closure (ADR 0903's MU10a log caught it with DH1 `0.266`, `0.626`).
- MU11 is ADR 0903's (the `Some` branch of the closure of `viscoelastic_parts`, lines 575 to 579). ADR 0903's MU10 (the
  `None` branch of that closure, which no registered test reaches) is not a mutation of this registration; that branch is
  F-1018's test.

| Id | Mutation (site on 1837464f) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16, ADR 0903's patch) | `hex8x.rs` line 554: the Incompatible thermal load without the condensation of `f_a`, by `git apply` of `crates/rcfd-fem/tests/si_hex8x_linear.mutation.patch` | TH4a; any of TH1 to TH3, PP1b also counts |
| MU2 | `hex8x.rs` line 613: `alpha` without `f_a` | TH4a, TH4b or PP1b |
| MU3 | `hex8x.rs` line 543: the BBar thermal load with `B` in place of `Bbar` | TH4a |
| MU4 | `assemble.rs` line 250: `D` of the first point at all points | PP1a or PP1b |
| MU5 | `recover.rs` line 109: `[D; 8]` and no thermal strain to `point_strains_at` | PP1a, PP1b or TH4a |
| MU6 | `thermal.rs` line 229: the opted dispatch dropped (Full thermal load) | PP1b or TH4a |
| MU7 | `geometric.rs` line 324: a zero geometric matrix for an opted element | GB1 or GB2 |
| MU8 | `damped.rs` line 733: the loss-factor closure with the compatible stiffness | DM1 |
| MU9 | `damped.rs` line 992: the own-frequency parts with the compatible stiffness | DM2b (or DM2a) |
| MU10 | `harmonic_direct.rs` line 764, as stated above | DH1 or DH2 |
| MU11 | `harmonic_direct.rs` line 579, `d` `Some` (ADR 0903's restatement) | DH3a, DH3b or DH3c |
| MU12 | `estimate.rs` line 602: `element_samples` with `element.strain_at` for an opted element | ES3b-E1 or ES3b-E3 |
| MU13 | `hex8x.rs` line 643: `strain_at` of BBar without the mean-dilatation correction | SA1 |
| MU14 | `hex8x.rs` line 69: `refuse_incompatible_viscoelastic` returns `Ok` | RF2 |
| MU15 | `assemble.rs` line 247: a Full Hex8 takes the BBar branch of the assembly | B1 (or `si_hex8x_bits`) |

A mutation is caught if one of its named rows prints `MISSED`, or if the test stops (a panic, an `unwrap` of a refused
call) inside the computation of that row's measure before the row prints.

Rule 16's committed mutation is ADR 0903's `crates/rcfd-fem/tests/si_hex8x_linear.mutation.patch` (MU1), on main; its first
line is `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_hex8x_linear
th4a_th4b_element_identities_with_a_non_uniform_temperature` (on one line in the file), and that test exists and runs
(T2). No second patch is committed.

The mutations are applied by a script (ADR 0903's `mutate.py`, copied to this scratch folder, with its paths and MU10 changed
as above), one at a time, to a single `git archive` copy of this registration's commit in the scratch folder, with a git
repository made in it; the source is restored before the next, and the change checked with `git diff --stat` in the copy
before each run (the script stops if the source did not change, or if a replaced text does not occur exactly once); all are
built in the copy's `target/mutation`. The unmutated copy is run first. For each mutation, once: `cargo test -p rcfd-fem
--release --target-dir target/mutation --no-fail-fast --test si_hex8x_linear --test si_hex8x_estimate --test
si_hex8x_linear_bits --test si_hex8x_bits -- --nocapture --test-threads=1`, then `cargo test -p rcfd-fem --release
--target-dir target/mutation --test si_eas -- rf1_rf2_rf3_refusals_after_f596 --exact --nocapture`. MU1's patch's own
first-line command is run there as well. The rows that print `MISSED`, the failed assertions and the tests that fail are
recorded. Each log is checked for a compile of `rcfd-fem`; a mutant that does not compile is not a run and is reported.
Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply
--check`).

## Size

Size (agent): done; 0; 1; 0; 75000

(Expected done: the library and test files are byte-for-byte those of ADR 0903's run, which met every row unamended, and
MU10's real site was caught by DH1 and DH2 in ADR 0903's diagnostic run. One heavy run: the first release builds of
`rcfd-fem` and `rcfd-api` in a fresh target folder, then sixteen builds of the mutation copy. No question for the maintainer
expected. Bytes to read: the reading list 53104, ADR 0903's scripts and the sites checked.)

## Decision rule

- **done** for F-588 (the brief's rule): every row of the check table holds in its single registered run with no amendment
  of this registration; the defaults bit-identical (B1 to B4); and each of MU1 to MU15 caught by a registered row as the
  mutation table requires.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught (or not run, as a
  mutant that does not compile).
- **todo**: the checks could not be run (the test files do not compile on main).

## Open questions for the maintainer

None at registration. The scope questions of ADR 0525 (the equal-weight viscoelastic `Incompatible` arm, L2; the
enhanced-gradient term of the geometric stiffness, L3), ADR 0530's (sampling Hex8 at more than the centroid) and ADR 0903's
question 2 (answered: F-1018) are outside the brief and are not reopened.

## What is not covered

- What ADR 0525 lists under "Limits (not covered)", L1 to L6, and ADR 0530's L1 to L3.
- ES3b in its first form (the ignored known miss of ADR 0525), as in ADR 0903.
- The direct harmonic solve of an opted elastic block beside a viscoelastic one (the `None` branch of `viscoelastic_parts`),
  F-1018's.
