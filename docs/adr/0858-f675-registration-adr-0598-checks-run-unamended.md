# ADR 0858: F-675 registration: ADR 0598's checks of the rotating paths on a cyclic sector of beams, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-675 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0598's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f675-beam-rotating-sector-unamended.md` ([the brief](briefs/f675-beam-rotating-sector-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch
`f675-beam-rotating-sector-unamended`, at the brief's commit 5bc1acaa (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f675-beam-rotating-sector-unamended-scratch`. This is a further registration
of roadmap item F-675; its parent is
[ADR 0598](0598-f675-registration-rotating-paths-on-a-cyclic-sector-of-beams.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-675 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. RotatingSector on the ADR 0595 wheel sector (stress stiffening and spin softening, and with Coriolis the whirl modes) at two speeds gives the frequencies of each harmonic of RotatingPart on the full ring of beams within 1e-8; the defaults bit-identical.

Its gap: "Partial only by the rule: the skew check of the assembled matrices was met after an amendment of the measure.
Not covered: full_rotor and expanded modes with beams, whirl directions and the split, state and sparse solvers beyond a
smoke run, offset or non-principal sections."

The clauses are ADR 0598's: **c0** every limit registered here; **c1** `RotatingSector::modes` on the wheel sector W with
stress stiffening and spin softening at two speeds against `RotatingPart::modes` on the full ring of beams, per harmonic
within `1e-8`; **c2** the same with Coriolis, `RotatingSector::whirl_modes` against `RotatingPart::whirl_modes`, within
`1e-8`; **c3** the defaults bit-identical.

The lead's decision of 2026-11-29 (in the brief): ADR 0598's checks are run again on main as written, with no amendment,
on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). ADR 0598's amendment 1
corrected the measure of CB2 on the assembled matrices (its first run compared `c_ij` with `-c_ji` by `to_bits`, which
takes `+0` and `-0` as different). Here the measure as that amendment fixed it is the measure, named before the run, and
the run is made once with nothing amended. The scope ADR 0598 lists as not covered (`full_rotor` and the expanded modes
with beams: F-674, [ADR 0601](0601-f674-registration-full-rotor-and-expansion-of-a-cyclic-sector-with-beam2.md); an
independent whirl reference for beams: F-679,
[ADR 0602](0602-f679-registration-an-independent-whirl-reference-for-spinning-beams.md); and the rest it lists) is not
this work's.

## What was read

AGENTS.md; the rules (version 5, in full); the brief (in full); ADR 0598 in full (the clauses c0 to c3, D1 to D4, the
arithmetic, the checks, the negative controls, the mutations X1 to X6, the decision rule, amendment 1, Addendum 1 with
its remaining questions and roadmap entries); [ADR 0855](0855-f683-registration-adr-0611-checks-run-unamended.md) (the
same kind of work, for the form); the test file on main `crates/rcfd-fem/tests/sa_rotating_cyclic_beams_f675.rs` in full
(671 lines); `crates/rcfd-fem/src/beam.rs` at the sites of the mutations (`to_global`, lines 322 to 335; `congruence`,
line 337; `local_coriolis`, lines 836 to 861; `element_coriolis`, lines 865 to 882; `model_coriolis`, lines 885 to 894);
`crates/rcfd-fem/src/rotating/whirl.rs` (`coriolis_matrix_with_shells`, line 66; `coriolis_assembly`, lines 72 to 100;
`RotatingPart::coriolis`, lines 715 to 724); [ADR 0799](0799-f672-registration-whirl-and-full-rotor-of-a-beam-sector-by-default.md)
D1 (it changed the guard of `RotatingPart::coriolis` from `options.beams || beams_opted_in(model)` to `options.beams ||
shells_opted_in(model)` after ADR 0598, with the same call for W, whose cyclic constraint has `shells` and `beams`, by its
case 1); [the tolerance table](../process/tolerances.md); the head and the patch handling of `scripts/push_main.py`
(`verify_patch`, the `# expect-fail:` line); the list of committed `*.mutation.patch` files (none for
`sa_rotating_cyclic_beams_f675`); the roadmap entry of F-675 (by a script). The test files of B1 were listed, not read.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0598's measured number).

## Design

