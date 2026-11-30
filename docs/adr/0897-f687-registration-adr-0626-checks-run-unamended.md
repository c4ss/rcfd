# ADR 0897: F-687 registration: ADR 0626's checks of the through-thickness gradient on Shell3 and Layup shells, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-687 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of ADR 0626's addendum, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f687-shell-thermal-gradient-unamended.md` ([the brief](briefs/f687-shell-thermal-gradient-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f687-shell-thermal-gradient-unamended`, at the brief's commit a6577eba (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f687-shell-thermal-gradient-unamended-scratch`. This is a further registration
of roadmap item F-687; its parent is
[ADR 0626](0626-f687-registration-through-thickness-temperature-gradient-on-shell3-and-layup-shells.md), whose checks it
runs again. The file name follows the form of
[ADR 0893](0893-f384-registration-adr-0436-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-687 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Load::ShellTemperatureGradient on a Shell3 model and on a Layup Shell4 model gives the curvature thermal load (ply-integrated for a layup); a clamped plate under a uniform gradient gives the closed-form moment within 1e-12; a model without a gradient gives the bits it gave before.

Its gap: "Partial by the rule: 12 of 13 mutations caught (removing the one-ply route is bitwise equivalent on the
registered data) and two load checks were met only after a test set-up amendment. Not covered: a case-file key, per-ply
temperatures."

The lead's decision of 2026-11-29 (in the brief): ADR 0626's checks are run again on main, with the two load checks L1
and L2 on the set-up of ADR 0626 amendment 2 registered from the start, and the one-ply-route mutation MU12 declared
equivalent before any run, with its reason, outside the decision rule; the case-file key and per-ply temperatures are not
this work's and get no amendment, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). Scope ADR 0626 names as not covered is not this work's.

ADR 0626's clauses are kept as it numbered them (its section "What F-687 asks"): a1 every other limit registered, a2 the
Shell3 curvature thermal load, a3 the ply-integrated layup load, a4 the clamped plate's closed-form moment within 1e-12,
a5 the former bits without a gradient; b1 the membrane-bending coupling of an unsymmetric layup, b2 the refusals of beams,
solids and the nonlinear paths kept, b3 the ADR 0612 B1 digests, b4 no case-file key, b5 mutations, b6 the free-plate
limits.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0626 in full (clauses, arithmetic 1 to 7, D1 to D4,
the checks, the controls, MU1 to MU13, the decision rule, amendments 1 and 2, Addendum 1 and its remaining questions);
ADR 0893 in full, for the form. On main (a6577eba): `crates/rcfd-fem/tests/si_shell_thermal_gradient_shell3_layup.rs`
(1228 lines, in full; last changed by 2022562d, ADR 0626 amendment 2); the heads and assertions of
`si_shell_thermal_gradient_bits.rs` (B1) and `si_shell_thermal_gradient_layup_bits.rs` (B1b); the `#[ignore]` lines of
`si_shell_thermal_gradient.rs`; the mutation sites in `crates/rcfd-fem/src/shell.rs` (lines 861 to 1490, 1860 to 1870,
2045 to 2070), `shell3.rs` (lines 1068 to 1080, 1210 to 1220), `laminate.rs` (lines 247, 354) and `thermal.rs` (lines 60
to 70). ADR 0626's mutation script `w49i-work/f687-scratch/mut.py` and its summary log (the exact texts of MU1 to MU13,
reused below). The tolerance table [tolerances.md](../process/tolerances.md); `verify_patch` of `scripts/push_main.py`;
the list of committed `*.mutation.patch` files (110; none beside the four F-687 and F-527 test files); the roadmap entry of
F-687 (by a script).

The library has changed since ADR 0626's run (414e9765, F-709, in `shell.rs`); every mutation site above was found on
main with the text of `mut.py`, each once in its file (MU11 and MU12 by their two-line texts, MU13 by the whole body of
`takes_gradient`).

