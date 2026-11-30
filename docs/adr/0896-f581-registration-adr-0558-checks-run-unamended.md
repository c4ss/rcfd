# ADR 0896: F-581 registration: ADR 0558's checks of the Arrhenius creep factor on the time-stepping driver, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-581 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0558's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f581-creep-temperature-factor-unamended.md`
([the brief](briefs/f581-creep-temperature-factor-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f581-creep-temperature-factor-unamended`, at the brief's
commit e0a28835 (an ancestor of `origin/main` 40a78412 when this was written, which adds no file under `crates/`). Scratch
folder `E:/projects/cfd/w49i-work/f581-creep-temperature-factor-unamended-scratch`. This is a further registration of
roadmap item F-581; its parent is
[ADR 0558](0558-f581-registration-arrhenius-temperature-factor-for-creep-on-the-time-stepping-driver.md), whose checks
it runs again. The file name follows rule 1 and the form of
[ADR 0891](0891-f594-registration-adr-0509-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-581 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Material::Creep takes an optional Arrhenius factor exp(-Q/(R T)) with the temperature of the point context; at a uniform temperature the uniaxial creep strain equals the closed form with A exp(-Q/(R T)) within 1e-8. solve_in_time takes load and prescribed-displacement histories against time (linear between points) and a uniform temperature; with constant histories it gives the bits of ADR 0489. The relaxation and creep checks of ADR 0485 (R1, C1, C2) run on it with their limits. Materials without the factor keep their bits.

Its gap: "Mutation MU5 (check T > 0 removed from the factor) is caught only by NA2b, added after the run, not by the
registered controls. The case-file key creep = { base, a, n, m, activation } is not added and is the maintainer's call."

The lead's decision of 2026-11-29 (in the brief): ADR 0558's checks are run again on main, with NA2b registered from the
start as MU5's catcher; the case-file key is not this work's; no amendment, as ADRs 0855, 0856 and 0874 did for F-683,
F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR
0558 names as not covered is not this work's.

ADR 0558's clauses are kept: **a0** every limit registered (ADR 0558's, taken here unchanged, and this document); **a1**
`Material::Creep` takes an optional factor `exp(-Q/(R T))` with the temperature of the point context, and at a uniform
temperature the uniaxial creep strain equals `A exp(-Q/(R T)) sigma^n t` within `1e-8`; **a2** the driver takes load and
prescribed-displacement histories (piecewise linear) and a uniform temperature, and with constant histories gives the bits
of ADR 0489; **a3** R1, C1, C2 of ADR 0485 run on it with their limits; **a4** materials without the factor keep their
bits. ADR 0558's readings of the clauses are kept as written there (a2 as the property CH1 of `solve_in_time_with`; a3 as
the ADR 0499 test re-run unchanged, with RA as companion; a4 as B0, the default-bits files and `baseline_hashes`).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0558 in full (the acceptance and its clauses, the
readings, the audit of refusals, arithmetic 1 to 5, the design D1 to D5, the checks A1 to N4, the mutations MU1 to MU8, the
decision rule, the limits not covered, the open questions, amendment 1 (NA2b), Addendum 1 with its numbers and its
remaining questions and roadmap entries); ADR 0891 in full for the form; the head and D2 of
[ADR 0578](0578-f651-registration-arrhenius-creep-factor-non-positive-temperature-control-and-the-nonlinear-transient-integrator.md)
(F-651, which after ADR 0558 added `mat_creep::check_factor_temperature`, called by `solve_in_time_with`); the test files
on main, in full: `crates/rcfd-fem/tests/sa_creep_arrhenius.rs` (555 lines) and
`crates/rcfd-fem/tests/sa_creep_arrhenius_default_bits.rs` (210 lines), and the test
`r1t_c1t_c2t_q2_relaxation_and_creep_by_one_call` of `crates/rcfd-fem/tests/sa_qs_visco.rs` (lines 337 to 394); the
mutation sites on main: in `crates/rcfd-fem/src/mat_creep.rs` `arrhenius_factor` (lines 128 to 142: the check `T > 0` at line
129, the factor at line 134), `check_factor_temperature` (lines 149 to 190, its refusal of no temperature option at line
171), `update` (lines 318 to 352: the factor arm at line 332, the product at line 339); in
`crates/rcfd-fem/src/nonlinear.rs` `solve_in_time_with` (ADR 0558 D3 at line 3609, the call of `check_factor_temperature`
at line 3628, the temperature history at the attempt's end at line 3698) and `Histories::at` (line 3900); ADR 0558's
mutation script `w49i-work/f581-scratch/mutate.py` (for the texts of the mutations; read, not run); the classes of
[the tolerance table](../process/tolerances.md); the check of registrations in `scripts/process_report.py` (`sec_r`); the
list of committed `*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for the test files above); the roadmap
entry of F-581 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0558's measured
number).

