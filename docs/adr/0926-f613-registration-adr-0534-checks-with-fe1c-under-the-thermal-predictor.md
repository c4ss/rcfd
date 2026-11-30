# ADR 0926: F-613 registration: ADR 0534's checks of the nodal temperature field on the nonlinear paths, run again with FE1c under the thermal predictor, no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-613 under this registration and before any run of its
checks.** Before this text nothing of this registration was compiled or run: the files under "What was read" were read,
and the estimates below are the measured numbers of the addenda of ADR 0534 and ADR 0539, not measured again. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f613-temperature-nonlinear-unamended.md` ([the brief](briefs/f613-temperature-nonlinear-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f613-temperature-nonlinear-unamended`, at the brief's commit d34a29c9 (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f613-temperature-nonlinear-unamended-scratch`. This is a further registration of
roadmap item F-613; its parent is
[ADR 0534](0534-f613-registration-nodal-temperature-field-with-thermal-strain-on-the-nonlinear-paths.md), whose checks it
runs again. FE1c is taken in the form of the thermal predictor of F-617,
[ADR 0539](0539-f617-registration-thermal-predictor-for-the-attempts-of-the-nonlinear-paths-with-a-temperature-field.md).
The form follows [ADR 0910](0910-f416-registration-adr-0476-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-613 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The quasi-static driver and the nonlinear transient integrator take a nodal temperature field against time (a table of fields, the step-end value) with the thermal strain of the material's expansion; a uniform field gives the bits of ADR 0526 without expansion, and a free thermal expansion of an unconstrained elastic cube under a temperature step equals alpha dT within 1e-12. Models without a temperature keep their bits.

Its gap: "No unmet clause is recorded: the known miss FE1c (full step from u = 0 halves twice) is closed by the thermal
predictor of F-617. No case-file key. Refused with shells, BBar blocks, the energy-momentum step and for the strain
energy."

The lead's decision of 2026-11-29 (in the brief): ADR 0534's checks are run again on main, with FE1c registered from the
start with F-617's thermal predictor on, and ADR 0534's other rows as it registered them, limits unchanged; the case-file
key and the refused paths are not this work's; no amendment; on the maintainer's standing instruction of 2026-11-26 (go
with the recommended option always). Scope ADR 0534 names as not covered is not this work's.

ADR 0534's clauses are kept as it numbered them: a0 every limit registered; a1 the quasi-static driver takes a nodal field
against time with the thermal strain; a2 the nonlinear transient integrator the same; a3 a uniform field gives the bits of
ADR 0526 without expansion; a4 the free expansion of an unconstrained cube equals `alpha dT` within `1e-12`; a5 models
without a temperature keep their bits. Its set-ups (arithmetic 5 to 11), its design D1 to D8 and its amendment 1 (the
thermal force in the residual reference, written before its run) are taken unchanged; they are the library on main.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0534 in full (clauses, arithmetic 1 to 11, D1 to D8,
the checks, the mutations MU1 to MU12 and E1, the decision rule, amendment 1 with MU13, Addendum 1 with the diagnosis of
FE1c and its mutation table); ADR 0539 in full (D1 to D8, its checks, among them FE1c-p, its Addendum 1); ADR 0910 in full,
for the form. On main (d34a29c9): `crates/rcfd-fem/tests/sa_temp_field.rs` (991 lines; lines 1 to 360 in full and the
rows of the rest; last changed by e8635e97, ADR 0534); `crates/rcfd-fem/tests/sa_temp_predictor.rs` (586 lines; lines 1
to 76 and 240 to 352 in full); `crates/rcfd-fem/tests/pred_common/mod.rs` (the fields `step_field`, `ramp_field`,
`hot_field`, `v3t_field`); the heads and assertions of `sa_temp_field_default_bits.rs` and
`sa_temp_predictor_default_bits.rs`; in `crates/rcfd-fem/src/`: `nonlinear.rs` lines 350 to 362 (the multiplicative point
update), 1930 to 1942 (amendment 1), 3655 to 3670 (the driver's coverage of the field), 3720 to 3765 (the attempt loop
with `field_at(t1)` and ADR 0539's `thermal_start`); `nl_transient.rs` lines 835 to 842 (`check_coverage`) and 1280 to
1310 (`substep`); `thermal.rs` lines 405 to 430 (`point_temperature`, the head of `check_field_model`); ADR 0534's mutation
script `w49i-work/f613-scratch/mutate.py` (the texts of MU1 to MU13 and E1) and its log `mutations.log`; `verify_patch`
of `scripts/push_main.py`; the tolerance table [tolerances.md](../process/tolerances.md); the list of committed
`*.mutation.patch` files of `rcfd-fem` (none beside `sa_temp_field.rs` or `sa_temp_predictor.rs`); the roadmap entry of
F-613 (by a script).

Every replacement text of ADR 0534's `mutate.py` was looked for in the source on main by a script
(`sites.py` in the scratch folder) and is found exactly once, at the lines given in the mutation table below. Each site is
on a path a registered test reaches: the point update of `nonlinear.rs` 358 to 361 (MU1 to MU3) is the thermal branch of
every element evaluation with a field whose expansion acts (FE1, FE2, HB1, TG1, LIN, FEi); `point_temperature` of
`thermal.rs` 412 to 416 (MU4, MU7, MU8) is called for every element with a field (all field runs, and UB1, UB2 with
`alpha = 0`); `nonlinear.rs` 3737 (MU5) is the attempt of every driver step; `nl_transient.rs` 1294 (MU6, MU12) is every
sub-step of the integrator (FEi, V3T, UB2); `nonlinear.rs` 3663 (MU9) and `nl_transient.rs` 840 (MU11) are the coverage
checks the refusals of RF4 reach; `thermal.rs` 427 (MU10) is the length check RF4's wrong-length field reaches;
`nonlinear.rs` 1938 (MU13) is the residual reference of every attempt with an expanding field. ADR 0539 added the
predictor's start beside lines 3737 and 1294 without changing their texts; with the predictor off (every run of
`sa_temp_field.rs`) none of its code is entered (ADR 0539 D7).

No arithmetic was done for this registration beyond the margins of the check table. No reference value is new: every
reference is ADR 0534's closed form computed inside the test files (`a (X - X_A)`, `a_n (X - X_A)` with `LoadTable::value`,
HB1's `-E/(1 - 2 nu) (theta^2 - 1)/(2 theta)`), the linear thermal solve of ADR 0281 or the code's own other route (the
temperature history of ADR 0526, a restart). ADR 0534 derives each from first principles in its arithmetic; this
registration names no published source and uses none.

## What main holds of ADR 0534's checks

The line is that of the call that records the row (`c.holds`, `c.at_most`, `c.at_least`, `c.within`). In
`sa_temp_field.rs`:

- **FE1, FE1s, FE2, HB1, HB1u** (a1, a4): `fe1_fe2_hb1_free_expansion_and_the_held_cube` (line 221) through
  `free_expansion_and_the_held_cube` (line 227) with `assert_fe1c = false`: FE1 line 274, FE1s line 279, FE2 line 300,
  HB1 line 353, HB1u line 354; and line 268, the part of FE1c without the predictor that ADR 0534's companion test asserts
  (u = 0 at `t = 0`, 4 entries), named **FE1c-0** here.
- **TG1** (a1): `tg1_the_consistent_tangent_with_a_field` (line 370): line 397.
- **LIN-h, LIN-t, LINo-h, LINo-t** (a1): `lin_the_small_strain_limit_of_a_non_uniform_field` (line 441): lines 456, 457
  (once per mesh).
- **UB1, NCU** (a3): `ub1_ncu_a_uniform_field_on_the_driver` (line 543): UB1 line 584, NCU line 604.
- **UB2** (a3): `ub2_a_uniform_field_on_the_integrator` (line 676): line 704.
- **FEi, V3T, NC3** (a2, a4): `fei_v3t_nc3_the_integrator` (line 733): FEi lines 761 and 766, V3T line 820, NC3 line 844.
- **RF4** (a1, a2): `rf4_refusals` (line 855): lines 922 and 944 (loops), 961, 972, 976, 983, 989 (seventeen refusals).
- The ignored record `fe1c_the_step_without_halving_known_miss` (line 212) is not run.

**FE1c**, registered here from the start with the thermal predictor on, as the lead decided: in `sa_temp_predictor.rs`,
`fe1p_fe2p_fe0p_hb1p_the_driver` (line 241), the row at line 266 (ADR 0539's FE1c-p). It runs the set-up of ADR 0534 FE1
(the 3-2-1 cube, `step_field`: `(0, T_ref), (1, T_ref + dT), (3, T_ref + dT)`, step ends 1, 2, 3, `tight()` Newton) with
`with_thermal_predictor(true)` and asserts in one condition: no halving at any entry, 4 entries, `max abs(u(0)) / (a L) <=
1e-12`, and at most 2 corrections per entry. The first three are ADR 0534 FE1c's limits unchanged; the fourth is ADR
0539's limit of the same row, which this registration takes with it (the row is one assertion on main) and reports
separately. The other rows of that test (FE1p, FE1s-p, NCp, FE2p, FE0p, NC0, HB1p) are ADR 0539's; they run in the same
function and are recorded, and they do not enter the decision rule of this registration.

Default bits: **N1** `n1_default_bits_of_the_base` (`sa_temp_field_default_bits.rs` line 170, the assertion at line 344)
against `EXPECTED`, the 12 digests of 679081a1; **N1b** `b2_runs_with_a_field_and_no_predictor_keep_their_bits`
(`sa_temp_predictor_default_bits.rs` line 38, the assertion at line 103), the 9 digests of 8ebc67e8 (ADR 0539 B2: the field
runs of F-613 without the predictor), added beside N1 because FE1c is now taken with the predictor.

No new test is written: every clause has its test on main.

## Design

No design of its own. The design is ADR 0534 D1 to D8 with its amendment 1, and for FE1c ADR 0539 D1 to D7; the code is
the library on main and the test files on main, none changed. The only file added under `crates/` is the committed
mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. T-1: `cargo test -p rcfd-fem --release --test sa_temp_field --test sa_temp_field_default_bits --test
   sa_temp_predictor_default_bits -- --nocapture --test-threads=1`.
2. T-2: `cargo test -p rcfd-fem --release --test sa_temp_predictor fe1p_fe2p_fe0p_hb1p_the_driver -- --nocapture
   --test-threads=1`.
3. T-3 (N5): `cargo test -p rcfd-fem --release --test sa_temp_history --test sa_qs_visco --test sa_nl_transient --test
   sa_emc --test sb_thermal --test sa_temp_history_default_bits --test sa_qs_visco_default_bits --test
   sa_nl_transient_default_bits --test sa_emc_default_bits -- --test-threads=1`.
4. L: `cargo test -p rcfd-fem --release --lib`; N4: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0534's, unchanged (for FE1c with ADR 0539's correction limit beside it); estimates are the measured
numbers of ADR 0534 Addendum 1 (FE1c: ADR 0539 Addendum 1); margins are limit over estimate (for a lower limit, estimate
over limit), "exact" where the row is exact. Kinds by rule 14.

| Id | Clause | Check (file, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| FE1 | a1, a4 | `sa_temp_field.rs` 274: free expansion of the 3-2-1 cube under the step, `max abs(u_i - a X_i) / L` over the 3 step ends | `<= 1e-12` | the acceptance ("equals alpha dT within 1e-12"); ADR 0534 FE1 | `3.469e-18` | `2.9e5` | code verification |
| FE1s | a4 | 279: `max abs(f_int) / (E a L^2)` at every entry | `<= 1e-10` | ADR 0534 FE1s | `7.250e-17` | `1.4e6` | code verification |
| FE1c | set-up | `sa_temp_predictor.rs` 266: the FE1 run with the thermal predictor on: halvings at every entry; entries; `max abs(u(0)) / (a L)`; corrections per entry | halvings `== 0`; 4 entries; `<= 1e-12`; `<= 2` | ADR 0534 FE1c (no halving, `u(0) <= 1e-12 a L`), with the predictor as the lead decided; ADR 0539 FE1c-p (corrections) | 0; 4; 0; 1 | exact; exact; exact; 2 | code verification |
| FE1c-0 | set-up | `sa_temp_field.rs` 268: the run without the predictor, `u(0) <= 1e-12 a L` and 4 entries | each | ADR 0534 FE1c, the part its companion test asserts | `0`; 4 | exact | code verification |
| FE2 | a1 | 300: the ramp, `max abs(u_i - a_n X_i) / L` over the 4 step ends | `<= 1e-12` | ADR 0534 FE2; the acceptance ("the step-end value") | `3.469e-18` | `2.9e5` | code verification |
| HB1 | a1 | 353: the held cube, `abs(sum f_x(xmax) - S_xx) / abs(S_xx)` | `<= 1e-10` | ADR 0534 HB1 | `7.667e-16` | `1.3e5` | code verification |
| HB1u | a1 | 354: the held cube, `max abs(u) / (a L)` | `<= 1e-12` | ADR 0534 HB1u | `3.745e-16` | `2.7e3` | code verification |
| TG1 | a1 | 397: the tangent with a field against the central difference of the internal force | `<= 1e-6` | ADR 0534 TG1 | `4.245e-11` | `2.4e4` | code verification |
| LIN-h | a1 | 456: Hex8 beam, `e(A)` against the linear thermal solve | `<= 1e-4` | ADR 0534 LIN-h | `5.421e-7` | 184 | solution verification |
| LIN-t | a1 | 456: the same on Tet10 | `<= 1e-4` | ADR 0534 LIN-t | `1.159e-6` | 86 | solution verification |
| LINo-h, LINo-t | a1 | 457: `e(A)/e(A/2)` on each mesh | in `[1.8, 2.2]` | ADR 0534 LINo | `2.000` both | 0.2 from either end | solution verification |
| UB1 | a3 | 584: the driver, ADR 0526 S2 with the uniform field against the history: every `u`, state, internal force, halving and sub-step count over 101 entries | bits equal | the acceptance ("gives the bits of ADR 0526"); ADR 0534 UB1; tolerance table, "Bit-identity of default output" | equal | exact | unchanged default output |
| NCU | control of UB1 | 604: the same field with `alpha = 1e-5`, `max abs(u - u_0526) / max abs(u_0526)` | `>= 1e-3` | ADR 0534 NCU | `0.2701` | 270 | code verification |
| UB2 | a3 | 704: the integrator, ADR 0526 V2T run A with the uniform field against the history, 800 steps, `u`, `v`, `a`, internal force and the state bytes | bits equal | the acceptance; ADR 0534 UB2; tolerance table, "Bit-identity of default output" | equal | exact | unchanged default output |
| FEi | a2, a4 | 761, 766: the integrator at the thermal equilibrium, 50 steps, as FE1 | 50 steps; `<= 1e-12` | the acceptance; ADR 0534 FEi | 50; `2.672e-18` | exact; `3.7e5` | code verification |
| V3T | a2 | 820: the integrator under a non-uniform field step against the restart, 40 steps: bits of `u`, `v`, `a`, `f_int`, the state bytes; no halving | bits equal; 0 halvings | ADR 0534 V3T; tolerance table, "Same discrete problem by two routes" (exact here) | equal; 0 | exact | code verification |
| NC3 | control of V3T | 844: the step run against the constant `F1` | `>= 1e-2` | ADR 0534 NC3 | `0.3139` | 31 | code verification |
| RF4 | a1, a2 | 922, 944, 961, 972, 976, 983, 989: seventeen refusals, each with its key | each | ADR 0534 RF4 | all seventeen | exact | code verification |
| N1 | a5 | `sa_temp_field_default_bits.rs` 344: the 12 digests equal `EXPECTED` of 679081a1 | `==` | rule 3; the acceptance ("Models without a temperature keep their bits"); ADR 0534 N1 | equal | exact | unchanged default output |
| N1b | a5 | `sa_temp_predictor_default_bits.rs` 103: the 9 digests equal `EXPECTED` of 8ebc67e8 | `==` | rule 3; ADR 0539 B2 | equal | exact | unchanged default output |
| N5 | a3, a5 | T-3: the files `sa_temp_history`, `sa_qs_visco`, `sa_nl_transient`, `sa_emc`, `sb_thermal` and the default-bits files of ADR 0534 D8 (`sa_temp_history_default_bits`, `sa_qs_visco_default_bits`, `sa_nl_transient_default_bits`, `sa_emc_default_bits`) pass, their ignored records not run | pass | rule 3; ADR 0534 N5 | pass | 1 | unchanged default output |
| L | a5 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes | 1 | unchanged default output |
| N4 | a5 | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unchanged | passes | rule 3; ADR 0534 N4 | 3 passed, 1 ignored | 1 | unchanged default output |
| S1 | a5 | `git diff d34a29c9 --stat -- crates` at the end lists only `crates/rcfd-fem/tests/sa_temp_field.mutation.patch` | as stated | rule 3; the brief | as stated | 1 | unchanged default output |

Every aggregated error is required finite by the `Checks` helpers of the test files (a NaN is a miss, ADR 0534 b9). No
row is of kind validation: the item claims no agreement with a measured case (every reference is a closed form of the
model's equations or the code's own other route).

ADR 0534's N5 was the whole `rcfd-fem` run; here it is the named files of its N5 and D8 (T-3), because rule 7 leaves the
whole crate's integration tests to the lead's push script and the full run. This is stated now, before any run, and is
not an amendment of a limit.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source changes), `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`.

## Negative controls and planned mutations

Controls, ADR 0534's, in T-1 and in the table: NCU (the field with an expansion differs from the history) and NC3 (the
step run differs from the constant field). The control of FE1c is ADR 0534's own measurement: without the predictor the
full step halves twice (the ignored record, not run here; FE1c-0 runs that set-up and prints its halvings).

