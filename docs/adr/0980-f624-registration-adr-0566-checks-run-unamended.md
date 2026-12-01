# ADR 0980: F-624 registration: ADR 0566's checks of the cached dissection order and symbolic analysis, run again on main with A4 in its amended form and no amendment

Status: **REGISTERED 2026-12-01, written before any code of F-624 under this registration and before any run of its
checks.** Before this text nothing of this registration was compiled or run except the build of the `docs_site` test
binary of `rcfd-cli` (the brief's link check, not a check of F-624): the files under "What was read" were read, `df -h /e`
gave 464 GB free on E:, free physical memory was 15.8 GB, and every number below that is not a limit is taken from ADR
0566's Addendum 1 or ADR 0979's Addendum 1, not measured again. Results go in the addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f624-a4-unamended.md` ([the brief](briefs/f624-a4-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f624-a4-unamended`, at the
brief's commit 273d4ea3 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f624-a4-unamended-scratch`, with `CARGO_TARGET_DIR` its `target` and `CARGO_BUILD_JOBS=8`. This
is a further registration of roadmap item F-624 under rule 13; its parent is
[ADR 0566](0566-f624-registration-cached-dissection-order-and-symbolic-analysis-of-the-newton-supernodal-factor.md), whose
checks it runs again, and its time clause is the record of
[ADR 0979](0979-f655-registration-adr-0566-heavy-record-on-a-quiet-machine.md) (F-655).

## The item and the lead's decision

The acceptance of F-624 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The supernodal factor of NewtonOptions reuses its nested dissection order and symbolic analysis while the tangent's pattern is unchanged, with the same bits as without the reuse: the total Lagrangian contact solve of the ADR 0517 hub at 16 cells (d = 1e-4 a) in under a third of the present time, measured with no other build on the machine, and every result of ADR 0542 bit-identical.

Its gap: "ADR 0566's check A4 was met only after its amendment 1, so ADR 0566's decision rule keeps F-624 partial. The time
clause is met on a quiet machine by F-655 (ADR 0979, 2026-12-01): min(t_s)/min(t_p) 0.216 against 1/3, no cargo or rustc
at any of 39 samples, the digests of ADR 0542 kept."

The lead's decision of 2026-11-30 (in the brief): ADR 0566's checks are run again on main, with its fast checks registered
from the start, A4 in amendment 1's form (the two refusals compared by their `Debug` text and their kind, the test
`f624_a4_refusals_equal_amended`), the others and the mutations as ADR 0566 registered them, limits unchanged; the time
clause is F-655's heavy record (ADR 0979), cited and not run again; ADR 0566's first A4 test stays an ignored record; no code
change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing
instruction of 2026-11-26 (go with the recommended option always). Scope that ADR 0566 names as not covered is not this
work's.