## Design

No design of its own. The design is ADR 0558's (D1 to D5); the code is the library on main and the test files on main,
none changed. No new test is written: every clause has a test on main (the table gives each). Three changes from ADR
0558, all fixed here before any run:

1. **MU5's catcher is NA2b** (the test `na2b_a_large_negative_temperature_is_refused`, line 537), registered from the
   start as the lead decided. NA2 stays a check as registered there.
2. **MU8 written against main.** Since ADR 0578 D2, `solve_in_time_with` refuses a factor material without any temperature
   option twice: by ADR 0558 D3 (line 3609) and by `check_factor_temperature` (line 171, reached from line 3628), with the
   same error (`InvalidValue`, key `"temperature"`). ADR 0558's MU8 (D3 alone removed) therefore leaves the refusal in place
   on main, and NA1 (ii), which checks the kind and key of the error, cannot tell it apart: on main it is an equivalent
   mutant of the driver's behaviour. MU8 is registered here as the removal of the driver's up-front refusal of a factor
   material without a temperature, which on main is both lines (the mutation ADR 0558 meant: "the driver's check D3
   removed (the material refusal kept)"). ADR 0558's text of MU8 is run as well, as a record (MU8a) outside the decision
   rule, with its expected outcome written now: not caught. MU4 (which also removes D3) keeps ADR 0558's text; its catcher
   on main is NA1 (i), the material half of the mutation. Taken on the maintainer's standing instruction of 2026-11-11 (take
   the recommendation); the alternative (MU8 as ADR 0558 wrote it, counted in the rule) would register a mutation that
   cannot be caught on main.
