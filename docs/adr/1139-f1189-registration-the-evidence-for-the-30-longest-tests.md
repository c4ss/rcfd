# ADR 1139: F-1189 registration: the evidence for the 30 longest tests of the gate, the first rows of the schedule-only list and the three retirements

Status: **REGISTERED 2026-12-16, written before any code of F-1189 and before any run of its checks.** What was done
before this text: reading (below) and one piece of arithmetic in the scratch folder on the recorded times of an earlier
gate run (`top30.py`, finding 1). No cargo command was started, no file of the worktree was changed, and no check of
this registration was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1189-longest-tests-evidence.md` ([the brief](briefs/f1189-longest-tests-evidence.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1189-longest-tests-evidence`, at the brief's commit c7d19d74a, the base B of every comparison below; never
`origin/main`. Scratch folder `E:/projects/cfd/w49i-work/f1189-longest-tests-evidence-scratch` (named S below).

Size (agent): done; 0; 4; 3; 190000

## The item and this part

The acceptance of F-1189 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. gate_test.py reads a list of tests that run only on a registered schedule (at least weekly, the run named and its failures reported as a gate's are) and not in a dispatched or daily gate; the list is empty when this item is merged, and a row is added only on the maintainer's word for that test. The shards are split from the times of the latest full run, and the longest shard's test step is within a registered margin of the even share. For each of the 30 longest tests the registration's table states what it checks, why it is long, whether another test covers it (shown by a run, not read from the source), and what the longest shard would be without it. No existing test is edited, ignored, shortened or removed by this item, and no limit changes.

This registration is one of three of F-1189 and F-1190 issued at once. Its part, from the brief: **p1** the table for
the 30 longest tests; **p2** the rows of `scripts/gate_schedule_only.tsv` that the maintainer's answer (2) allows;
**p3** for each of three tests the evidence the maintainer's answer (3) asks for, and its retirement only where all of
it holds. The list's reader, the weekly run and the split belong to `f1189-schedule-only-tier`.

The maintainer's answers of 2026-12-16, quoted from [ADR 1137](1137-the-gates-longest-tests-and-its-build-time-scoping-record.md),
are the only authority of this work for a row or a retirement:

> "yes to all three recommendations, swarm F-1189 and F-1190". So: (1) a test may leave the dispatched and daily gate for the schedule-only tier by a list approved row by row, each row still run weekly; (2) the printed records and diagnoses that assert nothing go to that tier; (3) each of the three covered tests (a2t_c1, d5c, the ADR 0060 Blasius test) is retired after an agent has shown by a run that the pair is the same computation.

The acceptance says the list is empty at the merge and that no test is removed; answers (2) and (3) are later and are
the maintainer's word for the rows and retirements they name. Nothing else is taken from them.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; ADR 1137 in full; the scout's
note `E:/projects/cfd/w49i-work/gate-time-scoping/1-longest-tests.md` in full (a reading of sources, nothing run; its
claims are not relied on below unless this registration read the source itself); the four `times.tsv` of run
49646095945 under `E:/projects/cfd/w49i-work/gate-red-diagnosis/` (by the script); `scripts/gate_test.py` lines 78 to
101 (`shard_of`, `shard_split`) and `scripts/gate_limits.tsv`; of `crates/rcfd-fv/tests/immersed_unsteady_force_f346.rs`
lines 1 to 52 and 486 to 930; of `crates/rcfd-fv/tests/immersed_solid_f219.rs` lines 22 to 251 and 493 to 607;
`crates/rcfd-fv/src/immersed.rs` lines 236 to 245; of `crates/rcfd-api/tests/wall_motion.rs` lines 300 to 482; of
`crates/rcfd-fv/tests/pressure_interp_f246.rs` lines 150 to 374 and 474 to 545; of
`crates/rcfd-api/tests/transient_sources.rs` lines 440 to 539; of `crates/rcfd-fv/tests/immersed_piso_stop_f355.rs`
lines 338 to 395 and 498 to 540; the heads and the mesh sequences of `validation_blasius_plate.rs` and
`validation_blasius_plate_f970.rs`; by `grep`, the lines on D5d of ADR 0098, on C1 and C1r of ADR 0249 and the open
question 1 of ADR 1023; ADR 1101 lines 1 to 110 (the form of a registration). Bytes read: about 190 000. No published
source is needed: the work registers no algorithm and no reference value.

Findings, before any run:

1. **The times (arithmetic done beforehand).** Run 49646095945 has 6,852 tests run (6,848 ok, 4 failed) in 38,135 s.
   The 30 longest take 17,755 s, 46.56 % of it. Dealt by `shard_split` from these same times into 4 shards of 3
   workers, the longest shard's test step is 3,178 s (53.0 minutes); the run's own longest shard carried 11,669
   test-seconds against 9,534 for an even deal. The numbers of the scout are reproduced. The table of the addendum
   takes its seconds and its "longest shard without it" from this script (`S/top30.py`), not from a new run: no check
   of this registration is a timing (the brief).
2. **`a2t_c1_two_d_two_on_t` and `a3_two_d_two_strouhal_number`.** Both build the T mesh, the DFG channel, the
   cylinder, the start field and the PISO settings by the same text (the lines are paired under A-in). `a2t_c1`
   evaluates, after each step, the unsteady force from the state without changing it. What each asserts is listed
   under A-as: four assertions of `a2t_c1` (the maximum drag of A2T, D1p, C1, C1r) are **not** made by `a3`, which
   never evaluates the unsteady force, and three of `a3` (the mirror symmetry and the cell count of S3, E1) are not
   made by `a2t_c1`. Neither test contains the other.
3. **`d5c_taylor_couette_torque` and `d5d_taylor_couette_torque_converged`.** `d5c` solves n_r = 32, 64 and 128 with
   a cap of 6,000 iterations; `d5d` solves n_r = 128 with a cap of 20,000 and converged after 6,206 (ADR 0098, line
   131). The case text is the same function with the same arguments but for the cap, so the third solve of `d5c` is,
   by the source, the first 6,000 iterations of `d5d`'s solve, not the whole of it. `d5c` asserts through `torque()`
   that each of its three solves ends without a failure, and the torque of n_r = 128 within 1 %; `d5d` makes the two
   at n_r = 128 and not the two at 32 and 64, which it does not solve.
4. **The ADR 0060 Blasius test** runs the meshes n = 60, 120, 240 (`validation_blasius_plate.rs` line 220); its
   successor `validation_blasius_plate_f970` runs n = 40, 80, 160 (line 25). The inputs differ.
5. **The printed records and diagnoses.** In `pressure_interp_f246.rs`, `levels_16_32` prints the orders and asserts
   only `a.converged && b.converged` of V0, and not on the mesh W (line 350); `mms_run`, which every solve of the file
   goes through, has one guard on the test's own boundary data before any solver call (line 203: the net boundary
   flux is at most 1e-13 of the gross). `t3d_..._converged_outer_iterations` calls `t3d_run`, which asserts
   `du <= 1e-6` and `jmax <= 1e-6` at two times (lines 506 and 507). `d1_to_d8_variants` asserts that every control's
   verdict is "runs", and "runs" is "no stop and the largest speed at most 10" (lines 340 to 348, 539).

