# ADR 0925: F-542 registration: ADR 0459's checks of the orthotropic and tabulated materials on the rotating, buckling and transient paths, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-542 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, the estimates below are the measured numbers of ADR 0459's and ADR 0463's addenda, taken from the repository and
not measured again, and the only arithmetic is the limit rule of ADR 0463 applied again to its recorded probe (below).
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f542-ortho-tabulated-unamended.md` ([the brief](briefs/f542-ortho-tabulated-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f542-ortho-tabulated-unamended`,
at the brief's commit d34a29c9 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f542-ortho-tabulated-unamended-scratch`. This is a further registration of roadmap item F-542;
its parent is [ADR 0459](0459-f542-registration-orthotropic-and-tabulated-materials-on-rotating-buckling-transient.md),
whose checks it runs again, with the transient isotropic check on the probed limit of
[ADR 0463](0463-f545-registration-transient-isotropic-equivalence-probed-limit.md) (F-545).

## The item and the lead's decision

The acceptance of F-542 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The rotating modes (stress stiffening, spin softening), the buckling factors and the transient integrator take the orthotropic and tabulated materials of ADR 0452 through the per-point stiffness; the rotating modes of an orthotropic disc or blade with cylindrical axes match a closed form or a registered reference within registered limits; isotropic constants in an orthotropic material give the results of the isotropic material within 1e-12 on stocky models; a cyclic constraint with cylindrical axes about its own axis is opened or refused by name; the paths still not opened refuse the variants by name; default paths bit-identical.

Its gap: "No acceptance clause is reported unmet. The transient isotropic miss was a limit below the set-up's rounding and
met within one-ulp-probed limits by F-545 (9.25e-12 against 5e-11). Buckling and the transient integrator with a cyclic
constraint stay refused by name. The maintainer decides done."

