# ADR 0930: F-681 registration: ADR 0609's checks of the inertia-term reference on the energy-momentum step, run as registered with no amendment and with ADR 0625's off-rest control in place of the control from rest

Status: **REGISTERED 2026-11-30, written before any code of F-681 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from the Addendum 1 of ADR 0609 and of ADR 0625, not measured again. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f681-inertia-reference-unamended.md`
([the brief](briefs/f681-inertia-reference-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f681-inertia-reference-unamended`, at the brief's commit
f6abff3f (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f681-inertia-reference-unamended-scratch`. This is a further registration of roadmap item
F-681; its parent is
[ADR 0609](0609-f681-registration-the-inertia-term-residual-reference-on-the-energy-momentum-step.md), whose checks it
runs again, and the negative control it registers from the start in place of ADR 0609's NZ is that of
[ADR 0625](0625-f691-registration-a-negative-control-of-the-energy-momentum-inertia-term-reference-off-rest.md) (F-691,
done).

## The item and the lead's decision

The acceptance of F-681 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. ResidualReference::InertiaTerms taken by the energy-momentum step with the products of its midpoint inertia force; a free vibration of a solid without external load over a registered number of periods at the default tolerance with no step rejected at a rounding floor and the energy conserved within a registered limit; the default bits unchanged.

Its gap: "Acceptance numbers are met; the known miss is that the negative control of a step from rest at h/1024
converged with the driver reference (1.6e-11), so it did not separate. A control off rest is supplied by F-691; what
remains is the partial status of this item."

The lead's decision of 2026-11-29 (in the brief): ADR 0609's checks are run again on main, with ADR 0609's rows as it
registered them, limits unchanged, and with ADR 0625's off-rest control registered from the start in place of the control
from rest (NZ); any mutation registered as not caught is declared before the run, and there is no amendment, as ADRs
0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the
recommended option always). ADR 0609's clauses are kept: **c0** every limit registered; **c1** `InertiaTerms` taken by the
energy-momentum step with the products of its midpoint inertia force; **c2** a free vibration of a solid without external
load over a registered number of periods at the default tolerance with no step rejected at a rounding floor, read by ADR
0609 as two runs, both required (V, the clamped Hex8 cantilever over 100 periods of its first mode, and S, the free
spinning bar of ADR 0514 over ten turns), with negative controls that show the rounding floor is real on this step;
**c3** the energy conserved within a registered limit; **c4** the default bits unchanged. Scope ADR 0609 names as not
covered (its "Limits") is not this work's.

The replacement of NZ: ADR 0609's NZ (the step from rest at `h_f = T_1/40960` with `Driver`) is held on main as the
ignored record `fz_nz_a_step_at_the_zero_crossing_known_miss` of `sa_emc_inertia_reference.rs` (line 180). By rule 2 it
stays an ignored record and is not run here. In its place stand N1 and N1b of ADR 0625 (the step centred on a zero
crossing at `h_c = T_1/2621440`, refused with `Driver` after the 5 halvings at the rounding floor), with ADR 0625's C1 (the
same step converging with `InertiaTerms`), which is the positive half of that control. FZ (the inertia-term half of NZ's
step) stays, as the active test `fz_a_step_at_the_zero_crossing`.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0609 in full (the clauses and readings, "The floor",
D1 to D3, the checks RT1, FZ, NZ, S, NS, V1, V, DB1 to DB3, the mutations MU1 to MU6, the decision rule, Limits, Addendum
1 with the NZ diagnosis, the remaining questions and roadmap entries); ADR 0625 in full (the off-rest floor, the checks C1,
N1, N1b, DB, DZ, the mutations, Addendum 1, which records every row met and MU1, MU2, MU4, MU5 caught, MU3 not caught as
registered); ADR 0924 for the form; the test files on main `crates/rcfd-fem/tests/sa_emc_inertia_reference.rs` in full
(545 lines) and `crates/rcfd-fem/tests/sa_emc_inertia_reference_off_rest.rs` (lines 1 to 20 and 95 to 236: the header,
`cantilever`, `emc`, `h_c`, `centred_start`, `number_after` and the three tests); in
`crates/rcfd-fem/tests/sa_nl_inertia_reference.rs` the list of tests and their ignore lines (lines 161 to 334: FT1/NC1 an
ignored record since ADR 0604, RF1 ignored by ADR 0609 D3, NT3 heavy); the library at the sites of the mutations on main:
`crates/rcfd-fem/src/nl_transient/emc.rs` (`substep`, lines 302 to 400, the function at line 304: `ci` at line 324, the products of the start at
lines 325 to 336, the products of the iterate and `reference.max(r1)` at lines 357 to 364, the acceptance test at line
371) and `crates/rcfd-fem/src/nl_transient.rs` (`ResidualReference` lines 88 to 102, the field `residual_reference` line
133, `invalid` line 397, `Integrator::new` lines 607 to 640, with the line 624 comment where the refusal of ADR 0603 D2
was); `verify_patch` of `scripts/push_main.py`; the list of committed `*.mutation.patch` files under
`crates/rcfd-fem/tests/` (none beside either test file of this item); the registration lint of
`scripts/process_report.py` (`checks_table`, `sec_r`); the roadmap entries of F-681 and F-691 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over the measured number of
ADR 0609 or ADR 0625, or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0609 D1 and D2 (the products of the midpoint inertia and damping force in the
reference of each iterate of `emc::substep`, opt-in by `ResidualReference::InertiaTerms`; the refusal of ADR 0603 D2
lifted) and D3 (the superseded RF1 record), and for the control ADR 0625's set-up (the cantilever started at
`u_0 = -(h_c/2) v_0`). The code is the library on main and the test files on main, none changed. No new test is written:
every clause of the acceptance has a test on main (the table below gives the assertion of each).

### The tests of the run

In `sa_emc_inertia_reference.rs` (ADR 0609), every active test:

- T-RT1 `rt1_inertia_terms_taken_by_the_energy_momentum_step` (line 122): RT1.
- T-FZ `fz_a_step_at_the_zero_crossing` (line 141): FZ.
- T-V1 `v1_one_period_of_the_cantilever` (line 272): V1.
- T-S `s_ns_spinning_bar_ten_turns_at_the_default_tolerance` (line 406): S, NS.
- T-DB1 `db1_default_energy_momentum_bits` (line 529) and T-DB2 `db2_explicit_driver_reference_bits` (line 537): DB1, DB2.

and the heavy record T-V `v_cantilever_100_periods_inertia_term_reference` (line 292, `#[ignore]` as a heavy registered
record), run once alone with `--ignored --exact`: V. The record `fz_nz_a_step_at_the_zero_crossing_known_miss` is not run.

