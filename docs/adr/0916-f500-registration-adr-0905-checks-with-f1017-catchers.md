# ADR 0916: F-500 registration: ADR 0905's checks of the rotating modes of a cyclic sector, with F-1017's checks as the catchers of M3 and M4

Status: **REGISTERED 2026-11-30, written before any code of F-500 under this registration and before any run of its
checks.** Before this text nothing of this registration was compiled or run: the files under "What was read" were read,
and the estimates below are the measured numbers of ADR 0905's and ADR 0914's Addenda 1, not measured again. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f500-with-f1017-catchers.md` ([the brief](briefs/f500-with-f1017-catchers.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f500-with-f1017-catchers`, at
the brief's commit 47f21af0 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f500-with-f1017-catchers-scratch`. This is a further registration of roadmap item F-500; its
earlier registrations are [ADR 0407](0407-f500-registration-rotating-modes-of-a-cyclic-sector.md) and
[ADR 0905](0905-f500-registration-adr-0407-checks-run-unamended.md); the catchers are those of F-1017,
[ADR 0914](0914-f1017-registration-pair-family-loss-and-rest-shift-checks.md).

## The item and the lead's decision

The acceptance of F-500 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. K_eff(Omega) of F-396 on the cyclic harmonic pair of ADR 0386/0395 with the pre-stress of the index-0 sector: at each harmonic index h and speed the frequencies of the sector equal those of the full rotor mesh for that nodal-diameter family within 1e-8 relative; at Omega = 0 the bits of the cyclic modes of F-394; a loss of stiffness is reported per index and speed; the Campbell table holds one family of tracks per index, with the crossings with the engine orders.

Its gap is ADR 0905's: every registered check met with no amendment; M3 and M4 not caught on the disc D; Coriolis
neglected (F-499).

The lead's decision of 2026-11-29 (in the brief): ADR 0905's checks are run again on main, with ADR 0914's rows Q1 to Q3
registered from the start as M3's catchers and Z1 as M4's, and ADR 0905's rows and other mutations as it registered them;
no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always). Coriolis (F-499) and the scope ADR 0905 names as not covered are not
this work's.

The clauses keep ADR 0407's numbering: **b0** every limit registered; **b1** the sector at every index and speed equals
the full rotor for that nodal-diameter family within `1e-8` relative; **b2** at `Omega = 0` the bits of
`cyclic::modal_analysis_harmonic` (the cyclic modes of F-394); **b3** a loss of stiffness reported per index and speed;
**b4** the Campbell table: one family of tracks per index, with the engine-order crossings.

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, first. ADR 0905 in full (the item, what main holds, the
checks, the controls, the mutations M1 to M7, the decision rule, Addendum 1 and the lead's answer). ADR 0914 in full (the
reasoning on why D did not see M3 and M4, T-Q and T-Z, the rows Q0 to Q3, Z0, Z1, the controls NQ and NZ, Addendum 1).
On main (47f21af0): `crates/rcfd-fem/tests/si_rotating_cyclic_loss_rest_f1017.rs` (275 lines, in full) and its committed
patch; the committed patch `crates/rcfd-fem/tests/si_rotating_cyclic.mutation.patch` (M6); the test and finish lines of
`crates/rcfd-fem/tests/si_rotating_cyclic.rs` (by `grep`). ADR 0905's scratch scripts `mutate_0407.py`,
`run_mutations.py` and `run1.sh` (in `w49i-work/f500-rotating-cyclic-sector-unamended-scratch`), for the exact texts of M1
to M7 and the form of the runs. The roadmap entries of F-500 and F-1017 (by a script).

Since ADR 0905's base 874569a4, `git log` shows no change of `rotating.rs`, `cyclic.rs`, `mpc.rs`, `eigen.rs` or
`si_rotating_cyclic.rs`; `git diff 874569a4 47f21af0 --stat -- crates` lists only F-1017's test file and its patch among
the files these checks reach. So every line number of ADR 0905's table holds at 47f21af0, and each of the seven texts of
`mutate_0407.py` is in `rotating.rs` exactly once, at lines 1342, 1341, 1381, 1330, 1559, 1137, 1338 for M1 to M7
(checked by a script). Both mutated lines of M3 and M4 are reached by registered tests: line 1381 by Q (index `k_P` at
`Omega_P` returns there; ADR 0914 Addendum 1 measured `Some(2)` from it) and by T3, line 1330 by T2 and Z1 (every
`modes(k, 0)`).