No design of its own and no library change. The design is ADR 0598 D1 to D4 (the opt-in routes, the Coriolis matrix of
the Beam2 section, the models and the set-up, the list protocol); the code is the library on main, unchanged. ADR 0598
D3 fixes everything a run needs: W and the ring of ADR 0595 (axis `(1, 2, 2) / 3` through `(0.3, -0.2, 0.5)`, `N = 6`,
ring and spoke Beam2 blocks, hubs clamped on six components, `CyclicOptions::new().shells(true).beams(true)`), modal
options `tolerance 1e-12` with `ResidualTest::Backward`, the sector with 4 modes per harmonic and the ring with 30 and
`RotatingOptions::beams(true)`, the effect sets A (both effects), B (`spin_softening(false)`), C
(`stress_stiffening(false)`), W (A with `coriolis(true)`), and the speeds `0.2 omega_1` and `0.4 omega_1` with `omega_1`
the square root of the lowest sector eigenvalue at rest over `k = 0 .. 3`.

### The tests on main and the one clause group without a running test

On main the test file `sa_rotating_cyclic_beams_f675.rs` has five tests:

- T1 `cb1_cb2_beam_coriolis_rigid_fields` (line 239): CB1 (three forms) and the element CB2; assertion at line 312.
- T2 `cb2_assembled_after_amendment_1` (line 586): CB2 on the assembled matrices of W and the ring, by the measure of
  ADR 0598 amendment 1 (`skew_values`, line 559: `c_ij == -c_ji` as values, `c_ii == 0`, a non-zero entry, and every pair
  whose bits differ a pair of zeros); assertion at line 604.
- T3 `b3_the_beams_option_changes_no_bit_without_beams` (line 621): B3 (a) and (b); assertion at line 644.
- T4 `nc1_nc2_refusals_without_the_option` (line 658): NC1, NC2; assertion at line 670.
- The ignored `ma_mb_mc_w_rotating_sector_of_beams_against_the_full_ring_run1_record` (lines 383 to 553): ADR 0598's
  run-1 record of MA, MB, MC, W, W0, SM and of CB2 by the defective `to_bits` measure (`skew_bits`, line 214, used at
  lines 496 to 509). Its one assertion (line 552) covers all of them, so with the defective CB2 it fails whatever MA to SM
  give.

So the checks of c1 and c2 (MA, MB, MC, W, W0, SM) **have no running test on main**: their only test is an ignored record
whose assertion is bound to the measure amendment 1 replaced. Rule 2 forbids editing it, and running it would fail on the
defective measure. By the brief ("new tests ... only if a clause has no test on main (registered as such)") this
registration adds one new test file, registered here as that:

- T5 `crates/rcfd-fem/tests/sa_rotating_cyclic_beams_unamended_f675.rs`, one test
  `ma_mb_mc_w_w0_sm_rotating_sector_of_beams_against_the_full_ring`. Its builders (`sector`, `ring`, the sections, the
  frame, `opts`, `modal_options`) are copies of lines 19 to 191 of the file on main, and its body is a copy of the
  record's lines 386 to 495 and 510 to 552 (MA, MB, MC, W, W0, SM with their limits and prints), the CB2 block of lines
  496 to 509 left out (CB2 on the assembled matrices is T2). The helpers it uses (`compare`, `sector_eigenvalues`,
  `ring_eigenvalues`, `sector_whirl`, `ring_whirl`, `fmt_list`, `met`) are copies of lines 193 to 199 and 317 to 381.
  Nothing else is changed: the same models, options, speeds, cut-off, pairing and limits. Its header names ADR 0858 and
  F-675 (rule 12). The file on main is not edited and the record stays ignored and is not run.

## Checks

The registered runs are, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

- R1 `cargo test -p rcfd-fem --release --test sa_rotating_cyclic_beams_f675 -- --test-threads=1 --nocapture` (T1 to T4;
  the record is ignored and not run);
- R2 `cargo test -p rcfd-fem --release --test sa_rotating_cyclic_beams_unamended_f675 -- --test-threads=1 --nocapture`
  (T5).

