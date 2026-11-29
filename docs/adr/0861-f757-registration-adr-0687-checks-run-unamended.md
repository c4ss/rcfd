# ADR 0861: F-757 registration: ADR 0687's checks of the Rhie-Chow ddt correction on coupled faces in the fractional step and with BDF2, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-757 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0687's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f757-coupled-ddt-unamended.md` ([the brief](briefs/f757-coupled-ddt-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch `f757-coupled-ddt-unamended`,
at the brief's commit 44dfba15 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f757-coupled-ddt-unamended-scratch`. This is a further registration of roadmap item F-757; its
parent is [ADR 0687](0687-f757-registration-rhie-chow-ddt-correction-on-coupled-faces-in-the-fractional-step-and-with-bdf2.md),
whose checks it runs again, as [ADR 0855](0855-f683-registration-adr-0611-checks-run-unamended.md) did for F-683.

## The item and the lead's decision

The acceptance of F-757 (read from `docs/roadmap.json` by a script), unchanged:

> the fractional step's ddt correction gives the coupled pairs the term behind the same opt-in, defaults bit-identical; on ADR 0672's channel against its twin with ddt_correction on, the fractional-step run and a BDF2 PISO run are each within a registered limit of the twin on every step where the run without the opt-in is not. Every limit not stated here is registered in the ADR before the run.

Its gap: "No acceptance clause is stated as unmet. The BDF2 PISO check was met only after amendment 1 (the first set-up
kept as a known miss), so the item waits for the maintainer to call it done. Whether the three coupled-face opt-ins become
defaults is open."

The lead's decision of 2026-11-29 (in the brief): F-757 is partial by the registered rule, because ADR 0687's BDF2 PISO
check (P1b, P2b) missed in its first set-up and was met only after amendment 1, with the opt-in
`PimpleSettings::periodic_partner_extrapolated` that is on main now. ADR 0687's checks are run again on main as written,
with the amended set-up named before the run and no new amendment, on the maintainer's standing instruction of 2026-11-26
(go with the recommended option always). Whether the three coupled-face opt-ins (`coupled_ddt_correction`,
`fractional_periodic_implicit`, `periodic_partner_extrapolated`) become defaults is the maintainer's and not this work's.

## What was read

AGENTS.md; the rules (version 5, in full); the brief (in full); ADR 0687 in full (the acceptance and its clauses c1, c2,
c3f, c3b, the reading of c3, reads 1 to 7, the design, the estimates, the checks, the mutations, the decision rule,
amendment 1, Addendum 1 with its remaining questions and roadmap entries); ADR 0855 in full (the form of this
registration); the test file on main `crates/rcfd-fv/tests/coupled_ddt_fractional_bdf2_f757.rs` in full (664 lines; its
head names ADR 0687 and F-757, rule 12); `crates/rcfd-fv/src/pimple/fractional.rs` at the mutation sites
(`coupled_harmonic`, lines 58 to 72; the implicit links of the predictor, lines 231 to 238; the coupled faces of the
intermediate flux, lines 288 to 346); `crates/rcfd-fv/src/pimple.rs` at the mutation sites (the fields, lines 273 to 284
and their defaults 1208 to 1210; `bc_extrapolated`, lines 2171 to 2184, 2208 to 2219, 2313 to 2318; `coupled_ddt_term` and
`coupled_ddt_defect`, lines 3729 to 3790; `ddt_history_weights`, 3794 to 3800); the test
`fractional_channel_with_body_force_against_the_twin` of `crates/rcfd-fv/tests/fractional_body_force_f771.rs` (lines 186
to 366, F-771, [ADR 0691](0691-f771-registration-body-force-in-the-fractional-step.md)) and the roadmap entry of F-771 (by
a script), for question Q2; [the tolerance table](../process/tolerances.md); `verify_patch` of `scripts/push_main.py`;
the head of `scripts/fmt_check.py`; the list of committed `*.mutation.patch` files under `crates/rcfd-fv/tests/` (three,
none for this test file). [ADR 0672](0672-f752-registration-pressure-part-of-the-non-orthogonal-correction-on-coupled-faces.md)
and [ADR 0675](0675-f754-registration-rhie-chow-ddt-correction-on-coupled-faces.md) were not read again: ADR 0687 restates
what this run needs of them (the channel `P`, its twin `T`, the map `m`, the lockstep and its settings).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0687's measured
number; for a control, the measured number over the limit).