3. **N5 narrowed by rule 7.** ADR 0558's N5 was `cargo test -p rcfd-fem --release` (every test binary); rule 7 of version 6
   forbids a whole crate's integration tests to an agent (the lead's push script and the full run make them). N5 here runs
   the files ADR 0558's reading of a4 names: the five default-bits files, `sa_creep.rs`, `sa_qs_visco.rs`, and `--lib`.
   `si_fbar.rs` and `sa_scaffold.rs` (also in ADR 0558's list) are left to the lead's run.

### The tests of the run

- T-A `a1_a2_a3_na4_uniaxial_creep_with_the_factor` (`sa_creep_arrhenius.rs` line 253): A1 (line 256), A2 (line 261), A1e
  (line 274), NA4 (line 287), A3 (line 304).
- T-TA `ta_tangent_with_the_factor_central_differences` (line 315): TA set-up (line 324), TA (line 348).
- T-RA `ra_relaxation_with_the_factor_through_a_motion_history` (line 374): RA (line 406).
- T-CH `ch1_constant_histories_give_the_bits_of_adr_0489` (line 417): CH1 (i), (iv) (line 440), (ii) (line 450), (iii)
  (line 458).
- T-P `p1_na1_na2_na3_no_increment_and_refusals` (line 469): P1 (line 489), NA1 (i) (line 493), NA1 (ii) (line 504), NA2
  (lines 511, 518), NA3 (line 525).
- T-NA2b `na2b_a_large_negative_temperature_is_refused` (line 537): NA2b (lines 543, 549).
- T-N1 `n1_default_bits_of_the_base` (`sa_creep_arrhenius_default_bits.rs` line 110): N1, the 10 digests `EXPECTED` of
  15f1fee9 (assertion line 208).
- T-R1t `r1t_c1t_c2t_q2_relaxation_and_creep_by_one_call` (`sa_qs_visco.rs` line 338): R1t (line 356), C1t (line 364), C2t
  (line 366).

Every test of `sa_creep_arrhenius.rs` and `sa_qs_visco.rs` prints each row with "met" or "MISSED" and asserts once at its
end (`Checks::finish`), so every row of a test is decided by one run unless the computation itself panics (an `unwrap` or
the stress-control `assert!` at line 219), in which case the rows after it in that test are recorded as not decided.

## Checks

The registered runs are, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

- R1: `cargo test --release -p rcfd-fem --test sa_creep_arrhenius --test sa_creep_arrhenius_default_bits --test sa_qs_visco -- --test-threads=1 --nocapture`
  (ADR 0558's registered run, with NA2b in it from the start).
- R2: `cargo test --release -p rcfd-fem --test sa_creep_default_bits --test sa_qs_visco_default_bits --test sa_temp_history_default_bits --test sa_temp_field_default_bits --test si_fbar_default_bits --test sa_creep`,
  `cargo test --release -p rcfd-fem --lib`, `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0558's, unchanged. Estimates are ADR 0558's measured numbers of its registered run (Addendum 1);
margins are limit over estimate.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1 | T-A line 256: material point, uniaxial stress control, `n = 3`, `m = 0`, `sigma = 2e6`, `A f1 = 1e-25`, `T1 = 700 K`, 100 steps of 0.1 s: largest relative error of `eps_c,xx` against `A f1 sigma^n t` | `<= 1e-8` | the acceptance of F-581 (1e-8); ADR 0558 A1 | `5.831e-13` | 1.7e4 | code verification |
| A1e | a1 | T-A line 274: one Hex8, dead traction 0.2 Pa, `solve_in_time` with `temperature(T1)`, `A f1 = 1.25e-9`, 100 steps: the same measure at every point | `<= 1e-8` | the acceptance of F-581 (1e-8); ADR 0558 A1e | `4.515e-10` | 22 | code verification |
| A2 | a1 | T-A line 261: A1 with `m = -0.5` against `A f1 sigma^n t^(1/2)/(1/2)` | `<= 1e-3` | ADR 0558 A2; tolerance table, "Agreement with a closed form" | `1.950e-13` | 5.1e9 | code verification |
| A3 | a1 | T-A line 304: one Hex8, the temperature history `T1 -> T2 = 750 K` at 5 s, 100 steps: largest relative error against `A sigma^n (f1 min(t,5) + f2 max(t-5,0))` | `<= 1e-8` | ADR 0558 A3 (the acceptance's 1e-8) | `1.130e-9` | 8.8 | code verification |
| NA4 | a1 | T-A line 287: the ratio of the final creep strains of A1e at `T2` and `T1` against `f2/f1 = 9.8838` | relative `<= 1e-8` | ADR 0558 NA4 (the acceptance's 1e-8) | `1.346e-9` | 7.4 | code verification |
| TA | a1 | T-TA lines 324, 348: consistent tangent with the factor against central differences, `n = 3, m = 0` and `n = 4, m = -0.5`, `ctx(2, 0.5)` at `T1`, step `1e-10`; set-up creeping | `<= 1e-6`; creeping | ADR 0558 TA | `4.764e-10` | 2.1e3 | code verification |
| RA | a3 | T-RA line 406: relaxation of the factor material held by a motion history, `temperature(T1)`, 800 steps to 10 s, against the closed form | `<= 5e-3` | ADR 0558 RA (ADR 0489 R1) | `1.719e-3` | 2.9 | code verification |
| CH1 | a2 | T-CH lines 440, 450, 458: constant histories against `solve_in_time`, every field of every step, (i) load history, (ii) motion history, (iii) halving step (2 and 2 halvings), (iv) (i) with the factor at `T1` | bits equal | the acceptance of F-581 (the bits of ADR 0489); ADR 0558 CH1; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| R1t | a3 | T-R1t line 356: ADR 0485 R1 by one call of the driver | `<= 1e-10` | the acceptance of F-581 (ADR 0485's limits); ADR 0499 R1t | `4.654e-16` | 2.1e5 | code verification |
| C1t | a3 | T-R1t line 364: ADR 0485 C1 at 20 steps per `tau` | `<= 1e-3` | the acceptance of F-581; ADR 0499 C1t | `1.209e-5` | 83 | solution verification |
| C2t | a3 | T-R1t line 366: observed order of C1t | `>= 1.9` | the acceptance of F-581; ADR 0499 C2t; tolerance table, "Observed order of accuracy" | `1.996` | 1.05 | solution verification |
| P1 | a4 | T-P line 489: the factor material with no increment and at the default context: bits of the material without the factor | bits equal | ADR 0558 P1 (arithmetic 2); tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| NA1 | a1 | T-P lines 493, 504: (i) `update` with an increment and no temperature, key `"temperature"`; (ii) `solve_in_time` of the A1e cube without a temperature, `InvalidValue` key `"temperature"` | refused | ADR 0558 NA1 (D1, D3) | both refused | 1 | code verification |
| NA2 | a1 | T-P lines 511, 518: `update` at `T = 0` and `T = -1 K`, `arrhenius_factor(Q, 1e-3)`: key `"temperature"` | refused | ADR 0558 NA2 (D1) | all three | 1 | code verification |
| NA2b | a1 | T-NA2b lines 543, 549: `update` at `T = -1e10 K` and `arrhenius_factor(Q, -1e10)`: key `"temperature"` | refused | ADR 0558 amendment 1 (NA2b), registered here before the run | both | 1 | code verification |
| NA3 | a1 | T-P line 525: `creep_arrhenius` with activation 0, -1, NaN, inf: key `"activation"` | refused | ADR 0558 NA3 (D1) | all four | 1 | code verification |
| N1 | a4 | T-N1 line 208: the 10 digests of 15f1fee9 | equal | rule 3; ADR 0558 N1 (D5); tolerance table, "Bit-identity of default output" | 10 of 10 | 1 | unchanged default output |
| N5 | a4 | R2: the five default-bits files, `sa_creep.rs`, `rcfd-fem --lib` | pass | rule 3; ADR 0558 N5 (narrowed by rule 7, design item 3) | pass | 1 | unchanged default output |
| N4 | a4 | R2: `baseline_hashes` | pass | rule 3; ADR 0558 N4 | 3 passed, 1 ignored | 1 | unchanged default output |
| B0 | a4 | `git diff e0a28835 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_creep_arrhenius.mutation.patch` | as stated | rule 3 (no library line changes) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the references are closed forms and the
code's own other route).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose tests the run uses and whose `tests/`
gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under
`docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`.
Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are ADR 0558's NA1 to NA4 and NA2b, rows of the table above.

The mutations are ADR 0558's MU1 to MU8, with the texts of its `mutate.py`, written now against main (lines of e0a28835).
The catching checks are ADR 0558's, with MU5's set by the lead and MU4's and MU8's as design item 2 says:

| Id | Mutation (site on main) | Must be caught by |
|---|---|---|
| MU1 | `mat_creep.rs` line 134: the sign of the exponent flipped (`exp(+Q/(R T))`) | at least one of A1, A1e, NA4 |
| MU2 | `mat_creep.rs` line 339: the factor dropped (`a_t = a`, the factor still computed) | at least one of A1, A1e, A3, NA4 |
| MU3 | `mat_creep.rs` line 134: `R` replaced by `8.314` | A1 |
| MU4 | `mat_creep.rs` line 332: a missing temperature taken as factor 1 (the arm guarded by `point.temperature.is_some()`), and `nonlinear.rs` line 3609 (D3) `if false` | NA1 (i) |
| MU5 (committed, rule 16) | `mat_creep.rs` line 129: the check `T > 0` removed (`if !temperature.is_finite()`) | NA2b |
| MU6 | `nonlinear.rs` line 3698: the temperature history taken at `t - h` (the attempt's start) | A3 |
| MU7 | `nonlinear.rs` line 3900: the load histories ignored at `t = 0` (the condition `self.loads.is_empty()` widened by "or `t == 0.0`") | CH1 (i) or (iv) |
| MU8 | `nonlinear.rs` line 3609 (D3) and `mat_creep.rs` line 171 (the no-option refusal of `check_factor_temperature`), each `if false` | NA1 (ii) |
| MU8a (record, not in the rule) | `nonlinear.rs` line 3609 (D3) alone `if false`, ADR 0558's text | expected not caught (design item 2) |

MU5 is committed as `crates/rcfd-fem/tests/sa_creep_arrhenius.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_creep_arrhenius na2b_a_large_negative_temperature_is_refused`.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository, by exact text replacement (each old text checked to occur once),
the source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the
copy shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs once
`cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_creep_arrhenius --no-fail-fast -- --test-threads=1 --nocapture`
(every catching check is in that file). MU5 is applied by `git apply` of the committed patch and its first line's command
is run in the copy as well. A mutation is caught by a check if the check's row prints MISSED, or if the computation of the
row panics (the row's test fails there). The mutant binaries are deleted before any unpatched run in that target. MU0, the
copy without a mutation, is run first in the same way and must pass. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 1; 95000

(Expected done: the library and the test files are those of ADR 0558's runs, which met every check, and NA2b caught MU5
there; ADR 0578 changed `mat_creep.rs` and `solve_in_time_with` after ADR 0558 but kept every refusal, so the numbers
should be unchanged. No further registration, no heavy run (the mutation builds rebuild `rcfd-fem` nine times in one
copy). One question for the maintainer: the case-file key, carried as out of scope. Bytes to read: the brief's reading
list 47549, the test files and sites about 45000.)

## Decision rule

- **done** for F-581: every row of the table (A1 to B0) holds in its single registered run, with no amendment of this
  registration; the defaults are bit-identical (N1, N4, N5, P1, CH1, B0); and each of MU1 to MU8 is caught by the check or
  one of the checks it must be caught by (MU5 by NA2b). MU8a is a record and does not enter the rule.
- **partial**: otherwise, with the test files built and the default bits unchanged: a check missed (recorded as a miss with
  its number and cause; by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an
  amendment, and the item stays partial), a check met only after an amendment, a check not run or not decided, or a
  mutation not caught by a check it must be caught by.
- **todo**: the test files do not build or a default bit (N1, N4, N5, B0) changes.

## What is not covered

- What ADR 0558 lists under "Limits (not covered)": one activation energy, no threshold or `sinh` law, isotropic base,
  `n >= 1`; the temperature held over a step; only the quasi-static driver and the material point are checked (the
  integrator is ADR 0578's); no case-file key; no material data.
- ADR 0558's remaining questions 2 (the case-file key) and 3 (the nonlinear transient integrator, since answered by F-651,
  ADR 0578) are not this work's. Its question 1 (re-registration for done) is what the lead decided and this registration
  answers.
- `si_fbar.rs`, `sa_scaffold.rs` and the rest of `rcfd-fem`'s integration tests (rule 7; the lead's run).

## Addendum 1: results (2026-11-30)

Commits: the registration 0b560788 (alone); the committed mutation MU5, 8fbc70c5 (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. The registered runs, made once each, at
8fbc70c5 (logs in `f581-creep-temperature-factor-unamended-scratch`): R1 (`run_r1.log`) `sa_creep_arrhenius` 6 passed,
`sa_creep_arrhenius_default_bits` 1 passed, `sa_qs_visco` 6 passed; R2 (`run_r2.log`) passed. Every number below is the one
those runs printed; each equals ADR 0558's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 (a1) | `<= 1e-8` | 5.831e-13 | yes |
| A1e (a1) | `<= 1e-8` | 4.515e-10 | yes |
| A2 | `<= 1e-3` | 1.950e-13 | yes |
| A3 | `<= 1e-8` | 1.130e-9 | yes |
| NA4 | `<= 1e-8` | 1.346e-9 (ratio 9.8838488885 against 9.8838489018) | yes |
| TA | `<= 1e-6`; creeping | 4.764e-10 (n = 3, 3 local iterations) and 3.956e-10 (n = 4, 9 local iterations), both creeping | yes |
| RA (a3) | `<= 5e-3` | 1.719e-3 (S_xx(10 s)/S_xx(0) = 0.3017) | yes |
| CH1 (a2) | bits equal | (i), (ii), (iii) with 2 and 2 halvings, (iv): all equal | yes |
| R1t (a3) | `<= 1e-10` | 4.654e-16 (808 point values) | yes |
| C1t (a3) | `<= 1e-3` | 1.209e-5 | yes |
| C2t (a3) | `>= 1.9` | 1.996 | yes |
| P1 (a4) | bits equal | equal, equal | yes |
| NA1 | refused | (i) key temperature; (ii) `InvalidValue` key temperature (the message of ADR 0558 D3) | yes |
| NA2 | refused | `T = 0`, `T = -1 K`, underflow at `1e-3 K`: key temperature | yes |
| NA2b | refused | `update` and `arrhenius_factor` at `T = -1e10 K`: key temperature | yes |
| NA3 | refused | activation 0, -1, NaN, inf: key activation | yes |
| N1 (a4) | 10 of 10 | 10 digests equal to `EXPECTED` of 15f1fee9 | yes |
| N5 (a4) | pass | `sa_creep_default_bits`, `sa_qs_visco_default_bits`, `sa_temp_history_default_bits`, `sa_temp_field_default_bits`, `si_fbar_default_bits` 1 passed each; `sa_creep` 9 passed; `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| N4 (a4) | pass | `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| B0 | as stated | `git diff e0a28835 --stat -- crates`: the patch file only (14 lines) | yes |

`python scripts/fmt_check.py rcfd-fem` (386 files in 10 batches): exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: exit 0. `cargo test -p rcfd-cli --release --test docs_site`: 2 passed (run before this
addendum, which adds no link). All 109 committed `*.mutation.patch` files under `crates/` apply to the branch head
(`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 8fbc70c5 made a git repository, `mutate.py` in the scratch folder, target
`target/mutation` in the copy, log `mutations.log`; each entry shows the `git diff --stat` of its mutant, the `Compiling`
of `rcfd-fem`, and an empty diff after the restore; every mutant compiled; each ran once; MU0 passed 6 of 6; the copy's
`target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 sign of the exponent | one of A1, A1e, NA4 | A1 (its computation panics: `update` fails in the stress control, line 214); also CH1 (iv), RA, TA | yes |
| MU2 factor dropped | one of A1, A1e, A3, NA4 | A1 (the same panic, line 214); also CH1 (iv), RA | yes |
| MU3 `R = 8.314` | A1 | A1 1.910e-3; also A2, A1e, A3 1.910e-3, NA4 1.275e-4 | yes |
| MU4 missing temperature as factor 1, D3 removed | NA1 (i) | NA1 (i) (accepted); NA1 (ii) still met (ADR 0578 D2) | yes |
| MU5 `T > 0` removed (committed) | NA2b | NA2b both rows (`arrhenius_factor(Q, -1e10) = 1.0000024`); NA2 met; the patch's own command failed in the copy (exit 101) | yes |
| MU6 temperature history at the attempt's start | A3 | A3 1.484e-1 | yes |
| MU7 load histories ignored at `t = 0` | CH1 (i) or (iv) | CH1 (i) and (iv) | yes |
| MU8 the driver's up-front refusal removed (both lines) | NA1 (ii) | NA1 (ii): a `Solver` error after 5 halvings instead | yes |
| MU8a D3 alone removed (record) | expected not caught | not caught: refused by `check_factor_temperature` with the same key (exit 0) | as expected |

**Deviations.** None from the registered runs. The three changes from ADR 0558 (MU5's catcher, MU8 against main, N5 by rule
7) were registered before any run.

What was not run: `si_fbar.rs`, `sa_scaffold.rs` and the rest of `rcfd-fem`'s integration tests (rule 7, as registered).

Size (actual): done; 0; 0; 1; 100000

**Decision by the registered rule: done.** Every row A1 to B0 holds in its single registered run, with no amendment of
this registration; the defaults are bit-identical (N1, N4, N5, P1, CH1, B0); each of MU1 to MU8 is caught by a check it
must be caught by (MU5 by NA2b).

### Open questions for the maintainer

1. **The case-file key** `creep = { base, a, n, m, activation }` (ADR 0558 remaining question 2, in F-581's gap), outside
   this work as the brief says. Options: (a) a new item that adds it with the quasi-static time study of ADR 0499
   remaining question 1; (b) leave the factor to the library API. Recommendation: (a), so the gap's second sentence moves to
   an item of its own when F-581 is set done.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0896, 2026-11-30, done: ADR 0558's checks run again on main as registered, with NA2b registered from the start as the catcher of mutation MU5 and no amendment, no change of library or test; uniaxial creep with the factor within 5.8e-13 at the material point and 4.5e-10 on one Hex8 by the driver (limit 1e-8), a temperature step within 1.1e-9, constant histories bit-equal to solve_in_time in four set-ups, ADR 0485 R1, C1, C2 on the driver at 4.7e-16, 1.21e-5 and order 1.996; ten default digests, the default-bits files and baseline_hashes unchanged; eight of eight mutations caught (MU5 by NA2b, committed as a patch; MU8 written against main, where ADR 0578 duplicates the D3 refusal).

> Follow-up proposed: "Case-file key for Arrhenius creep". Deps F-581. Acceptance: Every limit not stated here is registered in the ADR before the run. A case file key creep = { base, a, n, m, activation } builds Material::creep_arrhenius (and Material::creep without activation), refuses a non-positive or non-finite activation with the key activation, and a one-element case run by the quasi-static time study reproduces the library run of ADR 0558 A1e bit for bit; files without the key keep their bits.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the open question: option (a). F-1014 is the case-file key for Arrhenius creep.

Merged at c644694b.
