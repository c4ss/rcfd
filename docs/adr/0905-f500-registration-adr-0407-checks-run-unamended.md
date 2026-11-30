# ADR 0905: F-500 registration: ADR 0407's checks of the rotating modes of a cyclic sector, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-500 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of ADR 0407's Addendum 1, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f500-rotating-cyclic-sector-unamended.md` ([the brief](briefs/f500-rotating-cyclic-sector-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f500-rotating-cyclic-sector-unamended`, at the brief's commit 874569a4 (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f500-rotating-cyclic-sector-unamended-scratch`. This is a further registration
of roadmap item F-500; its parent is
[ADR 0407](0407-f500-registration-rotating-modes-of-a-cyclic-sector.md), whose checks it runs again. The file name follows
the form of ADR 0874 and ADR 0899.

## The item and the lead's decision

The acceptance of F-500 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. K_eff(Omega) of F-396 on the cyclic harmonic pair of ADR 0386/0395 with the pre-stress of the index-0 sector: at each harmonic index h and speed the frequencies of the sector equal those of the full rotor mesh for that nodal-diameter family within 1e-8 relative; at Omega = 0 the bits of the cyclic modes of F-394; a loss of stiffness is reported per index and speed; the Campbell table holds one family of tracks per index, with the crossings with the engine orders.

Its gap: "No measured clause is missing; sector frequencies equal the full rotor's within 8.8e-14. The registered tracking
check missed (0.895 against 0.9, degenerate pairs of k = N/2) and was met only after amendment 1 (0.99998). Coriolis is
neglected (F-499). The maintainer decides done."

The lead's decision of 2026-11-29 (in the brief): ADR 0407's checks are run again on main, with the tracking check
registered from the start in amendment 1's form for the degenerate pairs and its limit unchanged; no amendment, as ADRs
0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the
recommended option always). Coriolis (F-499) and the scope ADR 0407 names as not covered are not this work's.

ADR 0407's clauses are kept as it numbered them: **b0** every limit registered; **b1** the sector at every index and speed
equals the full rotor for that nodal-diameter family within `1e-8` relative; **b2** at `Omega = 0` the bits of
`cyclic::modal_analysis_harmonic` (the cyclic modes of F-394); **b3** a loss of stiffness reported per index and speed;
**b4** the Campbell table: one family of tracks per index, with the engine-order crossings.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0407 in full (D1 to D4, the set-up, the arithmetic, the
checks, the controls N1 to N3, the mutations M1 to M7, the decision rule, amendment 1 and Addendum 1); ADR 0899 in full and
the head of ADR 0874, for the form. On main (874569a4): `crates/rcfd-fem/tests/si_rotating_cyclic.rs` (917 lines, in
full); `crates/rcfd-fem/src/rotating.rs` lines 1131 to 1138 (`engine_order_excites`) and 1290 to 1560
(`RotatingSector::modes`, `campbell`, `groups_of`, `cluster_spaces`, the head of `track_families`); the file was last
changed by f37dd535 (F-666), after ADR 0407, and each of the seven texts that ADR 0407's mutation script replaces is still
there exactly once (checked by a script: lines 1342, 1341, 1381, 1330, 1559, 1137, 1338 for M1 to M7); ADR 0407's mutation
script `w49i-work/f500-scratch/mutate.py` (the exact texts of M1 to M7, reused below); the loss paths of
`crates/rcfd-fem/src/gyro.rs` (lines 835 to 870) and `crates/rcfd-fem/src/rotating/whirl.rs` (its own `count_below` at line
694), and the pair-count checks of `si_rotating_odd_index.rs` (lines 380 to 560) and `si_rotating_whirl_sector_state.rs`
(lines 360 to 410), to see whether any test on main sees M3: none does (those tests count through the whirl path, not
through `RotatingSector::modes`); the tolerance table [tolerances.md](../process/tolerances.md); ADR 0403 lines 37 to 43 and
291 (the tracking limit 0.9 of F-396's acceptance, the crossing limit `1e-2` of A7); the roadmap entry of F-500 (by a
script). No `*.mutation.patch` is committed beside `si_rotating_cyclic.rs`, so one is committed by this work (rule 16).

No arithmetic was done for this registration beyond the margins of the check table.

## What main holds of ADR 0407's checks

All in `crates/rcfd-fem/tests/si_rotating_cyclic.rs`, each test ending in `ch.finish()` (the assertion at line 58), so a
row that prints `MISSED` or `FAILS` fails its test:

- **T1** `c1_c2_sector_equals_full_rotor_by_family` (line 191, finish at 308): C1, C1b, C2, L3, N1, N2.
- **T2** `c3_zero_speed_bits_and_continuity` (line 318, finish at 370): C3, C3c, C3d.
- **T3** `l1_l2_loss_of_stiffness_per_index` (line 376, finish at 433): L1, L2.
- **T5** `p1_p2b_p3_p5_campbell_by_family_amended` (line 598, finish at 751): P1, C3b, P2 in amendment 1's form (printed
  `P2b`), N3, P3, P5, on the table of the registration's speeds (ten speeds and `Omega_L`, with the loss speed's fallback).
- **T6** `p2c_campbell_with_both_effects` (line 756, finish at 808): P2 in amendment 1's form with both effects on
  (printed `P2c`), the shape, the crossings.
- **T7** `p4_engine_order_excitation` (line 814, finish at 844): P4.
- **T8** `r1_refusals` (line 860, finish at 916): R1.
- **T4** `p1_p2_p3_p5_campbell_by_family_known_miss` (line 440) is ADR 0407's ignored record of the registered run's miss.
  It is held as a record and is not run (rule 2); its body equals T5's but for the labels, so it adds nothing to the run.

Every clause has a test on main, so no new test is written (the brief allows one only where main has none). The library
on main holds amendment 1's cluster tracker (`cluster_spaces`, `CLUSTER_TOLERANCE`, lines 1501 to 1527); that is the form in
which the tracking check is registered here from the start, its limit 0.9 unchanged.

## Design

No design of its own. The design is ADR 0407 D1 to D4 with its amendment 1's tracker, as on main; the code is the library
on main and the test file on main, neither changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. R-1: `cargo test -p rcfd-fem --release --test si_rotating_cyclic -- --nocapture --test-threads=2`.
2. R-2: `cargo test -p rcfd-fem --release --test si_rotating --test si_cyclic --test si_cyclic_harmonic -- --test-threads=2`.
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0407's, unchanged; estimates are ADR 0407's measured numbers; margins are limit over estimate (for a
lower limit, estimate over limit), "exact" for a bit test or a count. Lines are of `si_rotating_cyclic.rs`. `omega_ref` is
the lowest rest frequency of the sector, rad/s, and `Omega_L` the loss speed, both derived by the run by ADR 0407's rules.