## Design

No design of its own. The design is ADR 0687's (the coupled faces' `Gamma_f R_f + (Gamma_f / dt) D_f` with the
pair-harmonic `Gamma` and ADR 0675's coupled defect in the fractional step, behind `coupled_ddt_correction` with
`fractional_step_consistent`; the implicit periodic partner `fractional_periodic_implicit`; and from its amendment 1 the
extrapolated partner `periodic_partner_extrapolated` of the BDF2 PISO predictor); the code is the library on main and the
test file on main, neither changed. No new test is written: every clause of the acceptance has a test on main (the table
below gives the assertion of each).

### The set-ups (named before the run)

- **The fractional runs**: ADR 0687's set-up as the test file builds it: `frac_solver` (line 236), ADR 0672's meshes `P`
  (`mesh(0.0)`) and `T` (`mesh(0.5 L)`) and the map `m` from `pair()` (line 263), walls `ymin`, `ymax`, the initial
  velocity `u_init` (line 218) with no body force (ADR 0687 read 2 and Q2 (a)), `base_settings` (line 179) with
  `ddt_correction = true`, central convection, `TIGHT` solvers, `non_orth_correctors = 0`, `FractionalSettings::default()`,
  `fractional_step_consistent`, `fractional_periodic_implicit` and `coupled_ddt_correction` as each run states, 200 steps of
  `dt = 0.01`.
- **The BDF2 PISO runs**: the corrected set-up of ADR 0687 amendment 1: `piso_solver_x(g, opt, true, true, ref)` (line
  199), that is ADR 0675's lockstep (ADR 0672's flow with the body force `(0.8, -2.0)`, 6 non-orthogonal passes,
  `coupled_non_orth`, `coupled_body_pair_mean`, `ddt_correction = true`) with `TimeScheme::Bdf2` and
  **`periodic_partner_extrapolated = true` in all four runs** (`P_on`, `P_off`, `T_on`, `T_off`). The first set-up,
  `piso_solver` (line 194, the opt-in off), is not used by this run.

### The tests of the run

The five tests of the file that are not ignored:

- T1 `fractional_step_channel_against_the_twin` (line 409): P1f, NC1f, P2f, D1Lf, C1f, G0, NCL, D5; assertion at line 464.
- T2 `fractional_periodic_implicit_without_pairs_is_a_no_op` (line 469): D6; assertion at line 500.
- T3 `fractional_step_bdf2_channel_against_the_twin` (line 537): S1fb, SNC1fb; assertion at line 578.
- T4 `bdf2_piso_extrapolated_partner_against_the_twin` (line 586): P1b', NC1b', P2b', D1Lb', C1b', G0; assertion at line
  609.
- T5 `periodic_partner_extrapolated_is_a_no_op_without_extrapolation_or_pairs` (line 615): D7, D8; assertion at line 663.