The lead's decision of 2026-11-29 (in the brief): ADR 0459's checks are run again on main, with the transient isotropic
check registered from the start on ADR 0463's probed limit, derived as ADR 0463 derived it, and ADR 0459's other rows as it
registered them; the refusals of buckling and the cyclic transient stay as they are; no amendment, as ADRs 0855, 0856 and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). ADR 0459's clauses are kept: **a0** every limit
registered before the run; **a1** the rotating modes, the buckling factors and the transient integrator take both variants
through the per-point stiffness; **a2** the rotating modes of an orthotropic blade with cylindrical axes against a registered
reference; **a3** isotropic constants in an orthotropic material give the isotropic results within `1e-12` on stocky models
(on the transient Hex20 block: within ADR 0463's probed limit, below); **a4** a cyclic constraint with cylindrical axes about
its own axis opened or refused by name; **a5** the paths not opened refuse both variants by name; **a6** default paths
bit-identical; and the lead's additions of ADR 0459, **b1** (the reference with registered estimates of the discretisation
error) and **b2** (a table's temperature on the rotating pre-stress). Scope ADR 0459 names as not covered is not this
work's.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0459 in full (clauses, findings, arithmetic 1 to 4,
D1 to D9, the checks, the controls NB1 to NB5 and NR1, the mutations Mu1 to Mu7, the decision rule, the limits, amendment
1, Addendum 1, its remaining questions and roadmap entries); ADR 0463 in full (the probe table, the limit rule, the checks,
the mutations, Addendum 1); [ADR 0879](0879-f537-registration-adr-0457-checks-run-unamended.md) for the form; the test file
on main `crates/rcfd-fem/tests/sa_ortho_rotating.rs` (lines 1 to 400, 476 to 1442; lines 400 to 475 are the ignored record
`rb1_to_rb4_nb1_to_nb4_rotating_blade`, of which the head and the ignore text were read); `sa_transient_iso_equiv.rs` in
full (162 lines); `sa_ortho_rotating_default_bits.rs` (lines 1 to 30, 140 to 160, 236 to 257); the sources at the mutation
sites on main: `crates/rcfd-fem/src/rotating.rs` lines 336 to 440, 610 to 640, 1060 to 1080 and 1240 to 1280,
`mat_ortho.rs` lines 455 to 575, `buckling.rs` lines 160 to 170 and 280 to 292, `transient.rs` lines 450 to 456 and 600 to
615 (with the `grep` of the calls of `point_stiffness`, `assemble_geometric`, `add_supports`, `refuse_with_cyclic`,
`check_cyclic_axes` and `without_expansion` in those files); `verify_patch` of `scripts/push_main.py`; the committed
`*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for `sa_ortho_rotating`); the rows of
[the tolerance table](../process/tolerances.md); the roadmap entry of F-542 (by a script).

What has changed on main since ADR 0459's run, as read:

1. **The blade test.** ADR 0459's registered blade test is the ignored record `rb1_to_rb4_nb1_to_nb4_rotating_blade` (line
   396); its NB3 set-up (at `Omega_b` without stress stiffening) was defective, a loss of stiffness, and amendment 1 replaced
   it by NB3b (at `Omega_a`), run in `rb1_to_rb4_nb1_nb2_nb3b_nb4_amended` (line 480). In this registration NB3b is
   registered from the start with amendment 1's set-up and its expectation `> 0.5` unchanged, as the lead's decision does
   for the transient check: no row is amended after a run here. NB3 at `Omega_b` is not a check of this registration (its
   set-up has no positive definite `K_eff`, ADR 0459 amendment 1).
2. **The transient isotropic check.** ADR 0459's TR2 test is the ignored record `tr1_tr2_tr3_transient_known_miss` (line
   880, limit `1e-12` kept); its TR1, TR2 rows on `TRB` and TR3 run in `tr1_tr2t_tr3_after_known_miss` (line 921) with ADR
   0459's limits. TR2 on `BLK` runs on main only in `sa_transient_iso_equiv.rs` as EQ-H20E: the set-up `setup(mat, true,
   false)` (lines 56 to 83) is ADR 0459's `BLK` (Hex20 4 x 2 x 1 on `1 x 0.4 x 0.25`, `xmin` held in all components) and
   `run` (lines 86 to 98) is ADR 0459's `transient_run` (lines 864 to 876 of `sa_ortho_rotating.rs`: the nodal force `(0, 0,
   -1e4)` N on the `xmax` nodes, the same table, method, damping, step and 25 steps), with the materials `Fixed(I)`,
   `Fixed(rot((1, 2, 3), 0.5))` of TR2 and `Cylindrical` in addition. Its H8T set-up is ADR 0459's `TRB`
   (`tr_block(mat, Field::None, true, true)`, lines 231 to 253). No new test is needed.
3. **The cyclic refusal.** ADR 0459 D3's `refuse_with_cyclic` is on main the check of buckling (`buckling.rs` line 168) and
   of the integrator (`transient.rs` line 456) only; the rotating part and the sector take ADR 0462's `check_cyclic_axes`
   (`rotating.rs` lines 625, 1249, 1272), which still refuses `Fixed` axes with a cyclic constraint by name and opens
   cylindrical axes about the constraint's axis ([ADR 0462](0462-f544-registration-cyclic-symmetry-with-cylindrical-material-axes.md),
   F-544). ADR 0459's R3 runs on main as `r3_paths_not_opened_after_f544` (line 1287), where the sector rows solve (clause a4,
   opened) and the cyclic rows of buckling and the integrator stay refused by name (the brief: they stay as they are). ADR
   0459's R3 test `r3_paths_not_opened_after_f542` (line 1129) is an ignored record and is not run (rule 2).
4. **Mu7's site.** ADR 0459's Mu7 ("`refuse_with_cyclic` returns `Ok`") is caught on main by the buckling and integrator
   rows of R3's cyclic block (lines 1367 to 1374), since the rotating rows of that block now go through `check_cyclic_axes`.

### The limit of TR2 on the two blocks, derived as ADR 0463 derived it

ADR 0463's rule: the limit of a set-up is 4 times the largest of its six one-ulp probe values (the `nu`, `E` and `G` probes,
displacement and velocity), rounded up to one significant figure. Applied again to ADR 0463's recorded probe table (the
probe is not run again: its values are the repository's):

| Set-up (ADR 0459 name) | Largest probe value (ADR 0463) | 4 x largest | Limit |
| --- | --- | --- | --- |
| H20E (`BLK`) | `1.08e-11` (`G` + ulp, velocity) | `4.32e-11` | `5e-11` |
| H8T (`TRB`) | `3.48e-13` (`G` + ulp, velocity) | `1.392e-12` | `2e-12` |

These are ADR 0463's limits. On `TRB` ADR 0459's own TR2 limit `1e-12` is stricter and stays registered as it was (the
lead: ADR 0459's other rows as it registered them); the `2e-12` row of EQ-H8T runs beside it in the same file as ADR 0463
registered it. The H20T and H8E rows of `sa_transient_iso_equiv` (limits `2e-12`, `6e-13`, ADR 0463) and its controls NC1,
NC2 run in the same test and are recorded with it.

## Design

No design of its own. The design is ADR 0459 D1 to D9; the code is the library on main and the test files on main, none
changed. No new test is written: every clause of the acceptance has a test on main (the table below gives the assertion of
each). The only file under `crates/` this work adds is the committed mutation patch.

### The tests of the run

- T-RB `rb1_to_rb4_nb1_nb2_nb3b_nb4_amended` (`sa_ortho_rotating.rs` line 480): RB1 to RB4, NB1, NB2, NB3b, NB4.
- T-RC `rc2_rc2t_w1_isotropic_constants_rotating` (line 575): RC2, RC2t, W1.
- T-RQ `rq1_rp1_nr1_rotating_per_point` (line 614): RQ1, RP1, RP1t, NR1.
- T-BK1 `bk1_nb5_orthotropic_column` (line 724): BK1, BK1b, NB5.
- T-BK2 `bk2_bk3_bk4_buckling` (line 788): BK2, BK2t, BK3, BK4.
- T-TR `tr1_tr2t_tr3_after_known_miss` (line 921): TR1, TR2t, TR3.
- T-EQ `eq_nc1_nc2_transient_isotropic_equivalence` (`sa_transient_iso_equiv.rs` line 109): TR2b (EQ-H20E), TR2h (EQ-H8T),
  and EQ-H20T, EQ-H8E, NC1, NC2 of ADR 0463.
- T-R1 `r1_r2_paths_after_f542` (line 1021): R1.
- T-R3 `r3_paths_not_opened_after_f544` (line 1287): R3.
- T-B1 `b1_default_paths_bits` (`sa_ortho_rotating_default_bits.rs` line 241): B1.

Each row of `sa_ortho_rotating.rs` prints its number and `met` or `MISSED` (`Checks::at_most`, `above`, `below`, `holds`,
lines 40 to 75) before the test's one assertion (`Checks::finish`, line 77), so a miss of one row does not hide the others
of its test; `sa_transient_iso_equiv.rs` prints each row (lines 116, 136, 152) before its assertion (line 161). The three
ignored records of `sa_ortho_rotating.rs` (lines 396, 880, 1129) are not run (rule 2).

## Checks

The registered run is, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

1. `cargo test -p rcfd-fem --release --test sa_ortho_rotating --test sa_transient_iso_equiv --test sa_ortho_rotating_default_bits -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-fem --release --test sa_ortho_modal --test sa_ortho_modal_default_bits --test sa_ortho_default_bits --test sa_ortho --test sa_scaffold --test sa_scaffold_bits --test si_rotating --test si_rotating_cyclic --test si_rotating_cyclic_loss_rest_f1017 --test si_rotating_flap_lag --test si_rotating_odd_index --test si_rotating_whirl --test si_rotating_whirl_sector_state --test si_rotating_whirl_sparse --test si_rotating_whirl_state --test si_rotating_whirl_state_refine --test si_rotating_whirl_state_sparse --test si_rotating_whirl_stationary --test si_buckling_mechanism --test si_buckling_prescribed_mechanism --test si_transient --test si_transient_mpc -- --test-threads=1` (B2: the files ADR 0459's B1 row names)
3. `cargo test -p rcfd-fem --release --lib` (B2)
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B3)

Every limit is ADR 0459's, unchanged, except TR2 on `BLK`, which is ADR 0463's (derived above, as the lead decided).
Estimates are the measured numbers of ADR 0459's Addendum 1 (and ADR 0463's for T-EQ), largest over the rows of the check;
for a lower bound the smallest, for an upper bound of a control the largest. Margins are limit over estimate, or for a lower
bound estimate over limit. The line is that of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RB1 | a2, a1, b1 | blade `BL`: lag and flap `f` at 0, `Omega_a`, `Omega_b` against the Timoshenko reference `F_REF` (T-RB, line 488) | `<= 5e-3` each | ADR 0459 RB1 (its D9 estimate) | `7.62e-4` | 6.6 | code verification |
| RB2 | a2, a1, b1 | lag and flap `S` at `Omega_a`, `Omega_b` against `S_REF` (T-RB, line 499) | `<= 1e-2` each | ADR 0459 RB2 | `1.12e-3` | 8.9 | code verification |
| RB3 | a2 | `S(Omega_a)` against the first-order closed form `Q_CLOSED` (T-RB, line 505) | `<= 2e-2` each | ADR 0459 RB3 | `9.92e-3` | 2.0 | code verification |
| RB4 | a2, a1 | the blade turned 0.7 rad (transformation path) against the blade, four frequencies at three speeds (T-RB, line 519) | `<= 1e-9` | ADR 0459 RB4; tolerance table, "Same discrete problem by two routes" | `9.84e-11` | 10 | code verification |
| RC2 | a3 | `BLK` rotating at `Omega_c`: `ISO_O` `Fixed(I)`, `Fixed(rot)`, `ISO_C` against `ISO`, six modes (T-RC, line 591) | `<= 1e-12` | the acceptance of F-542; tolerance table, "Same discrete problem by two routes" | `6.4e-14` | 15.6 | code verification |
| RC2t | a3 | `TRB`, the same (T-RC, line 593) | `<= 1e-12` | the acceptance of F-542 | `1.1e-14` | 91 | code verification |
| W1 | a1 | dense whirl, three lowest `omega`, `Fixed(rot)` against `ISO` (T-RC, line 607) | `<= 1e-9` | ADR 0459 W1 | `1.97e-13` | 5.1e3 | code verification |
| RQ1 | a1 | `BLK`, `TRB` with `TAB` and `CYL`: rotating modes against the pre-stressed modes (D8) (T-RQ, line 637) | `<= 1e-10` | ADR 0459 RQ1; tolerance table, "Same discrete problem by two routes" | `1.7e-14` | 5.9e3 | code verification |
| RP1 | a1, b2 | `BLK` with `TAB_U` and `TAB_A` against `ISO(E(443))`: frequencies (line 656) and unit pre-stress (line 662) | `<= 1e-12` each | ADR 0459 RP1 | 0 | unbounded | code verification |
| RP1t | a1, b2 | `TRB` with `TAB_U` against `ISO(E(443))`: frequencies (T-RQ, line 674) | `<= 1e-12` | ADR 0459 RP1t | 0 | unbounded | code verification |
| BK1 | a1, b1 | column `COL`: factors 1, 2 against Euler `LAMBDA_E` (T-BK1, line 730) | `<= 1e-2` | ADR 0459 BK1 | `2.671e-3` | 3.7 | code verification |
| BK1b | a1, b1 | the same against Engesser `LAMBDA_EN` (T-BK1, line 735) | `<= 3e-3` | ADR 0459 BK1b | `4.05e-4` | 7.4 | code verification |
| BK2 | a3 | `BLK` under `S_xx = -2e8`: three factors, `ISO_O` `Fixed(I)`, `Fixed(rot)` against `ISO` (T-BK2, line 797) | `<= 1e-12` | the acceptance of F-542 | `6.8e-14` | 14.7 | code verification |
| BK2t | a3 | `TRB`, the same (T-BK2, line 802) | `<= 1e-12` | the acceptance of F-542 | `1.6e-14` | 62 | code verification |
| BK3 | a1, b2 | `BLK`, `TRB` with `TAB_U` against `ISO(E(443))` (T-BK2, lines 809, 817) | `<= 1e-12` | ADR 0459 BK3 | 0 | unbounded | code verification |
| BK4 | a1 | `BLK`, `TRB` with `TAB` and `CYL`: factors 1, 2 against the static solve (D8) (T-BK2, lines 826, 831) | `<= 1e-9` | ADR 0459 BK4; tolerance table, "Same discrete problem by two routes" | `1.3e-15` | 7.7e5 | code verification |
| TR1 | a1 | `BLK`, `TRB` with `TAB` and `CYL`: `max_n abs(q_n - cos(n theta))`, 40 steps (T-TR, lines 924, 929) | `<= 1e-8` | ADR 0459 TR1 | `9.1e-13` | 1.1e4 | code verification |
| TR2t | a3 | `TRB`: `ISO_O` `Fixed(I)`, `Fixed(rot)` against `ISO`, end displacement and velocity (T-TR, lines 941, 942) | `<= 1e-12` | the acceptance of F-542 (ADR 0459 TR2) | `3.4e-13` | 2.9 | code verification |
| TR2b | a3 | `BLK` (H20E): `Fixed(I)`, `Fixed(rot)`, `Cylindrical` against `ISO`, end displacement and velocity (T-EQ, line 135) | `<= 5e-11` each | ADR 0463 EQ-H20E, its probe rule (derived above) | `9.25e-12` | 5.4 | code verification |
| TR2h | a3 | `TRB` (H8T), the same three materials (T-EQ, line 135) | `<= 2e-12` each | ADR 0463 EQ-H8T, its probe rule | `3.91e-13` | 5.1 | code verification |
| EQ | a3 (recorded with T-EQ) | H20T and H8E of ADR 0463, the same three materials (T-EQ, line 135) | `<= 2e-12`; `<= 6e-13` | ADR 0463 EQ-H20T, EQ-H8E | `7.78e-13`; `1.21e-13` | 2.6; 5.0 | code verification |
| TR3 | a1, b2 | `BLK`, `TRB` with `TAB_U` against `ISO(E(443))`, displacement and velocity (T-TR, lines 947 to 952) | `<= 1e-12` | ADR 0459 TR3 | 0 | unbounded | code verification |
| R1 | a1, a5 | `r1_r2_paths_after_f542`, both variants: E1, E2, E3, E6 to E10 solve (line 1072); E4, E5 refused naming the variant, `"material 0, element set 'all'"` and `FOLLOW_UP` (line 1086); R2 Shell4 static refused (line 1099) | every row as stated | ADR 0459 R1 (D6) | 21 of 21 rows (ADR 0459) | 1 | code verification |
| R3 | a4, a5 | `r3_paths_not_opened_after_f544`: both variants refused by `stiffness`, `geometric_stiffness`, `nonlinear::solve`, `damped_modes`, `DirectHarmonic::new` (line 1312); `buckling::factors`, `Integrator::new`, `RotatingPart::new` solve (line 1340); Shell4 modal refused (line 1351); `TRB` with `ORTHO` `Fixed(I)` and a cyclic constraint refused by name by `modal_analysis_with`, `buckling::factors`, `Integrator::new`, `RotatingPart::new`, `RotatingPart::with_unit_prestress` (line 1385); the sector with cylindrical axes about its axis solves (lines 1404, 1411, ADR 0462); `TAB` without a field refused, key `temperature` (line 1435) | every row as stated | ADR 0459 R3, as continued by ADR 0462 | as stated (31 of 31 rows in ADR 0879's run of this test) | 1 | code verification |
| B1 | a6 | `b1_default_paths_bits`: 20 digests of main 2504fd62 (lines 248, 256) | 0 digests differ | the acceptance of F-542; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| B2 | a6 | runs 2 and 3: the files ADR 0459's B1 row names and `rcfd-fem --lib`, unedited, pass (their ignored records not run) | pass | rule 3; ADR 0459 B1 | pass | 1 | unchanged default output |
| B3 | a6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B4 | a6 | `git diff d34a29c9 --stat -- crates` lists only `crates/rcfd-fem/tests/sa_ortho_rotating.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

