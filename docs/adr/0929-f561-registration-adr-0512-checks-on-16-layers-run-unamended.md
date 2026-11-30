# ADR 0929: F-561 registration: ADR 0512's checks of the thick sphere with J2 run again on ADR 0518's 16-layer octant, as registered, with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-561 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the numbers below are taken from the Addendum 1 of ADR 0512 and of ADR 0518, not measured again. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f561-sphere-16-layers-unamended.md`
([the brief](briefs/f561-sphere-16-layers-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f561-sphere-16-layers-unamended`, at the brief's commit
f6abff3f (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f561-sphere-16-layers-unamended-scratch`. This is a further registration of roadmap item F-561;
its parent is [ADR 0512](0512-f561-registration-sphere-refined-octant-residual-hoop-stress.md), whose checks it runs
again, on the octant of [ADR 0518](0518-f602-registration-sphere-16-radial-layers-residual-hoop-stress.md) (F-602, done).

## The item and the lead's decision

The acceptance of F-561 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The partly plastic sphere of ADR 0475 on a 4 x 4-per-face cubed-sphere octant with 8 radial Hex20 layers: the residual hoop stress at the bore after unloading from p(1.25 a) within 2 percent of sigma_y - (12/7) p, the elastic Lame hoop stress of the same mesh at every point of the inner layer within 1 percent, and S1, S2 of ADR 0475 still within 1 percent.

Its gap: "Two clauses miss: residual hoop stress at the bore is 2.70e-2 against the 2e-2 limit, and the elastic Lame hoop
stress in the inner layer is 1.162e-2 against 1e-2. Cause is radial resolution of 8 Hex20 layers (16 layers gave 4.5e-3
and 9.3e-3). Follow-up F-602."

The lead's decision of 2026-11-29 (in the brief): ADR 0512's checks are run again on main, with ADR 0512's rows registered
from the start on ADR 0518's 16-layer octant, ADR 0512's limits unchanged; the heavy run may stay an ignored record run
once with `--ignored`, as ADR 0518 did; no amendment; as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0512 names as not
covered is not this work's.

ADR 0512's clauses are kept, read on the model the lead named: **a1** the residual hoop stress at the bore after unloading
from `p(1.25 a)` within 2 percent of `sigma_y - (12/7) p1`; **a2** the elastic Lame hoop stress of the same mesh at every
integration point of the inner layer within 1 percent of the local value; **a3** S1 and S2 of ADR 0475 within 1 percent.
The model of every clause is the cubed-sphere octant with 4 x 4 cells per face and **16** radial Hex20 layers (768
elements, 3849 nodes; inner layer `[1, 1.0625]`). The acceptance's words "8 radial Hex20 layers" are held here as the
control N1 (the 8-layer misses of ADR 0512 reproduced), not as a clause this run can meet; whether a 16-layer pass closes
an acceptance that names 8 layers is a question of scope and is listed under "Open questions" (rule 6: not taken).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0512 in full (the acceptance, the clauses a1 to a3,
arithmetic 1 to 4 with the closed form `sigma_y - (12/7) p1` derived by hand and exact for `b/a = 2`, the design, the
checks M1, R1, E1, S1, S2, C1, F1, the controls N1 to N4, the mutations MT1 to MT7, the decision rule, Addendum 1 with its
diagnosis of the R1 and E1 misses and the 16-layer diagnostic); ADR 0518 in full (the same rows on 16 layers, N1 as the
8-layer control, N5, MT8, Addendum 1: every row met, R1 `4.524e-3`, E1 `9.296e-3`); the form of ADR 0924; the test files on
main `crates/rcfd-fem/tests/sa_j2_f602.rs` in full (532 lines) and `crates/rcfd-fem/tests/sa_j2_f561.rs` (lines 1 to 12,
the list of tests, `f561_met_rows` and the three ignored tests, lines 495 to 613); the list of tests of
`crates/rcfd-fem/tests/sa_j2.rs` (ADR 0475); ADR 0512's mutation script (`w49i-work/f561-scratch/mutate.py`); the library
at the sites of the mutations on main: `crates/rcfd-fem/src/mat_j2.rs` line 103 (the yield function) and line 129 (the
update of `alpha`), `crates/rcfd-fem/src/nonlinear.rs` lines 1997 and 2041 (`states: trial,` in the converged step);
`verify_patch` of `scripts/push_main.py` (lines 718 to 735); the registration lint `sec_r` of `scripts/process_report.py`;
the list of committed `*.mutation.patch` files (none beside `sa_j2_f561.rs` or `sa_j2_f602.rs`); the roadmap entries of
F-561 and F-602 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0518's measured number,
or for a lower bound the measured number over the limit). The closed forms are ADR 0512's arithmetic 1 (derived there from
first principles: equilibrium of the perfectly plastic zone and the Lame field of the thick sphere), not repeated.