The ignored test `bdf2_piso_channel_against_the_twin_known_miss` (lines 507 to 533) is ADR 0687's record of its first
BDF2 PISO set-up (rule 2); it is not run, not edited and not part of this registration's checks. Each check prints its
number and `met` or `MISSED` before the test's one assertion (`check`, line 61), so a miss of one row does not hide the
others of its test. The rows of T1 and T4 that `common_checks` (line 355) carries are decided at its lines 360 (P1), 367
(NC1), 374 (P2), 381 (D1L), 388 (C1) and 397 (G0).

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fv --release --test coupled_ddt_fractional_bdf2_f757 -- --test-threads=1 --nocapture`

Every limit is ADR 0687's (its table of checks and amendment 1), unchanged; the acceptance of F-757 hands its limits to
the registration ("within a registered limit"), and ADR 0687 fixed them before its run. Estimates are ADR 0687's measured
numbers of Addendum 1; margins are limit over estimate (for a control, estimate over limit).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1f | c3f | fractional, Euler: every step `G_on(n) = max_c abs(u_Pon - u_Ton(m(c))) / U_ref` (T1, line 360) | `<= 1e-8` each step | ADR 0687 P1f under the acceptance of F-757; tolerance table, "Same discrete problem by two routes" (`<= 1e-8`) | `1.18e-14` | 8.5e5 | code verification |
| NC1f | c3f (non-vacuous) | `G_off(n)`, `P` without `coupled_ddt_correction` against `T_on` (T1, line 367) | `> 1e-8` on at least one step | ADR 0687 NC1f (the reading of c3) | `3.19e-4` | 3.2e4 | code verification |
| P2f | supporting | every step `max_c abs(p_Pon - p_Ton) / (0.5 U_ref^2)` (T1, line 374) | `<= 1e-8` each step | ADR 0687 P2f; tolerance table, "Same discrete problem by two routes" | `1.38e-13` | 7.2e4 | code verification |
| D1Lf | supporting | every step per-cell divergence difference over `U_ref h dz` (T1, line 381) | `<= 1e-9` each step | ADR 0687 D1Lf (ADR 0672) | `5.5e-15` | 1.8e5 | code verification |
| C1f | c1 | every step `max abs(phi_f + phi_g) / (U_ref h dz)` over `P_on`'s pairs (T1, line 388) | `<= 1e-12` each step | ADR 0687 C1f; tolerance table, "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates) | `4.4e-16` | 2.3e3 | code verification |
| G0 | set-up | ADR 0672's cell map: largest distance, one-to-one (T1 and T4, line 397) | `<= 1e-12`, one-to-one | ADR 0687 G0 | `8.9e-16`, yes | 1.1e3 | code verification |
| NCL | supporting | `P_on` without `fractional_periodic_implicit` against `T_on` (T1, line 453) | `> 1e-6` on at least one step | ADR 0687 NCL (read 3) | `1.89e-2` | 1.9e4 | code verification |
| D5 | c2 | `coupled_ddt_correction` without `fractional_step_consistent` against neither, 200 steps (T1, line 461) | bit for bit every step | ADR 0687 D5; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| D6 | c2 | `fractional_periodic_implicit` on against off on a mesh without pairs, 20 steps (T2, line 497) | bit for bit every step | ADR 0687 D6; as D5 | equal | 1 | unchanged default output |
| P1b' | c3b | PISO BDF2, the amended set-up: every step `G_on(n)` (T4, line 360) | `<= 1e-8` each step | ADR 0687 amendment 1 P1b' (P1b's limit); tolerance table, "Same discrete problem by two routes" | `3.41e-15` | 2.9e6 | code verification |
| NC1b' | c3b (non-vacuous) | `G_off(n)` (T4, line 367) | `> 1e-8` on at least one step | ADR 0687 amendment 1 NC1b' | `1.84e-5` | 1.8e3 | code verification |
| P2b' | supporting | every step `max_c abs(p_Pon - p_Ton) / (abs(g_y) H)` (T4, line 374) | `<= 1e-8` each step | ADR 0687 amendment 1 (P2b's limit) | `8.4e-14` | 1.2e5 | code verification |
| D1Lb' | supporting | per-cell divergence, as D1Lf (T4, line 381) | `<= 1e-9` each step | ADR 0687 amendment 1 (D1Lb's limit) | `6.4e-15` | 1.6e5 | code verification |
| C1b' | c1 | pair sums on `P_on` (T4, line 388) | `<= 1e-12` each step | ADR 0687 amendment 1 (C1b's limit) | `4.4e-16` | 2.3e3 | code verification |
| D7 | c2 | `periodic_partner_extrapolated` on against off under implicit Euler, ADR 0675's lockstep, 20 steps (T5, line 654) | bit for bit every step | ADR 0687 amendment 1 D7; as D5 | equal | 1 | unchanged default output |
| D8 | c2 | the same under BDF2 PISO on the mesh without pairs, 20 steps (T5, line 660) | bit for bit every step | ADR 0687 amendment 1 D8; as D5 | equal | 1 | unchanged default output |
| S1fb | supporting | fractional BDF2: every step `G_on(n)` (T3, line 563) | `<= 1e-8` each step | ADR 0687 S1fb | `1.09e-14` | 9.2e5 | code verification |
| SNC1fb | supporting | fractional BDF2 `G_off(n)` (T3, line 570) | `> 1e-8` on at least one step | ADR 0687 SNC1fb | `5.31e-4` | 5.3e4 | code verification |
| B1 | c2 | `cargo test -p rcfd-api --release --test baseline_hashes`; `cargo test -p rcfd-fv --release --lib`; and, each once, `cargo test -p rcfd-fv --release --test <file>` for ADR 0687's named files `coupled_ddt_correction_f754`, `skewed_periodic_channel_f752`, `rotational_sector_pressure_part_f753`, `periodic`, `consistent_periodic_f367`, `fractional_step`, `fractional_step_consistent_f454`, `w33b_default_bits`, `w33b_transient_order`, `step_consistent_paths_f443`, `piso_thin_gap_f299`, `sliding_annulus_inlet_f744` | pass | rule 3; ADR 0687 B1 and its deviation 2; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | c2 | `git diff 44dfba15 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fv/tests/coupled_ddt_fractional_bdf2_f757.mutation.patch` | as stated | rule 3 (no library change) | as stated | 1 | unchanged default output |
| Q2b | for Q2 only, not in the decision rule | `cargo test -p rcfd-fv --release --test fractional_body_force_f771 fractional_channel_with_body_force_against_the_twin`: the fractional run with `coupled_ddt_correction` on ADR 0672's channel **with its body force** against the twin, P1 (`G_on`) and NC1 (`G_off`) of that test (lines 319 and 326) | P1 `<= 1e-8` each step; NC1 `> 1e-8` on one step | ADR 0691 (F-771's registration), unchanged | `1.8e-14`; `4.4e-4` (F-771's roadmap note) | 5.6e5; 4.4e4 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

Q2b is a test of F-771, not of F-757; it is run once beside the registered run to give the maintainer a measured answer to
the reading of "ADR 0672's channel" (question Q2 below), and it does not enter the decision rule.

Printed by the tests, no limit: `G_on`, `G_off` at steps 1 and 2 and their largest; `T_on` against `T_off`; the old-level
defect on `T_on`'s faces at the images of `P`'s cut; C1 of `P_off`; for T3 its pressure, divergence and pair sums; elapsed
times.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fv` (the batched `cargo fmt -p rcfd-fv --check` of the push
script; `cargo fmt -p rcfd-fv --check` itself is tried first and, if it stops with os error 206, `rustfmt --check` on the
files stands in as the lead allows) and `cargo clippy -p rcfd-fv --release --all-targets -- -D warnings` (the crate whose
`tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is
under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls: NC1f, NC1b' and SNC1fb (without `coupled_ddt_correction` the periodic run differs from the twin, so P1f, P1b'
and S1fb test a real term) and NCL (without `fractional_periodic_implicit` the fractional run differs from the twin by
the lagged partner, so the second opt-in is needed).

The mutations are ADR 0687's seven required ones and its diagnostic MF4, at the same sites, written now against the source
on main as exact text replacements (each replaced text occurs once; the script refuses otherwise):

| Id | Mutation (file, line on main: text -> text) | Must be caught by |
|---|---|---|
| MF1 | `fractional.rs` 334: `Some((gc, d)) => phi_star[f] += gc[f] * r + gc[f] / dt * d[i],` -> `Some(_) => phi_star[f] += dte * r,` (the fractional coupled term not read) | T1 (P1f) |
| MF2 | the same line -> `Some((gc, d)) => phi_star[f] += dte * r + gc[f] / dt * d[i],` (`dte` kept in front of `R_f`) | T1 (P1f) |
| MF3 | the same line -> `Some((gc, d)) => phi_star[f] += gc[f] * r - gc[f] / dt * d[i],` (the coupled defect's sign) | T1 (P1f) |
| MB1 | `pimple.rs` 3783: `let mut d = c1 * (phi_hist.old[f]` -> `let mut d = (if c2 != 0.0 { c2 } else { c1 }) * (phi_hist.old[f]`, and 3785: `d -= c2 * (phi_older[f]` -> `d -= c1 * (phi_older[f]` (the BDF2 weights swapped where `c2 != 0`) | T4 (P1b') and T3 (S1fb); P1f of T1 must stay met (recorded) |
| MB2 | `pimple.rs` 3767: `(true, Some(o)) => o[c],` -> `(true, Some(_)) => hist_u[k].old[c],`, and 3776: `let phi_older = phi_hist.older.as_ref().unwrap_or(&phi_hist.old);` -> `let phi_older = &phi_hist.old;` (the older level replaced by the old one) | T4 (P1b') |
| ML1 | `fractional.rs` 233 to 234: `let lk = s` and `.fractional_periodic_implicit` -> `let lk = (s.fractional_periodic_implicit && false)` (`fractional_periodic_implicit` not read) | T1 (P1f) |
| MX1 (committed, rule 16) | `pimple.rs` 2173: `Some(r) if s.periodic_partner_extrapolated && g.coupled_face` -> `Some(r) if false && g.coupled_face` (`periodic_partner_extrapolated` not read) | T4 (P1b') |
| MF4 (diagnostic, not in the rule) | `fractional.rs` 68: `out[f] = 1.0 / (w / gamma[f] + (1.0 - w) / gamma[g]);` -> `out[f] = w * gamma[f] + (1.0 - w) * gamma[g];` (the arithmetic pair mean) | none required (ADR 0687 found it caught by P1f) |

MX1 is committed as `crates/rcfd-fv/tests/coupled_ddt_fractional_bdf2_f757.mutation.patch` (made with `git diff` on a
scratch copy), first line `# expect-fail: cargo test --release -p rcfd-fv --target-dir target/mutation --test
coupled_ddt_fractional_bdf2_f757 bdf2_piso_extrapolated_partner_against_the_twin`. It guards the opt-in of amendment 1,
whose check was the reason F-757 stayed partial; no patch is committed yet for this test file.

The mutations are run after the registered run, on one `git archive` copy of the branch head (after the patch commit) in
the scratch folder, each applied alone by a script and taken off again before the next, with one target directory for the
copy (`mut/target`), and the test file run once per mutation with
`cargo test -p rcfd-fv --release --test coupled_ddt_fractional_bdf2_f757 -- --test-threads=1 --nocapture`. Under MX1 the
committed patch itself is applied to the copy by `git apply` and its first line's command run in the copy (its target the
copy's `target/mutation`), then the whole file run as for the others. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`), as the lead asked.

## Size

Size (agent): done; 0; 0; 1; 125000

(Expected done: the library and the test file are those of ADR 0687's runs, which met every row of the amended set-up; no
amendment is expected. No further registration. No heavy run: the test file ran in about 16 s; `piso_thin_gap_f299` takes
about 75 s; the mutation builds are incremental release builds of `rcfd-fv` in one target. One question for the maintainer
expected: Q2, a question of scope, left open. Bytes to read: the brief's 51648 plus ADR 0855 (22282), the test file (about
25000), the sites of `pimple.rs` and `fractional.rs` and the F-771 test, about 25000.)

## Decision rule

- **done** for F-757: every clause (c1: C1f, C1b'; c2: D5, D6, D7, D8, B1, B2; c3f: P1f with NC1f; c3b: P1b' with NC1b')
  and every supporting row (P2f, D1Lf, G0, NCL, P2b', D1Lb', S1fb, SNC1fb) holds in its registered run, with no amendment
  of this registration; the defaults are bit-identical (D5 to D8, B1, B2); and each of MF1, MF2, MF3, MB1, MB2, ML1 and MX1
  is caught by at least one of the tests it must be caught by. c3f is read with ADR 0687's Q2 (a) (ADR 0672's meshes, walls,
  viscosity and step, driven by an initial velocity), as ADR 0687 registered it and the lead's brief runs it; Q2 stays open
  below and Q2b is reported beside it without entering this rule.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 a missed check of the
  file would be held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays
  partial), a row met only after an amendment, a row not run, or a required mutation not caught.
- **todo**: T1 or T4 could not be run, or c2 fails (D5 to D8, B1 or B2).

## What is not covered

- What ADR 0687 lists as not covered: the fractional step's flow is not ADR 0672's body-force flow (Q2; F-771 adds the body
  force, ADR 0691); no non-orthogonal correction in the fractional runs; translational pairs only; the incremental form
  only; not on a moving mesh or with `rhie_chow_step_consistent`; one channel, 2-D; the least-squares momentum gradient's
  coupled face values stay lagged under BDF2.
- The defaults: a default BDF2 periodic PISO run still differs from its twin (ADR 0687: up to `4.2e-4 U_ref`); whether
  the three opt-ins become defaults changes default results and is the maintainer's (ADR 0687 remaining questions 2 and 3,
  ADR 0675 Q3).
- The ignored record `bdf2_piso_channel_against_the_twin_known_miss`, not run (rule 2).

## Open questions for the maintainer

- **Q2. The reading of "ADR 0672's channel" for the fractional-step run** (ADR 0687 Q2, a question of scope, so not taken
  under rule 6). Options: (a) ADR 0672's meshes, walls, viscosity and step, driven by an initial velocity (ADR 0687's
  registered set-up, run here as P1f); (b) ADR 0672's flow with its body force, which the fractional step reads only with
  F-771's `fractional_body_force` (ADR 0691; its twin check is run here as Q2b, beside the rule); (c) both required.
  Recommendation (a) for F-757, with Q2b recorded beside it: the coupled-face term that F-757 adds is the same in either
  flow, and the body-force flow's twin check belongs to F-771.