## Design

No library code and no test code is written. The work is a table, rows of a list that another agent's code reads, and
evidence from runs of existing, unchanged tests.

**D1. The table (p1).** Addendum 1 gives, for each of the 30 longest tests of run 49646095945: crate, binary, test,
the ADR its file names, seconds, what it checks, why it is long, whether another test covers it, and the longest
shard's test step without it (finding 1's model). "Covered" is written only where a run of this registration shows
it; an overlap read from a source is written as "read, not run" and is no claim. Anything that could move or shrink is
a row with options for the maintainer, not an edit.

**D2. The rule for a row (p2).** Every assertion a test can reach (its own, and those of the helpers it calls) is put
in one class: **F**, the test finishes: a solve ends without a failure, an `unwrap` or `expect` of a construction, a
guard on the test's own input data evaluated before any solver call; **C**, a solver's converged flag; **V**, a
comparison of a computed result with a number or with another result. A test gets a row only if it reaches no
assertion of class V (the brief: "only a test that asserts nothing beyond finishing or converging gets a row; a test
that asserts a value does not, and is reported"). A guard of class F is named in the table. By finding 5, fixed here
before any run:

| Test | Assertions reached | Class | Row |
|---|---|---|---|
| `pressure_interp_f246::m3_w_levels_16_32` | the flux guard of `mms_run` (line 203), six times | F | yes |
| `pressure_interp_f246::m3_k_levels_16_32` | the flux guard; V0 converged at 16 and 32 (line 351) | F, C | yes |
| `pressure_interp_f246::m3_s_levels_16_32` | as K | F, C | yes |
| `pressure_interp_f246::m3_w2_levels_16_32` | as K | F, C | yes |
| `transient_sources::t3d_solved_potential_cancels_the_motional_current_converged_outer_iterations` | no failure; `du <= 1e-6`, `jmax <= 1e-6` at t = 0.1 and 1 | F, V | no, reported |
| `immersed_piso_stop_f355::d1_to_d8_variants` | the lead-in does not stop (line 389); every control: no stop and largest speed at most 10 | F, V | no, reported |

The file `scripts/gate_schedule_only.tsv` is created with the brief's header (`crate`, `binary`, `test`, `reason`,
`adr`, `approved`, tab-separated) and the four rows; `adr` is this ADR, as the `adr` of `scripts/gate_limits.tsv` is
the ADR that registers the row, and `approved` holds the maintainer's words and date. No script of this branch reads
the file, so the rows change no run of this branch.