ADR 0566's clauses are kept: **a0** every limit registered; **a1** the supernodal factor of `NewtonOptions` reuses its
nested dissection order and symbolic analysis while the tangent's pattern is unchanged; **a2** with the same bits as
without the reuse; **a3** ADR 0517's hub at 16 cells, `d = 1e-4 a`, in under a third of the present time; **a4** measured
with no other build on the machine; **a5** every result of ADR 0542 bit-identical.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0566 in full (the acceptance and its clauses a0 to a5,
findings 1 to 3, the probe, D1 and D2, the time protocol, the checks, the controls N1 to N3, the mutations M1 to M7, the
decision rule, amendment 1, Addendum 1 and its roadmap entries); ADR 0979 in full (the quiet-machine heavy record and its
results); [ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the form of a registration that runs a
parent's checks again; the test files on main in full: `crates/rcfd-linalg/tests/sa_supernodal_analysis_f624.rs` (252
lines), and by their parts `crates/rcfd-linalg/tests/sa_supernodal_f624_bits.rs` (lines 1 to 14, 120 to 136),
`crates/rcfd-fem/tests/sa_newton_reuse_f624.rs` (lines 1 to 161), `crates/rcfd-fem/tests/sa_newton_f624_bits.rs` (lines 1
to 14, 79 to 104), `crates/rcfd-fem/tests/f624_common/mod.rs` (`Checks`, lines 39 to 48); the committed patch
`crates/rcfd-fem/tests/sa_newton_reuse_f624.mutation.patch` (ADR 0979's MU1); the code at the mutation sites:
`crates/rcfd-linalg/src/sparse_chol.rs` (the extend-add loop at line 1310, `SupernodalAnalysis::matches` at lines 1467 to
1469, `SupernodalLdlt::factor_analysed` at lines 1520 to 1545) and `crates/rcfd-fem/src/nonlinear.rs` (`factor_solve`,
lines 2445 to 2490); the heads of the existing bit records ADR 0566 named (`sa_newton_f618_default_bits.rs`,
`sa_newton_supernodal_f618.rs`, `sa_f594_bits.rs`, `sa_contact_default_bits.rs` of ADR 0507,
`sa_contact_f615_default_bits.rs` of ADR 0533, `sa_contact_project_f604_default_bits.rs` of ADR 0517, all in
`crates/rcfd-fem/tests`); ADR 0566's mutation script `w49i-work/f624-scratch/mutate.py` (its exact texts of M1 to M7);
the rows of [the tolerance table](../process/tolerances.md); the roadmap entry of F-624 (by a script). No source outside
the repository; no vendor's.

**Main against what ADR 0566 measured.** 7e6abe04 is ADR 0566's last code commit (the clippy fix of its test, after
amendment 1 at 53f6a05c) and an ancestor of main. `git diff --stat 7e6abe04 273d4ea3` over the code and tests of the checks
gives:

- unchanged (empty diff): `crates/rcfd-linalg/src/sparse_chol.rs` (`SupernodalAnalysis`, `factor_analysed`, `analyse`,
  `numeric`, the dissection), `skyline.rs` (`validate`, `SkylineError`), `reorder.rs`, `cskyline.rs`; the four F-624 test
  files and `f624_common`;
- changed, in `rcfd-linalg`: `matrix.rs` (ADR 0943: `CsrMatrix::from_triplets` skips a row whose columns are already
  sorted and otherwise sorts the (column, value) pairs with the same stable sort by column, so the stored order is the
  same; the product of two matrices runs serially for short loops) and `vecops.rs` (ADR 0943's serial path for short
  loops, documented as computing the same chunks in the same order); neither is called by the supernodal factor's
  arithmetic, but `from_triplets` builds every matrix of the checks;
- changed, in `rcfd-fem`: `nonlinear.rs` (1224 insertions) and `contact.rs` (164) by later opt-in items, the ones ADR 0979
  lists; in `factor_solve` an `indefinite` branch (F-774, off by default) now precedes the supernodal arm, whose text
  (the cached analysis, the counters, `factor_analysed`, the refusals) is ADR 0566's.

So A3, A4, A5 and N2 run the code ADR 0566 measured, on matrices built by a `from_triplets` that should store the same
order; the fem checks run ADR 0566's supernodal arm behind default-off branches. The bit records (G1 to G8, V0 and ADR
0542's records) decide both by the bits. ADR 0979's run of V16 and D on main (all digests kept) already showed the hub's
bits unchanged.

No arithmetic was done for this registration beyond the margins of the check table (limit over the estimate).

## Design

No design of its own. The design is ADR 0566 D1 and D2 (the analysis of one pattern with its value map, the factor of an
analysed pattern that validates first, the one-slot cache in the Newton driver and its counters); the code is the library
on main and the tests are the test files on main, none changed. No new test is written: every clause has a test on main
(the table gives the assertion of each), and A4 in amendment 1's form is on main as `f624_a4_refusals_equal_amended` (line
172), registered here from the start. ADR 0566's first A4 test, `f624_a4_refusals_equal` (line 134), stays an ignored record
and is not run. No new mutation patch: one is committed for `sa_newton_reuse_f624.rs` (ADR 0979, M3 of ADR 0566) and still
applies to 273d4ea3 (`git apply --check`), so rule 16 is met by it.