## Design

No design of its own. The design is ADR 0512's (the octant, the material, the stress recovery at the 27 integration
points of each Hex20, the hoop stress from the second Piola-Kirchhoff stress, the 16-step load-unload `Ramp`, the
quadratic fit evaluated at `r = 1`, the pointwise error relative to the local Lame value, S1 and S2 by `c_FE`), with the
layer count 16 as in ADR 0518. The code is the library on main and the test file `sa_j2_f602.rs` on main, none changed. No
new test is written: every clause has a test on main. The registered run is ADR 0518's record `f602_registered_run`
(line 374, ignored as a heavy record of 155 s), run once with `--ignored --exact` without an edit; it prints each row with
`met` or `MISSED` (`Checks::at_most`, `at_least`, `holds`, lines 34 to 59) and asserts once at the end (`Checks::finish`,
line 60), so a missed row does not hide the others.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-fem --release --test sa_j2_f602 -- f602_registered_run --exact --ignored --nocapture` (the rows
   M1, R1, E1, S1, S2, C1, F1, N1 to N5),
2. `cargo test -p rcfd-fem --release --test sa_j2_f602 --test sa_j2_f561 --test sa_j2 -- --nocapture` (S1x: the active
   tests of the three files, among them `f602_fast_rows` and `f561_met_rows`),
3. `cargo test -p rcfd-fem --release --lib` (S1x), `cargo test -p rcfd-api --release --test baseline_hashes` (B1),
   `git diff f6abff3f --stat -- crates` (S3).

Every limit is ADR 0512's, unchanged (N1 in its 8-layer form and N5 are ADR 0518's, the form those controls take on the
16-layer octant). Estimates are the measured numbers of ADR 0518's registered run (Addendum 1); margins are limit over
estimate, or estimate over limit for a lower bound, and 1 for a check that holds or not. Lines are those of
`sa_j2_f602.rs` at f6abff3f, the call that records the row in `f602_registered_run`.

| Id | Clause | Check (line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| M1 | mesh | `n = 4`, 16 layers: 768 elements and 3849 nodes (line 386); octant volume, the sum of the integration weights, against `7 pi/6`, relative (line 396) | counts exact; `<= 5e-4` | ADR 0512 M1 | exact; `9.92e-5` | 1; 5.0 | code verification |
| R1 | a1 | residual hoop stress at the bore: the fit at `r = 1` of the hoop stress of the 1296 points of the inner layer after the 16-step load-unload ramp from `p1 = p(1.25 a)`, `abs(FE - closed)/abs(closed)` against `sigma_y - (12/7) p1 = -0.628903 sigma_y` (line 411; the point count 1296, line 410) | `<= 2e-2`; 1296 | the acceptance of F-561 (2 percent); ADR 0512 R1 | `4.524e-3`; 1296 | 4.4; 1 | solution verification |
| E1 | a2 | elastic material under `p1`, one step: the largest `abs(hoop - Lame)/Lame` over the 1296 points of the inner layer, Lame `(p1/7)(1 + 4/r^3)` (line 464) | `<= 1e-2` | the acceptance of F-561 (1 percent); ADR 0512 E1 | `9.296e-3` | 1.08 | solution verification |
| S1 | a3 | loading to `p(1.25 a)` in 8 steps: `abs(p(c_FE) - p)/p` (line 473) | `<= 1e-2` | the acceptance of F-561 (1 percent); ADR 0475 S1 | `2.752e-4` | 36 | solution verification |
| S2 | a3 | loading to `p(1.5 a)` in 10 steps: same (line 473) | `<= 1e-2` | the acceptance of F-561 (1 percent); ADR 0475 S2 | `1.148e-3` | 8.7 | solution verification |
| C1 | a3 | points wrong at S1 and at S2: `r < c - 0.05 a` elastic or `r > c + 0.05 a` yielded (line 474) | 0 each | ADR 0512 C1; ADR 0475 C1 | 0 of 20736 each | 1 | solution verification |
| F1 | all | every aggregate finite (`max_finite`, lines 66 to 74, panics on a NaN; `Checks` counts a non-finite value as missed); the ramp, elastic and loading solves return `Ok` (`unwrap`, lines 261, 323, 342) | all | ADR 0512 F1 | all | 1 | code verification |
| N1 | control | the 8-layer misses of ADR 0512 kept: the bore residual at 8 layers against `-0.611919 sigma_y`, `abs(FE + 0.611919)` (line 486); its R1 error above the limit (line 491); its E1 largest error above the limit (line 493) | `<= 2e-5`; `>= 2e-2`; `>= 1e-2` | ADR 0518 N1 (the 16-layer form of ADR 0512 N1); ADR 0512 Addendum 1 | `3.7e-7`; `2.7005e-2`; `1.1623e-2` | 54; 1.35; 1.16 | code verification |
| N2 | control | the residual is not the loaded hoop: `abs(FE residual - (sigma_y - p1))/sigma_y` (line 424) | `>= 0.5` | ADR 0512 N2 | `0.676` | 1.35 | code verification |
| N3 | control | the elastic material (`sigma_y = 1e30`) through the same ramp: the largest `abs(hoop)/sigma_y` of the inner layer at the end (line 451) | `<= 1e-6` | ADR 0512 N3 | `2.4e-182` | 4e175 | code verification |
| N4 | control | the unloading is elastic: the largest difference of the equivalent plastic strain of an inner-layer point after the unloading and after the up-only run of 8 steps (line 437) | `<= 1e-12` | ADR 0512 N4 | 0 | unbounded | code verification |
| N5 | control | angular resolution: `n = 2`, 16 layers, the E1 largest error (line 497) | `>= 1e-2` | ADR 0518 N5 | `2.891e-2` | 2.9 | code verification |
| S1x | all | the existing tests unedited and passing: the active tests of `sa_j2_f602` (`f602_fast_rows`), `sa_j2_f561` (`f561_met_rows`, ADR 0512's met rows on 8 layers and its n = 2 control), `sa_j2` (ADR 0475), and `rcfd-fem --lib` | 0 failed | ADR 0512 decision rule (the rcfd-fem suite); rule 3 | 0 failed | 1 | unchanged default output |
| S3 | all | `git diff f6abff3f --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_j2_f602.mutation.patch` | as stated | ADR 0512 (no library file edited); rule 3 | as stated | 1 | unchanged default output |
| B1 | all | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | ADR 0512 decision rule (the baseline hashes); rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

S1x differs from ADR 0512's "the rcfd-fem suite" in scope, not in limit: rule 7 of version 6 forbids a whole crate's
integration tests to an agent, so S1x is the test files of ADR 0512, ADR 0518 and ADR 0475 plus `--lib`. Recorded, not
hidden. ADR 0512's control N1 on `n = 2` (8 layers) is run by `f561_met_rows` in S1x; on the 16-layer octant its role (the
limits discriminate a coarse mesh) is held by N1 (8 layers) and N5 (`n = 2`), as in ADR 0518.

Recorded without a limit, as ADR 0512 did (printed by the run, quoted in the addendum, not checks): the loaded fit at the
bore against `sigma_y - p1`; the elastic fit at the bore against `5/7 p1`; the largest pointwise error of the unloaded hoop
against the closed residual field; the mean of E1; the number of increments; the largest alpha of the inner layer; the
elapsed time.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets -- -D
warnings` (the crate whose `tests/` gets the patch file; no source of it changes), both before the registered run;
`cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py
check docs/roadmap/proposals/0929-F-561.json` and `python scripts/process_report.py --check`. Each is made once; an output
already shown is not made again.