</content>
</invoke>

## Addendum 1: results (2026-11-29)

Commits: the registration 0a34cf83 (alone, first); the committed mutation MX1, a6bc0bea (the patch file only); this
addendum with the proposal file. No library or test file changed, and nothing was amended. The registered run, made once,
at a6bc0bea: `cargo test -p rcfd-fv --release --test coupled_ddt_fractional_bdf2_f757 -- --test-threads=1 --nocapture`
(log `f757-coupled-ddt-unamended-scratch/run1.log`): 5 passed, 0 failed, 1 ignored (ADR 0687's known-miss record, not
run), 11.0 s. Every number below is the one that run printed; each equals ADR 0687's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| P1f (c3f) | `<= 1e-8` each step | `1.1821e-14` (step 52; step 1 `2.67e-15`) | yes |
| NC1f | `> 1e-8` on one step | largest `3.1928e-4` (step 6); from step 2 at least `2.05e-6` | yes |
| P2f | `<= 1e-8` each step | `1.3847e-13` | yes |
| D1Lf | `<= 1e-9` each step | `5.4956e-15` | yes |
| C1f (c1) | `<= 1e-12` each step | `4.441e-16` (16 pairs) | yes |
| G0 | `<= 1e-12`, one-to-one | `8.88e-16`, yes (T1 and T4) | yes |
| NCL | `> 1e-6` on one step | `1.8850e-2` (step 16) | yes |
| D5 (c2) | bit for bit | equal every step | yes |
| D6 (c2) | bit for bit, 20 steps | equal | yes |
| P1b' (c3b) | `<= 1e-8` each step | `3.4116e-15` (step 24; step 1 `2.06e-15`) | yes |
| NC1b' | `> 1e-8` on one step | largest `1.8432e-5` (step 6); from step 2 at least `8.07e-6` | yes |
| P2b' | `<= 1e-8` each step | `8.4432e-14` | yes |
| D1Lb' | `<= 1e-9` each step | `6.3768e-15` | yes |
| C1b' (c1) | `<= 1e-12` each step | `4.441e-16` | yes |
| D7 (c2) | bit for bit, 20 steps | equal | yes |
| D8 (c2) | bit for bit, 20 steps | equal | yes |
| S1fb | `<= 1e-8` each step | `1.0908e-14` | yes |
| SNC1fb | `> 1e-8` on one step | `5.3067e-4` (step 3) | yes |
| B1 (c2) | pass | `baseline_hashes` 3 passed, 1 ignored (its own); `rcfd-fv --lib` 115 passed, 6 ignored; `coupled_ddt_correction_f754` 2; `skewed_periodic_channel_f752` 3; `rotational_sector_pressure_part_f753` 3; `periodic` 3; `consistent_periodic_f367` 13 (2 ignored); `fractional_step` 13 (3 ignored); `fractional_step_consistent_f454` 3; `w33b_default_bits` 1; `w33b_transient_order` 6 (9 ignored); `step_consistent_paths_f443` 5 (2 ignored); `piso_thin_gap_f299` 18 (2 ignored, 62 s); `sliding_annulus_inlet_f744` 2 (1 ignored); every ignored test its file's own | yes |
| B2 (c2) | the patch file only | `git diff 44dfba15 --stat -- crates`: the patch file, 14 lines | yes |
| Q2b (beside the rule) | P1 `<= 1e-8` each step; NC1 `> 1e-8` on one step | P1 `1.8430e-14` (step 32); NC1 `1.4986e-3` (step 1), from step 2 at least `4.43e-4` | yes |