The mutations are ADR 0534's MU1 to MU13 with the replacement texts of its `mutate.py`, each an exact replacement of a
single occurrence in the source on main (lines of d34a29c9). The catchers listed are those ADR 0534 measured; a mutation
is required to be caught by at least one registered check of the table above (a control alone does not count). MU8 was
registered by ADR 0534 as possibly equivalent and was caught in its run, so it is counted here. E1 was registered by ADR
0534 as equivalent before its run (no registered run can tell the two damping tangents apart) and was not caught there; it
is run and recorded, and is not counted.

| Id | Mutation (site) | Caught in ADR 0534 by |
|---|---|---|
| MU1 | `nonlinear.rs` 358, 360, 361: the additive Green-Lagrange thermal strain, `S = S_e`, `D = D_e` | FE1, FE2, HB1, FEi |
| MU2 (committed, rule 16) | `nonlinear.rs` 360: `S = S_e` (the factor `theta` dropped) | HB1, TG1 |
| MU3 | `nonlinear.rs` 361: the tangent unscaled, `D = D_e` | TG1 |
| MU4 | `thermal.rs` 415, 416: the point temperature and change at the element mean of the nodal values | LIN-h, LIN-t, LINo |
| MU5 | `nonlinear.rs` 3737: the driver's attempt at the step-start field `field_at(t)` | UB1, the FE1 run refused |
| MU6 | `nl_transient.rs` 1294: the integrator's sub-step at the step-start field `t_a` | V3T, UB2 |
| MU7 | `thermal.rs` 413, 416: the reference ignored (`dT_q = T_q`) | FE1 (run refused), FEi, LIN-h, LIN-t, LINo |
| MU8 | `thermal.rs` 412: the uniform-element shortcut removed | UB1, UB2 |
| MU9 | `nonlinear.rs` 3663: the driver's field coverage check removed | RF4 |
| MU10 | `thermal.rs` 427: the field length check removed | RF4 |
| MU11 | `nl_transient.rs` 840: the integrator's run coverage removed | RF4 |
| MU12 | `nl_transient.rs` 1294: the sub-step without the field | FEi, NC3, UB2 |
| MU13 | `nonlinear.rs` 1938: the thermal reference of amendment 1 left out | FE1 (run refused), FEi, LIN (runs refused) |
| E1 (equivalent) | `nl_transient.rs` 766, 907: the damping tangent with the thermal strain | not caught (equivalent, as registered by ADR 0534) |