A mutation patch is committed beside each of the two test files (M6 by ADR 0905, M3 by ADR 0914), so rule 16 needs none
from this work, and none is added.

No arithmetic was done for this registration beyond the margins of the check table.

## What main holds of the checks

In `crates/rcfd-fem/tests/si_rotating_cyclic.rs` (ADR 0905's T1 to T8, lines as listed there, each test ending in
`ch.finish()`): T1 `c1_c2_sector_equals_full_rotor_by_family` (191, finish 308); T2 `c3_zero_speed_bits_and_continuity`
(318, 370); T3 `l1_l2_loss_of_stiffness_per_index` (376, 433); T5 `p1_p2b_p3_p5_campbell_by_family_amended` (598, 751);
T6 `p2c_campbell_with_both_effects` (756, 808); T7 `p4_engine_order_excitation` (814, 844); T8 `r1_refusals` (860, 916).
T4 (line 440) is ADR 0407's ignored record and is not run (rule 2).

In `crates/rcfd-fem/tests/si_rotating_cyclic_loss_rest_f1017.rs` (ADR 0914), each test ending in `ch.finish()` (the
assertion at line 38): TQ `q1_q3_pair_family_loss_count` (line 129, finish 210); TZ
`z0_z1_free_sector_rest_bits_at_automatic_shift` (line 216, finish 274).

Every clause has a test on main, so no new test is written.

## Design

No design of its own: ADR 0407 D1 to D4 with its amendment 1's tracker, as on main, and ADR 0914's T-Q and T-Z. No
library, test, golden or patch file changes; nothing under `crates/` is added.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit of this registration, by one script:

1. R-1: `cargo test -p rcfd-fem --release --test si_rotating_cyclic --test si_rotating_cyclic_loss_rest_f1017 --
   --nocapture --test-threads=2`.
2. R-2: `cargo test -p rcfd-fem --release --test si_rotating --test si_cyclic --test si_cyclic_harmonic --
   --test-threads=2`.
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.
4. FMT: `python scripts/fmt_check.py rcfd-fem`; CLIPPY: `cargo clippy -p rcfd-fem --release --all-targets -- -D
   warnings` (no crate is touched; rcfd-fem is the crate whose tests are run, as in ADR 0905).

Every limit is ADR 0905's (for C1 to B3) or ADR 0914's (for Q0 to Z1), unchanged; estimates are their measured numbers;
margins are limit over estimate, "exact" for a bit test or a count. Lines of rows C1 to R1 are of `si_rotating_cyclic.rs`,
of rows Q0 to Z1 of `si_rotating_cyclic_loss_rest_f1017.rs`. `omega_ref`, `Omega_L`, `Omega_P` and `k_P` are derived by
the run by ADR 0407's and ADR 0914's rules.