Clause a0 is this table. No row is of kind validation: the item claims no agreement with a measured case (the blade
reference is ADR 0459's Ritz solution of a rotating Timoshenko beam, first principles, its values the constants `F_REF`,
`S_REF`, `Q_CLOSED` of the test, lines 268 to 282; the column values are ADR 0459's closed forms, lines 701 and 702).

Beside these, by rule 7 and before the registered runs: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p
rcfd-fem --release --all-targets -- -D warnings` (the crate whose `tests/` gets the patch file; no source of it changes);
after them `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python
scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`. Each is made once;
an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0459's (NB3b from amendment 1, registered from the start here), each must show the difference it names:

| Id | Set-up (test, line) | Limit | Source | Estimate | Margin |
| --- | --- | --- | --- | --- | --- |
| NB1 | `BL` with the axes turned 90 degrees about z: lag `f/f_ref` at rest (T-RB, line 523) | `< 0.5` | ADR 0459 NB1 | `0.318` | 1.57 |
| NB2 | `BL` without spin softening: lag `abs(S/S_ref - 1)` at `Omega_b` (T-RB, line 530) | `> 0.3` | ADR 0459 NB2 | `0.602` | 2.0 |
| NB3b | `BL` without stress stiffening: flap `abs(S/S_ref - 1)` at `Omega_a` (T-RB, line 545) | `> 0.5` | ADR 0459 amendment 1 | `1.0003` | 2.0 |
| NB4 | `BL_T` with `Fixed(I)` axes against `BL`, at rest (T-RB, line 553) | `> 1e-2` | ADR 0459 NB4 | `0.612` | 61 |
| NB5 | `COL` with the axes turned 90 degrees: factor 1 over `LAMBDA_E` (T-BK1, line 743) | `< 0.5` | ADR 0459 NB5 | `0.0999` | 5.0 |
| NR1 | `BLK` with `TAB_A`: the static stress with the thermal strain against the unit pre-stress (T-RQ, line 690) | `> 1` | ADR 0459 NR1 | `4.49e4` | 4.5e4 |
| NC1 | T-EQ: `E` times `(1 + 1e-6)` seen on each set-up (line 151) | `> 100 L` | ADR 0463 NC1 | `3.29e-7` (H8T, against `2e-10`) | 1.6e3 |
| NC2 | T-EQ: the isotropic run twice (line 117) | `== 0` | ADR 0463 NC2 | 0 | 1 |

The mutations are ADR 0459's Mu1 to Mu7, written now against the sources on main (line numbers of d34a29c9). The catchers
are those of ADR 0459's plan as its Addendum 1 found them, adjusted only where main moved the site (Mu7, finding 4). "Caught"
means the row prints `MISSED`, or its test fails at the model's solve (an `unwrap` of a refusal or of a loss of stiffness,
`modes_of`, line 211).

| Id | Mutation (site on main) | Must be caught by (at least one) |
| --- | --- | --- |
| Mu1 (committed, rule 16) | the unit centrifugal model keeps the expansions: `rotating.rs` lines 358 to 362, `material.clone()` for every material (in place of `without_expansion` when `points`) | RP1 (`TAB_A`) |
| Mu2 | the unit centrifugal model without the temperature field: `rotating.rs` lines 371 to 375 removed | RQ1, RP1 (`TAB` refused, key `temperature`), R3 (`RotatingPart::new` with `Tabulated` solves) |
| Mu3 | `K_sigma,1` left out for a per-point material: after `rotating.rs` line 419, the values of `kg1` set to 0 when `mat_ortho::uses_point_materials(model)` | RB1, RB2, RC2, RQ1 |
| Mu4 | `M_perp` left out for a per-point material: after `rotating.rs` line 421, the values of `m_perp` set to 0 under the same condition | RB2 (lag), RC2 |
| Mu5 | buckling on the transformation without the supports: `buckling.rs` line 288 removed | BK4 (`TRB`) |
| Mu6 | the integrator on the transformation without the supports: `transient.rs` line 611 removed | TR1 (`TRB`) |
| Mu7 | `refuse_with_cyclic` returns `Ok(())` at its start (`mat_ortho.rs` line 459) | R3 (the cyclic rows of `buckling::factors` and `Integrator::new`) |

Mu1 is committed as `crates/rcfd-fem/tests/sa_ortho_rotating.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_ortho_rotating rq1_rp1_nr1_rotating_per_point`.
It is chosen because it is the mutation of clause b2's own design (D2: the pre-stress at 1 rad/s carries no thermal strain),
seen only by the `TAB_A` row; the test it names exists on main and runs (line 614, not ignored).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run, the source
restored after each, all built in the copy's `target/mutation`. For each, `sa_ortho_rotating` is run once in the copy with
`--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that print `MISSED` or the tests that fail are recorded. A
mutant that does not compile is not a run and is reported as such. Mu1 is applied in the copy by `git apply` of the
committed patch and its first line's command run there. Separately, every committed `crates/*/tests/*.mutation.patch` is
checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 190000

(Expected done: the library and the test files carry ADR 0459's run, whose only miss was TR2 on `BLK` against a limit below
the set-up's rounding, now registered from the start on ADR 0463's probed limit, and whose amended control NB3b is
registered from the start. No further registration. No heavy run: ordinary release tests; the mutation builds rebuild
`rcfd-fem` in one copy seven times. No question for the maintainer expected. Bytes to read: the brief, the rules, ADR 0459,
ADR 0463, ADR 0879, the test files and the source sites.)

## Decision rule

- **done** for F-542: every row RB1 to B4 holds in its registered run and NB1 to NB5, NB3b, NR1, NC1, NC2 as expected, with
  no amendment of this registration; the defaults are bit-identical (B1 to B4); and each of Mu1 to Mu7 is caught by at least
  one of the rows it must be caught by.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only after
  an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0459 lists under "Limits (what is not covered)", less what F-544 (ADR 0462) has since opened (the cyclic harmonic
  paths and the rotating sector with cylindrical axes about the cyclic axis); those rows in T-R3 are recorded, not claimed
  beyond clause a4. Buckling and the transient integrator with a cyclic constraint stay refused by name, as the brief says.
- ADR 0463's mutations of `mat_ortho.rs` (F-545's) are not run again here; T-EQ's rows other than TR2b and TR2h are recorded
  with their ADR 0463 limits and not claimed for F-542.