## Negative controls and planned mutations

The controls are N1 to N5 of the table above.

The mutations are ADR 0512's seven, written now against main (line numbers of f6abff3f), with MT1 to MT4 applied to
`sa_j2_f602.rs` (the test of this run) instead of `sa_j2_f561.rs`. The catchers named are those of ADR 0518's run of the
same mutations on this octant (registered from the start); "caught" means at least one of the rows named prints `MISSED`
in the mutant's run of `f602_registered_run`, or a solve or `max_finite` panics so that the test fails.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MT1 | the closed form `10/7` for `12/7` (`sa_j2_f602.rs` line 378, `12.0 / 7.0`) | R1 |
| MT2 (committed, rule 16) | the reader takes `sigma_rr` for the hoop stress (`sa_j2_f602.rs` line 213, `hoop: 0.5 * (tr - srr)` made `hoop: srr`) | R1, E1, N2 |
| MT3 | the fit evaluated at the middle of the inner layer, `r = 1.03125` (`sa_j2_f602.rs` line 315, `fit_at(&pts, 1.0)`); ADR 0512's `1.0625` was the middle of the 8-layer inner layer, ADR 0518 moved it with the layer | R1 |
| MT4 | the unloading leg removed (`sa_j2_f602.rs` line 313, `ramp_solve(.., false)` made `true`) | R1, N2, N3 |
| MT5 | the library: `alpha` not updated in the return map (`mat_j2.rs` line 129, `out[12] += s23 * dg` made `out[12] += 0.0 * dg`) | S1, S2, C1 |
| MT6 | the library: the driver keeps the committed states (`nonlinear.rs` lines 1997 and 2041, `states: trial` made `states: states_c.to_vec()`) | S1, S2, R1 |
| MT7 | the library: the yield stress of the return map `1.05 sigma_y` (`mat_j2.rs` line 103) | S1, S2, R1 |