MU2 is the committed mutation because HB1 measures it directly in a test that runs (its factor `theta` is the
multiplicative split of ADR 0534 arithmetic 1): it is committed as `crates/rcfd-fem/tests/sa_temp_field.mutation.patch`
(made with `git diff`), first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test
sa_temp_field fe1_fe2_hb1_free_expansion_and_the_held_cube`, on one line in the file. The test it names exists on main
(line 221) and is not ignored.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, with a git repository made there; the source is restored before the next and the change
is checked with `git diff --stat` in the copy before each run; files are written with `open(p, "w", newline="")`. All
are built in the copy's `target/mutation`. The unmutated copy is run first. For each mutation, once: `cargo test -p
rcfd-fem --release --target-dir target/mutation --test sa_temp_field -- --nocapture --test-threads=1` and `cargo test -p
rcfd-fem --release --target-dir target/mutation --test sa_temp_predictor fe1p_fe2p_fe0p_hb1p_the_driver -- --nocapture
--test-threads=1`. The rows that print `MISSED` and the tests that fail are recorded. A mutation is caught by a row if
that row prints `MISSED`, or if the test stops (a panic, an `unwrap` of a refused call) inside the computation of that
row's measure before the row prints. MU2 is applied in the copy by `git apply` of the committed patch, and its first
line's command is run there as well. A mutant that does not compile is not a run and is reported. Separately, every
committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 190000

(Expected done: the library and the test files are those on main, FE1c is registered with the predictor from the start
and was met so in ADR 0539; every counted mutation was caught in ADR 0534. One heavy run: the first release build of the
`rcfd-fem` test files and of `rcfd-api` for N4 in a fresh target folder, and the mutation builds. No question for the
maintainer expected. Bytes to read: the reading list 61323, ADR 0539 27209, ADR 0910 31500, the test files and source
parts 70000.)

## Decision rule

- **done** for F-613 (the brief's rule): every row FE1 to RF4 holds in its single registered run with no amendment of this
  registration (FE1c with the predictor on); NCU and NC3 as registered; the defaults bit-identical (N1, N1b, N5, L, N4,
  S1); and each of MU1 to MU13 caught by at least one registered check.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit
  intact through an amendment), a row met only after an amendment, a row not run, or a counted mutation not caught.
- **todo**: the checks could not be run (the test files do not compile on main), or a default-bits row changed.

## Open questions for the maintainer

None at registration. The scope questions of ADR 0534 (a case-file key; shells, the F-bar Hex8, the energy-momentum step
and the strain energy with a field; the damping tangent with the thermal strain) are outside this work by the brief and
are not reopened.

## What is not covered

- What ADR 0534 lists under "Limits (not covered)": an isotropic constant expansion only; shells, the F-bar Hex8, the
  energy-momentum step, the neo-Hookean material and the strain energy refused with a field; the field given, not solved;
  the damping tangent without the thermal strain; no case-file key; one mesh per check except LIN.
- The ignored record `fe1c_the_step_without_halving_known_miss` and the ignored records of the files of T-3: not run.
- The tests of F-617 other than the FE1c row and its default bits (`sa_temp_predictor.rs` P1 to P5, CONV, INT, UBp, RFp):
  not run; they are that item's record.
- ADR 0534's whole-crate run of `rcfd-fem`: replaced by T-3, as stated under "Checks".

## Addendum 1: results (2026-11-30)

Commits: the registration edaf1a00 (alone); the committed mutation MU2, d4af20d8 (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. The registered runs T-1, T-2, T-3, L
and N4, with fmt, clippy, S1 and the patch check, were made once each at d4af20d8 by one script (log
`f613-temperature-nonlinear-unamended-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| FE1 | `<= 1e-12` | `3.469447e-18` | yes |
| FE1s | `<= 1e-10` | `7.250356e-17` | yes |
| FE1c (predictor on) | halvings 0; 4 entries; `<= 1e-12`; corrections `<= 2` | 0; 4; `0`; 1 | yes |
| FE1c-0 | each | `u(0) = 0`, 4 entries (halvings 2 printed, as ADR 0534 measured) | yes |
| FE2 | `<= 1e-12` | `3.469447e-18` | yes |
| HB1 | `<= 1e-10` | `7.667352e-16` (`S_xx = -4.975247524752e9` Pa at all three step ends) | yes |
| HB1u | `<= 1e-12` | `3.744525e-16` | yes |
| TG1 | `<= 1e-6` | `4.244697e-11` | yes |
| LIN-h | `<= 1e-4` | `5.421200e-7` | yes |
| LIN-t | `<= 1e-4` | `1.158589e-6` | yes |
| LINo-h, LINo-t | in `[1.8, 2.2]` | `2.000000`, `2.000000` | yes |
| UB1 | bits equal | 101 and 101 entries, none differing | yes |
| NCU | `>= 1e-3` | `0.2700851` | yes |
| UB2 | bits equal | 800 and 800 steps, none differing, bytes equal, halvings 0 and 0 | yes |
| FEi | 50 steps; `<= 1e-12` | 50; `2.672014e-18` | yes |
| V3T | bits equal; 0 halvings | 40 and 40 steps, none differing, bytes equal; 0 and 0 | yes |
| NC3 | `>= 1e-2` | `0.3139144` | yes |
| RF4 | each | all seventeen with their keys; the run beyond the field leaves the time at 0 | yes |
| N1 | `==` | the 12 digests equal `EXPECTED` | yes |
| N1b | `==` | the 9 digests equal `EXPECTED` | yes |
| N5 | pass | nine test binaries: 10, 1, 7, 1, 6, 1, 3, 1, 7 passed, 0 failed (their ignored records not run) | yes |
| L | passes | `rcfd-fem --lib`: 17 passed, 1 ignored | yes |
| N4 | passes | `baseline_hashes`: 3 passed, 1 ignored, the file unchanged | yes |
| S1 | as stated | `git diff d34a29c9 --stat -- crates`: only `sa_temp_field.mutation.patch`, 14 lines | yes |