**D3. The rule for a retirement (p3).** A test is retired only if all three hold for its pair: **in**, the same case
and settings by the comparison of the inputs registered below; **run**, the same printed digits in one run of each
test; **as**, every assertion of the test to retire is made by the test that stays. An assertion the stayer lacks is
not moved into it by this work: the brief allows the move where no limit changes, but its list of owned files gives
this work the retired test functions and "nothing else under `crates/`", and rule 2 does not let an existing test be
edited; the narrower reading is taken and the wider one is an open question. So, fixed before any run:

- `a2t_c1` (finding 2): **as** does not hold. The test is kept whatever the run shows, and reported.
- `d5c` (finding 3): **as** does not hold (the solves at n_r = 32 and 64), and **in** holds only up to the iteration
  cap. The test is kept whatever the run shows, and reported.
- The ADR 0060 Blasius test (finding 4): **in** does not hold; the maintainer's condition ("the same computation")
  cannot be met by any run, because the two tests solve different meshes. It is a successor, not a twin. The test is
  kept and reported, and its pair is not run.

The two pair runs are still made, once each, because the acceptance asks that "whether another test covers it" be
shown by a run, and because the open questions rest on whether the pairs print the same digits.

**A-in** (read at B; left column `immersed_unsteady_force_f346.rs`, right `immersed_solid_f219.rs`): the T mesh, lines
550 to 554 and 119 to 123; the channel, boundary values, cylinder and forcing, 573 to 606 with 30 to 37, and 155 to
182 (`ImmersedForcing::build` with `ImmersedSettings::new(K_DFG)`, whose `modified` is `true` by
`src/immersed.rs` line 241, against the same call with `st.modified = true`); the start field, 724 to 727 and 518 to
521; the PISO settings, 728 to 734 and 522 to 528; the solver, 735 to 736 and 529 to 530; the step and the count, 737
and 531 to 532; the force coefficient, 738, 758, 763 to 764 and 185 to 189; the window statistics, 639 to 679 and 553
to 580. The script `S/inputs.py` compares, token for token after comments and white space are removed, the constants
`H`, `NU`, `DIAM`, `CENTRE`, `DZ`, `K_DFG` and the functions `geo_start`, `uniform`, `join`, `t_mesh`, `inflow_mean`,
`inflow_point` and `crossings` of the two files, and, as sets of normalised lines, the settings lines and the start
field lines named above.

**A-run**, the numbers both tests print: (P1) the cell count and the solid-cell count; (P2) at each of the 16 times
t = 0.5 to 8.0, `C_D`, `C_L` (the evaluation `force_moment`, "old" in `a2t_c1`) and the Courant number; (P3) of the
window of that evaluation: the crossings, St, the period spread, the spread of the `C_L` maxima, the amplitude, the
maximum, minimum and mean of `C_D`, the maximum and minimum of `C_L`, and the largest speed in the solid. 61 numbers.
Two numbers printed in one format are the same when their texts are equal; printed with d and e decimals, d < e, when
they differ by at most 0.5e-d + 0.5e-e (the bound for two roundings of one number). The state hash `a3` prints has
no counterpart in `a2t_c1`, so the fields are not compared bit for bit.

**A-as**, the assertions of `a2t_c1` one by one, and where `a3` makes them:

| Assertion of `a2t_c1` (line) | Limit | Made by `a3` (line) |
|---|---|---|
| the run does not stop (900) | - | yes (537) |
| S2: at least 6 upward crossings (844) | 6 | yes (558) |
| S2: period spread (847) | `<= 0.01` | yes (591) |
| S2: spread of the `C_L` maxima (850) | `<= 0.02` | yes (592) |
| S2: `C_L` amplitude (853) | `>= 1.0` | yes (593) |
| D1p: new against old evaluation, drag and lift (856) | `<= 1e-3` | **no** |
| A2T: maximum `C_D` of the new evaluation against 3.2200 (871) | `<= 1.5 %` | **no** |
| C1: the old maximum `C_L` misses 0.9859 (905) | `> 1.5 %` | **no** |
| C1r: old maximum `C_D`, maximum `C_L`, St (910) | 3.2462, 1.0113 to 5e-5; 0.30073 to 5e-6 | **no** |

The other way: of `a3`'s assertions, `a2t_c1` makes S2 and the non-stop; C1r implies A3 (0.30073 is 0.38 % from
0.30188, inside 5 %); it does not make S3 (mirror symmetry, line 514; 53,136 cells, line 515) or E1 (line 594),
though it prints the cell count and the largest speed in the solid.

**D-in**: both tests build the case of n_r = 128 by `taylor_couette(128, 1.0, -0.5, Some(1.0))` (`wall_motion.rs`
line 368, in `d5c` with `n_r` from its loop and the depth of line 395, and line 465); `d5d` replaces
`max_iterations = 6000` by `20000` (line 465) and runs to 20,000 (line 468), `d5c` keeps the case's cap of 6,000.
`d5c` also solves n_r = 32 and 64. **D-run**, the numbers both print for n_r = 128: the torque (6 and 7 decimals, the bound above: 5.5e-7) and the
relative error (one format). The converged flag `d5c` prints for n_r = 128 is recorded, with no limit: `false` shows
that its solve is the first 6,000 iterations of `d5d`'s. **D-as**:

| Assertion of `d5c` (line) | Limit | Made by `d5d` (line) |
|---|---|---|
| the solve at n_r = 32 ends without a failure (357) | - | **no** (not solved) |
| the solve at n_r = 64 ends without a failure (357) | - | **no** (not solved) |
| the solve at n_r = 128 ends without a failure (357) | - | yes (469) |
| the torque at n_r = 128 (380) | within 1 % | yes (481), on the converged state |

## Checks (rule 14)

The four cargo commands are run once each, one at a time, in release, with `CARGO_BUILD_JOBS=2` and
`CARGO_TARGET_DIR=S/target`, their output saved in S: `cargo test -p rcfd-fv --release --test
immersed_unsteady_force_f346 -- --exact a2t_c1_two_d_two_on_t --nocapture`; `cargo test -p rcfd-fv --release --test
immersed_solid_f219 -- --exact a3_two_d_two_strouhal_number --nocapture`; `cargo test -p rcfd-api --release --test
wall_motion -- --exact d5c_taylor_couette_torque --nocapture`; the same with `d5d_taylor_couette_torque_converged`.
None is an ignored test and none is judged by its time.