MT2 is committed as `crates/rcfd-fem/tests/sa_j2_f602.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_j2_f602 f602_fast_rows`. That test
exists, is not ignored, and runs E1, which reads the mutated hoop stress (ADR 0518's MT2 measured E1 at `2.39`).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run, the source
restored before the next, all built in the copy's `target/mutation`; files are written with `open(p, "w", newline="")`.
For each, `f602_registered_run` is run once with `--ignored --exact --nocapture`; the rows that print `MISSED` and the
panics are recorded. MT2 is applied in the copy by `git apply` of the committed patch, and its first line's command is run
there as well. A mutant that does not compile is not a run and is reported as such. Separately, every committed
`*.mutation.patch` file is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 8; 1; 120000

(Expected done: the library and the test file are those of ADR 0518's run, which met every row. No further registration.
Heavy runs: the registered run (155 s in ADR 0518) and its seven mutant runs, each a run of more than two minutes on the
shared machine. One question for the maintainer: the scope question on the acceptance's layer count. Bytes to read: the
brief's 37244 plus ADR 0518, the two test files and the script, about 120000.)

## Decision rule

- **done** for F-561: every clause (a1 to a3: the rows M1, R1, E1, S1, S2, C1, F1, and every control N1 to N5 as stated)
  holds in its registered run, with no amendment of this registration; the defaults are bit-identical (S1x, S3, B1); and
  each of MT1 to MT7 is caught by at least one of the rows it must be caught by.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run, or a default bit changed.

E1's margin is thin (ADR 0518: 7 percent); a run on this machine reproduces ADR 0518's deterministic arithmetic, so the
same number is expected, and a miss would be recorded as a miss.

## What is not covered

- What ADR 0512 lists under "Limits (not covered)": one mesh density and no convergence study in `n` or in the layer
  count; small-strain closed forms against the total-Lagrangian driver (the difference is of the order of the strain);
  only the elastic unloading from `p(1.25 a)`; perfect plasticity only; no case-file key.
- The 8-layer clauses as the acceptance words them: their misses stay as ADR 0512's ignored records
  `r1_residual_hoop_stress_known_miss` and `e1_elastic_lame_known_miss`, not run (rule 2); N1 reproduces their numbers.
- ADR 0512's `f561_registered_run` and `diag_radial_layers` records are not run (rule 2).

## Open questions

1. **The layer count of the acceptance.** F-561's acceptance names 8 radial Hex20 layers; this run, on the lead's
   decision, is on 16 (ADR 0518's octant), where F-602 already met the same rows. Options: (a) F-561 is decided by this
   registration's rule on the 16-layer octant, its acceptance text left as it is and the 8-layer misses kept as ADR 0512's
   records and as the control N1; (b) F-561 stays partial with its gap pointing to F-602, and this run is a confirmation
   only; (c) the acceptance of F-561 is reworded to 16 layers by the maintainer before it is closed. Recommendation: (a),
   the lead's decision as written in the brief; it is a question of scope, so rule 6 leaves it to the maintainer, and it
   is repeated in the addendum.

## Addendum 1: results (2026-11-30)

Commits: the registration fd878027 (alone); the committed mutation MT2, f88569b4 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. Before the run: `python scripts/fmt_check.py
rcfd-fem` (392 target files in 10 batches, exit 0) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`
(clean, log `clippy.log`). The registered run, made once, at f88569b4 (log
`f561-sphere-16-layers-unamended-scratch/run1.log`): `f602_registered_run` with `--exact --ignored`, 1 passed, 291.4 s on
the shared machine (ADR 0518: 155 s). Every number below is the one that run printed; each equals ADR 0518's Addendum 1
to its printed digits.

| Id | Check | Limit | Measured | Met |
|---|---|---|---|---|
| M1 | 768 elements, 3849 nodes; volume vs `7 pi/6` | exact; `5e-4` | exact; `9.922577e-5` | yes |
| R1 | residual hoop stress at the bore vs `-0.628903 sigma_y` (1296 points, 16 increments) | `2e-2`; 1296 | `-0.626058 sigma_y`, `4.524070e-3`; 1296 | yes |
| E1 | elastic hoop vs Lame, largest relative error over the 1296 points of the inner layer | `1e-2` | `9.295712e-3` | yes (7 percent margin) |
| S1 | `c = 1.25 a` | `1e-2` | `2.751750e-4` | yes |
| S2 | `c = 1.5 a` | `1e-2` | `1.148256e-3` | yes |
| C1 | points wrong at S1, S2 | 0 | 0 of 20736 each | yes |
| F1 | every aggregate finite, the solves `Ok` | all | all (no panic before the last line) | yes |
| N1 | 8 layers: bore residual vs `-0.611919`; R1 error above `2e-2`; E1 above `1e-2` | `2e-5`; above; above | `3.685252e-7`; `2.700500e-2`; `1.162320e-2` | yes |
| N2 | gap of the residual to `sigma_y - p1` | `>= 0.5` | `0.6758643` | yes |
| N3 | elastic material through the ramp, largest hoop after unloading | `1e-6` | `2.366065e-182` | yes |
| N4 | alpha after unloading vs after loading | `1e-12` | 0 | yes |
| N5 | `n = 2`, 16 layers, E1 error above `1e-2` | above | `2.890956e-2` | yes |
| S1x | `sa_j2_f602`, `sa_j2_f561`, `sa_j2` active tests; `rcfd-fem --lib` | 0 failed | 1 passed (1 ignored), 1 passed (4 ignored), 9 passed (5 ignored); lib 17 passed (1 ignored) | yes |
| S3 | `git diff f6abff3f --stat -- crates` | the patch only | `crates/rcfd-fem/tests/sa_j2_f602.mutation.patch`, 14 insertions | yes |
| B1 | `baseline_hashes` | pass | 3 passed, 1 ignored | yes |

Recorded without a limit: 16 increments; loaded fit at the bore `0.055722 sigma_y` against `sigma_y - p1 = 0.049807`;
elastic fit at the bore `0.717281 p1` against `5/7 = 0.714286`; E1 mean `2.4389e-3`; largest pointwise error of the
unloaded hoop against the closed residual field `5.8584e-3 sigma_y`; largest alpha of the inner layer `1.284e-3`.

All 172 committed `*.mutation.patch` files apply to f88569b4 (`git apply --check`).

**Mutations** (one `git archive` copy of f88569b4 made a git repository, `mutate.py`, target `target/mutation` in the copy;
`git diff --stat` recorded before each run, one file changed each; every mutant compiled; logs `mut_MT*.log` and
`mutations.log` in the scratch folder; each run once; the copy clean after the last restore):

| Id | Caught by (rows that printed MISSED) | Registered catcher hit |
|---|---|---|
| MT1 `10/7` | R1 (`7.516e-1`) | yes (R1) |
| MT2 hoop = `sigma_rr` (committed) | R1 (`1.002`), N2 (`4.84e-2`), E1 (`2.392`), N1 (`6.17e-1`); the patch's command `f602_fast_rows` failed (exit 101, E1 `2.392`) | yes |
| MT3 fit at `r = 1.03125` | R1 (`1.666e-1`), N1 (`8.85e-2`) | yes (R1) |
| MT4 loading only | R1 (`1.089`), N2 (`5.9e-3`), N3 (`0.673`), N1 | yes |
| MT5 alpha not updated | S1 (`4.055e-2`), S2 (`9.073e-2`), C1 (4320 and 9504 wrong) | yes |
| MT6 committed states kept | R1 (`1.0`), N2, S1, S2, C1, N1 | yes |
| MT7 yield `1.05 sigma_y` | R1 (`8.389e-2`), S1 (`2.127e-2`), S2 (`2.982e-2`), C1 (432 wrong at S2), N1 | yes |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. The run took 291 s against ADR
0518's 155 s (other agents' builds on the machine); it is the same ignored record, run once. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed, and their results are in the report to the lead.

What was not run: the ignored records of the three files (ADR 0512's four, ADR 0475's five), as rule 2 holds them.

Size (actual): done; 0; 8; 1; 125000

**Decision by the registered rule: done.** Every row M1, R1, E1, S1, S2, C1, F1 holds in the one registered run with no
amendment, the controls N1 to N5 came out as stated, the defaults are bit-identical (S1x, S3, B1), and each of MT1 to MT7
was caught by a row it had to be caught by. The run is on 16 radial layers, as the lead decided; the 8-layer misses of ADR
0512 are reproduced by N1 and stay its records. E1 passes with the 7 percent margin ADR 0518 reported.

### Open questions for the maintainer

1. **The layer count of the acceptance.** F-561's acceptance names 8 radial Hex20 layers; this run, on the lead's
   decision, is on 16, where every clause holds. Options: (a) F-561 done by this registration's rule, its acceptance text
   left as it is, the 8-layer misses kept as ADR 0512's records and as N1; (b) F-561 stays partial with its gap pointing to
   F-602, this run a confirmation only; (c) the acceptance reworded to 16 layers before F-561 is closed. Recommendation:
   (a), the lead's decision in the brief. A question of scope, so rule 6 leaves it open.

## For the lead: roadmap entries

Status proposed for F-561: done.

> ADR 0929, 2026-11-30, done: ADR 0512's checks run again on main on ADR 0518's octant (4 x 4 cells per face, 16 radial Hex20 layers), as registered, with no amendment and no change of library or test; residual hoop stress at the bore after unloading from p(1.25 a) -0.626058 sigma_y against sigma_y - (12/7) p1 = -0.628903 (error 4.52e-3, limit 2e-2); elastic Lame hoop stress at every one of the 1296 points of the inner layer, largest error 9.30e-3 (limit 1e-2); S1 2.75e-4 and S2 1.15e-3 (limit 1e-2), C1 0 wrong of 20736 each; the 8-layer misses of ADR 0512 reproduced as a control (2.70e-2 and 1.16e-2) and stay its known-miss records; defaults bit-identical (baseline_hashes pass), seven of seven mutations caught (hoop stress read as sigma_rr committed as a patch); the acceptance's 8-layer wording is an open question of scope in the ADR.

No follow-up proposed. The same entry is in `docs/roadmap/proposals/0929-F-561.json`.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the open question: option (a), F-561 is closed on the 16-layer run with ADR 0512's limits unchanged; the 8-layer misses stay as ADR 0512's records and as control N1.

Merged at 67a71d11.