No arithmetic was done for this registration beyond the margins of the check table. No reference value is new: every
reference is a closed form of ADR 0626 arithmetic 1 to 5, computed inside the test files.

## What main holds of ADR 0626's checks

All in `si_shell_thermal_gradient_shell3_layup.rs` unless named otherwise.

- **L1** (a2): `l1_shell3_load_on_a_triangle_after_amendment2` (line 594), the corrected set-up of amendment 2, not
  ignored; registered here from the start. The registered test of ADR 0626, `l1_shell3_load_on_a_triangle` (line 555), is
  an ignored record of the defective set-up and is not run.
- **L2** (a3, b1): `l2_layup_load_on_a_rectangle_after_amendment2` (line 687), likewise; its record
  `l2_layup_load_on_a_rectangle` (line 635) is not run.
- **L3** (a3, one ply): `l3_one_isotropic_ply_is_the_shell_block` (line 740). **C1** (a4): `c1_clamped_shell3_plate`
  (line 790). **C2, C3, N11** (a4, b1): `c2_c3_n11_clamped_layup_plates` (line 867, rows in `clamped_layup_rows`, line
  827). **F1, F2, F3** (b6): lines 885, 914, 966. **X1** (b6): line 1011. **N1'** (b2): `n3_to_n8_after_adr_0626` (line
  1077). **N9, N10, N12** (b2): `n9_to_n12_refusals_kept` (line 1178).
- **B1** (a5, b3): `b1_models_without_a_gradient_keep_their_bits` in `si_shell_thermal_gradient_bits.rs` (line 126,
  assertion line 189). **B1b** (a5): `b1b_layup_and_shell3_models_without_a_gradient_keep_their_bits` in
  `si_shell_thermal_gradient_layup_bits.rs` (line 171, assertion line 234).
- **B2** (a5): the twelve rcfd-fem test files ADR 0626 B2 names and `baseline_hashes`, as below.
- **b4** (no case-file key): no library or schema line is changed by this work (row S1).

No new test is written: every clause has its tests on main.

## Design

No design of its own. The design is ADR 0626 D1 to D4; the code is the library on main and the test files on main, none
changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. T-1: `cargo test -p rcfd-fem --release --test si_shell_thermal_gradient_shell3_layup -- --nocapture --test-threads=1`
   (the eleven tests that are not ignored).
2. T-2 (B1, B1b, B2): `cargo test -p rcfd-fem --release --no-fail-fast --test si_shell_thermal_gradient --test
   si_shell_thermal_gradient_bits --test si_shell_thermal_gradient_layup_bits --test si_shell_thermal --test
   si_shell_thermal_bits --test si_shell --test sa_shell3 --test sa_shell4_membrane --test sa_laminate --test
   sa_laminate_body --test sa_rotating_cyclic_shells --test sb_loads --test sb_thermal -- --test-threads=1`.
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0626's, unchanged; estimates are its measured numbers (Addendum 1); margins are limit over estimate
(for a lower limit, estimate over limit), "exact" where the estimate is 0 or the row is exact. The line is that of the call
that records the row. Placements P (identity) and Q (inclined), meshes TH, TH3, RG and layups SYM, UNS, BIM, ANG as ADR
0626 "Checks" defines them.