The other rows of T-2's test (ADR 0539's, not counted here) were met as well: FE1p `1.73e-18`, FE1s-p `6.48e-17`, NCp,
FE2p `3.47e-18`, FE0p `1.73e-18`, NC0 (refused, pivot `-2.17e10` at node 5 component 2), HB1p `7.67e-16` and `3.74e-16`.
`python scripts/fmt_check.py rcfd-fem`: exit 0. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: exit
0. All 136 committed `*.mutation.patch` files apply to the branch head (`git apply --check`), the new one included.

**Mutations** (a `git archive` copy of d4af20d8 with a git repository made in it, `mutate.py` in the scratch folder,
target `target/mutation` in the copy; `git diff --stat` showed the mutated file before each run; every mutant compiled;
the unmutated copy passed first; each mutant ran once; logs `mutations-part1.log` and `mutations.log`):

| Id | Caught by (rows that printed `MISSED`, or the measure's run refused) | As registered |
| --- | --- | --- |
| MU1 additive Green-Lagrange | FE1, FE2 (`4.95e-5`), HB1 (`4.98e-3`), FEi | yes |
| MU2 `S = S_e` (committed) | HB1 (`9.90e-3`), TG1 (`5.69e-3`); the patch's own command failed (exit 101) | yes |
| MU3 `D = D_e` | TG1 (`5.70e-3`) | yes |
| MU4 element-mean temperature | LIN-h (`0.837`), LIN-t (`0.630`), LINo (`1.000` both) | yes |
| MU5 driver at the step-start field | UB1 (first differing entry 51); the FE1 run refused (line 244); FE1c's run refused (`sa_temp_predictor.rs` 247) | yes |
| MU6 integrator at the step-start field | V3T (step 20), UB2 (step 400) | yes |
| MU7 reference ignored | FE1 (run refused), FEi (`4.24e-2`), LIN-h (`2.9e3`), LIN-t (`1.3e3`), LINo (`0.5`); FE1c's run refused | yes |
| MU8 uniform-element shortcut removed | UB1 (entry 1), UB2 (step 0) | yes |
| MU9 driver coverage check removed | RF4 (the run accepted and refused later by the solver instead) | yes |
| MU10 field length check removed | RF4 (a panic in `thermal.rs` 464 inside `rf4_refusals`) | yes |
| MU11 integrator run coverage removed | RF4 (a panic in `thermal.rs` 401 inside `rf4_refusals`) | yes |
| MU12 sub-step without the field | FEi (`1.52e-2`), NC3 (`0`), UB2 (refused, line 654) | yes |
| MU13 thermal reference left out | FE1 (run refused, line 244), LIN (refused, line 424), FE1c's run refused (`sa_temp_predictor.rs` 247) | yes |
| E1 (equivalent) | not caught, as registered | yes |

**Deviations.** (1) The mutation script was stopped by this agent during MU9, after MU0 to MU8 had run, when the lead's
coordinator asked for a report (the request was for a report only); MU1 to MU8 stand as run. On resumption a first start
failed in its set-up before any mutant was built (the old copy's read-only git files could not be deleted; it then had no
git repository); the copy was deleted and made again from the same head d4af20d8, and MU9 to MU13 and E1 were run once
each. MU9 had not reached its test run before the stop. No registered value is changed by this. Nothing else deviated. No
check was run more than once; no limit, test or golden was changed.

What was not run: nothing registered was left out. The ignored records were not run (as registered). `cargo test -p
rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py
--check` are run after this addendum is committed, and their results are in the report to the lead.

Size (actual): done; 0; 1; 0; 200000

**Decision by the registered rule: done.** Every row FE1 to RF4 holds in its single registered run with no amendment
(FE1c with the thermal predictor on: no halving, 4 entries, `u(0) = 0`, one correction per entry); NCU and NC3 as
registered; the defaults bit-identical (N1, N1b, N5, L, N4, S1); each of MU1 to MU13 caught by a registered check; E1
equivalent, as registered.

### Open questions for the maintainer

None. ADR 0534's remaining questions 2 to 5 (the damping tangent with a field, the strain energy with a field, shells and
the F-bar Hex8 with a field, a case-file key) stay outside this work by the brief.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0926, 2026-11-30, done: ADR 0534's checks run again on main as registered, with FE1c under the thermal predictor of F-617 registered from the start, no amendment and no change of library or test; free expansion of the 3-2-1 cube 3.5e-18 (limit 1e-12) and its full step with the predictor without halving (one correction per entry), the ramp 3.5e-18, the held cube's stress 7.7e-16, the tangent 4.2e-11, the small-strain limit 5.4e-7 and 1.2e-6 with order 2.000, a uniform field without expansion bit-equal to ADR 0526 on the driver and the integrator, the integrator at equilibrium 2.7e-18 and bit-equal to a restart under a field step, seventeen refusals; defaults bit-identical (12 and 9 digests, baseline hashes); 13 of 13 mutations caught.