Printed, no limit: fractional `T_on` against `T_off` `5.90e-6 U_ref`, BDF2 PISO `1.46e-8`, fractional BDF2 `1.42e-5`; the
old-level defect on `T_on`'s faces at the images of the cut `3.26e-3` (fractional), `4.29e-5` (PISO BDF2), `3.78e-3`
(fractional BDF2) `U_ref h dz`; C1 of `P_off` `4.4e-16`, `3.3e-16`, `4.4e-16`; fractional BDF2 pressure `3.24e-13`,
divergence `5.50e-15`, pair sums `4.4e-16`.

`cargo fmt -p rcfd-fv --check`: exit 0, no output (no os error 206 for this crate). `cargo clippy -p rcfd-fv --release
--all-targets -- -D warnings`: clean (exit 0). All 80 committed `crates/*/tests/*.mutation.patch` files, the new one
included, apply to a6bc0bea (`git apply --check`).

**Mutations** (one `git archive` copy of a6bc0bea, `mut/`, target `mut/target`; scripts `mutate.py`,
`run_mutations.sh`, `run_mutations2.sh`; logs `mut_*.log`, `mut_summary.log` in the scratch folder; the copy's `src`
compared equal to the head's before and after; one `Compiling rcfd-fv` per mutation log; the test file run once per
mutation):