In `sa_emc_inertia_reference_off_rest.rs` (ADR 0625), every test:

- T-C1 `c1_the_centred_step_converges_with_the_inertia_term_reference` (line 137): C1.
- T-N1 `n1_the_centred_step_refused_with_the_driver_reference` (line 176): N1, N1b.
- T-DZ `dz_the_step_from_rest_at_h_c_with_the_driver_reference_diagnostic` (line 220): DZ, a diagnostic that asserts
  nothing; recorded, not in the decision rule.

Each row prints its number and `met` or `MISSED` (`Checks::at_most`, `holds`, and in the second file `above`) before the
test's one assertion (`Checks::finish`), so the miss of a row does not hide the others of its test.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-fem --release --test sa_emc_inertia_reference --test sa_emc_inertia_reference_off_rest --
   --test-threads=1 --nocapture` (RT1, FZ, V1, S, NS, DB1, DB2, C1, N1, N1b, DZ),
2. `cargo test -p rcfd-fem --release --test sa_emc_inertia_reference -- v_cantilever_100_periods_inertia_term_reference
   --exact --ignored --nocapture` (V),
3. `cargo test -p rcfd-fem --release --test sa_emc --test sa_emc_default_bits --test sa_dg --test sa_dg_default_bits
   --test sa_dgm --test sa_dgm_default_bits --test sa_nl_inertia_reference --test sa_nl_transient --test
   sa_nl_rounding_floor` and `cargo test -p rcfd-fem --release --lib` (DB3),
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B1) and `git diff f6abff3f --stat -- crates` (S3).

Every limit is ADR 0609's (for C1, N1, N1b ADR 0625's), unchanged. Estimates are the measured numbers of ADR 0609's
registered run (its Addendum 1) and, for C1, N1, N1b, of ADR 0625's (its Addendum 1); margins are limit over estimate, or
estimate over limit for a lower bound, and 1 for a check that holds or not. A bar written `abs(...)` below is the absolute
value. The line is that of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| RT1 | c1 | `Integrator::new` of the cantilever with `.energy_momentum().residual_reference(InertiaTerms)` and with `Driver` (T-RT1, lines 131, 132) | both `Ok` | the acceptance of F-681 ("taken by the energy-momentum step"); ADR 0609 RT1 | both `Ok` | 1 | code verification |
| FZ | c1 | the cantilever, one step from `u_0 = 0` at `h_f = 1/(40 f_1 1024)`, `InertiaTerms`, defaults: halvings (T-FZ line 156); final relative residual (line 161); `max abs(u_1 - h_f v_0/(1 + (omega_1 h_f)^2/4)) / max abs(h_f v_0)` (line 166) | 0; `<= 1e-10`; `<= 1e-8` | ADR 0609 FZ | 0; `2.25e-16`; `5.32e-9` | 1; 4.4e5; 1.9 | code verification |
| S | c2, c3 | the spinning bar, `NlTransientOptions::new(0.01).energy_momentum().residual_reference(InertiaTerms)`, defaults, 1000 steps (ten turns): every step `Ok` (T-S line 438); total halvings (439); largest final relative residual (440); `max abs(P_n - P_0)/abs(P_0)` (442); `max abs(J_n - J_0)/abs(J_0)` (443); `max abs(E_n - E_0)/abs(E_0)` (444) | 1000 `Ok`; 0; `<= 1e-10`; `<= 1e-10`; `<= 1e-6`; `<= 1e-6` | the acceptance of F-681 (the default tolerance `1e-10`, no step rejected); ADR 0609 S (the conservation limits) | 1000 `Ok`; 0; `9.99e-11`; `1.83e-13`; `3.44e-13`; `5.59e-14` | 1; 1; 1.0; 546; 2.9e6; 1.8e7 | code verification |
| NS | c2 (negative control) | the same first step with `Driver` (T-S lines 449, 454) | refused, `FemError::Solver { solver: "nl_transient" }` | ADR 0609 NS | refused after 5 halvings, `1.29e-10` at `h/32` | 1 | code verification |
| V1 | c2, c3 | the cantilever at `h = 1/(40 f_1)`, `InertiaTerms`, defaults, 40 steps (one period): every step `Ok` (T-V1 line 275); halvings (280); `max abs(H_n - H_0)/H_0` (281) | 40 `Ok`; 0; `<= 1e-6` | ADR 0609 V1 | 40 `Ok`; 0; `1.46e-13` | 1; 1; 6.8e6 | code verification |
| V | c2, c3 | the same over 4000 steps (100 periods of the first mode): every step `Ok` (T-V line 297); total halvings (302); largest final relative residual (303); `max abs(H_n - H_0)/H_0` (304) | 4000 `Ok`; 0; `<= 1e-10`; `<= 1e-6` | the acceptance of F-681; ADR 0609 V (100 periods, the energy limit) | 4000 `Ok`; 0; `9.9996e-11`; `1.13e-11` | 1; 1; 1.0; 8.8e4 | code verification |
| C1 | c2 (positive half of the control) | the cantilever, one step centred on a zero crossing (`u_0 = -(h_c/2) v_0`) at `h_c = T_1/2621440`, `InertiaTerms`: converges (T-C1 line 152); halvings (153); final relative residual (158); `max abs(u_1 + u_0)/max abs(h_c v_0)` (162); `max abs(v_1 - v_0)/max abs(v_0)` (164); `abs(H_1 - H_0)/H_0` (166) | `Ok`; 0; `<= 1e-10`; `<= 1e-8`; `<= 1e-8`; `<= 1e-8` | ADR 0625 C1 | `Ok`; 0; `2.09e-17`; `1.07e-14`; `2.17e-14`; `2.02e-16` | 1; 1; 4.8e6; 9.3e5; 4.6e5; 5.0e7 | code verification |
| N1 | c2 (negative control, in place of NZ) | the same step with `Driver` (T-N1 line 197) | refused, `FemError::Solver { solver: "nl_transient" }`, the message naming "after 5 halvings" | ADR 0625 N1 | refused after 5 halvings | 1 | code verification |
| N1b | c2 (the floor) | the last level's relative residual (T-N1 line 202) and energy ratio (line 207) read from N1's message | `> 1e-10`; `<= 1e-20` | ADR 0625 N1b | `2.31e-5`; `1.31e-31` | 2.3e5; 7.6e10 | code verification |
| DB1 | c4 | the default energy-momentum runs (the spinning bar at residual `1e-7`, 20 steps; the cantilever at `h = 1/(40 f_1)`, 40 steps): FNV-1a 64 of `u`, `v`, `a` against the hashes recorded on the library before F-681 (T-DB1, lines 512, 517) | equal, both | the acceptance of F-681 ("the default bits unchanged"); ADR 0609 DB1 | equal, both | 1 | unchanged default output |
| DB2 | c4 | the same with `.residual_reference(Driver)` explicitly (T-DB2) | equal to DB1's record | ADR 0609 DB2 | equal, both | 1 | unchanged default output |
| DB3 | c4 | the existing tests unedited and passing: `sa_emc`, `sa_emc_default_bits`, `sa_dg`, `sa_dg_default_bits`, `sa_dgm`, `sa_dgm_default_bits`, `sa_nl_inertia_reference`, `sa_nl_transient`, `sa_nl_rounding_floor`, and `rcfd-fem --lib` | 0 failed (ignored records stay ignored) | ADR 0609 DB3; rule 3 | 0 failed | 1 | unchanged default output |
| S3 | c4 | `git diff f6abff3f --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_emc_inertia_reference_off_rest.mutation.patch` | as stated | rule 3 (no library change here); the brief | as stated | 1 | unchanged default output |
| B1 | c4 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | ADR 0609 DB3; rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. The margins of about 1.0 of S's and V's
largest final residual are not a risk of a miss: a step is accepted only when its relative residual is at most the
tolerance (`emc.rs` line 371), so the row holds whenever every step is accepted, which the rows before it check.

DB3 differs from ADR 0609's run in one respect, recorded here: at ADR 0609's run, `sa_nl_inertia_reference`'s
`ft1_nc1_a_step_at_the_zero_crossing` failed (F-631's NC1, accepted at F-571's rounding bound since ADR 0604); on main it
is an ignored record (line 189, the ignore of ADR 0604 amendment 1), so it is not run. `rcfd-fem --lib` is added by rule
7; ADR 0609 did not name it. Nothing else of ADR 0609's run is changed.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), both before the registered run;
`cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check
docs/roadmap/proposals/0930-F-681.json` and `python scripts/process_report.py --check`. Each is made once; an output already
shown is not made again.

## Negative controls and planned mutations

The controls are NS (ADR 0609's, on the spinning bar) and N1 with N1b (ADR 0625's, off rest, in place of NZ). DZ is
ADR 0625's diagnostic and is recorded only.

The mutations are ADR 0609's six, written now against main (line numbers of f6abff3f). "Caught" means at least one of the
rows named fails in the mutant's run (prints `MISSED`, or its integrator or solve panics so that its test fails at that
row). The catchers are ADR 0609's, with ADR 0625's C1 and N1 added where ADR 0625's run recorded them catching the same
mutation (its Addendum 1).

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed, rule 16) | `R1` not taken with `InertiaTerms`: `reference = reference.max(r1);` replaced by `let _ = r1;` (`emc.rs` line 363) | S, C1 (FZ registered by ADR 0609 but not expected: at `h_f` the present reference converges, as NZ did) |
| MU2 | the products without their factors: `ci *` and `2.0 / h *` replaced by `1.0 *` and `/ h` by `/ 1.0` in the products of the start (lines 329, 330, 332) and of the iterate (lines 359, 361); the factor `ci` of the inertia force itself (line 324, used at line 344) unchanged | S, C1 |
| MU3 | only the velocity product kept: the start's `t` is `2.0 / h * norm(M v)` alone (lines 329 to 333) and `r1 = t` for the iterate (lines 359 to 362) | S (ADR 0609: 3119 halvings); not C1 (ADR 0625: the velocity product is the largest there) |
| MU4 | `R1` taken also with `Driver`: the `Driver => None` arm (line 327) joined to the `InertiaTerms` arm | NS, N1, DB1, DB2 |
| MU5 | the refusal of ADR 0603 D2 restored: at line 624 of `nl_transient.rs`, `Integrator::new` returns `invalid("nl_transient", ..)` when `options.step == StepKind::EnergyMomentum` and the reference is `InertiaTerms` | RT1 (and C1, FZ, S, V1, which unwrap the integrator) |
| MU6 | the damping products dropped (lines 331 to 333 and 360 to 362) | declared not caught before the run: no check of the acceptance has damping (ADR 0609 MU6 "none expected", met as not caught in its run); not in the decision rule |

MU1 is committed as `crates/rcfd-fem/tests/sa_emc_inertia_reference_off_rest.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_emc_inertia_reference_off_rest
c1_the_centred_step_converges_with_the_inertia_term_reference`. That test exists, is not ignored, runs one step in well
under a second, and its step passes through line 363 (the cantilever with `InertiaTerms` on the energy-momentum step):
with the reference left `R0` the step is refused as N1 is (ADR 0625 MU1).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run, the source
restored before the next, all built in the copy's `target/mutation`. For each, `sa_emc_inertia_reference` and
`sa_emc_inertia_reference_off_rest` are run once with `--no-fail-fast -- --test-threads=1 --nocapture`; the rows that
print `MISSED` and the panics are recorded. MU1 is applied in the copy by `git apply` of the committed patch and its
first line's command run there as well. A mutant that does not compile is not a run and is reported as such. Separately,
every committed `*.mutation.patch` file is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 160000

(Expected done: the library and the test files are those of ADR 0609's and ADR 0625's runs, which met every row named here;
the one miss of ADR 0609, NZ, is replaced by ADR 0625's N1 as the lead decided. No further registration. No heavy run: V
took 47 s in ADR 0609's run, the rest are one-step or short runs; the mutation builds rebuild `rcfd-fem` in one copy. No
question for the maintainer expected beyond the scope note on MU6. Bytes to read: the brief's 42135 plus ADR 0625, ADR
0924, the two test files and the library sites, about 160000.)

## Decision rule

- **done** for F-681: every clause (c1 to c4: every row RT1, FZ, S, V1, V, C1, DB1, DB2, DB3, S3, B1, and every control
  NS, N1, N1b as expected) holds in its registered run, with no amendment of this registration; the defaults are
  bit-identical (DB1 to DB3, S3, B1); each of MU1 to MU5 is caught by at least one of the rows it must be caught by; fmt
  and clippy clean. DZ and MU6 do not enter.
- **partial**: otherwise, with RT1, FZ and the default rows met: a row or control missed (recorded as a miss with its
  number and its cause; by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an
  amendment, and the item stays partial), a row met only after an amendment, a row not run, or one of MU1 to MU5 not
  caught by a row it must be caught by.
- **todo**: DB1, DB2, DB3, S3 or B1 missed (the default bits changed), RT1 or FZ missed, or the test files could not be
  run.

## What is not covered

- What ADR 0609 lists under "Limits": the damping products are not checked (MU6); the neo-Hookean and F-425 materials of
  the step are not run with the reference; the internal-force rounding under rotation is not reduced; no rounding bound on
  the energy-momentum step; `R1` grows with a rigid drift; the option is not in the case schema, CLI or MCP.
- What ADR 0625 lists under its limits (one model, one mode, one step size far below practice).
- ADR 0609's NZ record and ADR 0603's FT1/NC1 and RF1 records are not run (rule 2); the heavy record NT3 of
  `sa_nl_inertia_reference.rs` is not run (not F-681's).
- ADR 0609's remaining questions 2 (a rounding bound on the step) and 3 (the default) are not this work's.

## Addendum 1: results (2026-11-30)

Runs, each once, release profile, `CARGO_TARGET_DIR` the scratch folder's `target`, `CARGO_BUILD_JOBS=8`: the
registration committed alone (8e2d0718); the committed mutation patch (ec5403be, no other file); `python
scripts/fmt_check.py rcfd-fem` (exit 0) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (exit 0,
`clippy.log`) before the run; the registered run at ec5403be by one script `run.sh` (logs `run1.log`, `run2-v.log`,
`run3-db3.log`, `run3-lib.log`, `run4-b1.log`, `run4-s3.log`); the mutations on a `git archive` copy of ec5403be with its
own `target/mutation` (`mutate.py`, `MU1.log` to `MU6.log`, `patch-mu1.log`). No library or test line changed.

Measured: `f_1 = 5.330987204 Hz`, `h_c = 7.1557e-8 s`, `omega_1 h_c = 2.3968e-6`.

| Check | Limit | Measured | Met |
|---|---|---|---|
| RT1 `InertiaTerms`; `Driver` | both `Ok` | both `Ok` | yes |
| FZ halvings; final residual; first step against the linear midpoint step | 0; `<= 1e-10`; `<= 1e-8` | 0 (2 iterations); `2.251e-16`; `5.317e-9` | yes |
| S 1000 steps; halvings; largest final residual | 1000 `Ok`; 0; `<= 1e-10` | 1000 `Ok`; 0 (6963 iterations); `9.990e-11` | yes |
| S dP; dJ; dE | `<= 1e-10`; `<= 1e-6`; `<= 1e-6` | `1.827e-13`; `3.440e-13`; `5.589e-14` | yes |
| NS `Driver` refused at step 1 | refused (`nl_transient`) | refused after 5 halvings, relative residual `1.287e-10`, energy ratio `1.35e-28` | yes |
| V1 40 steps; halvings; energy | 40 `Ok`; 0; `<= 1e-6` | 40 `Ok`; 0; `1.456e-13` | yes |
| V 4000 steps; halvings; largest final residual; energy | 4000 `Ok`; 0; `<= 1e-10`; `<= 1e-6` | 4000 `Ok`; 0 (18015 iterations); `9.9996e-11`; `1.127e-11` (221.4 s) | yes |
| C1 converges; halvings; final residual | `Ok`; 0; `<= 1e-10` | `Ok`; 0 (2 iterations); `2.089e-17` | yes |
| C1 `u_1 + u_0`; `v_1 - v_0`; energy | `<= 1e-8` each | `1.071e-14`; `2.174e-14`; `2.016e-16` | yes |
| N1 `Driver` refused, "after 5 halvings" | refused | refused after 5 halvings | yes |
| N1b last level relative residual; energy ratio | `> 1e-10`; `<= 1e-20` | `2.307e-5`; `1.309e-31` | yes |
| DB1 default hashes | equal to the record | `0xfe094c8e3a145311`, `0xcd910d4f0b77ec56`, equal | yes |
| DB2 explicit `Driver` | equal | equal, both | yes |
| DB3 the nine test files; `rcfd-fem --lib` | 0 failed | `sa_dg` 8 passed 1 ignored, `sa_dg_default_bits` 1, `sa_dgm` 9 passed 1 ignored, `sa_dgm_default_bits` 1, `sa_emc` 10 passed 2 ignored, `sa_emc_default_bits` 1, `sa_nl_inertia_reference` 3 passed 3 ignored, `sa_nl_rounding_floor` 1 passed 1 ignored, `sa_nl_transient` 7 passed 6 ignored; `--lib` 17 passed 1 ignored; 0 failed | yes |
| S3 `git diff f6abff3f --stat -- crates` | only the patch | only `sa_emc_inertia_reference_off_rest.mutation.patch` (14 lines) | yes |
| B1 `baseline_hashes` | pass | 3 passed, 1 ignored | yes |
| DZ (diagnostic) | recorded | refused after 5 halvings, last level `9.994e-5`, energy ratio `1.73e-33` (as ADR 0625) | recorded |

Every number equals ADR 0609's and ADR 0625's to the digits they recorded (the library and tests are unchanged).

**Mutations** (each mutant compiled; `git diff --stat` before each run showed the one mutated file, and empty after the
restore):

| Id | Caught by |
|---|---|
| MU1 `R1` not taken | S (step 1 refused, `1.287e-10`) and C1 (refused after 5 halvings, `2.307e-5`); the committed patch's own command fails as expected (`patch-mu1.log`, exit 101) |
| MU2 the products without their factors | S (step 1 refused) and C1 (refused, last level `2.107e-7`) |
| MU3 only the velocity product | S (3119 halvings); not C1, as registered |
| MU4 `R1` also with `Driver` | NS (converges, `2.269e-11`), N1 and N1b (converge, `2.089e-17`), DB1 and DB2 (spinning bar hash `0xd5d7ab9162cc0137`) |
| MU5 the refusal restored | RT1 (refused, key `nl_transient`), and FZ, S, V1, C1 (the integrator unwrapped) |
| MU6 the damping products dropped | not caught, as declared before the run |

MU1 to MU5 caught by rows they had to be caught by; MU6 not caught, as declared. All 172 committed `*.mutation.patch`
files of the repository apply to ec5403be (`git apply --check`).

**Deviations:** none from the registration. The first test file took 108 s and V 221 s (ADR 0609: 47 s) because the
mutation builds ran on the machine at the same time; no limit is a time. **Not run:** the ignored records named under
"What is not covered", as registered.

**Actual size:** Size (actual): done; 0; 1; 1; 165000 (V ran above two minutes under load; one question, on MU6, below).

**Decision by the registered rule: done.** Every row RT1, FZ, S, V1, V, C1, DB1, DB2, DB3, S3, B1 and every control NS,
N1, N1b as expected, in the registered run with no amendment; the default bits unchanged; MU1 to MU5 caught; fmt and
clippy clean.

## Open questions for the maintainer

1. **MU6, the damping products.** The products `C u_{n+1}/h` and `C u_n/h` of D1 are not reached by any check of the
   acceptance (it has no damping), so dropping them is not caught; this registration declared that before the run, as
   ADR 0609 did. Options: (a) leave it as a declared limit of F-681; (b) a follow-up item with a damped energy-momentum
   check of the reference. Recommendation (a): damping is outside F-681's acceptance and the products are by the same
   code path as the others; a damped check belongs with a damped use of the step when one is asked for. A scope
   question, so not taken here (rule 6).

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0930, 2026-11-30, done: ADR 0609's checks run again on main as registered, with ADR 0625's off-rest control in place of the control from rest, no amendment and no change of library or test; the energy-momentum step takes ResidualReference::InertiaTerms; at the default tolerance the cantilever runs 100 periods (4000 steps, 0 halvings, energy 1.13e-11, limit 1e-6) and the spinning bar ten turns (1000 steps, 0 halvings, energy 5.6e-14), where the driver reference is refused at the floor on the bar (1.29e-10) and on the centred step off rest (2.31e-5); default bits unchanged (DB1, DB2, baseline_hashes), five of five mutations caught (R1 not taken committed as a patch), the damping-product mutation not caught as declared.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the open question: option (a), the damping products are a declared limit of F-681.

Merged at ef77fc10.