Every limit is ADR 0598's, unchanged. Estimates are ADR 0598's measured numbers (Addendum 1, worst over speeds and
harmonics); margins are limit over estimate.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| CB1t | c2 (set-up of the matrix) | translation form of `beam::element_coriolis` against `rho A L v . (a x v')`, relative (T1, line 312) | `<= 1e-13` | ADR 0598 CB1 (its arithmetic 6) | `2.2e-16` | 450 | code verification |
| CB1r | c2 | rotation form against `(theta' x theta) . (J_c a)`, relative (T1, line 312) | `<= 1e-13` | ADR 0598 CB1 | `6.7e-16` | 150 | code verification |
| CB1m | c2 | mixed form over `rho A L^2 abs(v) abs(theta')` (T1, line 312) | `<= 1e-13` | ADR 0598 CB1 | `6.5e-17` | 1500 | code verification |
| CB2e | c2 | the element matrix skew bit for bit (`c_ij` and `-c_ji` equal bits, `c_ii == 0`) and not zero (T1, line 312) | exact; non-zero | ADR 0598 CB2; tolerance table, "Bit-identity of default output" (exact) | exact | 1 | code verification |
| CB2a | c2 | W's and the ring's assembled `coriolis()`: the measure of ADR 0598 amendment 1 (`skew_values`): `c_ij == -c_ji` as values, `c_ii == 0`, non-zero, every bit-differing pair a pair of zeros (T2, line 604) | exact; non-zero | ADR 0598 CB2 as amended | exact (2 and 10 zero pairs) | 1 | code verification |
| MA | c1 | set A, both speeds: counts equal, ring complete, per harmonic `max abs(f_s / f_r - 1)` (T5) | equal; `<= 1e-8` | the acceptance of F-675; tolerance table, "Same discrete problem by two routes" (`<= 1e-8`) | `9.3e-13` | 1.1e4 | code verification |
| MB | c1 | set B, as MA (T5) | as MA | as MA | `2.7e-13` | 3.7e4 | code verification |
| MC | c1 | set C, as MA (T5) | as MA | as MA | `1.26e-12` | 7.9e3 | code verification |
| W | c2 | set W, both speeds: `whirl_modes` of the sector against the ring's, counts equal, ring complete, per harmonic `max abs(omega_s / omega_r - 1)` (T5) | equal; `<= 1e-8` | as MA | `9.5e-13` | 1.1e4 | code verification |
| W0 | c2 (vacuity) | at `0.4 omega_1`, `k = 1`: largest `abs(omega_W / omega_A - 1)` below the cut-off (T5) | `>= 1e-4` | ADR 0598 W0 (its arithmetic 5) | `6.89e-2` | 690 (estimate over limit) | code verification |
| SM | c2 (smoke) | `split_modes`, `whirl_state` for `k = 0 .. 3`, `whirl_campbell`, `campbell`: `Ok`, finite (T5) | `Ok`, finite | ADR 0598 SM | `Ok` | 1 | code verification |
| NC1 | c3 (negative control) | the ring without `RotatingOptions::beams`, `whirl_modes` with `coriolis(true)` and with `shells(true)`: refused `NotYetSupported Beam2` naming `beam::SOLID_ROUTINES` (T4, line 670) | refused as before | ADR 0598 NC1 | refused | 1 | code verification |
| NC2 | c3 (negative control) | the public `coriolis_matrix` and `coriolis_matrix_with_shells` of W: refused as NC1 (T4, line 670) | refused as before | ADR 0598 NC2 | refused | 1 | code verification |
| B1 | c3 | the existing rcfd-fem tests ADR 0598 B1 names, release: `--lib`, `sa_cyclic_beams_f672`, `sa_rotating_cyclic_shells`, `sa_rotating_cyclic_shells_default_bits`, `sa_gyro`, `sa_gyro_default_bits`, `sa_gyro_rayleigh`, every `sa_gyro_sector*`, every `si_rotating*`, `sa_geometric_struct`, `sa_geometric_struct_bits`, `si_beam`, `si_beam_loads`, `sa_prestress_mixed`, `sa_prestress_mixed_bits`, `sa_disc_whirl_shells` (the files on main matching these names), one command | pass | ADR 0598 B1; rule 3 | pass | 1 | unchanged default output |
| B2 | c3 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | ADR 0598 B2; rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B3 | c3 | (a) the Hex8 box part with `opts(4).coriolis(true)` with and without `.beams(true)`: `coriolis()` and `whirl_modes(200)` omegas equal bits; (b) W's Coriolis matrix with `opts(4)` and `opts(4).beams(true)`: equal bits (T3, line 644) | equal bits | ADR 0598 B3; tolerance table, "Bit-identity of default output" | equal bits | 1 | unchanged default output |
| B4 | c3 | `git diff 5bc1acaa --stat -- crates` lists only T5's new file and the committed mutation patch | as stated | rule 3; the brief's list of owned files | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. The run prints the reported
`omega_max` and `10 n_q eps omega_max / omega_lo` beside W, as ADR 0598 registered; they are records, not checks.