| Id | Clause | Check (test, lines) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | b1 | T1 lines 242 to 252: at 0, 0.5, 0.9 `omega_ref`, the sector eigenvalues of every index below the cut-off against the full rotor's; count, `max abs(sqrt(l_s / l_f) - 1)` | count equal; `<= 1e-8` | the acceptance ("within 1e-8 relative"); ADR 0407 C1 | equal; `8.8e-14` | exact; 1.1e5 | code verification |
| C1b | b1 | T1 lines 253 to 258: the largest pair split of the doubled indices at each speed | `<= 1e-8` | ADR 0407 C1b; tolerance table, "Same discrete problem by two routes" | `1.1e-13` | 9.1e4 | code verification |
| C2 | b1 | T1 lines 259 to 272: `abs(RQ_full(expand_k(phi)) / l - 1)` of every sector mode on the full rotor's `K_eff` and `M` | `<= 1e-8` | the acceptance ("for that nodal-diameter family"); ADR 0407 C2 | `2.0e-13` | 5.0e4 | code verification |
| C3 | b2 | T2 lines 323 to 345: `modes(k, 0)` against `modal_analysis_harmonic`, `k = 0 .. 6`, every field by `to_bits` | identical | the acceptance ("the bits of the cyclic modes of F-394"); tolerance table, "Bit-identity of default output" | identical | exact | unchanged default output |
| C3b | b2 | T5 lines 643 to 650: the speed-0 column of every family against the rest values by `to_bits` | identical | as C3 | identical | exact | unchanged default output |
| C3c | b2 | T2 lines 346 to 355: `modes(k, 1e-6 omega_ref)` against rest, `max abs(l / l_0 - 1)` | `<= 1e-8` | ADR 0407 C3c; tolerance table, "Same discrete problem by two routes" | `1.6e-12` | 6.2e3 | code verification |
| C3d | b1 | T2 lines 356 to 369: index 0 at `0.5 omega_ref` against `RotatingPart::modes` of the same sector | identical (`to_bits`) | ADR 0407 C3d; tolerance table, "Bit-identity of default output" | identical | exact | code verification |
| L1 | b3 | T3 lines 392 to 419: at `Omega_L`, index `k*` returns `LossOfStiffness` with its index, the speed's bits and `negative >= 1` (`>= 2` and even for a pair) | each | ADR 0407 L1 (its "Derived speeds", min-max) | each | exact | code verification |
| L2 | b3 | T3 lines 420 to 432: the full rotor's negative count equals the sum of the index counts; every pair count even | exact | ADR 0407 L2 (its D2, Sylvester's law) | `1 = 1`; even | exact | code verification |
| L3 | b3 | T1 lines 206 to 219 and 273 to 279: no index and not the full rotor loses stiffness at `0.9 omega_ref` (a loss panics at line 122 or 218) | each | ADR 0407 L3 (its bound under "Derived speeds") | none | exact | code verification |
| P1 | b4 | T5 lines 611 to 642: 7 families in index order, multiplicities 1, 2, 2, 2, 2, 2, 1, 4 tracks each, the loss of `k*` at `Omega_L` with `None` frequencies, every number finite | each | ADR 0407 P1 | each | exact | code verification |
| P2 | b4 | T5 lines 651 to 662 (`P2b`): the smallest stored track assurance at `0.1 .. 0.9 omega_ref`, cluster tracker of amendment 1 | `>= 0.9` | the acceptance of F-396 (a8, "modal assurance above 0.9", ADR 0403 line 43); ADR 0407 P2 | `0.9999999` | 1.11 | code verification |
| P2' | b4 | T6 lines 764 to 784 (`P2c`): both effects on, `0 .. 0.9 omega_ref`, 7 families of 4 tracks, no loss, finite; the smallest assurance | each; `>= 0.9` | as P2; ADR 0407 amendment 1 P2c | `0.99998` | 1.11 | code verification |
| P3 | b4 | T5 lines 678 to 715: at least one crossing per family with orders `1 .. 24` below `0.9 omega_ref`; each against a direct solve, `abs(sqrt(l) / (E Omega_c) - 1)` | `>= 1` per family; `<= 1e-2` | ADR 0407 P3; ADR 0403 A7 (line 291) | 52 to 80 per family; `6.7e-8` | 52; 1.5e5 | code verification |
| P3' | b4 | T6 lines 785 to 807: the same on the table with both effects on | `>= 1` per family; `<= 1e-2` | as P3 | `>= 1`; `2.3e-5` | 435 | code verification |
| P4 | b4 | T7 lines 818 to 843: `engine_order_excites(E, k, 12)` for `E = 0 .. 36`, `k = 0 .. 6` against the projection | all equal | ADR 0407 P4 (its D3) | all equal | exact | code verification |
| P5 | b4 | T5 lines 716 to 750: CSV of 78 rows, the harmonic column, numbers parse back by `to_bits`; JSON with 7 families, no `NaN` or `inf`, `null` at the loss, flagged crossings | each | ADR 0407 P5 | each | exact | code verification |
| R1 | b0 | T8 lines 862 to 915: the nine refusals with their keys | each | ADR 0407 R1 | each | exact | code verification |
| B1 | b2 | G1: `baseline_hashes` passes; the file unchanged | passes | rule 3; tolerance table, "Bit-identity of default output" | passes | exact | unchanged default output |
| B2 | b2 | R-2: every test of `si_rotating`, `si_cyclic`, `si_cyclic_harmonic` that is not ignored passes; L: `rcfd-fem --lib` passes | passes | ADR 0407 R2; rule 7 | passes | exact | unchanged default output |
| B3 | b2 | `git diff 874569a4 --stat -- crates` at the end lists only `crates/rcfd-fem/tests/si_rotating_cyclic.mutation.patch` | as stated | rule 3 | as stated | exact | unchanged default output |

The tracking check is registered in one form only, amendment 1's, as the brief says; the registered run's miss of ADR 0407
(0.8952, the old tracker) is ADR 0407's record and is not a row here. No row is of kind validation: the item claims no
agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls are ADR 0407's, with its expectations unchanged:

| Id | Control (test, lines) | Expected |
|---|---|---|
| N1 | T1 lines 282 to 297: the sector without `K_sigma,1` against the full rotor with it, at `0.9 omega_ref` | `> 1e-3` (ADR 0407: `0.330`) |
| N2 | T1 lines 298 to 307: the rest spectrum against the full rotor at `0.9 omega_ref` | `> 1e-3` (ADR 0407: `0.324`) |
| N3 | T5 lines 663 to 677: the vector MAC of the pairs' first vectors over the table | reported, not asserted (ADR 0407: `5.7e-9`) |

N1 and N2 are asserted in T1 (`holds`), so a control that does not come out as expected fails T1.

