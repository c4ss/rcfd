# ADR 0971: F-607 registration: ADR 0523's checks of the energy-momentum step for hyperelastic materials, run again on main as registered with no amendment

Status: **REGISTERED 2026-12-01, written before any code of F-607 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from the Addendum 1 of ADR 0523, not measured again. Results go in the addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f607-discrete-gradient-unamended.md`
([the brief](briefs/f607-discrete-gradient-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f607-discrete-gradient-unamended`, at the brief's commit
b7185266 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f607-discrete-gradient-unamended-scratch`. This is a further registration of roadmap item
F-607; its parent is
[ADR 0523](0523-f607-registration-energy-momentum-step-for-hyperelastic-materials.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-607 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A NeoHookean spinning bar (the bar of ADR 0479 with a NeoHookean material of the same small-strain moduli) over ten turns, linear momentum within 1e-10, angular momentum within 1e-6, energy within 1e-6 relative; on an isotropic elastic model the step equals the F-570 step within 1e-12.

Its gap: "No unmet clause: the bar limits and the 1e-12 equality are met. Partial because amendment 2 of ADR 0523 fixed a
defect of the library (Integrator::start), not a set-up, and no record of the failing run is kept as a test. F-425's
energies are taken by the separate variant of F-611 (ADR 0544, done); DiscreteGradient keeps the step's own neo-Hookean
energy. No case-file key."

The lead's decision of 2026-11-30 (in the brief): ADR 0523's checks are run again on main, registered from the start in
their corrected form (the five neo-Hookean tests as the corrected run ran them after amendment 2), the others and the
mutations as ADR 0523 registered them, limits unchanged, with no code change and no amendment, as ADRs 0855, 0856 and 0874
did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). ADR 0523's clauses are kept: **c1** the spinning bar of ADR 0514 D6 (ADR 0479 D5: `[10, 2, 2]` Hex8, `L = 1`,
`b = 0.02`, `rho = 7850`, free, spin `2 pi rad/s` about `z` through `(L/2, 0, 0)` plus the translation `(0.5, 0.25, 0.1)
m/s`, `dt = 0.01 s`, 1000 steps) with the neo-Hookean material of `mu = E/(2 (1 + nu))`, `kappa = E/(3 (1 - 2 nu))`, `E =
2e9`, `nu = 0.3`; **c2** linear momentum `max_n |P_n - P_0|/|P_0| <= 1e-10`; **c3** angular momentum `max_n |J_n -
J_0|/|J_0| <= 1e-6`; **c4** energy `max_n |E_n - E_0|/|E_0| <= 1e-6`, `E = T + W`; **c5** on an isotropic elastic model
the discrete-gradient step equals the F-570 step within `1e-12`, made precise by ADR 0523 as I1 and I2. Scope ADR 0523
names as not covered (its "Limits (not covered)") is not this work's.

"The corrected form" of the five neo-Hookean tests: amendment 2 of ADR 0523 corrected the library (`Integrator::start`
takes the surrogate's empty states for a neo-Hookean integrator) and left the tests unchanged. The tests on main
(`crates/rcfd-fem/tests/sa_dg.rs`) are therefore the registered tests, and main holds amendment 2's correction
(`crates/rcfd-fem/src/nl_transient.rs` lines 991 to 996). Amendment 1 of ADR 0523 (written before any model check ran:
the neo-Hookean material only with `DiscreteGradient` or `Average`, F1h gaining two rows) is part of the rows as they stood
before ADR 0523's first model run, and is the form of the tests on main.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0523 in full (the acceptance and clauses c1 to c5, the
discrete gradient and its derivation, arithmetic 1 to 5, D1 to D9, the checks A0 to B2, the controls and mutations MU1 to
MU10, the decision rule, amendments 1 and 2, Addendum 1 with its diagnoses and the roadmap entries); ADR 0927 and ADR 0930
for the form; in ADR 0555 the lines that retire F1h's Method-step row (48, 71, 143 to 147, 261, 420, 446, 453); the test
files on main `crates/rcfd-fem/tests/sa_dg.rs` in full (572 lines), `crates/rcfd-fem/tests/sa_hyper_paths.rs` lines 1 to
30 and 840 to 920 (`f1h_refusals_after_f620`), the test lists and ignore attributes of `sa_dg_default_bits.rs`,
`sa_emc_default_bits.rs`, `sa_nl_transient_default_bits.rs`, `sa_emc.rs` and `sa_nl_transient.rs`; the library on main:
`crates/rcfd-fem/src/nl_transient/dg.rs` in full (the step-local energy, `discrete_gradient`, `hyperelastic_stress`,
`elastic_discrete_gradient`, `surrogate`, `energy` and the unit tests P1 to P6, lines 1 to 597), `nl_transient/emc.rs`
lines 1 to 400 (`algorithmic_stress`, `element_step`, `force_and_tangent`, `internal_force`, `substep`),
`nl_transient.rs` at `ResidualReference` (lines 85 to 103), `Integrator::new` (lines 600 to 640), `temperature_at` and
`damping_at` (lines 887 to 930), `start` (lines 955 to 1010) and `strain_energy` (lines 1355 to 1445); the diff of
`dg.rs`, `emc.rs` and `nl_transient.rs` between ADR 0523's corrected run (commit 7d930a82) and main (b7185266), in full
for `dg.rs` and `emc.rs` and by its hunks for `nl_transient.rs` (the hunks of the Method step and of the opt-in features
read at their headers and at the energy-momentum paths); the log of commits on those files since 7d930a82; `verify_patch`
of `scripts/push_main.py`; the registration lint of `scripts/process_report.py` (`checks_table`, `sec_r`); the F-607
entry of `docs/roadmap.json` (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0523's measured number,
or for a lower bound the measured number over the limit).

## Main against ADR 0523's corrected run (commit 7d930a82)

The library at the paths of the checks has changed since ADR 0523's corrected run; recorded here before any run:

1. **F-611 (ADR 0544)** added `AlgorithmicStress::MaterialDiscreteGradient` (F-425's energies). In `dg.rs`: a new
   variant, `material_point` and `material_stress`, and in `surrogate` a new first arm for that variant (the old arm for
   every other mode unchanged, the function gaining the argument `mode`); in `emc.rs`: `algorithmic_stress` returns
   `material_stress` for that variant before the old code, the isotropic arm also taken by that variant, and
   `internal_force` gains `mode`, which every other variant maps to `Auto`, the old call; in `nl_transient.rs`:
   `strain_energy` takes `mat_hyper::energy` for that variant or the Method step and `dg::energy` otherwise. The paths of
   `DiscreteGradient`, `Average` and `Auto` read the same functions in the same order as at 7d930a82: the step-local
   neo-Hookean energy of ADR 0523 D2 is still the one `DiscreteGradient` takes (the `dg.rs` module text says so).
2. **F-592 (ADR 0526), F-613 (ADR 0534), F-617 (ADR 0539)**: `substep` reads `temperature_at(t_b)` and `damping_at(t_b)`
   in place of the stored temperature and damping; without a temperature history or field (every model here) both give
   the stored values.
3. **F-681 (ADR 0609)**: an opt-in `ResidualReference::InertiaTerms` in `substep`; the default `Driver` (every run here)
   leaves the reference as before.
4. **F-620 (ADR 0555)** opened the Method step to the hyperelastic material. ADR 0523's F1h row "the neo-Hookean material
   with the Method step refused (`NotYetSupported`)" is retired on main: `sa_dg.rs::f1h_refusals` carries an ignore
   attribute (line 532) naming its continuation `sa_hyper_paths.rs::f1h_refusals_after_f620` (line 848), the same five
   rows with that one row in ADR 0555's form (accepted). The other four rows are ADR 0523's, word for word. F1h is
   registered here as that continuation (F1h' below); the retired row is F-620's check, not F-607's, and the ignored
   record is not run (rule 2). Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation);
   listed as open question 1.
5. The tests of ADR 0523 on main: `sa_dg.rs` changed only by that ignore attribute (commit d1db72c6); `dg.rs`'s P1 to P6
   unchanged; `sa_dg_default_bits.rs` (B0) unchanged since 598bdbb9.

No difference is expected to change a measured number of a row below; the run decides.

## Design

No design of its own. The design is ADR 0523 D1 to D9 with amendments 1 and 2, as the library on main holds it, unchanged.
No new test is written: every clause of the acceptance and every row of ADR 0523 has a test on main (the table gives the
assertion of each).

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after the commit of the mutation patch:

1. `cargo test -p rcfd-fem --release --test sa_dg --test sa_dg_default_bits --test sa_emc_default_bits --test
   sa_nl_transient_default_bits --test sa_emc --test sa_nl_transient -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-fem --release --test sa_hyper_paths f1h_refusals_after_f620 -- --exact --nocapture` (F1h')
3. `cargo test -p rcfd-fem --release --lib -- --test-threads=1 --nocapture` (P1 to P6, and the crate's unit tests, S1)
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B2), `git diff b7185266 --stat -- crates` (S3)

Every limit is ADR 0523's, unchanged. Estimates are the measured numbers of ADR 0523's registered and corrected runs
(Addendum 1); margins are limit over estimate, or estimate over limit for a lower bound, and 1 for a check that holds or
not. Lines are those of main b7185266. `sa_dg.rs` collects its rows in `Checks` and fails at the end of a test, so every
row of a test is measured and printed even when one misses; the unit tests of `dg.rs` print every number before their
asserts.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A0 | c1 | the St. Venant-Kirchhoff steady solve converges; the neo-Hookean integrator with `DiscreteGradient` is built; 1000 steps converge, all measures finite (`sa_dg.rs` `a0_a1_a2_a3_neo_hookean_spinning_bar_ten_turns`, lines 305, 307, 317) | `Ok` | ADR 0523 A0 (the set-up of c1) | `Ok`, 1000 of 1000 steps | 1 | code verification |
| A1 | c2 | NH bar `max_n abs(P_n - P_0)/abs(P_0)` (same test, line 322) | `<= 1e-10` | the acceptance of F-607 (linear momentum within 1e-10) | `4.145e-13` | 241 | code verification |
| A2 | c3 | NH bar `max_n abs(J_n - J_0)/abs(J_0)` about the origin (line 323) | `<= 1e-6` | the acceptance of F-607 (angular momentum within 1e-6) | `7.521e-13` | 1.3e6 | code verification |
| A3 | c4 | NH bar `max_n abs(E_n - E_0)/abs(E_0)`, `E = T + W_NH` (line 324) | `<= 1e-6` | the acceptance of F-607 (energy within 1e-6 relative) | `2.112e-13` | 4.7e6 | code verification |
| I1 | c5 | isotropic bar, at every step `n = 0 .. 999` one `DiscreteGradient` step from the `Auto` state: the larger of the relative `Delta u` and `v` differences, maxed over `n`; 1000 steps of both (`i1_isotropic_bar_discrete_gradient_equals_the_f570_step`, lines 367, 372) | `<= 1e-12` | the acceptance of F-607 (the F-570 step within 1e-12); ADR 0523 I1 | `9.392e-13` | 1.06 | code verification |
| I1r | c5 (record) | the two models run 1000 steps each, `max_n abs(u_DG - u_570)_inf/abs(u_570)_inf` (`i1r_isotropic_bar_whole_runs_record`, line 389) | record | ADR 0523 I1r | `2.288e-13` | 1 | code verification |
| I2 | c5 | isotropic cube, the I1 comparison at every step of 500 (`i2_isotropic_cube_discrete_gradient_equals_the_f570_step`, lines 506, 511) | `<= 1e-12` | the acceptance of F-607; ADR 0523 I2 | `9.699e-14` | 10 | code verification |
| K0 | set-up | NH cube with `DiscreteGradient`: 500 steps converge, all finite (`k0_k1_k2_neo_hookean_cube`, line 474) | `Ok` | ADR 0523 K0 | `Ok`, 500 of 500 | 1 | code verification |
| K1 | energy | NH cube `max_n abs(E_n - E_0)/abs(E_0)` (line 479) | `<= 1e-7` | ADR 0523 K1 | `2.832e-9` | 35 | code verification |
| K2 | momenta | NH cube `max abs(P - P_0)/abs(P_0)`; `max abs(J - J_0)/abs(J_0)` (lines 480, 481) | `<= 1e-10`; `<= 1e-8` | ADR 0523 K2 | `2.139e-13`; `3.998e-13` | 467; 2.5e4 | code verification |
| N1h | negative control | NH cube with `Average`: at least 15 steps; `max_n abs(E_n - E_0)/abs(E_0)` (`n1h_average_on_the_neo_hookean_cube`, lines 494, 495) | `>= 15` steps; `>= 1e-4` | ADR 0523 N1h | 500 steps; `4.748e-3` | 33; 47 | code verification |
| P1 | point | NH, 800 random pairs, `abs(S_alg . de - (W_1 - W_0))/(sum abs(S_alg,i de_i) + m(W_0) + m(W_1))` (`dg.rs` `tests::p1_p2_identity_and_svk_reduction`, line 472) | `<= 1e-12` | ADR 0523 P1 | `7.86e-17` | 1.3e4 | code verification |
| P2 | c5 (point) | isotropic, the same pairs, the discrete gradient against `(S_0 + S_1)/2` (same test, line 473) | `<= 1e-12` | ADR 0523 P2 | `4.85e-16` | 2.1e3 | code verification |
| P3 | branch | P3a, P3b: `S_alg` equals `S(E_m)` bit for bit at `dE = 0`, `abs(dE) = 1e-13` and `1e-8`; P3c `max abs(S_alg - S(E_m))_inf/abs(S(E_m))_inf/(abs(dE)^2/abs(E_m))` (`tests::p3_branch_at_small_changes`, lines 533, 534) | exact; `<= 5` | ADR 0523 P3a to P3c | exact; `1.19` | 1; 4.2 | code verification |
| P4 | tangent | NH `D(E)` against central differences of `S` (`tests::p4_p5_p6_tangent_small_strain_and_stress`, line 594) | `<= 1e-6` | ADR 0523 P4 | `1.70e-8` | 59 | code verification |
| P5 | small strain | NH stress against the isotropic `D` of `mu`, `kappa` at strains of `1e-6` (same test, line 595) | `<= 1e-4` | ADR 0523 P5 | `1.20e-5` | 8.3 | code verification |
| P6 | stress | NH `S` against central differences of `W` (same test, line 596) | `<= 1e-6` | ADR 0523 P6 | `1.38e-9` | 725 | code verification |
| R1h | state | NH bar, 60 steps against 30 + bytes + restore + 30: equal state bytes (`r1h_neo_hookean_save_and_restore`, line 405) | exact | ADR 0523 R1h | exact | 1 | code verification |
| T1h | threads | NH cube, 50 steps with 1 and 4 threads: equal state bytes (`t1h_threads`, line 523) | exact | ADR 0523 T1h | exact | 1 | code verification |
| F1h' | refusals | with the energy-momentum step: Mooney-Rivlin with `DiscreteGradient` refused (key `"nl_transient"`, `ADR 0523`); NH with `Auto` refused; NH with `DiscreteGradient` accepted; NH in a BBar Hex8 block refused (key `"nl_transient"`, `ADR 0514`); and F-620's row, NH with the Method step accepted (`sa_hyper_paths.rs` `f1h_refusals_after_f620`, lines 854, 857, 863, 869, 880) | all | ADR 0523 F1h with amendment 1; the Method row ADR 0555 RC | all | 1 | code verification |
| B0 | defaults | the three digests of the energy-momentum step recorded on 615ad811 (`sa_dg_default_bits.rs` `b1_energy_momentum_step_bits_of_the_base`, line 235) | exact | ADR 0523 B1 (D9) | exact | 1 | unchanged default output |
| B1 | defaults | `sa_emc_default_bits`, `sa_nl_transient_default_bits`, `sa_emc`, `sa_nl_transient`, unedited: 0 failed, their ignored records not run | pass | ADR 0523 B1; rule 3 | pass | 1 | unchanged default output |
| B2 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | ADR 0523 B2; rule 3 | pass | 1 | unchanged default output |
| S1 | defaults | `rcfd-fem --lib`, unedited: 0 failed | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| S3 | defaults | `git diff b7185266 --stat -- crates` lists only the committed patch `crates/rcfd-fem/tests/sa_dg.mutation.patch` | as stated | rule 3 (no library change here); the brief | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Deviations from ADR 0523's table, recorded here before any run: F1h is run as its continuation F1h' (point 4 above); S1
and S3 are added. ADR 0523 ran the whole `rcfd-fem` suite afterwards (not a registered run); rule 7 of version 6 forbids a
whole crate's integration tests to an agent, so B1 is the files ADR 0523 named.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), both before the registered run;
`cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py
check` on `docs/roadmap/proposals/0971-F-607.json` and `python scripts/process_report.py --check`. Each is made once; an
output already shown is not made again.

## Negative controls and planned mutations

The control is N1h (ADR 0523's: the F-570 average on the neo-Hookean cube).

The mutations are ADR 0523's ten, written now against main (line numbers of b7185266). "Caught" means at least one of the
rows named misses in the mutant's run (its check is printed MISSED, its assertion fails, or its solve fails so that its
test fails at that row).

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed, rule 16) | the correction dropped: `let corrected = n2.sqrt() > DELTA && nu.abs() > beta;` (`dg.rs` line 262) becomes `let corrected = false;` | K1, P1 |
| MU2 | `S(E_{n+1})` in place of `S(E_m)` in (1): `pm.s` read as `p1.s` at `dg.rs` lines 256, 257 and 261 | P3c, P2, I2 |
| MU3 | `B_NL` at `F_{n+1}` in the force of the discrete-gradient paths: `let b = b_nonlinear(grad, &fm);` (`emc.rs` line 178) takes `&f1` when `mode != AlgorithmicStress::Auto` | A2 or K2, K1 |
| MU4 | the correction direction with engineering shear: `s[i] += c * 0.5 * de[i];` (`dg.rs` line 269) becomes `s[i] += c * de[i];` | K1, P1 |
| MU5 | `DELTA = 1e-1` (`dg.rs` line 28) | K1, P3c |
| MU6 | the strain energy of the hyperelastic material as `S . E/2`: `dg::energy` (`dg.rs` line 369) returns `0.5 S . E` of the step-local stress | A3 or K1 |
| MU7 | the volumetric stress without the factor `J`: `let volc = kappa * k.jm1 * k.j;` (`dg.rs` line 174) becomes `kappa * k.jm1` | P6 |
| MU8 | the tangent without the `II_{C^{-1}}` terms: `- i1 * ii` dropped from line 213 and `+ c_ii * ii` from line 214 of `dg.rs` | P4 |
| MU9 | the Mooney-Rivlin refusal removed: the arm `other => Err(invalid(...))` of `NeoHookean::of` (`dg.rs` lines 152 to 157) returns `NeoHookean` of `mat_hyper::small_strain_moduli(other)` | F1h' |
| MU10 | the rounding test removed: `BETA_FACTOR = 0.0` (`dg.rs` line 31) | I2 or P3b; recorded, not required (ADR 0523) |

MU3 as written: ADR 0523 named it "in the force of the hyperelastic path" and recorded it caught by I1 too, which compares
`DiscreteGradient` with `Auto` on the isotropic bar, so its run applied it beyond the hyperelastic material; it is written
here for every mode but `Auto` (the paths ADR 0523 added), which keeps the F-570 step of `Auto` as it is.

MU1 is committed as `crates/rcfd-fem/tests/sa_dg.mutation.patch` (made with `git diff`), first line `# expect-fail: cargo
test --release -p rcfd-fem --target-dir target/mutation --test sa_dg k0_k1_k2_neo_hookean_cube`. That test exists, is not
ignored, and runs K1, which ADR 0523 measured at `2.39e-3` under MU1 against `1e-7`. No `*.mutation.patch` file of
F-607 exists on main.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run and after
each restore, all built in the copy's `target/mutation`. For each, commands 1 (`sa_dg` only) and 2 above and the unit
tests `nl_transient::dg::tests::` of command 3 are run once with `--no-fail-fast`; the rows printed MISSED and the
assertions that failed are recorded. Every mutated line is reached by a registered test: MU1, MU2, MU4, MU5, MU10 lie in
`discrete_gradient`, called by P1 to P3 and by every `DiscreteGradient` step (A, I, K, R1h, T1h); MU7 and MU8 in
`NeoHookean::point` and `tangent`, called by P4 to P6 and every neo-Hookean step; MU3 in `element_step`, called by every
energy-momentum step; MU6 in `dg::energy`, called by `strain_energy` of the neo-Hookean bar (A3) and cube (K1); MU9 in
`NeoHookean::of`, called by `surrogate` for F1h's Mooney-Rivlin model. MU1 is applied in the copy by `git apply` of the
committed patch, and its first line's command is run there as well. A mutant that does not compile is not a run and is
reported as such. Separately, every committed `*.mutation.patch` file is checked to still apply to the branch head (`git
apply --check`).

## Size

Size (agent): done; 0; 0; 1; 200000

(Expected done: the library at the paths of the checks is that of ADR 0523's corrected run, which met every row, with the
opt-in additions recorded above; I1's margin is small (6 percent) but its number is a rounding of the stored displacement
on code that has not changed. No further registration. No heavy run: the bar has 297 unknowns, the cube 81; the mutation
builds rebuild `rcfd-fem` and three test binaries per mutant in one copy. One question of scope expected (F1h'). Bytes to
read: the brief's 57119 plus ADR 0555's lines, the test files, the library and its diff, about 200000.)

## Decision rule

- **done** for F-607: every row A0 to A3, I1, I2, K0 to K2, P1 to P6, R1h, T1h, F1h', B0 to B2, S1 and S3 holds and N1h
  comes out as registered, in the one registered run, with no amendment of this registration (I1r is a record); the
  defaults are bit-identical (B0 to B2, S1, S3); and each of MU1 to MU9 is caught by a registered check (at least one of
  the rows it must be caught by). MU10 is recorded, not required.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only after
  an amendment, a row not run, or a mutation of MU1 to MU9 not caught.
- **todo**: the test files could not be run, or a default bit changed (B0 to B2).

## What is not covered

- What ADR 0523 lists under "Limits (not covered)": F-425's material on this variant (that is F-611's
  `MaterialDiscreteGradient`), Mooney-Rivlin, other energies, the F-bar Hex8, shells, contributions, the derivative of the
  correction in the tangent, the bar's own steady start, a case-file key.
- ADR 0523's ignored record `sa_dg.rs::f1h_refusals` and the ignored records of the B1 files are not run (rule 2); F-620's
  own row in F1h' is run as part of that test, not as a check of F-607.
- The sources ADR 0523 cites for the discrete gradient and the neo-Hookean energy (its open question 4) are not read here;
  the design's identity is derived in ADR 0523 and checked directly by P1.

## Addendum 1: results (2026-12-01)

Commits: the registration c7f152be (alone); the committed mutation MU1, 32067449 (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. Before the run: `python
scripts/fmt_check.py rcfd-fem` (395 target files in 10 batches, exit 0) and `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings` (exit 0). The registered run, made once, at 32067449 (logs `run1.log`, `run2_f1h.log`,
`run3_lib.log`, `run4_bh.log`, `run4_diff.log` in the scratch folder): `sa_dg` 8 passed, 1 ignored (the F1h record, not
run); `sa_dg_default_bits` 1 passed; `sa_emc` 10 passed, 2 ignored; `sa_emc_default_bits` 1 passed; `sa_nl_transient` 7
passed, 6 ignored; `sa_nl_transient_default_bits` 1 passed; `f1h_refusals_after_f620` passed; `rcfd-fem --lib` 17 passed,
1 ignored; `baseline_hashes` 3 passed, 1 ignored; every command exit 0. Every number equals ADR 0523's Addendum 1 to its
printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A0 | `Ok` | steady solve converged; NH integrator built; 1000 of 1000 steps, no halving, largest final residual `9.704e-8` | yes |
| A1 | `<= 1e-10` | `4.145087e-13` | yes |
| A2 | `<= 1e-6` | `7.521380e-13` | yes |
| A3 | `<= 1e-6` | `2.111758e-13` | yes |
| I1 | `<= 1e-12` | `9.392113e-13`, 1000 of 1000 steps of both | yes |
| I1r (record) | record | `2.288e-13` | record |
| I2 | `<= 1e-12` | `9.699311e-14`, 500 of 500 steps | yes |
| K0 | `Ok` | 500 of 500 steps, no halving, largest final residual `9.852e-11` | yes |
| K1 | `<= 1e-7` | `2.831967e-9` | yes |
| K2 | `<= 1e-10`; `<= 1e-8` | `2.138512e-13`; `3.998265e-13` | yes |
| N1h | `>= 15` steps; `>= 1e-4` | 500 steps; `4.748469e-3` | as expected |
| P1 | `<= 1e-12` | `7.855e-17` (correction branch at 800 of 800 pairs) | yes |
| P2 | `<= 1e-12` | `4.848e-16` | yes |
| P3 | exact; `<= 5` | P3a, P3b bit for bit; P3c `1.190` | yes |
| P4 | `<= 1e-6` | `1.701e-8` | yes |
| P5 | `<= 1e-4` | `1.201e-5` | yes |
| P6 | `<= 1e-6` | `1.377e-9` | yes |
| R1h | exact | equal state bytes | yes |
| T1h | exact | equal state bytes | yes |
| F1h' | all | Mooney-Rivlin refused (`nl_transient`, "takes the neo-Hookean energy only (ADR 0523)"); NH with `Auto` refused (`nl_transient`, ADR 0514); NH with `DiscreteGradient` accepted; NH in a BBar block refused (`nl_transient`, ADR 0514); NH with the Method step accepted (F-620's row) | yes |
| B0 | exact | the three digests of 615ad811 (`sa_dg_default_bits` passed) | yes |
| B1 | pass | `sa_emc_default_bits`, `sa_nl_transient_default_bits`, `sa_emc`, `sa_nl_transient` passed, 0 failed | yes |
| B2 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own) | yes |
| S1 | 0 failed | `rcfd-fem --lib`: 17 passed, 0 failed | yes |
| S3 | as stated | `git diff b7185266 --stat -- crates`: the patch file only (14 lines) | yes |

All 198 committed `*.mutation.patch` files apply to 32067449 (`git apply --check`).

**Mutations** (one `git archive` copy of 32067449 made a git repository, `mutate.py` and `run_mutants.sh`, target
`target/mutation` in the copy; `git diff --stat` shown before each run and after each restore, every mutant compiled;
logs `mut_MU*.log` in the scratch folder; each run once; the copy deleted afterwards):

| Id | Must be caught by | Caught by (the row that missed, with its number) | As registered |
| --- | --- | --- | --- |
| MU1 correction dropped (committed) | K1, P1 | K1 `2.392e-3`; P1 `1.13e-2` (0 of 800 corrected); the patch's own command exit 101 | yes |
| MU2 `S(E_{n+1})` for `S(E_m)` | P3c, P2, I2 | P2 `0.967`; P3a, P3b false; P3c `3.1e6`; I2 `0.355`; A0 and I1 (step 1 does not converge) | yes |
| MU3 `B_NL` at `F_{n+1}` | A2 or K2, K1 | A2 `0.364`, A3 `0.637`, A0 (stops at step 594); K1 `4.16e-2`, K2 J `7.40e-2`; I1 `1.82e-3`, I2 `3.28e-2` | yes |
| MU4 engineering-shear direction | K1, P1 | K1 `3.007e-4`; P1 `1.88e-3` | yes |
| MU5 `DELTA = 1e-1` | K1, P3c | K1 `2.392e-3`; P1 `7.0e-3`; P3c gave 0 (no correction, not a miss) | yes (by K1) |
| MU6 strain energy as `S . E/2` | A3 or K1 | K1 `3.41e-2` (A3 met) | yes |
| MU7 volumetric stress without `J` | P6 | P6 `0.470`; P3b false, P3c `6.8e8`; `sa_dg` passed, as ADR 0523 predicted | yes |
| MU8 tangent without `II_{C^{-1}}` | P4 | P4 `18.4`; A0 (tangent not positive definite at step 1) | yes |
| MU9 Mooney-Rivlin refusal removed | F1h' | F1h' (Mooney-Rivlin accepted) | yes |
| MU10 `BETA_FACTOR = 0` (recorded, not required) | I2 or P3b | P3b false; I1 `1.789e-12`; I2 met | recorded, caught |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. The deviations from ADR
0523's table (F1h' for F1h, S1, S3) were registered before the run. `cargo test -p rcfd-cli --release --test docs_site`
was run once before the registration's commit (exit 0, 2 passed) to check its links; it, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed, and their results are in the report to the lead.

What was not run: the ignored records of the named files, as rule 2 holds them (ADR 0523's `f1h_refusals` among them).

Size (actual): done; 0; 0; 1; 210000

**Decision by the registered rule: done.** Every row A0 to A3, I1, I2, K0 to K2, P1 to P6, R1h, T1h, F1h', B0 to B2, S1
and S3 holds in the one registered run with no amendment, N1h came out as registered, the defaults are bit-identical
(B0 to B2, S1, S3), and each of MU1 to MU9 is caught by a registered check (MU10 caught as well).

### Open questions for the maintainer

1. **F1h is run as its continuation F1h'**, with ADR 0523's Method-step row in F-620's form (accepted). Options: (a)
   count F1h' as F1h (the four rows of ADR 0523 that main still holds are its rows word for word, and F-620 retired the
   fifth by its own registration); (b) hold F-607 partial until a test of F1h's exact form exists, which main cannot pass
   by F-620's design. Recommendation (a), taken on the maintainer's standing instruction of 2026-11-11 (take the
   recommendation) in the registration; a question of scope that changes no result.
2. **ADR 0523's sources** (the two Gonzalez papers, Simo and Taylor 1991, Holzapfel 2000; its open question 4) are still
   unread. Options: (a) leave it with ADR 0523's open question (nothing measured depends on them: the identity is derived
   and checked by P1); (b) a short follow-up that reads them and adds a "Sources read" addendum. Recommendation (b), as
   its own small item; it does not bear on this verdict.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0971, 2026-12-01, done: ADR 0523's checks run again on main as registered, with no amendment and no change of library or test, F1h as its continuation after F-620; NeoHookean bar over ten turns: linear momentum 4.1e-13 (1e-10), angular momentum 7.5e-13 (1e-6), energy 2.1e-13 (1e-6); the discrete gradient of the isotropic model equals the F-570 step within 9.4e-13 on the bar and 9.7e-14 on the cube (1e-12); NH cube energy 2.8e-9 (1e-7) against 4.7e-3 with the average; point checks P1 to P6 met; F-570 bits (B0), sa_emc, sa_nl_transient and baseline_hashes unchanged; MU1 to MU10 caught, MU1 committed as a patch.

## Answers of the maintainer (2026-12-01), written by the lead

Question 1: option (a), F1h' counts as F1h, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Question 2: option (b), the follow-up F-1141 reads the cited sources, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Merged at a881fc9d; F-607 recorded done.