Beside these, by rule 7: `cargo fmt -p rcfd-fem --check` (or, if it stops with os error 206, `rustfmt --check` on the
files of `crates/rcfd-fem`) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose
`tests/` gets the new file and the patch; no source of it changes), `cargo test -p rcfd-cli --release --test docs_site`
(this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python
scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls: NC1 and NC2 (without an option a beam's whirl paths and the public Coriolis matrices refuse, so W and CB2a test a
real branch), and W0 (the Coriolis term moves the frequencies, so W is not vacuous).

The mutations are ADR 0598's six, at the same sites, written now against the source on main. The catchers are those ADR
0598 registered, corrected for X5 by its own Addendum 1 (W cannot see X5: the mutated element of sector `j` takes the
matrix of the axis `R^j T_0^T a`, which keeps the structure cyclically symmetric; that is a finding of ADR 0598's run,
taken here before this run), and for X6 written for the guard as ADR 0799 D1 left it.

| Id | Mutation (file, site) | Must be caught by |
|---|---|---|
| X1 | `beam.rs` `local_coriolis`: `b` zero (`let b = [0.0, 0.0, 0.0];`) | T1 (CB1r) |
| X2 | `beam.rs` `local_coriolis`: `I_y` and `I_z` exchanged in `b` (`i_y()` in slot 1, `i_z()` in slot 2) | T1 (CB1r) |
| X3 | `beam.rs` `local_coriolis`: `xa` the projector `I - a a^T` in place of `[a x]` | T1 (CB1t or CB1r) |
| X4 | `beam.rs` `element_coriolis`: `to_global` (with its symmetrisation) in place of `congruence` | T1 (CB1, CB2e), T2 (CB2a: zero), T5 (W0) |
| X5 (committed, rule 16) | `beam.rs` `element_coriolis`: the local components replaced by the global ones (`let al = a;`) | T1 (CB1t, CB1r) |
| X6 | `whirl.rs` `RotatingPart::coriolis`: the guard of the beam route inverted (its condition, `self.options.beams` or `crate::cyclic::shells_opted_in(self.model)`, negated with `!( .. )`) | T4 (NC1 `Ok`), T5 (W, SM refused), T3 (B3b refused), T2 (refused) |

A mutation is caught when at least one test of its row fails. X5 is committed as
`crates/rcfd-fem/tests/sa_rotating_cyclic_beams_f675.mutation.patch` (made with `git diff` on a scratch copy), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_rotating_cyclic_beams_f675
cb1_cb2_beam_coriolis_rigid_fields`. It is the mutation the sector-ring comparison cannot see; committing it keeps the
matrix's own check watched by the push script.

Each mutation is applied by a script to its own `git archive` copy of the branch head (after the commit of T5 and the
patch) in the scratch folder, with one target directory under the scratch folder shared by the copies in turn (X5's copy:
the committed patch applied by `git apply` and its first line's command run in the copy, so its target is the copy's
`target/mutation`), and both test files run once per mutation with `--no-fail-fast -- --test-threads=1 --nocapture`
(the record stays ignored). Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the
branch head (`git apply --check`), as the lead asked.

## Size

Size (agent): done; 0; 0; 0; 110000

(Expected done: the library is that of ADR 0598's runs, with the guard of ADR 0799 D1, which makes the same call for W;
ADR 0598 met every row, CB2a after its amendment; no amendment is expected. No further registration. No heavy run: the
test file ran under 1 s; the six mutation builds are ordinary release builds of `rcfd-fem`; B1 is a set of existing test
files. No question for the maintainer expected. Bytes to read: the brief's 48169 plus the test file (about 27000), the
sites of `beam.rs` and `whirl.rs`, ADR 0855, ADR 0799 D1 and the tolerance table.)

## Decision rule

- **done** for F-675: every clause (c1 to c3: every row CB1t to B4) holds in its registered run, with no amendment of this
  registration; the defaults are bit-identical (B1 to B4, NC1, NC2); and each of X1 to X6 is caught by at least one of the
  tests it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 a missed check would
  be held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row
  met only after an amendment, a row not run, or a mutation not caught.
- **todo**: R1 and R2 could not be run.

## What is not covered

- What ADR 0598 lists as not covered: `full_rotor` and `FullRotor::expand*` with beams (F-674, ADR 0601), the accuracy of
  the split modes, the whirl state and the sparse whirl solvers on beams beyond the smoke run SM, the whirl numbers and
  directions, offset or non-principal sections, the public `coriolis_matrix`, `coriolis_matrix_with_shells` and
  `gyro::gyroscopic_matrix` without beams, the warping beam; an independent whirl reference for beams (F-679, ADR 0602,
  which also catches X5).
- ADR 0598's ignored run-1 record, which is not run (a record of a defective measure, rule 2).

## Addendum 1: results (2026-11-29)

Commits: the registration 757e820b (alone); T5 and the committed mutation X5, b2086c4f (the new test file and the patch
file only); this addendum with the proposal file. No library file and no existing test changed, and nothing was amended.
The registered runs, each made once, at b2086c4f (logs `f675-beam-rotating-sector-unamended-scratch/run1.log`,
`run2.log`): R1 4 passed, 0 failed, 1 ignored (ADR 0598's run-1 record, not run), 1.97 s; R2 1 passed, 0 failed, 4.01 s.
Every number below is the one those runs printed; each equals ADR 0598's Addendum 1 to its printed digits. T5's test
function is at line 269 of its file and its one assertion at line 422.

The speeds by the D3 rule: `omega_1 = 135.555535` rad/s, so 27.1111 and 54.2222 rad/s; no loss of stiffness.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| CB1t | `<= 1e-13` | `2.220e-16` | yes |
| CB1r | `<= 1e-13` | `6.661e-16` (section part `-1.633874e-3` of `-7.241063e-3`) | yes |
| CB1m | `<= 1e-13` | `6.541e-17` | yes |
| CB2e | exact; non-zero | skew bit for bit, non-zero | yes |
| CB2a | exact; non-zero | sector and ring: `c_ij == -c_ji`, `c_ii == 0`, non-zero; 2 and 10 bit-differing pairs, all pairs of zeros | yes |
| MA | equal; `<= 1e-8` | 18 / 18 at both speeds, ring complete; worst `9.299e-13` (`k = 0`, 27.11 rad/s) | yes |
| MB | equal; `<= 1e-8` | 18 / 18; worst `2.747e-13` (`k = 1`, 27.11 rad/s) | yes |
| MC | equal; `<= 1e-8` | 18 / 18; worst `1.256e-12` (`k = 0`, 54.22 rad/s) | yes |
| W | equal; `<= 1e-8` | 19 / 19 at both speeds, ring complete; worst `9.547e-13` (`k = 0`, 54.22 rad/s); ring `omega_max` 6.3999e4 rad/s, `n_q` 180, `10 n_q eps omega_max / omega_lo` `1.885e-10` (records) | yes |
| W0 | `>= 1e-4` | `6.8923e-2` (the lowest `k = 1` pair, 159.43 rad/s, splits to 148.60 and 170.42) | yes |
| SM | `Ok`, finite | `split_modes`, `whirl_state` for `k = 0 .. 3`, `whirl_campbell`, `campbell` | yes |
| NC1 | refused as before | both ring calls refused `NotYetSupported Beam2`, `beam::SOLID_ROUTINES` | yes |
| NC2 | refused as before | `coriolis_matrix` and `coriolis_matrix_with_shells` of W refused | yes |
| B1 | pass | `--lib` 17 passed, 1 ignored; the 34 named files 138 passed, 0 failed, 29 ignored (their own records); log `b1.log` | yes |
| B2 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged); log `b2.log` | yes |
| B3 | equal bits | (a) Hex8 part: Coriolis matrix and 4 whirl omegas equal bits; (b) W with and without `RotatingOptions::beams` equal bits | yes |
| B4 | as stated | `git diff 5bc1acaa --stat -- crates`: the patch file (18 lines) and T5's file (423 lines) only | yes |

`cargo fmt -p rcfd-fem --check` stopped with os error 206 (the command line too long on this machine); in its place
`rustfmt --edition 2021 --check` on all 462 `.rs` files of `crates/rcfd-fem` (batches of 40, the workspace
`rustfmt.toml`) gave exit 0 and no output. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: clean. All
79 committed `crates/*/tests/*.mutation.patch` and other `crates/**.mutation.patch` files apply to b2086c4f (`git apply
--check`).

**Mutations** (scratch `run_mutations.sh`, `mutate.py`; one `git archive` copy of b2086c4f at a time at the same path,
its `crates/rcfd-fem` files touched after each extraction so the build could not be stale, one `Compiling rcfd-fem` per
build in each log `mut_X*.log`, summary `mut_summary.log`; each run once with `--no-fail-fast`):

| Id | Caught by |
| --- | --- |
| X1 `b` zero | T1: CB1r `2.256e-1` |
| X2 `I_y`, `I_z` exchanged | T1: CB1r `2.012e-1` |
| X3 projector in place of `[a x]` | T1: CB1t `1.0`, CB1r `7.744e-1` |
| X4 symmetrising `to_global` | T1: CB1t and CB1r `1.0`, CB2e zero; T2: CB2a zero on both matrices; T5: W0 `6.99e-13` |
| X5 global axis components (committed) | T1: CB1t `1.295e-1`, CB1r `1.213e-1`, by the patch's own command (`--target-dir target/mutation` in its copy, exit 101) and by the whole file; T5 passes under X5 (W met, W0 `1.566e-1` against `6.89e-2`), as ADR 0598 found and this registration took |
| X6 inverted guard | T4: NC1 `Ok` (not refused); T5: W refused (the `unwrap` of `sector_whirl`, line 243); T3: B3b refused (line 642); T2: refused (line 593) |

Six of six caught, each by a test it had to be caught by.

**Deviations.** (1) `cargo fmt -p rcfd-fem --check` could not run (os error 206); `rustfmt --check` on the files stands in
for it, as registered. No other deviation: no amendment, no limit changed, no test edited, ignored or run again.

What was not run: ADR 0598's ignored run-1 record (a record of a defective measure, rule 2, as registered). `docs_site`,
`roadmap_proposals.py check` and `process_report.py --check` are run once after this addendum is committed; their output is
recorded in Addendum 2.

Size (actual): done; 0; 0; 0; 120000

**Decision by the registered rule: done.** Every row CB1t to B4 holds in the one registered run of R1 and R2 with no
amendment of this registration; the defaults are bit-identical (B1 to B4, NC1, NC2); each of X1 to X6 is caught by a test
it had to be caught by. F-675's acceptance is met clause by clause: `RotatingSector` on the ADR 0595 wheel sector at
27.11 and 54.22 rad/s gives the frequencies of each harmonic `k = 0 .. 3` of `RotatingPart` on the full ring of beams with
both effects, pre-stressed and spin-softened within `1.26e-12`, and with Coriolis the whirl modes within `9.55e-13`,
equal counts (limit `1e-8`), and the defaults are bit-identical. The skew check of the assembled matrices (CB2a) met its
measure, named before the run, with no amendment.

### Open questions for the maintainer

None. No question of scope came up: what ADR 0598 lists as not covered is F-674's (ADR 0601) and F-679's (ADR 0602), or
stays listed under "What is not covered".

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0858, 2026-11-29, done: ADR 0598's checks run again on main as registered, with no amendment and no library change (the skew measure of ADR 0598 amendment 1 named before the run; MA to SM, whose only test on main was the ignored run-1 record, run by a new test file copying it without the defective CB2); the wheel sector against the full ring of beams at 0.2 and 0.4 omega_1 agrees per harmonic within 1.26e-12 for the modes with both effects, pre-stressed and spin-softened, and within 9.55e-13 for the whirl modes with Coriolis (limit 1e-8, equal counts), the assembled Coriolis matrices are skew, baseline_hashes and the bit checks pass, six of six mutations caught (X5 committed as a patch).

## Addendum 2: the closing checks (2026-11-29)

Run once each at 82d8b30a, the commit of Addendum 1 and the proposal file. `cargo test -p rcfd-cli --release --test
docs_site`: 2 passed, 0 failed (log `docs_site.log`). `python scripts/roadmap_proposals.py check
docs/roadmap/proposals/0858-F-675.json`: "F-675: partial -> done; gap removed; note + 701 characters", exit 0. `python
scripts/process_report.py --check`: one failure, "generated file is not current: docs/adr/index.md", which rule 7 leaves
to the lead (rule 9); no other failure (log `process_report.log`). This addendum adds no link, no table and no change to
the proposal file, so the three checks were not run again.

## Answers of the maintainer (2026-11-29), written by the lead

No question was put. Recorded done as proposed. Merged at 605911e0 and pushed at 346c9280 with ADRs 0856 and 0857.