| Id | Part | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | p1 | the table of addendum 1: a row for each of the 30 longest tests of run 49646095945 with the columns of D1 | 30 of 30 rows, no empty cell | F-1189 acceptance | 30 | exact | code verification |
| S1 | p2 | `S/rows.py` on `scripts/gate_schedule_only.tsv` at the head: the header is the brief's; each row has 6 fields; `crates/<crate>/tests/<binary>.rs` has `fn <test>(` under `#[test]` with no `ignore` attribute; the rows are exactly the four of D2 | all hold | the brief (the interface); D2 | all hold | exact | code verification |
| N1 | p2 | negative control: `S/rows.py` on a copy of the list with the row of `t3d_...` added under a name that does not exist (`t3d_no_such_test`) | exit not 0, naming it | rule 16 | fails as stated | exact | code verification |
| A1 | p3 | A-in: `S/inputs.py` | every compared item equal | the brief ("the same case and settings by a registered comparison of the inputs") | equal | exact | code verification |
| A2 | p3 | A-run: the two commands end `test result: ok. 1 passed`; the 61 numbers | 61 of 61 the same | the brief ("the same printed digits"); ADR 0249 C1r ("the same code and set-up, deterministic") | 61 of 61 | exact | code verification |
| A3 | p3 | A-as: the table above, read again at the head against the two files | as registered: 5 made, 4 not; `a2t_c1` kept | the brief ("every assertion of the test to retire is made by the test that stays, listed one by one") | as registered | exact | code verification |
| D1 | p3 | D-in: `git diff B HEAD -- crates/rcfd-api/tests/wall_motion.rs` is empty and lines 368, 395, 465 and 468 are as read | as stated | the brief | as stated | exact | code verification |
| D2 | p3 | D-run: the two commands end `test result: ok. 1 passed`; the torque and the relative error at n_r = 128 | 2 of 2 the same; the converged flag recorded | the brief; ADR 0098 (D5d: -2.5024501, -4.307e-3) | 2 of 2 | exact | code verification |
| D3 | p3 | D-as: the table above; `d5c` kept | as registered: 2 made, 2 not | the brief | as registered | exact | code verification |
| B1 | p3 | the Blasius pair: the mesh sequences at the head (lines 220 and 25) | they differ; the test is kept; no run | the brief ("say plainly whether the maintainer's condition can be met") | differ | exact | code verification |
| L1 | - | `git diff --name-only B HEAD` | only this ADR, `scripts/gate_schedule_only.tsv` and `docs/roadmap/proposals/1139-F-1189.json` | the brief's owned files; rules 2, 3 | as stated | exact | unchanged default output |
| L2 | - | `python scripts/roadmap_proposals.py check --start 1195 docs/roadmap/proposals/1139-F-1189.json`; a script check that every link of this ADR names a file | exit 0; every link found | rule 9; the brief | pass | exact | code verification |
| P | - | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

No row is of kind validation: the part claims no agreement with a measured case. A test of A2 or D2 that fails, or a
number that differs, is a miss recorded with its output; no run is made twice.

**Defaults.** No file under `crates/` is changed (L1), so no default result, golden, hash table or
`baseline_hashes.rs` can change; `cargo fmt` and `cargo clippy` are run only for a crate whose test file changed, and
by D3 none does. **The full gate run is not needed**: no test is retired, no code is changed, and the list is read by
nothing on this branch; if a later decision retires a test, the lead decides that run.

**Mutations (rule 16).** None, and no committed patch: this work adds no code and no test, so there is no test a
mutation could fail; the reader of the list and its tests belong to `f1189-schedule-only-tier`. The negative control
N1 stands in for the check of the rows.

## Decision rule

Done for this part if T1, S1, N1, A1, A2, A3, D1, D2, D3, B1, L1, L2 and P are met as registered, with no amendment.
Partial if any of them is missed or amended. A test that is kept by D3 is reported with its reason and its question
and does not make the part partial: keeping is what the brief orders where a condition is not shown. F-1189 itself
stays partial after this part whatever the outcome: its reader, its weekly run and its split are other parts, and the
proposal file says what it still lacks.

## Not covered

- Whether a test other than the two pairs covers one of the 30: no run is made for it, and the table says so.
- A bit-for-bit comparison of the fields of a pair: the tests print no common hash, and no test is edited to print one.
- The time the gate would save: finding 1's model on one run's times, no new timing.
- The reading of the list by `gate_test.py`, the weekly run and the split: `f1189-schedule-only-tier`.

## Open questions for the maintainer

Registered now, because D3 already fixes that the three tests are kept; the recommendations are completed in the
addendum with the runs' results.

1. `a2t_c1` and `a3` (4,672 s together): neither contains the other. (a) Add to `a2t_c1` the three assertions of `a3`
   it lacks (S3 twice, E1), on values it already computes, and retire `a3`; (b) add to `a3` the unsteady evaluation
   and the four assertions of `a2t_c1`, and retire `a2t_c1`; (c) a row of the schedule-only list for one of them, no
   edit; (d) keep both. Each of (a) and (b) edits an existing test and needs one run of the edited test.
2. `d5c` (639 s): `d5d` does not solve n_r = 32 and 64. (a) Retire `d5c` and accept that the two coarse solves and the
   printed order are no longer run; (b) a row of the schedule-only list; (c) keep.
3. The tests that are diagnoses or have a successor but assert a value (`t3d_..._converged_outer_iterations`, 502 s;
   `d1_to_d8_variants`, 266 s; the ADR 0060 Blasius test, 459 s, open question 1 of ADR 1023): (a) a row of the
   schedule-only list for each, on the maintainer's word for that test; (b) keep them in every gate.
