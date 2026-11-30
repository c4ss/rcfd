# ADR 0886: F-548 registration: ADR 0467's checks of the pseudo-mode flag of the damped modes, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-548 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0467's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f548-damped-pseudo-mode-unamended.md`
([the brief](briefs/f548-damped-pseudo-mode-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f548-damped-pseudo-mode-unamended`, at the brief's commit
0c7b2152 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f548-damped-pseudo-mode-unamended-scratch`. This is a further registration of roadmap item F-548;
its parent is [ADR 0467](0467-f548-registration-damped-modes-pseudo-mode-flag.md), whose checks it runs again. The file
name follows rule 1 and the form of [ADR 0880](0880-f557-registration-adr-0486-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-548 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Each DampedMode reports the M-weighted share of its shape carried by the residual-vector coordinates of the basis, and roots with a share above a registered threshold are flagged as pseudo-modes of the truncation. Bar of F-532 at c = 0.9 Z and 2 Z on 20 modes with the residual vectors: the target roots of F-532 are not flagged, every other real root is; without the option every result is bit-identical to F-532's.

Its gap: "No measured clause is missing. The registered check D3 (option-on digests including notes) missed because an
option-on result gains a note by design; the corrected D3b was met after amendment 1. The maintainer decides done."

The lead's decision of 2026-11-29 (in the brief): ADR 0467's checks are run again on main, with D3b registered from the
start in place of D3 and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0467 names as not covered is not
this work's.

ADR 0467's clauses are kept: **a1** each `DampedMode` reports the M-weighted share of its shape carried by the
residual-vector coordinates; **a2** roots with a share above a registered threshold (`PSEUDO_SHARE = 0.1`, ADR 0467) are
flagged; **a3** bar at `c = 0.9 Z` and `2 Z`, 20 modes, option on: the target roots of F-532 are not flagged; **a4** every
other real root is flagged; **a5** without the option every result is bit-identical to F-532's. a0, the first sentence of
the acceptance, is met by ADR 0467's limits, registered there before its run and taken here unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0467 in full (the acceptance and its clauses, the
design and the threshold's arithmetic, the checks P1 to H1, the mutations MU1 to MU7, the decision rule, the limits not
covered, amendment 1 with D3b, Addendum 1 with its numbers, its remaining questions and roadmap entries); ADR 0880 in full
for the form; the test files on main `crates/rcfd-fem/tests/sa_damped_flag.rs` (307 lines) and
`crates/rcfd-fem/tests/sa_damped_flag_default_bits.rs` (262 lines), in full; the names, counts and ignored records of the
existing files `sa_damped.rs` (7 tests), `sa_damped_residual.rs` (5), `sa_damped_residual_default_bits.rs` (1) and
`sa_scaffold.rs` (41, of which 32 ignored records); the mutation sites on main in `crates/rcfd-fem/src/damped.rs`:
`PSEUDO_SHARE` (line 68), `coordinate_share` (lines 319 to 335, its quotient at line 332), the share of a mode (line 437),
its flag (line 448), the count `pseudo_modes` (line 906) and the note (lines 935 to 939); `verify_patch` of
`scripts/push_main.py`; the check of registrations in `scripts/process_report.py` (`sec_r`); the classes of
[the tolerance table](../process/tolerances.md); the list of committed `*.mutation.patch` files under
`crates/rcfd-fem/tests/` (none for `sa_damped_flag.rs` or `sa_damped_flag_default_bits.rs`); the roadmap entry of F-548
(by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0467's measured
number, or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0467's (the share `q_R^H (M_r)_RR q_R / q^H M_r q` of the Ritz coordinates,
`pseudo = share > PSEUDO_SHARE`, the count and the note); the code is the library on main and the test files on main,
none changed. No new test is written: every clause has a test on main (the table gives the assertion of each). D3b is the
check of a5 with the option on, registered here from the start; the test of ADR 0467's D3,
`d3_option_on_results_unchanged_known_miss`, is an ignored record (rule 2) and is not run.

### The tests of the run

- T-F `flags_on_the_bar_near_the_impedance` (`sa_damped_flag.rs` line 181): P1, P2, T0, T1, R1, R2, M1, M2, H1, both
  set-ups.
- T-D `defaults_carry_no_share_and_no_flag` (`sa_damped_flag.rs` line 265): D1b, D2.
- T-B1 `d1_default_results_bit_identical_to_f414` (`sa_damped_flag_default_bits.rs` line 176): D1a.
- T-B3 `d3b_option_on_numbers_unchanged` (`sa_damped_flag_default_bits.rs` line 247): D3b.

Each row of T-F and T-D prints its number and `met` or `MISSED` (`Checks::holds`, `at_most`, `at_least`, lines 27 to 52)
before the test's one assertion (`Checks::finish`, line 54), so a miss of one row does not hide the others of its test.
T-B1 and T-B3 print each digest and the count equal before their assertion (lines 196 to 197, 260 to 261).

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_damped_flag --test sa_damped_flag_default_bits -- --test-threads=1 --nocapture`

then once each `cargo test -p rcfd-fem --release --test sa_damped --test sa_damped_residual --test
sa_damped_residual_default_bits --test sa_scaffold` (E1), `cargo test -p rcfd-fem --release --lib` (B2) and
`cargo test -p rcfd-api --release --test baseline_hashes` (B1).

Every limit is ADR 0467's, unchanged (D3b's is that of its amendment 1). Estimates are ADR 0467's measured numbers of its
registered run (D3b: of its corrected run); margins are limit over estimate, or estimate over limit for a lower bound. The
line is that of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | a1 | both set-ups, every reported mode: `residual_share` in `[0, 1 + 1e-10]` (T-F, line 196); `abs(residual_share - s_ind)` against the share recomputed from the public shapes, residual vectors and consistent mass (line 197) | in range; `<= 1e-10` | ADR 0467 P1; tolerance table, "Same discrete problem by two routes" | in range; `2.2e-15` | 4.5e4 | code verification |
| P2 | a2 | both set-ups: the flag is exactly `share > PSEUDO_SHARE`, `PSEUDO_SHARE == 0.1`, `pseudo_modes` equals the count flagged, the note naming the count present iff it is positive (T-F, line 202) | exact | ADR 0467 P2 (the acceptance's "above a registered threshold") | holds (7 and 8 flagged) | 1 | code verification |
| T0 | a3 | `c = 0.9 Z`: the three oscillating targets not flagged (T-F, line 222); their largest share (line 223) | `false`; `<= 1e-2` | ADR 0467 T0 (the acceptance's "not flagged") | none flagged; `1.46e-4` | 68 | code verification |
| T1 | a3 | `c = 2 Z`: the real target and the three oscillating targets not flagged (line 222); their largest share (line 223) | `false`; `<= 1e-2` | ADR 0467 T1 | none flagged; `1.70e-4` | 59 | code verification |
| R1 | a4 | `c = 0.9 Z`: every non-oscillating root reported is flagged, and there is one (T-F, line 231) | all | ADR 0467 R1 (the acceptance's "every other real root is") | 6 of 6 | 1 | code verification |
| R2 | a4 | `c = 2 Z`: every non-oscillating root except the target of smallest modulus is flagged (line 231) | all | ADR 0467 R2 | 7 of 7 | 1 | code verification |
| M1 | a4 (margin) | the smallest share among the R1 and R2 roots (T-F, line 236) | `>= 0.3` | ADR 0467 M1 | `1.0` (0.9 Z), `0.682` (2 Z) | 2.3 | code verification |
| M2 | a2 (margin) | the largest share of an unflagged oscillating root, both set-ups (T-F, line 246); the count of flagged oscillating roots printed (line 245) | `<= 5e-2` | ADR 0467 M2 | `1.27e-2`, `1.50e-2`; 1 each | 3.3 | code verification |
| H1 | a1 | 1 and 4 threads, option on: every `residual_share` and `pseudo` bit-identical (T-F, line 259) | bits | ADR 0467 H1; tolerance table, "Bit-identity of default output" | identical | 1 | code verification |
| D1a | a5 | the nine digests of the set-ups without the option equal the constants `BASE` of ADR 0464 (T-B1, line 197) | `==` (9 of 9) | rule 3; ADR 0467 D1; tolerance table, "Bit-identity of default output" | 9 of 9 | 1 | unchanged default output |
| D1b | a5 | without the option, bar at `Z/2`, `2 Z`, `0.9 Z`: every share `0.0` in bits, no flag, `pseudo_modes == 0`, no note naming a pseudo-mode (T-D, line 278) | holds | rule 3; ADR 0467 D1 | holds | 1 | unchanged default output |
| D2 | a5 | option on with no dashpot (cantilever, Rayleigh; loss factor): equal to the option off in every field, shares 0, no flag (T-D, line 300) | bits | rule 3; ADR 0467 D2 | identical | 1 | unchanged default output |
| D3b | a5 | option on, both bar set-ups: the digest of every number of the result without the notes, plus the residual vectors, equals the constants `ON_NUMBERS` printed at main 69cb996a (T-B3, line 261) | `==` (2 of 2) | ADR 0467 amendment 1 (D3b); rule 3 | 2 of 2 | 1 | unchanged default output |
| E1 | a5 | `sa_damped`, `sa_damped_residual`, `sa_damped_residual_default_bits`, `sa_scaffold` pass unedited | pass | ADR 0467 E1; rule 3 | pass | 1 | unchanged default output |
| B1 | a5 | `cargo test -p rcfd-api --release --test baseline_hashes` passes | passes | rule 3 | passes | 1 | unchanged default output |
| B2 | a5 | `cargo test -p rcfd-fem --release --lib`, unedited and passing | pass | rule 3 | pass | 1 | unchanged default output |
| B3 | a5 | `git diff 0c7b2152 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_damped_flag.mutation.patch` | as stated | rule 3 (no library line changes) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the references are the closed-form
target roots of F-532 and the code's own earlier output).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` (the batched `cargo fmt -p rcfd-fem --check`) and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose `tests/` gets the patch file; no source
of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`),
`python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`. Each is
made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls of this item are the default rows: D1b and D2 require share `0.0` and no flag where there are no
residual vectors, and R1, R2 require the flag where the share is near 1. ADR 0467 registered no further control; none is
added (no new test, by the brief).

The mutations are ADR 0467's MU1 to MU7, written now against main (line numbers of 0c7b2152 in
`crates/rcfd-fem/src/damped.rs`). The catching rows are fixed here from ADR 0467's registered and measured tables of
mutations:

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed, rule 16) | line 332: the share of the mode coordinates instead, `1.0 - quad(m - r) / whole` | P1, T0, R1, M1 |
| MU2 | line 448: `pseudo: residual_share < PSEUDO_SHARE` (flag when below) | P2, T0, R1, M2, D1b |
| MU3 | line 332: only the first residual vector's coordinate counted, the quotient `mr[k * m + k] * abs(x[k])^2 / whole` with `k = m - r` | P1, R1, R2, M1 |
| MU4 | line 68: `PSEUDO_SHARE = 0.9` | P2, R2, M2 |
| MU5 | line 68: `PSEUDO_SHARE = 1e-4` | P2, T0, T1 |
| MU6 | line 906: `pseudo_modes` not set (`0`; the note then missing too) | P2 |
| MU7 | line 437: share `1.0` without residual vectors (a flag in the default path) | D1a, D1b, D2 |

MU1 is committed as `crates/rcfd-fem/tests/sa_damped_flag.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_damped_flag
flags_on_the_bar_near_the_impedance` (the test of P1, T0, R1 and M1, which must fail under it).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). For each, `cargo test -p rcfd-fem --release
--target-dir target/mutation --no-fail-fast --test sa_damped_flag --test sa_damped_flag_default_bits -- --test-threads=1
--nocapture` is run once (the ignored record is not run), and the rows that print `MISSED`, the digests that differ and
the tests that fail are recorded. MU1 is applied in the copy by `git apply` of the committed patch, and its first line's
command is run there as well. A mutation is caught if any registered row it must be caught by misses (a panic misses the
rows of its test). A mutant that does not compile is not a run, and is reported as such. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 70000

(Expected done: the library and the test files are those of ADR 0467's runs, which met every row, and D3b is registered
from the start. No further registration. No heavy run: two test targets of ordinary release tests and four existing
ones; the mutation builds rebuild `rcfd-fem` in one copy. No question for the maintainer expected. Bytes to read: the
brief's reading list 33794, the two test files about 21000, the sites and ADR 0880.)

## Decision rule

- **done** for F-548: P1, P2, T0, T1, R1, R2, M1, M2 and H1 hold in their single registered run, with no amendment of
  this registration; the defaults are bit-identical (D1a, D1b, D2, D3b, E1, B1, B2, B3); and each of MU1 to MU7 is caught
  by at least one of the rows it must be caught by.
- **partial**: otherwise, with the share reported (P1 holds): a row missed (recorded as a miss with its number and cause;
  by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays
  partial), a row met only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the share not reported or not in range (P1 does not hold), or the test files could not be run.

## What is not covered

- What ADR 0467 lists under "Limits (not covered)": the share is a diagnostic of the Ritz shape, not a bound on the error
  of a root; the threshold is a constant fixed from one-dimensional chain estimates and the structure of the 3-D bar;
  residual vectors of loads, of Rayleigh or loss-factor damping do not exist; flagged roots are kept in the results.
- ADR 0467's remaining questions (flags on oscillating pseudo-roots; a caller-set threshold) are not this work's.
- The ignored record `d3_option_on_results_unchanged_known_miss` and the ignored records of `sa_scaffold.rs` are not run,
  as rule 2 holds them.

## Addendum 1: results (2026-11-30)

Commits: the registration 44c64fdd (alone); the committed mutation MU1, 01b60031 (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at
01b60031 (log `f548-damped-pseudo-mode-unamended-scratch/run1.log`): `sa_damped_flag` 2 passed, `sa_damped_flag_default_bits`
2 passed and 1 ignored (the D3 record), no row printed `MISSED`. The default checks, made once each (log `run2.log`).
Every number below is the one those runs printed; each equals ADR 0467's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| P1 | in range; `<= 1e-10` | in range both; `1.22e-15` (0.9 Z), `2.22e-15` (2 Z) | yes |
| P2 | exact | holds; 7 flagged (0.9 Z), 8 (2 Z), note present | yes |
| T0 | `false`; `<= 1e-2` | none flagged; `1.4628e-4` | yes |
| T1 | `false`; `<= 1e-2` | none flagged; `1.7007e-4` (real target `3.22e-6`) | yes |
| R1 | all | 6 of 6 flagged (share 1.0) | yes |
| R2 | all | 7 of 7 flagged | yes |
| M1 | `>= 0.3` | `1.0` (0.9 Z), `0.68226` (2 Z) | yes |
| M2 | `<= 5e-2` | `1.2731e-2` (0.9 Z), `1.5041e-2` (2 Z); flagged oscillating 1 each (`0.3989`, `0.1816`) | yes |
| H1 | bits | identical, both set-ups | yes |
| D1a | 9 of 9 | 9 of 9 digests equal | yes |
| D1b | holds | `Z/2`, `2 Z`, `0.9 Z`: share 0, no flag, no count, no note | yes |
| D2 | bits | Rayleigh and loss factor: on equals off, no flag | yes |
| D3b | 2 of 2 | 2 of 2 digests equal | yes |
| E1 | pass | `sa_damped` 7, `sa_damped_residual` 5, `sa_damped_residual_default_bits` 1, `sa_scaffold` 9 passed (32 ignored, its own) | yes |
| B1 | passes | `baseline_hashes` 3 passed, 1 ignored (its own, unchanged) | yes |
| B2 | pass | `rcfd-fem --lib`: 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff 0c7b2152 --stat -- crates`: the patch file only (14 lines) | yes |

`python scripts/fmt_check.py rcfd-fem`: 385 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean (exit 0). All 99 committed `crates/*/tests/*.mutation.patch` files apply to the
branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 01b60031, `mutate.py` and `run_mut.sh` in the scratch folder, target
`target/mutation` in the copy, one `Compiling rcfd-fem` per mutation in each log, `mut_*.log`; each run once with
`--no-fail-fast`; the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by (rows that printed `MISSED`, digests that differ, tests that failed) | As registered |
| --- | --- | --- | --- |
| MU1 `1 - share` (committed) | P1, T0, R1, M1 | P1 (`1.0`), T0, T1 (largest target share `0.99999`), R1, R2, M1 (`0`); the committed patch's own command in the copy failed (exit 101) | yes |
| MU2 flag when below | P2, T0, R1, M2, D1b | P2 (20 flagged), T0, T1, R1, R2, M2 (`0.399`, `0.182`), D1b, D2, D1a (0 of 9) | yes |
| MU3 only the first residual coordinate | P1, R1, R2, M1 | P1 (`0.998`, `0.9998`), R1, R2, M1 (`2.33e-3`, `1.78e-4`) | yes |
| MU4 threshold 0.9 | P2, R2, M2 | P2, R2, M2 (`0.399`, `0.182`) | yes |
| MU5 threshold 1e-4 | P2, T0, T1 | P2 (25 flagged), T0, T1 | yes |
| MU6 count not set | P2 | P2 (both set-ups) | yes |
| MU7 share 1.0 without the option | D1a, D1b, D2 | D1a (0 of 9), D1b, D2 | yes |

**Deviations.** One, in the mutation step. The first pass of `run_mut.sh` applied MU1 by the committed patch, but
`mutate.py` stopped for MU2 to MU7 before writing the source (`TypeError`: the `newline` argument of `Path.write_text` is
not in the Python of this machine), so those six runs built the unmutated copy: no mutant was built, all their tests
passed, and they are not mutation runs (kept as `mut_MU2_notapplied.log` to `mut_MU7_notapplied.log`, with empty diffs).
The script's write was corrected (`open(..., newline="")`), the mutations, sites and catching rows unchanged, and MU2 to
MU7 were then built and run once each (`mut_MU2.log` to `mut_MU7.log`, each with its diff). No registered test, limit or
row was changed, and no registered run was repeated. `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed, and their results are in the report to the lead.

What was not run: the ignored record `d3_option_on_results_unchanged_known_miss` and the ignored records of
`sa_scaffold.rs` (rule 2, as registered).

Size (actual): done; 0; 0; 0; 75000

**Decision by the registered rule: done.** P1, P2, T0, T1, R1, R2, M1, M2 and H1 hold in their single registered run,
with no amendment of this registration (D3b registered from the start); the defaults are bit-identical (D1a, D1b, D2,
D3b, E1, B1, B2, B3); each of MU1 to MU7 is caught by a row it had to be caught by. The repeat of MU2 to MU7 after a
script fault that built no mutant is disclosed above for the lead to weigh.

### Open questions for the maintainer

None. No question of scope came up: ADR 0467's remaining questions (flags on oscillating pseudo-roots, a caller-set
threshold) and its limits not covered are outside F-548's acceptance.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0886, 2026-11-30, done: ADR 0467's checks run again on main as registered, with D3b (option-on numbers without the notes) registered from the start and no amendment, no change of library or test; the share agrees with the one recomputed from the public shapes within 2.2e-15; on the bar of F-532 with 20 modes and the residual vectors the target roots are not flagged (shares at most 1.70e-4, limit 1e-2) and every other real root is (6 and 7 roots, smallest share 0.682, limit 0.3); the largest unflagged oscillating share is 1.50e-2 (limit 5e-2); defaults bit-identical (9 of 9 and 2 of 2 digests, baseline_hashes pass); seven of seven mutations caught (MU1 committed as a patch).