The mutations are ADR 0407's M1 to M7, with the replacement texts of its `mutate.py`, each an exact replacement of a single
occurrence in `crates/rcfd-fem/src/rotating.rs`:

| Id | Mutation (site, line of 874569a4) | Must be caught by | ADR 0407 found |
|---|---|---|---|
| M1 | line 1342: the sine block of `K_eff` without `M_perp` | one of C1, C1b, C2 | C1, C1b, C2 |
| M2 | line 1341: `K_sigma,1` left out at `k > 0` | C1 or C2 | C1, C2 |
| M3 | line 1381: the loss count divided by the multiplicity | L1 or L2 | not caught (only the single family `k = 0` loses stiffness on D) |
| M4 | line 1330: the zero-speed shortcut removed | C3 or C3b | not caught (the general path's shift 0 meets the automatic shift, which chose 0 on D) |
| M5 | line 1559: the vector MAC of the first vectors in the tracker | P2 or P2' | P2b, P2c |
| M6 (committed, rule 16) | line 1137: `engine_order_excites` with `order mod N == k` only | P4 | P4 |
| M7 | line 1338: the transformation of index `k + 1` for `2k + 2 < N` | C1 or C2 | C1, C2, C3c, P2b, P2c, P3 |

Expected, from ADR 0407's runs on the same code: M3 and M4 not caught. No test on main sees either (see "What was read"),
and the brief allows no new test for them, since every clause has a test; so the expected verdict is partial (below).

M6 is committed as `crates/rcfd-fem/tests/si_rotating_cyclic.mutation.patch` (made with `git diff` on the scratch copy),
first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_rotating_cyclic
p4_engine_order_excitation`, on one line in the file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, with a git repository made in it; the source is restored before the next and the change
checked with `git diff --stat` in the copy before each run; all are built in the copy's `target/mutation`. The unmutated
copy is run first. For each mutation, once: `cargo test -p rcfd-fem --release --target-dir target/mutation --no-fail-fast
--test si_rotating_cyclic -- --nocapture --test-threads=2`. The rows that print `MISSED` or `FAILS`, the failed assertions
and the tests that fail are recorded. A mutation is caught by a row if that row prints `MISSED` or `FAILS`, or if the test
stops (a panic) inside the computation of that row's measure before the row prints. M6 is applied in the copy by `git
apply` of the committed patch, and its first line's command is run there as well. Each log is checked for a compile of
`rcfd-fem`. A mutant that does not compile is not a run and is reported. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): partial; 1; 1; 1; 135000

(Expected partial: every row is expected to hold, as in ADR 0407's runs with amendment 1's tracker, but M3 and M4 are
expected not caught, and the brief's rule asks each mutation to be caught. One further registration expected: the
follow-up of the question below. One heavy run: the first release build of `rcfd-api` for G1 in a fresh target folder.
One question for the maintainer. Bytes to read: the reading list 53555, the test file, the sites of `rotating.rs`, ADR 0899
and the heads of the whirl tests.)

## Decision rule

- **done** for F-500 (the brief's rule): every row of the check table holds in its single registered run with no amendment
  of this registration; the defaults are bit-identical (C3, C3b, B1 to B3); and each of M1 to M7 is caught by a row the
  mutation table names for it.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught as required.
- **todo**: the checks could not be run (the test file does not compile on main), or C1, C2, C3 or L2 missed.

## Open questions for the maintainer

1. **The two mutations the disc D cannot see (M3, M4).** If they survive again, F-500 stays partial by the brief's rule
   with every clause met. Options: (a) a follow-up registered under F-500 (rule 13) that adds checks on main for both: a
   sector set-up in which a pair family loses stiffness at the loss speed (L1's evenness and L2 then see M3; ADR 0407's
   remaining question 2), and C3 with modal options whose automatic shift is not 0 on the sector, or with an explicit
   non-zero shift, so the general path at rest differs from `modal_analysis_harmonic` (M4); (b) record M4 as equivalent on
   D and accept the item with M3 open; (c) leave F-500 partial with this gap. Recommendation (a): both are small test
   additions on the existing code, and they close the only reason the item would stay partial. It changes the scope of the
   item's checks, so it is left open (rule 6), not taken.

## What is not covered

- What ADR 0407 lists under "Limits (what is not covered)": Coriolis on the pair (F-499), a pre-stress of an index other
  than 0, mistuning, rigid sets at `k > 0` with speed, other geometries, case files and the CLI.
- A loss of stiffness under both effects (ADR 0407's remaining question 2): D never loses stiffness with stress
  stiffening on, so L1, L2 and P1's loss run with the registered fallback, as in ADR 0407.