| Id | Clause | Check (test, lines) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | b1 | T1 lines 242 to 252: at 0, 0.5, 0.9 `omega_ref`, sector eigenvalues of every index below the cut-off against the full rotor's; count, `max abs(sqrt(l_s / l_f) - 1)` | count equal; `<= 1e-8` | the acceptance ("within 1e-8 relative"); ADR 0905 C1 | equal; `8.79e-14` | exact; 1.1e5 | code verification |
| C1b | b1 | T1 lines 253 to 258: the largest pair split of the doubled indices | `<= 1e-8` | ADR 0905 C1b; tolerance table, "Same discrete problem by two routes" | `1.06e-13` | 9.4e4 | code verification |
| C2 | b1 | T1 lines 259 to 272: `abs(RQ_full(expand_k(phi)) / l - 1)` of every sector mode | `<= 1e-8` | the acceptance ("for that nodal-diameter family"); ADR 0905 C2 | `2.02e-13` | 5.0e4 | code verification |
| C3 | b2 | T2 lines 323 to 345: `modes(k, 0)` against `modal_analysis_harmonic`, `k = 0 .. 6`, every field by `to_bits` | identical | the acceptance ("the bits of the cyclic modes of F-394"); tolerance table, "Bit-identity of default output" | identical | exact | unchanged default output |
| C3b | b2 | T5 lines 643 to 650: the speed-0 column of every family against the rest values by `to_bits` | identical | as C3 | identical | exact | unchanged default output |
| C3c | b2 | T2 lines 346 to 355: `modes(k, 1e-6 omega_ref)` against rest | `<= 1e-8` | ADR 0905 C3c | `1.55e-12` | 6.5e3 | code verification |
| C3d | b1 | T2 lines 356 to 369: index 0 at `0.5 omega_ref` against `RotatingPart::modes` | identical | ADR 0905 C3d | identical | exact | code verification |
| Z0 | b2 | TZ lines 232 to 236: `modal_analysis_harmonic` of the free sector F at `k = 0` has a non-zero automatic shift | `!= 0` | ADR 0914 Z0 | `8.6365e5` | exact | code verification |
| Z1 | b2 | TZ lines 237 to 254: for `k = 0 .. 6`, `RotatingSector::modes(k, 0)` of F has the bits of `modal_analysis_harmonic` (every field, `rigid_free`, `==`) | identical | the acceptance ("the bits of the cyclic modes of F-394"); ADR 0914 Z1; tolerance table, "Bit-identity of default output" | identical | exact | unchanged default output |
| L1 | b3 | T3 lines 392 to 419: at `Omega_L`, index `k*` returns `LossOfStiffness` with its index, the speed's bits and `negative >= 1` | each | ADR 0905 L1 | each | exact | code verification |
| L2 | b3 | T3 lines 420 to 432: the full rotor's negative count equals the sum of the index counts; every pair count even | exact | ADR 0905 L2 (ADR 0407 D2, Sylvester's law) | `1 = 1` | exact | code verification |
| L3 | b3 | T1 lines 206 to 219 and 273 to 279: no loss at `0.9 omega_ref`, sector and full rotor | each | ADR 0905 L3 | none | exact | code verification |
| Q0 | b3 | TQ lines 180 to 184: `1 <= k_P <= 5`; index `k_P` at `Omega_P` returns `LossOfStiffness` with `harmonic == k_P`, `multiplicity == 2`, the speed's bits | each | the acceptance ("a loss of stiffness is reported per index and speed"); ADR 0914 Q0 | `k_P = 1` | exact | code verification |
| Q1 | b3 | TQ line 185: the count of index `k_P` is even and `>= 2` | each | ADR 0914 Q1 (ADR 0407 D2) | 2 | exact | code verification |
| Q2 | b3 | TQ lines 199 to 203: the full rotor's negative count at `Omega_P` equals the sum over `k = 0 .. 6` of the index counts | equal | ADR 0914 Q2 (ADR 0407 D2 and L2) | `3 = 3` | exact | code verification |
| Q3 | b3 | TQ line 204: every pair count (`k = 1 .. 5`) at `Omega_P` is even | each | ADR 0914 Q3 | even | exact | code verification |
| P1 | b4 | T5 lines 611 to 642: 7 families, multiplicities 1, 2, 2, 2, 2, 2, 1, 4 tracks each, the loss of `k*` at `Omega_L` with `None`, all finite | each | ADR 0905 P1 | each | exact | code verification |
| P2 | b4 | T5 lines 651 to 662 (`P2b`): smallest stored track assurance at `0.1 .. 0.9 omega_ref` | `>= 0.9` | the acceptance of F-396 (ADR 0403 line 43); ADR 0905 P2 | `0.9999999` | 1.11 | code verification |
| P2' | b4 | T6 lines 764 to 784 (`P2c`): both effects on, shape, no loss, finite; smallest assurance | each; `>= 0.9` | as P2 | `0.999979` | 1.11 | code verification |
| P3 | b4 | T5 lines 678 to 715: at least one crossing per family with orders `1 .. 24` below `0.9 omega_ref`; each against a direct solve | `>= 1` per family; `<= 1e-2` | ADR 0905 P3; ADR 0403 A7 (line 291) | 52 to 80; `6.73e-8` | 52; 1.5e5 | code verification |
| P3' | b4 | T6 lines 785 to 807: the same with both effects on | `>= 1` per family; `<= 1e-2` | as P3 | `2.28e-5` | 439 | code verification |
| P4 | b4 | T7 lines 818 to 843: `engine_order_excites(E, k, 12)` for `E = 0 .. 36`, `k = 0 .. 6` against the projection | all equal | ADR 0905 P4 | all equal | exact | code verification |
| P5 | b4 | T5 lines 716 to 750: CSV of 78 rows parse back by `to_bits`; JSON with 7 families, no `NaN` or `inf`, `null` at the loss | each | ADR 0905 P5 | each | exact | code verification |
| R1 | b0 | T8 lines 862 to 915: the nine refusals with their keys | each | ADR 0905 R1 | each | exact | code verification |
| B1 | b2 | G1: `baseline_hashes` passes; the file unchanged | passes | rule 3; tolerance table, "Bit-identity of default output" | passes | exact | unchanged default output |
| B2 | b2 | R-2: every test of `si_rotating`, `si_cyclic`, `si_cyclic_harmonic` that is not ignored passes; L: `rcfd-fem --lib` passes | passes | ADR 0905 B2; rule 7 | passes | exact | unchanged default output |
| B3 | b2 | `git diff 47f21af0 --stat -- crates` at the end is empty | empty | rule 3; the brief (no library change) | empty | exact | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Each test collects its rows and ends in
one assertion, so a row that prints `MISSED` or `FAILS` fails its test, and the run's set-up assertions (ADR 0914's:
`Omega_P` finite and positive, no `None` count at `Omega_P`, `modal_analysis_harmonic` of F succeeds at every index) are
recorded as a defective set-up, not a row, if they fire.