### The registered run

Made once, in the worktree, in this order, each command once:

1. `cargo test -p rcfd-linalg --release --lib --test sa_supernodal_analysis_f624 --test sa_supernodal_f624_bits --test
   sa_supernodal --test sa_supernodal_complex -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-fem --release --lib --test sa_newton_reuse_f624 --test sa_newton_f624_bits --test
   sa_newton_f618_default_bits --test sa_newton_supernodal_f618 --test sa_f594_bits --test sa_contact_default_bits --test
   sa_contact_f615_default_bits --test sa_contact_project_f604_default_bits -- --test-threads=1 --nocapture`
3. `cargo test -p rcfd-api --release --test baseline_hashes`

Ignored tests are not run: ADR 0566's first A4 test and its heavy record, ADR 0542's heavy record in
`sa_newton_supernodal_f618.rs`, and the ignored tests of the `--lib` targets. Before the run, by rule 7:
`python scripts/fmt_check.py rcfd-linalg rcfd-fem` and `cargo clippy -p rcfd-linalg -p rcfd-fem --release --all-targets --
-D warnings` (the two crates whose checks run; no source of either changes).

## Checks

Every limit is ADR 0566's, unchanged (A4 in its amendment 1's form, whose limit is the registered "equal"). Estimates are
ADR 0566's measured numbers (Addendum 1), or ADR 0979's for the cited rows; margins are limit over estimate, 1 for an
exact equality. The line is that of the assertion or of the call that records the row (`Checks::holds` prints `holds` or
`MISSED`; `Checks::finish` asserts, `f624_common/mod.rs` lines 39 to 47).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a3 | cited, not run: ADR 0979 T1, ADR 0566's heavy record `f624_tl_hub_n16_reuse_against_present_heavy` on main, `min(t_s) / min(t_p)` over five alternating pairs at `n = 16`, `d = 1e-4 a` | `< 1/3` | the acceptance of F-624; ADR 0566 T1 | `0.2163` (ADR 0979) | 1.54 | unchanged default output |
| Q | a4 | cited, not run: ADR 0979 Q, `cargo` and `rustc` processes at every 5 s sample of that run | 0 at every sample | the acceptance of F-624; ADR 0566 Q | 0 at 39 of 39 (ADR 0979) | 1 | code verification |
| V16 | a5 | cited, not run: ADR 0979 V16, the digests of the five supernodal and five present solves of that run | `0xfc936c7553ff35d5` each; `0xa5faff8918362a96` each | ADR 0566 V16 (ADR 0542's digests); tolerance table, "Bit-identity of default output" | all ten kept (ADR 0979) | 1 | unchanged default output |
| D | a2, a5 | cited, not run: ADR 0979 D, the supernodal solve of that run in a pool of one thread | `0xfc936c7553ff35d5` | ADR 0566 D | kept (ADR 0979) | 1 | unchanged default output |
| A1 | a1 | `f624_a_counts_and_bits_cantilever` (`sa_newton_reuse_f624.rs`), ADR 0542 Q5's cantilever, two calls of `solve_from_reusing` with one `FactorReuse`: `analyses()` (line 112); `factorisations()` against the corrections (line 113) | `1`; equal | ADR 0566 A1 | `1`; `13` of `13` | 1 | code verification |
| A1b | a1 | the same test, a second `FactorReuse`, the second call with the off-pattern zero entries: `analyses()` (line 126) | `2` | ADR 0566 A1b | `2` | 1 | code verification |
| A2 | a2 | the same test: A1's and A1b's two calls against `solve_from` without the reuse, displacement, internal force, residuals, energies (lines 132 to 139) | bit for bit | ADR 0566 A2; tolerance table, "Bit-identity of default output" | four of four equal | 1 | code verification |
| A3 | a2 | `f624_a3_analysed_factor_bit_for_bit` (`sa_supernodal_analysis_f624.rs`, assertion line 128): `factor_analysed` with the analysis of `lap7(10)` and of `lap7(24)` against `factor`, the same and the rescaled matrix: order, pivots, every column, a solve, the counts | bit for bit and equal | ADR 0566 A3; tolerance table, "Bit-identity of default output" | all equal | 1 | code verification |
| A4 | a2 | `f624_a4_refusals_equal_amended` (same file, comparison line 200, assertion line 204): the refusals of `factor_analysed` with the analysis of `lap7(10)` and of `factor` for the indefinite, NaN and unsymmetric matrices, compared by `Debug` text and kind | equal, all three | ADR 0566 A4, in its amendment 1's form | equal, all three | 1 | code verification |
| A5 | a1 (D1) | `f624_a5_order_and_not_square` (same file, lines 212, 218, 223): the analysis' order is `nested_dissection_order`; the pattern matches; `NotSquare` for 2 x 3 | equal; holds; holds | ADR 0566 A5 | as stated | 1 | code verification |
| V0 | a5 | `f624_v0_tl_hub_n4_adr0542_bits` (`sa_newton_reuse_f624.rs`, line 27): ADR 0542's hub at `n = 4`, `d = 1e-4 a`, by `ContactOptions::factor` and by `NewtonOptions::factor` | `0xecd8f40c5721a14f` both | ADR 0566 V0 (ADR 0542 C1) | both | 1 | unchanged default output |
| G1G2 | a2, defaults | `f624_b_g1_g2_supernodal_bits` (`sa_supernodal_f624_bits.rs`, lines 131, 132): the real and complex supernodal factors' bits recorded before ADR 0566's code | the four recorded digests | ADR 0566 B (G1, G2) | equal | 1 | unchanged default output |
| G3G8 | a2, a5, defaults | `f624_b_g3_to_g8_newton_bits` (`sa_newton_f624_bits.rs`, line 93): the hub at `n = 8`, the cantilever with and without the device, the error text at `d = 1e-3 a`, both factors | the six recorded digests | ADR 0566 B (G3 to G8) | equal | 1 | unchanged default output |
| BX | a5, defaults | the existing records ADR 0566 named, unedited and passing: `sa_supernodal`, `sa_supernodal_complex` (rcfd-linalg); `sa_newton_f618_default_bits`, the fast tests of `sa_newton_supernodal_f618` (ADR 0542), `sa_f594_bits`, `sa_contact_default_bits` (ADR 0507), `sa_contact_f615_default_bits` (ADR 0533), `sa_contact_project_f604_default_bits` (ADR 0517) | pass | ADR 0566 B; rule 3 | pass | 1 | unchanged default output |
| BL | defaults | `cargo test -p rcfd-linalg --release --lib`; `cargo test -p rcfd-fem --release --lib` | pass | rule 7 | pass | 1 | unchanged default output |
| BH | defaults | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; ADR 0566 B | pass | 1 | unchanged default output |
| BC | defaults | this work changes no source or test: `git diff 273d4ea3 --stat -- crates` empty at the branch head | empty | rule 3 | empty | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

A miss is recorded as a miss with its number and its cause and is not run again; by rule 2 it would be held as a
`*_known_miss` record with its limit intact, which needs an amendment, and the item would stay partial.

## Negative controls and planned mutations

Controls, ADR 0566's, each must hold so that the equality checks are not vacuous:

| Id | Control (test, line) | Must hold |
|---|---|---|
| N1 | A1 with the envelope factor: `analyses()` and `factorisations()` (`f624_a_counts_and_bits_cantilever`, line 149) | both 0 |
| N2 | `factor_analysed` of a matrix of the same `n` and entry count as `lap7(4)`, one pair moved (`f624_n2_another_pattern_panics`, `should_panic` line 232) | panics with "the analysis of another pattern" |
| N3 | A1b's count is not A1's (`f624_a_counts_and_bits_cantilever`, line 127) | `2 != 1` |

The mutations are ADR 0566's seven, by the exact texts of its `mutate.py`, each found once in main (line of 273d4ea3):

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| M1 | `matches` returns `true` (`sparse_chol.rs` line 1468) | A1b (and N2) |
| M2 | `matches` compares `n` and the entry count only: `a.n == self.n && a.col.len() == self.col.len()` (line 1468) | N2 |
| M3 (committed, rule 16) | an analysis at every factorisation: `factor_solve`'s test of the cached analysis replaced by `if true {` (`nonlinear.rs` line 2453); applied by `git apply` of `crates/rcfd-fem/tests/sa_newton_reuse_f624.mutation.patch` | A1 |
| M4 | `factor_analysed` skips `validate(a, 1e-12)?;` (`sparse_chol.rs` line 1529) | A4 |
| M5 | in `numeric`, the children's updates added in decreasing child order: `for &ch in &children[s]` -> `for &ch in children[s].iter().rev()` (line 1310) | G1G2 |
| M6 | every diagonal value placed as 0: in `factor_analysed` the diagonal map's closure gives `0.0` always (line 1534) | A3 |
| M7 | the envelope arm of `factor_solve` increments `factorisations` before `SkylineLdlt::factor` (`nonlinear.rs` line 2480) | N1 |

How. One `git archive` copy of the branch head (after this commit) in the scratch folder, made a git repository of one
commit so that `git diff --stat` shows each change; each mutation alone, by a script, by exact text replacement (M3 by
`git apply` of the committed patch), `git diff --stat` shown before each run, the copy reset after each; built with
`--target-dir target/mutation` inside the copy. For each mutation the four F-624 test files are run once:
`cargo test -p rcfd-linalg --release --target-dir target/mutation --no-fail-fast --test sa_supernodal_analysis_f624 --test
sa_supernodal_f624_bits -- --test-threads=1 --nocapture` and `cargo test -p rcfd-fem --release --target-dir
target/mutation --no-fail-fast --test sa_newton_reuse_f624 --test sa_newton_f624_bits -- --test-threads=1 --nocapture`
(the heavy record and the ignored A4 record not run). For M3 the committed patch's own command is that run's
`f624_a_counts_and_bits_cantilever`. A mutation is caught when a row or control its line names fails; that the mutated code
is reached is shown by the log's `Compiling` line of the mutated crate and by the failing row, or, for a survivor, said with
the test that calls the mutated function. The copy is deleted at the end.

## Size

Size (agent): done; 0; 0; 0; 160000

(Expected done: the code at the checks' paths is the code ADR 0566 measured, A4's amended form met on fb6db7c9 and the
quiet-machine time is ADR 0979's. No further registration. No heavy run: the heavy record is cited; the mutation builds
rebuild `rcfd-linalg` and `rcfd-fem` in one copy. No question for the maintainer expected. Bytes to read: the brief's 50086
plus ADR 0979, the test files and the sites.)

## Decision rule

- **done** for F-624: every clause holds in its registered run with no amendment of this registration (A1, A1b, A2, A3,
  A4, A5, V0, G1G2, G3G8, BX, BL, BH, BC met; T1, Q, V16 and D by ADR 0979's record); the defaults are bit-identical (V0,
  G1G2, G3G8, BX, BL, BH, BC); N1, N2 and N3 hold; and each of M1 to M7 is caught by a check its row names.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause), a row met only after an
  amendment, a row not run, a control that does not hold, or a mutation not caught by a check its row names.
- **todo**: the test files could not be built or run.

## What is not covered

- What ADR 0566 lists under "Limits (not covered)": one cached pattern, the reuse of `solve_from` across user calls without
  `solve_from_reusing`, the numeric phase unchanged, ADR 0542's open questions 1 to 3 (case-file key, default factor,
  `SparseMinimumDegree`).
- ADR 0566's heavy record is not run again (ADR 0979's run is cited); ADR 0566's first A4 test and ADR 0542's heavy record
  stay ignored records.
- The whole `rcfd-linalg` and `rcfd-fem` integration suites, which ADR 0566's B ran: left to the lead's push and full run
  (rule 7); the named files above are run.