- The ignored records of the named files are not run (rule 2); NB3 at `Omega_b` (a defective set-up) is not run.

## Open questions for the maintainer

None at registration. A question of scope that comes up in the run is listed in the addendum with options and a
recommendation.

## Addendum 1: results (2026-11-30)

Commits: the registration 5e7f50e3 (alone); the committed mutation Mu1, 5064a57c (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. Before the runs: `python scripts/fmt_check.py
rcfd-fem` (392 target files in 10 batches, exit 0) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`
(clean, exit 0). The registered runs, each made once at 5064a57c, release profile, `CARGO_TARGET_DIR` in the scratch folder
(logs `run1.log` to `run4.log` there): run 1 `sa_ortho_rotating` 8 passed, 3 ignored (the records, not run),
`sa_ortho_rotating_default_bits` 1 passed, `sa_transient_iso_equiv` 1 passed; run 2, 22 files, 104 passed, 0 failed, 46
ignored (their own records, not run); run 3 `rcfd-fem --lib` 17 passed, 1 ignored; run 4 `baseline_hashes` 3 passed, 1
ignored (its own, unchanged). Every number below is the one the run printed; each equals ADR 0459's (and for T-EQ ADR
0463's) Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| RB1 | `<= 5e-3` | lag `7.6213e-4`, `6.0939e-4`, `3.2512e-4`; flap `2.7490e-4`, `2.8257e-4`, `4.5728e-4` (`f` = 30.1400, 36.1393, 83.3504; 74.6342, 78.6940, 124.1237 Hz) | yes |
| RB2 | `<= 1e-2` | lag `5.2030e-4`, `5.1859e-4`; flap `7.0239e-4`, `1.1207e-3` | yes |
| RB3 | `<= 2e-2` | lag `9.0856e-3`; flap `9.9209e-3` | yes |
| RB4 | `<= 1e-9` | `9.8360e-11` | yes |
| RC2 | `<= 1e-12` | `4.5297e-14`; `6.4171e-14`; `5.0737e-14` | yes |
| RC2t | `<= 1e-12` | `5.6621e-15`; `1.0769e-14`; `9.3259e-15` | yes |
| W1 | `<= 1e-9` | `1.9651e-13` | yes |
| RQ1 | `<= 1e-10` | `TAB` BLK `1.6875e-14`, TRB `7.7716e-16`; `CYL` BLK `1.1102e-14`, TRB `2.6645e-15` | yes |
| RP1 | `<= 1e-12` | `TAB_U`, `TAB_A`: frequencies 0, 0; unit pre-stress 0, 0 | yes |
| RP1t | `<= 1e-12` | 0 | yes |
| BK1 | `<= 1e-2` | `2.6709e-3`, both factors (`17.9434138`) | yes |
| BK1b | `<= 3e-3` | `4.0516e-4`, both | yes |
| BK2 | `<= 1e-12` | `6.3394e-14`; `6.8390e-14` | yes |
| BK2t | `<= 1e-12` | `3.5527e-15`; `1.5543e-14` | yes |
| BK3 | `<= 1e-12` | 0; 0 | yes |
| BK4 | `<= 1e-9` | `TAB` `2.2204e-16`, `2.2204e-16`; `CYL` `1.3323e-15`, `6.6613e-16` | yes |
| TR1 | `<= 1e-8` | `TAB` BLK `9.1238e-13`, TRB `9.5479e-15`; `CYL` BLK `3.0165e-13`, TRB `1.8963e-13` | yes |
| TR2t | `<= 1e-12` | `Fixed(I)` `1.1232e-14`, `3.4228e-13`; `Fixed(rot)` `1.4798e-14`, `2.2901e-13` | yes |
| TR2b | `<= 5e-11` | `Fixed(I)` `1.6508e-12`, `9.2509e-12`; `Fixed(rot)` `3.8511e-12`, `6.2392e-12`; `Cylindrical` `2.2277e-12`, `8.9891e-12` | yes |
| TR2h | `<= 2e-12` | `1.1232e-14`, `3.4228e-13`; `1.4798e-14`, `2.2901e-13`; `6.8439e-15`, `3.9065e-13` | yes |
| EQ | `<= 2e-12`; `<= 6e-13` | H20T at most `7.7822e-13`; H8E at most `1.2131e-13` | yes |
| TR3 | `<= 1e-12` | 0 (all four) | yes |
| R1 | every row as stated | 21 of 21 rows met | yes |
| R3 | every row as stated | 31 of 31 rows met (the refusals of clause a5, the Shell4 modal, the five cyclic rows refused by name, the sector rows solving, `TAB` without a field) | yes |
| B1 | 0 digests differ | 0 of 20 differ | yes |
| B2 | pass | run 2 and run 3 pass, as above | yes |
| B3 | pass | 3 passed, 1 ignored | yes |
| B4 | as stated | `git diff d34a29c9 --stat -- crates`: the patch file only (18 lines) | yes |
| NB1 | `< 0.5` | `0.3180` | as expected |
| NB2 | `> 0.3` | `0.60168` | as expected |
| NB3b | `> 0.5` | `1.0003` (`S = -9.2343e-4`) | as expected |
| NB4 | `> 1e-2` | `0.61189` | as expected |
| NB5 | `< 0.5` | `9.9963e-2` | as expected |
| NR1 | `> 1` | `4.4855e4` | as expected |
| NC1 | `> 100 L` | `1.1857e-6` (H20E), `1.7339e-6` (H20T), `3.1382e-6` (H8E), `3.2878e-7` (H8T) | as expected |
| NC2 | `== 0` | 0 on all four, `u` and `v` | as expected |

The transient isotropic equivalence on the Hex20 block, TR2b, is `9.25e-12` against ADR 0463's probed limit `5e-11` (ratio
0.19); the same numbers missed ADR 0459's `1e-12`, which lay below the set-up's own one-ulp spread `1.08e-11`. On `TRB`
ADR 0459's stricter `1e-12` holds (`3.42e-13`).

All 136 committed `crates/*/tests/*.mutation.patch` files apply to 5064a57c (`git apply --check`).

**Mutations** (one `git archive` copy of 5064a57c made a git repository, `mutate.py`, target `target/mutation` in the copy,
`git diff --stat` shown before each run and empty after the restore; logs `mut_Mu1.log` to `mut_Mu7.log` in the scratch
folder; `sa_ortho_rotating` run once per mutant with `--no-fail-fast`; every mutant compiled):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| Mu1 the unit model keeps the expansions | RP1 (`TAB_A`) | RP1 `TAB_A`: loss of stiffness at `Omega_c` (66 negative, `modes_of` line 211), after the `TAB_U` rows met; the committed patch's own command in the copy, exit 101 | yes |
| Mu2 the unit model without the temperature field | RQ1, RP1, R3 | RQ1 `TAB` refused at line 629 (key `temperature`); R3 `Tabulated RotatingPart::new solves` MISSED | yes |
| Mu3 `K_sigma,1` left out for a per-point material | RB1, RB2, RC2, RQ1 | RB (loss of stiffness at 379 rad/s), RC2 and RC2t (`0.181`, `0.193`), W1 (`0.181`), RQ1 (`0.319` to `0.336`), RP1 and RP1t | yes |
| Mu4 `M_perp` left out for a per-point material | RB2 (lag), RC2 | RB1 lag (`8.29e-2`, `0.234`), RB2 lag (`0.571`, `0.602`), RB3 lag, RC2 and RC2t (`5.02e-2`, `5.35e-2`), W1, RP1, RP1t | yes |
| Mu5 buckling on the transformation without the supports | BK4 (`TRB`) | BK4 `TAB` TRB `0.731`, `CYL` TRB `9.83` | yes |
| Mu6 the integrator on the transformation without the supports | TR1 (`TRB`) | TR1 `TAB` TRB `1.99`, `CYL` TRB `1.76e-5` | yes |
| Mu7 `refuse_with_cyclic` returns `Ok` | R3 (cyclic rows of buckling and the integrator) | R3 `buckling::factors` and `Integrator::new` with the cyclic constraint MISSED (refused for the geometry, key `cyclic`, instead of by name) | yes |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after its
commit).

What was not run: the ignored records of the named files (rule 2, as registered), NB3 at `Omega_b` (as declared), ADR
0463's own mutations (not this item's).

Size (actual): done; 0; 0; 0; 200000

**Decision by the registered rule: done.** Every row RB1 to B4 holds in its one registered run and every control as
expected, with no amendment of this registration; the defaults are bit-identical (B1 20 of 20 digests, B2,
`baseline_hashes`, B4); each of Mu1 to Mu7 is caught by a row it had to be caught by. F-542's acceptance is met clause by
clause: the rotating modes, buckling and the transient integrator take both variants through the per-point stiffness; the
orthotropic blade with cylindrical axes is within `7.6e-4` of the rotating Timoshenko reference (limit `5e-3`); isotropic
constants in an orthotropic material give the isotropic results within `6.8e-14` on the rotating and buckling paths and
within `3.4e-13` on the transient transformation block (limit `1e-12`), and within `9.25e-12` on the transient Hex20 block
against the probed limit `5e-11`; a cyclic constraint with cylindrical axes about its own axis is opened (the sector, ADR
0462) and every other cyclic case is refused by name; the paths not opened refuse both variants by name; defaults
bit-identical.

### Open questions for the maintainer

None. No question of scope came up: the cyclic paths F-544 opened are its own, and buckling and the transient integrator
with a cyclic constraint stay refused by name, as the brief says.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0925, 2026-11-30, done: ADR 0459's checks run again on main as registered, with the transient isotropic check on the Hex20 block registered from the start on ADR 0463's probed limit (4 x the one-ulp spread 1.08e-11, rounded up: 5e-11) and NB3b from the start, no amendment and no change of library or test; the orthotropic blade with cylindrical axes within 7.6e-4 of the rotating Timoshenko reference (limit 5e-3), stiffening coefficients within 1.1e-3, the orthotropic column 4.05e-4 above Engesser, isotropic constants in an orthotropic material within 6.8e-14 on the rotating and buckling paths and 3.4e-13 on the transient transformation block (limit 1e-12) and 9.25e-12 on the transient Hex20 block (limit 5e-11), the paths not opened and buckling and the integrator with a cyclic constraint refused by name, the defaults bit-identical (20 digests, baseline_hashes pass), seven of seven mutations caught (Mu1 committed as a patch).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the report-check finding: option (b). process_report now takes the table of checks with a column kind before the table of limits above it.

Merged at 72b4d4b0.