Beside these, by rule 7 and the brief: `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check docs/roadmap/proposals/0916-F-500.json` and `python scripts/process_report.py
--check`, after the addendum. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls of ADR 0905 and ADR 0914, with their expectations unchanged:

| Id | Control (test, lines) | Expected |
|---|---|---|
| N1 | T1 lines 282 to 297: the sector without `K_sigma,1` against the full rotor with it, at `0.9 omega_ref` | `> 1e-3` (ADR 0905: `0.330`) |
| N2 | T1 lines 298 to 307: the rest spectrum against the full rotor at `0.9 omega_ref` | `> 1e-3` (ADR 0905: `0.324`) |
| N3 | T5 lines 663 to 677: the vector MAC of the pairs' first vectors | reported, not asserted (`5.68e-9`) |
| NQ | TQ lines 205 to 209: the sum with each pair count halved against the full count | differs (ADR 0914: 2 against 3) |
| NZ | TZ lines 255 to 273: `modal_analysis_harmonic` of F at `k = 0` with `Shift::Value(0.0)` | an error or other bits (ADR 0914: refused) |

N1, N2, NQ and NZ are asserted in their tests.

The mutations are ADR 0905's M1 to M7, with the replacement texts of ADR 0407's `mutate.py` (as copied in ADR 0905's
`mutate_0407.py`), each an exact replacement of a single occurrence in `crates/rcfd-fem/src/rotating.rs`:

| Id | Mutation (site, line of 47f21af0) | Must be caught by | ADR 0905 / ADR 0914 found |
|---|---|---|---|
| M1 | line 1342: the sine block of `K_eff` without `M_perp` | one of C1, C1b, C2 | C1, C1b, C2 |
| M2 | line 1341: `K_sigma,1` left out at `k > 0` | C1 or C2 | C1, C2 |
| M3 (committed by ADR 0914) | line 1381: the loss count divided by the multiplicity | Q1, Q2 or Q3 | not caught by L1, L2 (ADR 0905); Q1, Q2, Q3 (ADR 0914) |
| M4 | line 1330: the zero-speed shortcut removed | Z1 | not caught by C3, C3b (ADR 0905); Z1 (ADR 0914) |
| M5 | line 1559: the vector MAC of the first vectors in the tracker | P2 or P2' | P2, P2' |
| M6 (committed by ADR 0905) | line 1137: `engine_order_excites` with `order mod N == k` only | P4 | P4 |
| M7 | line 1338: the transformation of index `k + 1` for `2k + 2 < N` | C1 or C2 | C1, C2 and others |

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (this
registration's commit) in the scratch folder, with a git repository made in it; the copy is checked clean before each,
the change checked with `git diff --stat` in the copy before each run, and restored by `git checkout` after; all are built
in the copy's `target/mutation`. The unmutated copy is run first. For each, once: `cargo test -p rcfd-fem --release
--target-dir target/mutation --no-fail-fast --test si_rotating_cyclic --test si_rotating_cyclic_loss_rest_f1017 --
--nocapture --test-threads=2`. A mutation is caught by a row if that row prints `MISSED` or `FAILS`, or if the test stops
(a panic) inside the computation of that row's measure before the row prints. M3 and M6 are applied by `git apply` of
their committed patches, and each patch's first-line command is run there as well (expected to fail). Each log is checked
for a compile of `rcfd-fem`; a mutant that does not compile is not a run and is reported. Every committed
`crates/*/tests/*.mutation.patch` is checked to apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 90000

(Expected done: every row held in ADR 0905's and ADR 0914's runs on the same code, and every mutation was caught by a
named row in one of them. No further registration expected. One heavy run: the first release build of `rcfd-api` for G1
in a fresh target folder. No question expected. Bytes to read: the reading list 42375, ADR 0914, the F-1017 test file and
the scripts of ADR 0905.)

## Decision rule

- **done** for F-500 (the brief's rule): every row of the check table holds in its single registered run with no
  amendment of this registration; the defaults are bit-identical (C3, C3b, Z1, B1 to B3); and each of M1 to M7 is caught
  by a row the mutation table names for it.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, a set-up found defective, or a mutation not
  caught as required.
- **todo**: the checks could not be run (a test file does not compile on main), or C1, C2, C3 or L2 missed.

## Open questions for the maintainer

None at registration. A question of scope that comes up in the run is put in the addendum with options and a
recommendation.

## What is not covered

- What ADR 0905 lists under "What is not covered": Coriolis on the pair (F-499), a pre-stress of an index other than 0,
  mistuning, rigid sets at `k > 0` with speed, other geometries, case files and the CLI, a loss of stiffness under both
  effects.
- What ADR 0914 lists: a pair family in loss with stress stiffening on, an explicit non-zero shift at rest, the general
  path at a speed on a free sector.

## Addendum 1: results (2026-11-30)

Commits: the registration 1756efd3 (alone); this addendum with the proposal file. No library, test, golden or patch
file changed, and nothing was amended. The registered runs R-1, R-2, L, G1, FMT and CLIPPY were made once each at
1756efd3 by one script (`run1.sh`, log `run1.log` in the scratch folder). Derived set-up values, printed by the run, equal
ADR 0905's and ADR 0914's: `omega_ref = 1599.7736` rad/s; the loss checks took the registered fallback (stress
stiffening off), `Omega_L = 3395.5329` rad/s, `k* = 0`; `Omega_P = 7518.3405` rad/s, `k_P = 1`; the automatic shift of
the free sector F is `8.6365e5` at `k = 0` and `k = 1` (`rigid_free` true) and 0 at `k = 2 .. 6`.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | count equal; `<= 1e-8` | counts 25 = 25, 25 = 25, 23 = 23 at 0, 0.5, 0.9 `omega_ref`; `8.79e-14`, `5.26e-14`, `1.37e-14` | yes |
| C1b | `<= 1e-8` | `9.73e-14`, `1.06e-13`, `3.86e-14` | yes |
| C2 | `<= 1e-8` | `2.02e-13`, `9.26e-14`, `4.83e-14` | yes |
| C3 | identical | `k = 0 .. 6`, every field by `to_bits` | yes |
| C3b | identical | the speed-0 column of every family | yes |
| C3c | `<= 1e-8` | `1.55e-12` | yes |
| C3d | identical | the four eigenvalues have the bits of `RotatingPart::modes` | yes |
| Z0 | `!= 0` | `8.636525e5` | yes |
| Z1 | identical | `k = 0 .. 6`, every field, `rigid_free` and `==` | yes |
| L1 | each | `HarmonicLoss { harmonic: 0, multiplicity: 1, negative: Some(1) }` with the speed's bits | yes |
| L2 | exact | full rotor `Some(1)` = sum 1; pair counts even | yes |
| L3 | each | no loss at `0.9 omega_ref`, sector and full rotor | yes |
| Q0 | each | `k_P = 1`; `HarmonicLoss { harmonic: 1, multiplicity: 2, negative: Some(2) }` with the speed's bits | yes |
| Q1 | even, `>= 2` | 2 | yes |
| Q2 | equal | full rotor `Some(3)` = sum 3 (1 + 2) | yes |
| Q3 | each even | index 1: 2; indices 2 to 5: modes | yes |
| P1 | each | 7 families, multiplicities 1, 2, 2, 2, 2, 2, 1, 4 tracks each, the loss of `k = 0` with `None`, all finite | yes |
| P2 | `>= 0.9` | `0.9999999` (`P2b`) | yes |
| P2' | each; `>= 0.9` | shape holds; `0.9999789` | yes |
| P3 | `>= 1` per family; `<= 1e-2` | 463 crossings, per family 80, 78, 74, 65, 59, 55, 52; `6.73e-8` | yes |
| P3' | `>= 1` per family; `<= 1e-2` | per family 80, 78, 71, 63, 57, 54, 50; `2.28e-5` | yes |
| P4 | all equal | all equal | yes |
| P5 | each | CSV and JSON hold | yes |
| R1 | each | the nine refusals | yes |
| B1 | passes | `baseline_hashes` 3 passed, 1 ignored (its own); the file unchanged | yes |
| B2 | passes | `si_rotating` 9 passed, 1 ignored; `si_cyclic` 11 passed, 1 ignored; `si_cyclic_harmonic` 9 passed, 1 ignored; `rcfd-fem --lib` 17 passed, 1 ignored; in R-1 `si_rotating_cyclic` 7 passed, 1 ignored (ADR 0407's record, not run) and `si_rotating_cyclic_loss_rest_f1017` 2 passed | yes |
| B3 | empty | `git diff 47f21af0 --stat -- crates`: empty | yes |
| N1 | `> 1e-3` | `0.330` | as expected |
| N2 | `> 1e-3` | `0.324` | as expected |
| N3 | reported | `5.68e-9` | reported |
| NQ | differs | halved sum 2 against full count 3 | as expected |
| NZ | differs | `Shift::Value(0)` at `k = 0` on F refused (`K + sigma M` not positive definite, pivot `1.68e-4` of row 59) | as expected |

`python scripts/fmt_check.py rcfd-fem`: 389 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: exit 0. All 130 committed `*.mutation.patch` files apply to the branch head (`git apply
--check`).

**Mutations** (one `git archive` copy of 1756efd3 with a git repository made in it, `run_mutations.py` in the scratch
folder with the texts of ADR 0905's `mutate_0407.py`, target `target/mutation` in the copy; the copy clean before each and
`git diff --stat` showing `rotating.rs | 2 +-` before each run; one compile of `rcfd-fem` in each mutant log, no mutant
failed to compile; the unmutated copy passed first, 7 of 7 and 2 of 2; each run once; the copy restored afterwards,
status clean, and its `target/mutation` deleted):

| Id | Must be caught by | Caught by | As required |
| --- | --- | --- | --- |
| M1 sine block without `M_perp` | one of C1, C1b, C2 | C1 (counts 27 against 25 and 25 against 24; `9.17e-3`, `2.91e-2`), C1b (`1.42e-2`, `4.41e-2`), C2 (`1.81e-2`, `5.56e-2`); also Q1, Q2, Q3 (count of `k = 1` 1, sum 2 against 3) | yes |
| M2 `K_sigma,1` left out at `k > 0` | C1 or C2 | C1 (counts; `0.147`, `0.308`), C2 (`0.375`, `1.23`) | yes |
| M3 loss count divided by the multiplicity (committed by ADR 0914) | Q1, Q2 or Q3 | Q1 (count 1), Q2 (sum 2 against 3), Q3; the patch's own command failed (exit 101); L1 and L2 pass, as in ADR 0905 | yes |
| M4 zero-speed shortcut removed | Z1 | Z1 at `k = 0` and `k = 1` (the general path reports `LossOfStiffness { speed: 0, negative: None }`); C3 and C3b pass, as in ADR 0905 | yes |
| M5 vector MAC in the tracker | P2 or P2' | P2 (`5.68e-9`), P2' (`1.28e-8`) | yes |
| M6 `order mod N == k` only (committed by ADR 0905) | P4 | P4; the patch's own command failed (exit 101) | yes |
| M7 transformation of index `k + 1` | C1 or C2 | C1 (counts; `0.692`, `0.632`), C2 (`12.7`, `7.98`); also C3c (`2.31`), P2 (`2.8e-23`), P2' (`2.9e-23`), P3 (`0.171`), P3' (`0.170`), Q0, Q1, Q2 | yes |

**Deviations.** None. No check was run more than once; no limit, test or golden was changed.

What was not run: nothing registered was left out. `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed, and their results are in the report to the lead.

Size (actual): done; 0; 1; 0; 85000

**Decision by the registered rule: done.** Every row of the check table holds in its single registered run with no
amendment; the defaults are bit-identical (C3, C3b, Z1, B1 to B3); and each of M1 to M7 is caught by a row the mutation
table names for it, M3 by Q1, Q2 and Q3 and M4 by Z1.

### Open questions for the maintainer

None. The scope ADR 0905 names as not covered (Coriolis, F-499, among it) stays outside F-500's acceptance and is not
raised here.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0916, 2026-11-30, done: ADR 0905's checks run again on main with ADR 0914's rows from the start, no amendment and no change of library or test; sector frequencies equal the full rotor's within 8.79e-14 (limit 1e-8), the rest bits of modal_analysis_harmonic on the clamped and the free sector, the pair family k = 1 loses stiffness with count 2 and the full rotor's count 3 equals the sum, track assurance 0.9999999 and 0.9999789 (limit 0.9), 463 crossings within 6.73e-8, baseline_hashes pass; all seven mutations of ADR 0407 caught.
