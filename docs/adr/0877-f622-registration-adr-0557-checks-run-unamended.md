# ADR 0877: F-622 registration: ADR 0557's checks of the Full Hex8 locking control of the inflated sphere, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-622 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0557's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f622-full-hex8-sphere-unamended.md`
([the brief](briefs/f622-full-hex8-sphere-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f622-full-hex8-sphere-unamended`, at the brief's commit
9fb2f053 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f622-full-hex8-sphere-unamended-scratch`. This is a further registration of roadmap item F-622;
its parent is [ADR 0557](0557-f622-registration-full-hex8-locking-control-of-the-inflated-sphere.md), whose checks it runs
again. The file name follows rule 1 and the repository's form (`f622`, as ADRs 0855, 0856 and 0874 write their items);
the brief's pattern writes `f-622`.

## The item and the lead's decision

The acceptance of F-622 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The Full Hex8 locking control of the inflated sphere of ADR 0541 with a set-up that converges (a smaller inner stretch with its own registered limit, or pressure control with the arc-length step).

Its gap: "Mutations MU1 and MU2 named a dispatch the driver does not reach and were not caught; the corrected MU1' and MU2'
(amendment 2) were. Done depends on the maintainer accepting MU1' and MU2' in place of MU1 and MU2."

The lead's decision of 2026-11-29 (in the brief): ADR 0557's checks are run again on main, with MU1' and MU2' registered
from the start as the mutations of the dispatch and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and
F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope that ADR 0557
names as not covered is not this work's.

ADR 0557's clauses and its reading of the acceptance are kept: **f0** every limit registered (here: ADR 0557's limits,
unchanged); **f1** the Full Hex8 locking control of the sphere of ADR 0541 D6 (the same mesh, material and boundary values)
with a set-up that converges. Option (a), a smaller inner stretch (`l_a = 1.10`) with its own limit, is the acceptance's
set-up (A1). Option (b) is run, as in ADR 0557, as a companion (P1 to P3) by the load-stepping Newton driver with the
follower pressure, not the arc-length step (ADR 0557 arithmetic 4); the acceptance is an "or", so f1 is decided by A1, and
A2, A3, P1 to P3 enter the decision rule as companions, as ADR 0557's rule had them.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0557 in full (the acceptance and its clauses, the
arithmetic 1 to 7, D1 to D3, the checks, the controls, the mutations MU1 to MU5, the decision rule, amendment 1 with DX',
amendment 2 with MU1' and MU2', Addendum 1 with its numbers, its remaining questions and roadmap entries); the test file on
main `crates/rcfd-fem/tests/sa_hyper_lock.rs` in full (466 lines, last changed by 3652f1da of ADR 0557's work); the
mutation sites on main: `crates/rcfd-fem/src/nonlinear.rs` `hex8_evaluate` (lines 602 to 627, the dispatch at 612 and
613), `is_fbar` (lines 706 to 708) and its two calls in the driver's assembly (lines 1039 and 1138);
`crates/rcfd-fem/src/follower.rs` `positions` (lines 218 to 230) and `face_force` (lines 233 to 254, the traction at line
246); `crates/rcfd-fem/src/mat_hyper.rs` `stress_of` (lines 203 to 232, the volumetric factor at line 219) and
`stress_and_tangent` (line 251 on, whose tangent does not call `stress_of`'s volumetric factor); the head of
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the form; `verify_patch` of
`scripts/push_main.py`; the check of registrations in `scripts/process_report.py` (`sec_r`); the classes of
[the tolerance table](../process/tolerances.md); the list of committed `*.mutation.patch` files under
`crates/rcfd-fem/tests/` (none for `sa_hyper_lock.rs`); the roadmap entry of F-622 (by a script). ADRs 0560 and 0576 were
not needed: neither changes `sa_hyper_lock.rs`, and the follower load direction of the arc-length step is outside the
checks run here.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0557's measured
number, or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0557 D1 to D3 (displacement control to `l_a = 1.10`, pressure control at
`p_c(1.5)` with `FollowerPressure` on the inner surface, the lowest eigenvalue of the Full tangent by `tangent_modes`);
the code is the library on main and the test file on main, none changed. No new test is written: every clause has a test
on main (the table gives the assertion of each). The model, as `sphere_model(6, 8, f)` builds it (line 89): the octant of
the thick sphere `A = 1`, `B = 2`, 6 by 6 cells on each of three patches, 8 geometric layers, 864 Hex8, neo-Hookean
`mu = 1e6`, `kappa = 1e10` (`kappa / mu = 1e4`), density 1000; block Full (default) or BBar. Options `options(n)`
(line 198): 10 load steps, 4 threads, residual tolerance `1e-8`, `max_iterations` 20 for D1 and 40 for D2.

### The tests of the run

All tests of `sa_hyper_lock.rs` (none is ignored):

- T-A `a1_a2_a3_dx_displacement_control_to_1_10` (line 309): A1, A2, A3 and the diagnostic DX.
- T-P `p0_p1_p2_p3_pressure_control_at_p_c_1_5` (line 397): P0 to P3.
- T-DX `dx_after_amendment_1` (line 428): the diagnostic DX' of ADR 0557 amendment 1.

Each row prints its number and `met` or `MISSED` (`Checks::at_most`, `at_least`, `holds`, lines 29 to 54) before the
test's one assertion (`Checks::finish`, line 59), so a miss of one row does not hide the others of its test. Every measure
is tested finite before its limit (`value.is_finite() && ...`, lines 30 and 40); a failed solve records its rows as missed
(lines 333, 334, 339, 410, 411, 421).

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_hyper_lock -- --test-threads=1 --nocapture`

then once each `cargo test -p rcfd-fem --release --lib` (B2) and `cargo test -p rcfd-api --release --test baseline_hashes`
(B1).

Every limit is ADR 0557's, unchanged. Estimates are ADR 0557's measured numbers of its registered run; margins are limit
over estimate, or estimate over limit for a lower bound. The line is that of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | f0, f1 | D1 Full to `l_a = 1.10`: every load step converges (T-A, line 316), and `abs(p_FE - p_c(1.10)) / p_c(1.10)` (T-A, line 317) | converges; `>= 0.1` | the acceptance of F-622 ("its own registered limit"), registered in ADR 0557 A1 from ADR 0541 SPL | converged; `15.61` | 156 | code verification |
| A2 | f1 (companion) | D1 BBar to `1.10`: `abs(p_FE - p_c) / p_c` (T-A, line 338) | `<= 1e-2` | ADR 0557 A2 (ADR 0541 SP1's limit) | `4.06e-3` | 2.5 | code verification |
| A3 | f1 (companion) | D1 Full against the 1D full-integration model `p / mu = 4.769507`: relative difference (T-A, line 318) | `<= 5e-2` | ADR 0557 A3 (arithmetic 3) | `1.27e-4` | 394 | code verification |
| P1 | f1 (option b, companion) | D2 Full at `p_c(1.5)`: converges (T-P, line 402), `e_F > 0` (line 403), `e_F = (l_mean - 1) / 0.5` (line 404) | converges; `0 < e_F <= 0.1` | ADR 0557 P1 | converged; `2.282e-2` | 4.4 | code verification |
| P2 | f1 (option b, companion) | D2 Full: `abs(e_F / 2.2826e-2 - 1)` against the 1D model (T-P, line 405) | `<= 0.1` | ADR 0557 P2 (arithmetic 4) | `2.1e-4` | 476 | code verification |
| P3 | f1 (option b, companion) | D2 BBar at `p_c(1.5)`: converges (T-P, line 416), `abs(l_mean - 1.5) / 0.5` (line 417) | converges; `<= 2e-2` | ADR 0557 P3 | converged; `8.82e-3` | 2.3 | code verification |
| F1 | f0 | every measure above finite (lines 30, 40) | finite | ADR 0557 ("every measure is required finite") | finite | 1 | code verification |
| B1 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | defaults | `cargo test -p rcfd-fem --release --lib`, unedited and passing | pass | rule 3; ADR 0557 (no library change) | pass | 1 | unchanged default output |
| B3 | defaults | `git diff 9fb2f053 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_hyper_lock.mutation.patch` | as stated | rule 3; ADR 0557's bit identity by construction (no library line changes) | as stated | 1 | unchanged default output |

Reported, no limit, outside the decision rule (ADR 0557): **P0** (T-P, lines 406, 407, 418, 419) the spread
`(max |x_a| - min |x_a|) / (l_mean - 1)` (Full `2.6e-3`, BBar `3.6e-3`), the cavity-volume stretch (Full `1.0114119`,
BBar `1.4956508`) and the iterations per step; **DX** (T-A, lines 350 to 359) `omega_1^2` at rest, `1.10`, `1.125` with the
default eigen tolerance (in ADR 0557's run `1.125` was not measured: the eigen solve stopped at a residual `3.5e-10`
against `1e-10`); **DX'** (T-DX, lines 455 to 463) the same with the tolerance `1e-8` (ADR 0557: `8.377e3`, `2.171e3`,
`5.038e2`, zero crossing `l_a = 1.1326`; expectation of arithmetic 6, in `[1.125, 1.20]`).

No row is of kind validation: the item claims no agreement with a measured case (the reference is the closed form of the
continuum and a 1D model of the same discretisation).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` (the batched `cargo fmt -p rcfd-fem --check`; if it stops
with os error 206, `rustfmt --check` on the files) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`
(the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test
docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0557's: A1 is itself the negative control of ADR 0541 (the standard Hex8 on the mesh of SP1 must miss the
closed form by at least `0.1`); A2 and P3 are its positive companions (the mean-dilatation element on the same mesh and
set-up must meet it). No further control.

The mutations are ADR 0557's, with MU1' and MU2' of its amendment 2 registered from the start as the mutations of the
dispatch, written now against main (line numbers of 9fb2f053):

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1' (committed, rule 16) | `is_fbar` (`nonlinear.rs` line 707) returns `false`: every BBar Hex8 of the driver evaluated by the Full element | A2, P3 |
| MU2' | `is_fbar` (line 707) returns `true`: every Hex8 of the driver, Full blocks included, evaluated by the F-bar element | A1, A3, P1, P2 |
| MU3 | `follower.rs` `face_force`: the traction sign flipped, line 246 `t = [-p c]` -> `t = [p c]` | P1 (`e_F < 0`), P2, P3 |
| MU4 | `follower.rs` `positions`: the displacement ignored, lines 224 to 226 return `x0` (a dead pressure on the reference faces) | P3 |
| MU5 | `mat_hyper.rs` `stress_of`: the volumetric part of the stress halved, line 219 `vol = kappa (J - 1) J` -> `0.5 kappa (J - 1) J` (tangent unchanged) | A3 (or the solves of A1 and P1 do not converge) |

ADR 0557's MU1 and MU2 (the dispatch of `hex8_evaluate`, lines 612 and 613) are declared **equivalent for this test file
now, before any run**: ADR 0557 amendment 2 diagnosed that `hex8_evaluate` serves only the element entry points of ADR 0506
D5, and the driver's assembly chooses the element by `is_fbar` (lines 1039 and 1138), which is unchanged on main. They are
run once each as records (expected: not caught) and are outside the decision rule; MU1' and MU2' are the mutations of the
dispatch.

MU1' is committed as `crates/rcfd-fem/tests/sa_hyper_lock.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_hyper_lock
a1_a2_a3_dx_displacement_control_to_1_10` (the test of A2, which must fail under it).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). For each, `sa_hyper_lock` is run once with
`--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that print `MISSED` are recorded. MU1' is applied in the copy
by `git apply` of the committed patch, and its first line's command is run there as well. A mutation is caught if any
registered row it must be caught by misses (a solve that fails misses its rows). Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 90000

(Expected done: the library and the test file are those of ADR 0557's run, which met every row, and MU1' and MU2' were
caught there; no amendment is expected. No further registration. No heavy run: the test file is three ordinary release
tests of an 864-element model; the mutation builds rebuild `rcfd-fem` in one copy. No question for the maintainer
expected. Bytes to read: the brief's reading list 42461, the test file about 20000, the sites and ADR 0874.)

## Decision rule

- **done** for F-622: A1 (f1 by option (a)) and every companion A2, A3, P1 to P3 and F1 hold in their single registered
  run, with no amendment of this registration; the defaults are bit-identical (B1 to B3); and each of MU1', MU2', MU3, MU4,
  MU5 is caught by at least one of the rows it must be caught by.
- **partial**: A1 met, and otherwise a row missed (recorded as a miss with its number and cause; by rule 2 it would be held
  as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only
  after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: A1 missed (the Full solve to `1.10` fails or its error is below `0.1`), B1 or B2 fails, or the test file could
  not be run.

P0, DX, DX' and the records MU1, MU2 do not enter the rule.

## What is not covered

- What ADR 0557 lists under "Limits (not covered)": the control at `l_a = 1.10` and at `p_c(1.5)` only, not at F-425's
  stretch `1.5` (the discrete Full model has no stable state beyond about `1.133`); the arc-length step with a follower
  load direction (since F-572, ADR 0560, and F-649, ADR 0576, not this work's); one mesh; F-425's small-strain clause.
- ADR 0541's ignored records in `sa_hyper.rs` are not run, as rule 2 holds them.

## Addendum 1: results (2026-11-29)

Commits: the registration e1820dda (alone); the committed mutation MU1', ddddc00e (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at ddddc00e
(log `f622-full-hex8-sphere-unamended-scratch/run1.log`): `sa_hyper_lock` 3 passed, 0 failed, 0 ignored, no row printed
`MISSED`. Every number below is the one that run printed; each equals ADR 0557's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | converges; `>= 0.1` | Full to `l_a = 1.10` converged (10 steps, 4 iterations each); `p_FE / mu = 4.7701138` against `p_c = 0.2871548`: `15.61` (locking factor `16.61`) | yes |
| A2 | `<= 1e-2` | BBar to `1.10`: `p_FE / mu = 0.2883210`: `4.061e-3` | yes |
| A3 | `<= 5e-2` | `1.272e-4` | yes |
| P1 | converges; `0 < e_F <= 0.1` | Full at `p_c(1.5)` converged (10 steps, 4 iterations each); `l_mean = 1.0114106`, `e_F = 2.2821e-2` | yes |
| P2 | `<= 0.1` | `2.125e-4` | yes |
| P3 | converges; `<= 2e-2` | BBar converged (69 increments, 5 to 6 iterations each); `l_mean = 1.4955904`: `8.819e-3` | yes |
| F1 | finite | finite in every row | yes |
| B1 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged) | yes |
| B2 | pass | `rcfd-fem --lib`: 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff 9fb2f053 --stat -- crates`: the patch file only (15 lines) | yes |

Reported (no limit): P0 spread / `(l_mean - 1)` Full `2.614e-3`, BBar `3.593e-3`; cavity-volume stretch Full `1.0114119`,
BBar `1.4956508`. DX (default eigen tolerance): `omega_1^2` at rest `8.377e3`, at `1.10` `2.171e3`, at `1.125` not measured
(the subspace iteration stopped at the residual `3.53e-10` against `1e-10`, as in ADR 0557 run 1; the Full solve to
`1.125` itself converged in 11 increments). DX': `8.377e3`, `2.171e3`, `5.038e2`, zero crossing `l_a = 1.13255`, within
the expectation `[1.125, 1.20]` of ADR 0557 arithmetic 6.

`python scripts/fmt_check.py rcfd-fem`: 385 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 94 committed `crates/*/tests/*.mutation.patch` files apply to the branch head
(`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of ddddc00e, `mutate.py`, target `target/mutation` in the copy, one `Compiling
rcfd-fem` per mutation in each log; `mut_*.log` in the scratch folder; each run once with `--no-fail-fast`):

| Id | Must be caught by | Caught by (rows that printed `MISSED`) | As registered |
| --- | --- | --- | --- |
| MU1' `is_fbar` false | A2, P3 | A2 (`15.61`), P3 (`0.977`); also by the committed patch's own command in the copy (exit 101, A2) | yes |
| MU2' `is_fbar` true | A1, A3, P1, P2 | A1 (`4.06e-3`), A3 (`0.940`), P1 (`0.991`), P2 (`42.4`) | yes |
| MU3 traction sign | P1, P2, P3 | P1 (`e_F = -2.09e-2`), P2 (`1.92`), P3 (the solve did not converge, step 8) | yes |
| MU4 reference faces | P3 | P3 (the solve did not converge, step 10) | yes |
| MU5 volumetric stress halved | A3 (or A1, P1 not converging) | A1, A2, A3 (the solves did not converge in step 1), P2 (`0.983`), P3 (did not converge, step 8) | yes |
| MU1 (record, declared equivalent) | none | none: 3 passed, the numbers of run 1 | as declared |
| MU2 (record, declared equivalent) | none | none: 3 passed, the numbers of run 1 | as declared |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after its
commit).

What was not run: ADR 0541's ignored records in `sa_hyper.rs` (rule 2, as registered).

Size (actual): done; 0; 0; 0; 95000

**Decision by the registered rule: done.** A1 and every companion A2, A3, P1 to P3 and F1 hold in their single registered
run, with no amendment of this registration; the defaults are bit-identical (B1 to B3); each of MU1', MU2', MU3, MU4 and
MU5 is caught by a row it had to be caught by. F-622's acceptance is met: the Full Hex8 locking control of the inflated
sphere of ADR 0541 with a converging set-up, the inner stretch `1.10` under displacement control, misses the closed form by
`15.61` (registered limit `>= 0.1`), while the mean-dilatation Hex8 on the same set-up meets it within `4.06e-3`.

### Open questions for the maintainer

None. No question of scope came up: the arc-length step with a follower load direction is F-572 and F-649 (ADRs 0560,
0576), and F-425's small-strain clause is not this work's (ADR 0557, "Limits (not covered)").

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0877, 2026-11-29, done: ADR 0557's checks run again on main as registered, with the dispatch mutations at is_fbar (MU1', MU2') registered from the start, no amendment and no change of library or test; the Full Hex8 sphere driven to the inner stretch 1.10 converged and misses the closed form by 15.61 (limit >= 0.1; the 1D full-integration model within 1.27e-4), the mean-dilatation Hex8 within 4.06e-3 (limit 1e-2); under p_c(1.5) Full reaches e_F = 2.28e-2 (limit 0.1) and mean-dilatation 8.82e-3 (limit 2e-2); defaults bit-identical (baseline_hashes pass); five of five mutations caught (MU1' committed as a patch).