| Id | Must be caught by | Result |
| --- | --- | --- |
| MF1 term not read | T1 (P1f) | caught: P1f `3.19e-4`, P2f `3.7e-3`; S1fb `5.3e-4`; P1b' met |
| MF2 `dte` kept | T1 (P1f) | caught: P1f `1.13e-3`, P2f `1.3e-2`; S1fb `8.9e-4` |
| MF3 defect's sign | T1 (P1f) | caught: P1f `1.21e-3`, P2f `2.0e-2`; S1fb `1.9e-3` |
| MB1 BDF2 weights swapped | T4 (P1b'), T3 (S1fb); P1f met | caught: P1b' `2.86e-5`, P2b' `1.5e-4`; S1fb `2.27e-3`; P1f met (`1.18e-14`) |
| MB2 older level dropped | T4 (P1b') | caught: P1b' `2.65e-6`, P2b' `2.5e-5`; S1fb `2.1e-4`; P1f met |
| ML1 implicit partner not read | T1 (P1f) | caught: P1f `1.73e-2`, P2f `0.11`; S1fb `7.3e-3` |
| MX1 extrapolated partner not read (committed) | T4 (P1b') | caught: by the committed patch's own command in the copy (`--target-dir target/mutation`, exit 101) and by the whole file: P1b' `4.2194e-4` (step 85), P2b' `8.2756e-4`, equal to the known-miss record |
| MF4 (diagnostic) arithmetic pair mean | none | caught too: P1f `2.24e-6`, S1fb `2.06e-6` |

Seven of seven required mutations caught; D5 to D8 held under every mutation.

**Deviations.** (1) The first mutation script (`run_mutations.sh`) stopped at the application of each of MF1, MF2, MF3,
MB1, MB2, ML1 and MF4: `mutate.py` called `Path.write_text(..., newline="")`, which Python 3.9 refuses, and the call failed
before any file was written, so no test was built or run for them; its MX1 part ran (the committed patch). After the write
call was corrected, `run_mutations2.sh` checked that the copy's `src` equalled the head's and ran the seven, each once. No
mutation run was made twice. (2) Q2b is a test of F-771, run beside the rule as registered. No other deviation: no
amendment, no limit changed, no test edited, ignored or run again.

What was not run: the ignored record `bdf2_piso_channel_against_the_twin_known_miss` (rule 2, as registered); the ignored
tests of the B1 files (their own records).

Size (actual): done; 0; 0; 1; 130000

**Decision by the registered rule: done.** Every clause holds in its one registered run with no amendment of this
registration: c1 (C1f `4.4e-16`, C1b' `4.4e-16`, limit `1e-12`), c2 (D5 to D8 bit for bit, B1, B2), c3f (P1f `1.18e-14`
against the limit `1e-8`, with the control at `3.19e-4`), c3b (P1b' `3.41e-15` against `1e-8`, the control at `1.84e-5`);
every supporting row is met, the defaults are bit-identical, and each of MF1, MF2, MF3, MB1, MB2, ML1 and MX1 is caught by
a test it had to be caught by. c3f is read with ADR 0687's Q2 (a), as registered; Q2b shows that on ADR 0672's body-force
flow too (with F-771's opt-in) the fractional run with the opt-in stays within `1.84e-14` of the twin, against `4.4e-4` to
`1.5e-3` without it.

### Open questions for the maintainer

- **Q2**, as stated above this addendum: (a) the initial-velocity flow on ADR 0672's meshes (P1f), (b) the body-force flow
  (Q2b, met with F-771's opt-in), (c) both. Recommendation (a), with Q2b recorded: either reading is met by a run of this
  registration, so the answer does not change the result here.
- Whether `coupled_ddt_correction`, `fractional_periodic_implicit` and `periodic_partner_extrapolated` become defaults
  stays the maintainer's (ADR 0687 remaining questions 2 and 3). It is not this work's and is not taken here, because it
  changes default results.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0861, 2026-11-29, done: ADR 0687's checks run again on main as registered, with no amendment and no change of library or test (the BDF2 PISO set-up of ADR 0687 amendment 1, periodic_partner_extrapolated on in all four runs, named before the run); the fractional run with coupled_ddt_correction stays within 1.18e-14 U_ref of its unrolled twin on every one of 200 steps (limit 1e-8) against up to 3.2e-4 without it, the BDF2 PISO run within 3.41e-15 against up to 1.8e-5, pair fluxes opposite to 4.4e-16, the opt-ins bit-identical where not read, baseline_hashes and ADR 0687's suites pass, seven of seven mutations caught (MX1 committed as a patch); on the body-force flow with F-771's opt-in the fractional run is within 1.84e-14 too.

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q2: option (a), the initial-velocity flow on ADR 0672's meshes; both readings are met, so the result does not depend on it.
2. Whether the three coupled-face opt-ins become defaults: not taken; it changes default results and stays the maintainer's.

Merged at cc6b518b and pushed at e61c5729.