| Id | Clause | Check (line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | a2 | line 621: Shell3 triangle load against arithmetic 3, / max abs f; line 627: forces and `theta_z` exactly zero | `<= 1e-12`; exact | ADR 0626 L1; tolerance table, "Same discrete problem by two routes" (rounding only) | `1.8e-16`; zero | 5.6e3; 1 | code verification |
| L2 UNS, SYM, ANG | a3, b1 | line 718: layup rectangle load against arithmetic 2, / max abs f | each `<= 1e-12` | ADR 0626 L2; as L1 | `3.6e-16`, `2.4e-15`, `8.6e-16` | 2.8e3, 4.2e2, 1.2e3 | code verification |
| L2 zeros, SYM force | a3, b1 | line 724: `u_z`, `theta_z` exactly zero (each layup); line 727: SYM force entries / (`N_s` 0.24) | exact; `<= 1e-12` | ADR 0626 L2 | zero; `5.6e-17` | 1; 1.8e4 | code verification |
| L3 | a3 | lines 769, 774, 779: one steel ply against the `Shell` block: load, displacement, stresses | bitwise | ADR 0626 L3; tolerance table, "Bit-identity of default output" | bitwise | 1 | code verification |
| C1 P, Q | a4 | lines 814, 819, 820: clamped TH3, centroid moments against `(-M_s, -M_s, 0)` / `M_s`; faces / `s_s`; `max abs N / (s_s t)` | each `<= 1e-12` | the acceptance ("within 1e-12"); ADR 0626 C1 | P `2.5e-16`, `2.2e-16`, 0; Q `2.5e-16`, `2.2e-16`, `1.1e-18` | 4.0e3, 4.5e3, exact; 4.0e3, 4.5e3, 9.1e5 | code verification |
| C2 SYM | a4, b1 | lines 841, 842, 843, 855: clamped RG Q, `M`; `N`; faces; ply stresses | each `<= 1e-12` | the acceptance; ADR 0626 C2 | `2.2e-16`; `3.8e-17`; `3.1e-16`; `4.1e-16` | 4.5e3; 2.6e4; 3.2e3; 2.4e3 | code verification |
| C2 UNS | a4, b1 | the same lines, UNS | each `<= 1e-12` | as C2 SYM | `6.8e-16`; `9.7e-17`; `8.5e-16`; `8.5e-16` | 1.5e3; 1.0e4; 1.2e3; 1.2e3 | code verification |
| C3 BIM | a4, b1 | the same lines, BIM on TH Q | each `<= 1e-12` | the acceptance; ADR 0626 C3 | `3.0e-16`; `3.0e-17`; `2.2e-16`; `4.3e-16` | 3.3e3; 3.3e4; 4.5e3; 2.3e3 | code verification |
| F1 P, Q | a2, b6 | lines 897, 902: free TH3, `max abs M / M_s`; `max abs N / (s_s t)` | each `<= 1e-11` | ADR 0626 F1 (its arithmetic 6) | P `4.0e-13`, 0; Q `6.1e-13`, `1.0e-14` | 25, exact; 16, 1.0e3 | code verification |
| F2 P | a3, b6 | lines 937, 942, 948, 953: free BIM, curvature; membrane strain; `M`; `N` | each `<= 1e-11` | ADR 0626 F2 (its arithmetic 6) | `6.7e-13`; `1.1e-12`; `3.9e-13`; `1.1e-14` | 15; 9.1; 26; 9.1e2 | code verification |
| F2 Q | a3, b6 | the same lines, Q | each `<= 1e-11` | as F2 P | `2.7e-12`; `4.0e-12`; `1.1e-12`; `3.0e-14` | 3.7; 2.5; 9.1; 3.3e2 | code verification |
| F3 | a3, b6 | lines 987, 988, 994, 999: free UNS RG Q, strain; curvature; `M`; `N` | each `<= 1e-10` | ADR 0626 F3 (its arithmetic 6) | `1.1e-12`; `3.9e-12`; `3.1e-12`; `2.4e-13` | 91; 26; 32; 4.2e2 | code verification |
| X1 | b6 | lines 1020, 1025, 1040, 1045: exact discrete fields, TH3 P `M`, `N`; TH3 Q `M`, `N`; BIM `M`, `N`; UNS `M`, `N` | each `<= 1e-13` | ADR 0626 X1 (its arithmetic 4) | `4.2e-16`, 0; `9.7e-16`, `8.5e-15`; `4.0e-15`, `5.9e-15`; `2.9e-14`, `1.3e-14` | 2.4e2, exact; 1.0e2, 12; 25, 17; 3.4, 7.7 | code verification |
| B1 | a5, b3 | `si_shell_thermal_gradient_bits.rs` line 189: ADR 0612's seven digests | exact | rule 3; ADR 0626 B1; tolerance table, "Bit-identity of default output" | all equal | 1 | unchanged default output |
| B1b | a5 | `si_shell_thermal_gradient_layup_bits.rs` line 234: the eight digests | exact | as B1; ADR 0626 B1b | all equal | 1 | unchanged default output |
| B2 | a5 | T-2: the twelve test files pass (ignored records not run); G1: `baseline_hashes` passes, the file unchanged | pass | rule 3; ADR 0626 B2 | pass | 1 | unchanged default output |
| L | a5 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes | 1 | unchanged default output |
| S1 | a5, b4 | `git diff a6577eba --stat -- crates` at the end lists only `crates/rcfd-fem/tests/si_shell_thermal_gradient_shell3_layup.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0626's (N10 and N12 as its amendment 1 corrected them before its run), all in T-1:

| Id | Check (line) | Expected | Estimate |
|---|---|---|---|
| N1' | lines 1085 to 1147: ADR 0612 N3 to N8 (N7 runs in `si_shell_thermal_gradient.rs`, T-2) | as ADR 0612 registered them | all as registered |
| N9 | lines 1184, 1191: Beam2 stiffener with a gradient, load; stresses | `NotYetSupported { variant: "Beam2" }` with the gradient item and `GRADIENT_FOLLOW_UP`, both | as stated |
| N10 | line 1204: zero on the beam: load bitwise the shell model's | bitwise | bitwise |
| N11 | line 862: UNS clamped `max abs N / N_s` | `> 0.1` | `0.233` (margin 2.3) |
| N12 | lines 1214, 1222: BIM nonlinear (any refusal); TH3 nonlinear naming the gradient | refused; `InvalidValue { key: "nonlinear" }` naming the gradient | as stated |

The mutations are ADR 0626's MU1 to MU13, with the replacement texts of its `mut.py`, each an exact replacement of a
single occurrence in its file (lines of a6577eba):

| Id | Mutation (site) | Must be caught by (at least one of) |
|---|---|---|
| MU1 | `shell.rs` line 1449: the layup load's bending part with `m_th` for `p_th` | L2, F2, F3 |
| MU2 | `shell.rs` line 1448: the membrane part `n` zero | L2 UNS or ANG, F2, F3 |
| MU3 | `shell.rs` line 2051: the recovery without `- m_th g` | C2 UNS, C3 |
| MU4 | `shell.rs` line 2052: the recovery without `- p_th g` | C2, C3 |
| MU5 | `shell.rs` line 2066: the faces without `z g` | C2 faces, C3 faces |
| MU6 | `laminate.rs` line 354: `layup_response` without the gradient | C2 ply stresses, C3 ply stresses |
| MU7 | `laminate.rs` line 247: `p_th` with `t zbar^2` only | L2, C2, C3 |
| MU8 (committed, rule 16) | `shell3.rs` line 1074: the Shell3 load's `kappa_th` with its sign flipped | L1, F1 |
| MU9 | `shell3.rs` line 1074: the Shell3 load without `1 + nu` | L1, F1 |
| MU10 | `shell3.rs` line 1072: the first node's gradient for the mean | L1 |
| MU11 | `shell3.rs` lines 1214 to 1216: the Shell3 recovery without the thermal curvature | C1, X1 |
| MU13 | `thermal.rs` lines 67 to 69: `takes_gradient` true for every element | N9, N10 |

**MU12 is declared equivalent here, before any run, and is outside the decision rule** (the lead's decision): `shell.rs`
lines 1482 and 1483, the one-isotropic-ply route of `model_thermal_gradient_load_vector` removed, so that one ply takes the
general laminate path. Reason (ADR 0626 Addendum 1, its diagnosis): for one ply `zbar = 0` exactly, so `M_th = 0` and the
membrane part adds exact zeros, and `p_th = qa t^3/12` rounds on the L3 data as `D_00 + D_01` does; the recovery of a
one-ply layup keeps the homogeneous branch. The route is kept for ADR 0496 D3's bitwise promise on any data. MU12 is run
once like the others and its outcome recorded (expected: not caught, L3 bitwise); it counts for nothing in the rule.

MU8 is committed as `crates/rcfd-fem/tests/si_shell_thermal_gradient_shell3_layup.mutation.patch` (made with `git diff`),
first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test
si_shell_thermal_gradient_shell3_layup l1_shell3_load_on_a_triangle_after_amendment2`, on one line in the file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next and the change checked with `git diff --stat` in the
copy (a git repository made there for that), all built in the copy's `target/mutation`. The unmutated copy is run first.
For each mutation, once: `cargo test -p rcfd-fem --release --target-dir target/mutation --test
si_shell_thermal_gradient_shell3_layup -- --nocapture --test-threads=1`. The rows that print `MISSED` and the tests that
fail are recorded. A mutation is caught by a row if that row prints `MISSED`, or if the test stops (a panic, an `unwrap`
of a refused call) inside the computation of that row's measure before the row prints. MU8 is applied in the copy by `git
apply` of the committed patch, and its first line's command is run there as well. A mutant that does not compile is not a
run and is reported. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch
head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 150000

(Expected done: the library and the test files are those on main; L1 and L2 are registered on the corrected set-up from
the start and MU12 is outside the rule. One heavy run: the first release build of `rcfd-fem`'s thirteen test files and of
`rcfd-api` for G1 in a fresh target folder. No question for the maintainer expected. Bytes to read: the reading list
52521, the test file 55000, the mutation sites and the bits files, ADR 0893.)

## Decision rule

- **done** for F-687 (the brief's rule): every row of the check table holds in its single registered run with no
  amendment of this registration; the controls N1', N9, N10, N11, N12 as expected; the defaults bit-identical (B1, B1b,
  B2, L, S1); and each of MU1 to MU11 and MU13 caught as the mutation table requires (MU12 outside the rule).
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught as required.
- **todo**: the checks could not be run (the test files do not compile on main).

## Open questions for the maintainer

None at registration. The scope questions of ADR 0626 (a case-file key, per-ply temperatures, the equivalence of MU12) are
settled by the brief and are not reopened.

## What is not covered

- What ADR 0626 lists under "Limits (not covered)", L1 to L6: centre-only recovery, the Shell3 mean, beams and solids and
  the nonlinear paths refused, no per-ply temperatures, the gradient along each element's `e_3`, no case-file key.
- The ignored records `l1_shell3_load_on_a_triangle` and `l2_layup_load_on_a_rectangle` (ADR 0626's defective set-up), and
  every other ignored test of the files of T-2: not run.

## Addendum 1: results (2026-11-30)

Commits: the registration cafc1696 (alone); the committed mutation MU8, 8b5903f3 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs T-1, T-2, L and G1, with
fmt, clippy, S1 and the patch check, were made once each at 8b5903f3 by one script (log
`f687-shell-thermal-gradient-unamended-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| L1 | `<= 1e-12`; exact | `1.8421e-16`; forces and `theta_z` exactly zero | yes |
| L2 UNS, SYM, ANG | each `<= 1e-12` | `3.6432e-16`, `2.4147e-15`, `8.6098e-16` | yes |
| L2 zeros, SYM force | exact; `<= 1e-12` | exactly zero for each layup; `5.6171e-17` | yes |
| L3 | bitwise | load, displacement, stresses bitwise | yes |
| C1 P | each `<= 1e-12` | `2.5466e-16`, `2.1731e-16`, 0 | yes |
| C1 Q | each `<= 1e-12` | `2.5466e-16`, `2.1731e-16`, `1.0786e-18` | yes |
| C2 SYM | each `<= 1e-12` | `2.1732e-16`; `3.8212e-17`; `3.1000e-16`; `4.1171e-16` | yes |
| C2 UNS | each `<= 1e-12` | `6.8093e-16`; `9.6873e-17`; `8.5249e-16`; `8.5249e-16` | yes |
| C3 BIM | each `<= 1e-12` | `2.9944e-16`; `2.9944e-17`; `2.1731e-16`; `4.3462e-16` | yes |
| F1 P, Q | each `<= 1e-11` | P `4.0015e-13`, 0; Q `6.1497e-13`, `1.0305e-14` | yes |
| F2 P | each `<= 1e-11` | `6.7482e-13`; `1.1071e-12`; `3.9197e-13`; `1.0532e-14` | yes |
| F2 Q | each `<= 1e-11` | `2.7103e-12`; `4.0165e-12`; `1.0898e-12`; `2.9825e-14` | yes |
| F3 | each `<= 1e-10` | `1.1227e-12`; `3.8653e-12`; `3.1316e-12`; `2.4204e-13` | yes |
| X1 | each `<= 1e-13` | TH3 P `4.1700e-16`, 0; TH3 Q `9.7300e-16`, `8.4998e-15`; BIM `4.0425e-15`, `5.8591e-15`; UNS `2.8769e-14`, `1.3029e-14` | yes |
| B1 | exact | the seven digests equal (`si_shell_thermal_gradient_bits`, 1 passed) | yes |
| B1b | exact | the eight digests equal (`si_shell_thermal_gradient_layup_bits`, 1 passed) | yes |
| B2 | pass | T-2: the thirteen files, 77 passed, 0 failed, 15 ignored (records, not run); G1 `baseline_hashes` 3 passed, 1 ignored (its own), the file unchanged | yes |
| L | passes | `rcfd-fem --lib` 17 passed, 1 ignored | yes |
| S1 | the patch file only | `git diff a6577eba --stat -- crates`: `crates/rcfd-fem/tests/si_shell_thermal_gradient_shell3_layup.mutation.patch`, 14 lines | yes |

Closed forms printed: BIM free `eps0 = 2.5730e-5 (1, 1, 0)`, `kappa = 3.3476e-3 (1, 1, 0)` 1/m; UNS free `eps0 =
4.3340e-5 (1, -1, 0)`, `kappa = 1.4918e-3 (1, 1, 0)` 1/m, as ADR 0626 printed.

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| N1' | as ADR 0612 | N3 `InvalidValue { key: "gradient" }`; N4 `FieldLength { expected: 20, found: 19 }` and a NaN refused; N5 zero load and displacement; N6 Hex8 bits equal and `NotYetSupported { variant: "Hex8" }`; N8 `InvalidValue { key: "nonlinear" }` naming the gradient; N7 in T-2 (`si_shell_thermal_gradient` passed) | yes |
| N9 | refused `Beam2`, load and stresses | `NotYetSupported { variant: "Beam2" }` both, with `GRADIENT_FOLLOW_UP` | yes |
| N10 | bitwise | bitwise | yes |
| N11 | `> 0.1` | `0.23325` | yes |
| N12 | refused; TH3 naming the gradient | BIM `NotYetSupported { variant: "Layup" }` (corotated path); TH3 `InvalidValue { key: "nonlinear" }` naming the gradient | yes |

T-1: 11 passed, 2 ignored (the records of ADR 0626's defective set-up, not run). `python scripts/fmt_check.py rcfd-fem`:
386 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: exit 0. All 111
committed `*.mutation.patch` files apply to the branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 8b5903f3 with a git repository made in it, `mutate.py` and `mut.sh` in the
scratch folder, target `target/mutation` in the copy; `git diff --stat` showed the one changed file before each run; one
compile of `rcfd-fem` in each log `mut_*.log`, no mutant failed to compile; the unmutated copy passed first, 11 passed; each
run once; the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by (one of) | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 `m_th` for `p_th` | L2, F2, F3 | L2 UNS `1.04`, SYM `1.0`, ANG `1.04`; F2 P, Q (curvature `6.7`); F3 (strain `13`) | yes |
| MU2 membrane part zero | L2 UNS or ANG, F2, F3 | L2 UNS, ANG `1.0`; F2 (strain `0.61`); F3 (strain `0.51`) | yes |
| MU3 recovery without `- m_th g` | C2 UNS, C3 | C2 UNS `0.233`, C3 `0.088`, N11 (`7.0e-17`), F2, F3, X1 | yes |
| MU4 recovery without `- p_th g` | C2, C3 | C2 SYM, UNS, C3 `1.0`; F2, F3, X1 | yes |
| MU5 faces without `z g` | C2 faces, C3 faces | C2 SYM, UNS, C3 faces `1.0` | yes |
| MU6 `layup_response` without the gradient | C2, C3 ply stresses | C2 SYM, UNS, C3 ply stresses `1.0` | yes |
| MU7 `p_th` without `t^3/12` | L2, C2, C3 | L2 (`7.3e-3` to `6.2e-2`), C2 SYM `7.2e-2`, UNS `0.25`, C3 `0.25`; F2, F3, X1 | yes |
| MU8 Shell3 load sign flipped (committed) | L1, F1 | L1 `2.0`, F1 P, Q `2.0`; the patch's own command failed (exit 101) | yes |
| MU9 Shell3 load without `1 + nu` | L1, F1 | L1 `0.231`, F1 P, Q `0.231` | yes |
| MU10 first node's gradient | L1 | L1 `0.259` | yes |
| MU11 Shell3 recovery without the thermal curvature | C1, X1 | C1 P, Q `1.0` (moments, faces); F1 `1.0`; X1 TH3 P, Q `1.0` | yes |
| MU13 `takes_gradient` true for every element | N9, N10 | N9 load refused for the wrong reason (`InvalidValue { key: "property" }`), N9 stresses not refused, N10 refused; N1' also stopped at N6 (the `unwrap` of the Hex8 zero-gradient load) | yes |
| MU12 one-ply route removed (outside the rule) | declared equivalent | not caught: 11 passed, L3 bitwise, as declared | outside the rule |

**Deviations.** None. No check was run more than once; no limit, test or golden was changed.

What was not run: nothing registered was left out. The ignored records of T-1 and T-2 were not run (as registered).
`cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python
scripts/process_report.py --check` are run after this addendum is committed, and their results are in the report to the
lead.

Size (actual): done; 0; 1; 0; 160000

**Decision by the registered rule: done.** Every row of the check table holds in its single registered run with no
amendment (L1 and L2 on the corrected set-up registered from the start); N1', N9, N10, N11 and N12 as expected; the
defaults bit-identical (B1, B1b, B2, L, S1); each of MU1 to MU11 and MU13 caught as required; MU12 not caught, as declared
equivalent before the run, outside the rule.

### Open questions for the maintainer

None. Nothing came up in the runs.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0897, 2026-11-30, done: ADR 0626's checks run again on main as registered, with L1 and L2 on the corrected set-up of its amendment 2 registered from the start and the one-ply-route mutation declared equivalent before the run, no amendment and no change of library or test; Shell3 and layup gradient loads against closed forms within 2.4e-15, clamped plates give the closed-form moment within 6.8e-16 (limit 1e-12) and the unsymmetric thermal force within 9.7e-17, free plates within 4.0e-12, refusals kept, ADR 0612 and ADR 0626 digests and baseline hashes unchanged; 12 of 12 counted mutations caught.
