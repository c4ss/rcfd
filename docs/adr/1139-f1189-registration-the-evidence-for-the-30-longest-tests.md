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

## Addendum 1: results (2026-12-16)

Written after the runs, by the same agent. Nothing above is changed. Commits on the branch after the registration
46c51a86c: a9a922a93 (the list), then this addendum with the proposal file. The scripts and the logs are in S
(`top30.py`, `inputs.py`, `rows.py`, `compare.py`, `run_pairs.sh`, `runs.log`, `a2t_c1.log`, `a3.log`, `d5c.log`,
`d5d.log`).

### The checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | 30 of 30 rows, no empty cell | 30 rows, the table below | met |
| S1 | header, 6 fields, each test exists and is not ignored, exactly the four rows of D2 | `rows.py`: "4 rows; ok", exit 0 | met |
| N1 | the control fails, naming the row | exit 1: "no test t3d_no_such_test; rows ['t3d_no_such_test'] differ from the registered four" | met (the control held) |
| A1 | every compared item equal | 6 constants, 7 functions and the 9 settings and start-field lines equal; exit 0 | met |
| A2 | both tests ok; 61 of 61 numbers the same | `a2t_c1`: `test result: ok. 1 passed`, 1,142.84 s; `a3`: `test result: ok. 1 passed`, 1,260.38 s; 61 of 61 the same (56 as text, 5 within the rounding bound) | met |
| A3 | as registered: 5 made, 4 not; `a2t_c1` kept | read again at the head, the two files unchanged since B: as registered; kept | met |
| D1 | no change of `wall_motion.rs`; lines 368, 395, 465, 468 as read | the diff of `crates/` from B to the head is empty; the four lines as read | met |
| D2 | both tests ok; 2 of 2 numbers the same; the flag recorded | `d5c`: ok, 277.08 s; `d5d`: ok, 249.85 s; torque -2.502450 and -2.5024501, relative error -4.307e-3 and -4.307e-3: 2 of 2; `d5c` prints `converged false` at n_r = 128, `d5d` converged after 6,206 iterations | met |
| D3 | as registered: 2 made, 2 not; `d5c` kept | as registered; kept | met |
| B1 | the mesh sequences differ; kept; no run | `[60, 120, 240]` (line 220) and `[40, 80, 160]` (line 25); kept; not run | met |
| L1 | only this ADR, the list and the proposal file changed | `git diff --name-only` B to the head: those three | met |
| L2 | the proposal check exits 0; every link of this ADR names a file | "F-1189: todo -> partial; gap set; note + 504 characters", exit 0; 3 of 3 links found | met |
| P | 0 failures but a generated file that is only not current | 1 failure: "generated file is not current: docs/adr/index.md" | met (left to the lead, rule 7) |

What the runs show. `a2t_c1` and `a3` are one computation as far as their prints can show it: the same 53,136 cells
and 1,264 solid cells, the same `C_D`, `C_L` and Courant number at all 16 printed times, the same window (7
crossings, St 0.30073, period spread 5.513e-6, spread of the maxima 2.097e-4, amplitude 2.0582, largest speed in the
solid 3.780e-5). `a2t_c1` printed D1p 1.224e-7 and 1.859e-6 and the new maximum `C_D` 3.24624 (0.8150 %); `a3`
printed the state hash `2b26303711d85e0b`. The third solve of `d5c` is the first 6,000 iterations of `d5d`'s 6,206:
the same torque to the six decimals `d5c` prints, and `d5c` stops not converged. `d5c` printed the torques -2.473156
and -2.492650 at n_r = 32 and 64, both converged, and the order 0.930.

### The 30 longest tests of run 49646095945 (D1)

Seconds are of that run (6,852 tests, 38,135 s; the 30 take 17,755 s, 46.56 %). The last column is the longest
shard's test step when the test is left out and the rest is dealt from the same times (53.0 minutes with all of
them): a model on one run, not a timing. Rows 1, 2, 9 to 13, 15, 17, 19 and 21 are from this registration's reading
of the test; the others are from the head of the test file and the scout's note, and were not verified further.
Without the four rows of the list (#11, #15, #17, #19; 1,448 s) the model gives 3,057 s, 51.0 minutes.

| # | Test (crate, binary, test) | ADR | s | What it checks | Why it is long | Covered by another test | Longest shard without it |
|---|---|---|---|---|---|---|---|
| 1 | rcfd-fv `immersed_unsteady_force_f346::a2t_c1_two_d_two_on_t` | 0249 | 2657 | DFG 2D-2 on the T mesh: maximum drag (A2T), S2, D1p, the control C1 and C1r | 53,136 cells, 8,000 steps, the force evaluated twice a step | not covered. By a run: `a3` (#2) makes the same run and prints the same 61 numbers (A2), but lacks four of its assertions (A3) | 49.3 min |
| 2 | rcfd-fv `immersed_solid_f219::a3_two_d_two_strouhal_number` | 0218 | 2015 | the same run: St within 5 % (A3), S2, S3, E1 | 53,136 cells, 8,000 steps | not covered. By a run: `a2t_c1` (#1) makes the same run (A2) and makes S2, and its C1r implies A3, but lacks S3 and E1 | 50.2 min |
| 3 | rcfd-fv `immersed_unsteady_force_f346::a2_two_d_two_on_m2` | 0249 | 1381 | DFG 2D-2 on M2: maximum drag and lift within 1.5 %, S2, D1p | 18,304 cells, 8,000 steps | not shown: no run made | 51.0 min |
| 4 | rcfd-fv `immersed_piso_stop_f355::a_two_d_two_on_m2_strouhal` | 0254 | 1358 | two M2 runs side by side (bounded second-order and first-order forcing): St ratio, S2 | two runs of 8,000 steps on two threads | not shown; read, not run: its first-order half has the set-up of #3 | 51.1 min |
| 5 | rcfd-fv `immersed_solid_f219::a1_a2_two_d_one_drag_and_lift_on_m3` | 0218 | 1263 | steady DFG 2D-1 on M1, M2, M3: drag and lift on M3 within 5 % | three meshes to a converged steady state | not shown | 51.2 min |
| 6 | rcfd-api `fan_sector::s2_thin_blade_sequence_approaches_uniform_flow` | 0065 | 714 | three sector solves of falling blade thickness: the deviation from uniform flow falls and ends at most 0.08 | three 3-D solves of 1,500 iterations | not shown | 52.0 min |
| 7 | rcfd-fv `vof_waves::w2b_control_long_window` | 0052 | 648 | wave tank without beach, 20 periods: reflection at least 0.5 | 8,000 steps; the window is the corrected one | not shown | 52.1 min |
| 8 | rcfd-fv `vof_waves::w2b_beach_long_window` | 0052 | 645 | the tank with the beach, 20 periods: reflection at most 0.15, volume identity | 8,000 steps | not shown | 52.1 min |
| 9 | rcfd-api `wall_motion::d5c_taylor_couette_torque` | 0016 | 639 | Taylor-Couette torque at n_r = 128 within 1 %; the solves at 32, 64, 128 end without a failure; the order is printed | three solves, each to the cap of 6,000 iterations | in part. By a run: `d5d` (#12) gives the same torque at n_r = 128 (D2) and asserts its 1 %; no other test makes the solves at 32 and 64 | 52.1 min |
| 10 | rcfd-api `transient_sources::t3d_solved_potential_cancels_the_motional_current_converged_outer_iterations` | 0045 | 502 | transient Hartmann flow with 24 outer iterations: velocity difference and current at most 1e-6 at t = 0.1 and 1 (a diagnosis by its comment, but it asserts T3's limits) | 4,000 steps of 24 outer iterations, two solvers | not shown | 52.3 min |
| 11 | rcfd-fv `pressure_interp_f246::m3_w_levels_16_32` | 0193 | 498 | nothing on a result: prints the orders of three variants on the warped mesh W (the flux guard of the set-up only) | six 3-D solves, n = 32 to a cap of 30,000 iterations where V0 diverges | nothing to cover; read, not run: the guard at W, n = 16 and 32, is also reached by `f285_a1_a3_w_16_32` | 52.3 min |
| 12 | rcfd-api `wall_motion::d5d_taylor_couette_torque_converged` | 0016 (the check: 0098) | 478 | n_r = 128 to convergence: converged, torque within 1 % | 6,206 iterations to residuals of 1e-11 | not covered: `d5c` stops at the cap, not converged | 52.3 min |
| 13 | rcfd-api `validation_blasius_plate::b1_b4_blasius_skin_friction_profile_and_displacement_thickness_with_grid_sequence` | 0060 | 459 | laminar plate at n = 60, 120, 240 against Blasius: Cf, profile, displacement thickness | three meshes, each converged | not covered: its successor (#49 of the run, 103 s, ADR 1023) solves n = 40, 80, 160, other meshes (B1) | 52.3 min |
| 14 | rcfd-fv `cavitating_venturi::n2_to_n6_cavitating_venturi_corrected` | 0056 | 398 | cavitating venturi: N2 bounds, N3 location, N6 | 6,000 steps at the corrected step 5e-5 | not shown | 52.4 min |
| 15 | rcfd-fv `pressure_interp_f246::m3_k_levels_16_32` | 0193 | 359 | V0 converged at n = 16 and 32 on the skewed mesh K; the orders are printed | six 3-D solves | not shown; read, not run: `f285_a2_k32` asserts V0 converged at n = 32 | 52.5 min |
| 16 | rcfd-fv `pressure_interp_f246::m2_near_orthogonal_meshes` | 0193 | 321 | velocity-error ratio of V1 at most 1.10 on G and G3 at n = 32 | four 3-D solves at n = 32 | not shown | 52.5 min |
| 17 | rcfd-fv `pressure_interp_f246::m3_s_levels_16_32` | 0193 | 300 | as #15 on the stretched mesh S | six 3-D solves | not shown; read, not run: `f285_a2_s32` | 52.5 min |
| 18 | rcfd-fv `vof_waves::w1_w3_generation_and_beach` | 0052 | 295 | the beach tank for 10 periods: gauge heights, reflection, volume, drift, bounds | 4,000 steps | not shown; read, not run: its steps are the first 4,000 of #8, whose checks are at 20 periods | 52.6 min |
| 19 | rcfd-fv `pressure_interp_f246::m3_w2_levels_16_32` | 0193 | 291 | as #15 on the mesh W2 | six 3-D solves | not shown; read, not run: `f285_a2_w2_32` | 52.6 min |
| 20 | rcfd-fv `pressure_interp_f246::f285_a2_w2_32` | 0193 (the check: 0198) | 280 | with F-285's fix V0 reaches the default's fixed point on W2 at n = 32 (1e-6, 1e-8) | two 3-D solves at n = 32 | not shown | 52.6 min |
| 21 | rcfd-fv `immersed_piso_stop_f355::d1_to_d8_variants` | 0254 | 266 | the diagnosis D1 to D8: every control runs (no stop, largest speed at most 10); the verdicts are printed | 36 runs of 200 steps, four threads | not shown | 52.6 min |
| 22 | rcfd-fv `remesh_f247::p_tetrahedral_piston_with_local_remeshing` | 0215 | 246 | piston on a tetrahedral mesh with local remeshing: mesh hash P0, A1, A2, the B checks | many small moving-mesh steps | not shown | 52.6 min |
| 23 | rcfd-fem `sa_contact_hub_f604::f604_extension_and_long_hub` | 0517 | 238 | press fit: the extension and the long hub against the base solve (S1, L8) | three contact solves at n = 8 | not shown | 52.6 min |
| 24 | rcfd-fv `pressure_interp_f246::f285_a2_s32` | 0193 (the check: 0198) | 231 | as #20 on S | two 3-D solves at n = 32 | not shown | 52.6 min |
| 25 | rcfd-api `validation_cavity_ghia::c2_re400_against_ghia_u_with_grid_sequence` | 0060 | 231 | cavity at Re 400 on 40, 80, 160 against Ghia: at most 0.010 at 160 | three meshes, each converged | not shown | 52.6 min |
| 26 | rcfd-fv `pressure_interp_f246::f285_a2_k32` | 0193 (the check: 0198) | 228 | as #20 on K | two 3-D solves at n = 32 | not shown | 52.6 min |
| 27 | rcfd-fv `pressure_interp_f246::f285_a1_a3_w_16_32` | 0193 (the check: 0198) | 222 | with the fix V0 converges on W at 16 and 32; one default iteration moves u by at most 1e-8 | two 3-D solves | not shown | 52.7 min |
| 28 | rcfd-fv `overset_f134::a_cylinder_moving_through_a_background_mesh_conserves_mass_and_matches_the_body_fitted_drag` | 0219 | 221 | overset against body-fitted moving cylinder: drag, mass, X1 to X4 | 400 overset and 400 body-fitted steps | not shown | 52.7 min |
| 29 | rcfd-fv `sixdof_flow_f244::a1b_falling_block_reaches_the_lubrication_terminal_velocity` | 0211 | 187 | falling block: terminal velocity within 2 %, step halving | two runs, the second at half the step | not shown | 52.7 min |
| 30 | rcfd-api `pipe_sweep_compensation::r1_s10d_poiseuille_pipe_nz8_with_compensation` | 0050 | 183 | the swept pipe S10b with the compensation: the S10 limits | the registered mesh to convergence | not shown | 52.7 min |

What could move or shrink, as options for the maintainer and not as edits: #1 or #2 (question 1); #9 (question 2);
#10, #13 and #21 (question 3); #4, #18, #20, #24 and #26 overlap another test in part by the source (not run), and a
test on a coarser mesh or with fewer steps is a new test with a new limit for #3, #5, #6, #14, #16, #22, #23, #25,
#27 and #28 (the scout's reading, not checked here); #7, #8, #12, #29 and #30 are long by what they check.

### Deviations, and what was not run

- The first of the four runs (`a2t_c1`) started at the registration's commit 46c51a86c, the other three at
  a9a922a93; the commit between them adds only the list, which nothing reads.
- The open questions were written in the registration as well as here, because D3 fixed before the run that the
  three tests are kept.
- The ADR column of the table names the ADR in the head of the test's file and, where the check is of another ADR,
  that one too (#12, #20, #24, #26, #27).
- The local times of the four runs are recorded above and are no check.
- Not run: the Blasius pair (B1); any run for the other 26 tests; `cargo fmt`, `cargo clippy`, `--lib` tests and
  `baseline_hashes` (no file under `crates/` is changed); `docs_site` (L2's link check stands in for it: this ADR has
  three links); a full gate (registered as not needed: no test was retired and no code changed).
- No test was retired, edited, ignored or run a second time; no limit was changed; no mutation was registered.
- The `adr` column of the list holds 1139, by the reading of D2; the brief does not say which ADR it names, and the
  lead reconciles it with the reader of `f1189-schedule-only-tier`.

Size (agent), actual: done; 0; 4; 3; 200000

### Decision

By the registered rule: **done for this part** (T1, S1, N1, A1, A2, A3, D1, D2, D3, B1, L1, L2 and P met as
registered, no amendment). F-1189 itself is proposed **partial**: its reader, its weekly run and its split are other
parts, the acceptance's "shown by a run" is met for 4 of the 30 tests only, and none of the three retirements of the
maintainer's answer (3) was made.

### Open questions for the maintainer

1. `a2t_c1` (2,657 s) and `a3` (2,015 s) are one computation by their prints (A2), and neither makes all the
   assertions of the other (A3). (a) A row of the schedule-only list for `a2t_c1`, which is not the acceptance test of
   F-346 (that is `a2_two_d_two_on_m2`): no test is edited and it still runs weekly; (b) add to `a2t_c1` the three
   assertions it lacks (the mirror symmetry and the cell count of S3, E1) and retire `a3`: edits an existing test and
   needs one run of it; (c) add to `a3` the unsteady evaluation and the four assertions of `a2t_c1` and retire
   `a2t_c1`: the larger edit; (d) keep both. Recommendation: (a). This question also asks whether an agent may edit
   the test that stays: the brief allows moving an assertion where no limit changes, its list of owned files does not.
2. `d5c` (639 s): its solve at n_r = 128 is the first 6,000 iterations of `d5d`'s and gives the same torque (D2);
   `d5d` asserts the 1 % on the converged state. Retiring `d5c` ends the two coarse solves (asserted only not to
   fail) and the printed order 0.930. (a) Retire `d5c` on that understanding; (b) a row of the schedule-only list;
   (c) keep. Recommendation: (a).
3. Three tests that are diagnoses or have a successor, and assert values, so that answer (2) does not cover them:
   `t3d_solved_potential_cancels_the_motional_current_converged_outer_iterations` (502 s), `d1_to_d8_variants`
   (266 s) and the ADR 0060 Blasius test (459 s; open question 1 of ADR 1023, whose successor solves other meshes).
   (a) A row of the schedule-only list for each, on the maintainer's word for that test; (b) keep them in every gate.
   Recommendation: (a).

### For the lead: roadmap entries

Status proposed: partial. The same entries are in `docs/roadmap/proposals/1139-F-1189.json`. No follow-up item is
proposed: what remains is the other parts of F-1189 and the three questions above.

> ADR 1139, 2026-12-16, partial: the table of the 30 longest tests (46.56 % of run 49646095945) is written; four printed records of ADR 0193 M3 are the first rows of scripts/gate_schedule_only.tsv on the maintainer's answer (2); a2t_c1 and a3 print the same 61 numbers in one run each, and d5c and d5d the same torque, but none of the three tests of answer (3) is retired: a2t_c1 makes four assertions a3 lacks, d5c two that d5d lacks, and the ADR 0060 Blasius test solves other meshes than its successor.

> Missing: the reader of scripts/gate_schedule_only.tsv in gate_test.py, the weekly run and the split from current times (other parts of the item); for 26 of the 30 longest tests no run shows whether another test covers them; the three tests of the maintainer's answer (3) are kept, each with an open question in ADR 1139 (a2t_c1 against a3, d5c against d5d, the ADR 0060 Blasius test), as are two diagnoses that assert values (t3d, d1_to_d8).

## Amendment 1 (2026-12-16): the list is joined with the tier's, and one assertion of the tier's test is replaced

Written and committed alone, before the merge and the edit it covers and before any run of its checks. Nothing above
is changed. The head before it is 91f2a6824.

**What happened.** The part `f1189-schedule-only-tier` (ADR 1138, the same item, its commit dc0502646) also creates
`scripts/gate_schedule_only.tsv`: four comment lines, then the header, no row. Its test
`scripts/test_gate_schedule_only.py`, `List.test_the_committed_list_has_its_header_and_no_row` (L1 of ADR 1138),
asserts that the committed list reads as no row. With the four rows of D2 it fails, so the two parts cannot both be
merged as they are. This registration stopped there and reported: that test is an existing test and was not its to
edit (rule 2, the brief).

**The maintainer's word**, as the lead reports it to this agent (2026-12-16). To the lead's question "May I have the
test `test_the_committed_list_has_its_header_and_no_row` in `scripts/test_gate_schedule_only.py` changed to check the
header and that every row is well-formed and names an existing, non-ignored test?" the maintainer answered: "yes,
change that test". The four rows themselves rest, as before, on answer (2) of ADR 1137 ("the printed records and
diagnoses that assert nothing go to that tier").

**What is done, in this order.** (1) This amendment, alone. (2) When `origin/main` holds dc0502646, `origin/main` is
merged into this branch; the one conflict, the list, is resolved as the tier's four comment lines and header followed
by the four rows of D2, unchanged, their `adr` cell 1139 (the tier's reader does not read that cell and its comment
does not say which ADR it names). (3) In `scripts/test_gate_schedule_only.py` the one assertion of that test is
replaced; the name of the test, its `# L1` and every other line of the file stay. The new body: the committed list is
read by `gate_test.read_schedule_only`, which ends with a message on a wrong header or a row that is not well-formed
(as its own test L2 shows); then for every row the file `crates/<crate>/tests/<binary>.rs` exists and holds
`fn <test>(` directly under attribute lines that include `#[test]` and none with `ignore`. The name still says "no
row"; it is kept because only the assertion is the maintainer's to change here.

**What this gives up.** The clause of the acceptance "the list is empty when this item is merged" is no longer
checked by that test, nor by any other. It is the maintainer's to restate; the roadmap is not edited by this work.

**Checks of the amendment**, each run once at the new head; the registered S1 and L1 are replaced by M1 and M6, and
`S/rows.py`, which reads the header on the first line, is not run again.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| M1 | `python scripts/test_gate_schedule_only.py` | all tests pass, the changed one among them; the count recorded | the maintainer's word above; ADR 1138 | pass | exact | code verification |
| M2 | `python scripts/test_gate_test.py` | all pass | rule 2 | pass | exact | unchanged default output |
| M3 | the tier's committed patch `scripts/test_gate_schedule_only.mutation.patch`, applied to a copy of the head in S, then its `# expect-fail:` command there | `git apply` exits 0; the command fails | rule 16 | fails | exact | code verification |
| M4 | negative controls of the new assertion, on copies of the head in S, the changed test alone: (a) a fifth row that names `t3d_no_such_test` of `rcfd-api`, `transient_sources`; (b) a fifth row that names the ignored `m1_k_v0` of `rcfd-fv`, `pressure_interp_f246`; (c) the first comment line removed and the header's last cell emptied | each fails | rule 16; the maintainer's word ("well-formed", "existing, non-ignored") | each fails | exact | code verification |
| M5 | `git diff origin/main HEAD -- scripts/test_gate_schedule_only.py` | only lines of the body of that one test | the lead's instruction ("nothing else of that file changes") | as stated | exact | unchanged default output |
| M6 | `git diff --name-only origin/main HEAD`, `origin/main` being the commit merged | this ADR, the proposal file, the list and `scripts/test_gate_schedule_only.py` | the brief's owned files and this amendment | as stated | exact | unchanged default output |
| M7 | `python scripts/roadmap_proposals.py check --start 1198 docs/roadmap/proposals/1139-F-1189.json`; the links of this ADR | exit 0; every link found | rule 9; the lead | pass | exact | code verification |
| P2 | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current | rule 7 | as stated | exact | code verification |

The proposal file's `base` is the commit it was written against; if M7 names it stale after the merge, it is set to
the merged `origin/main` in the commit of addendum 2 and nothing else of it changes.

Decision rule, amended: done for this part if the checks of addendum 1 stay as recorded and M1 to M7 and P2 are met;
partial otherwise. This part is then done **with one amendment**, and the registered rule ("no amendment") is to be
read with that said.

## Addendum 2: results of amendment 1 (2026-12-16)

Written after the merge, the edit and the runs of amendment 1, by the same agent. Nothing above is changed. Commits
after the amendment 29a1f65aa: f3ea2f04b (the merge of `origin/main` f60a6422d, which holds dc0502646; one conflict,
the list, resolved as registered), 1ec5d2113 (the one assertion replaced), then this addendum with the proposal file.

| Id | Limit | Measured | Met |
|---|---|---|---|
| M1 | all tests of `test_gate_schedule_only.py` pass | "Ran 12 tests", OK, exit 0 | met |
| M2 | `test_gate_test.py` passes | exit 0 | met |
| M3 | the tier's patch applies; its command fails | `git apply` exit 0; `python -m unittest scripts/test_gate_schedule_only.py`: FAILED (failures=1), `Filter.test_a_row_that_names_no_test_ends_the_run`; exit 1 | met (still caught) |
| M4 | the three controls fail | (a) "None is not true : transient_sources::t3d_no_such_test"; (b) "False is not true : pressure_interp_f246::m1_k_v0"; (c) SystemExit "line 4: the header is not crate, binary, test, reason, adr, approved"; the restored copy: OK | met (the controls held) |
| M5 | only the body of that one test differs from `origin/main` | one hunk: the assertion of line 28 replaced by 13 lines of that body | met |
| M6 | four files differ from `origin/main` | this ADR, the proposal file, the list, `scripts/test_gate_schedule_only.py` | met |
| M7 | the proposal check exits 0; the links | with the registered file: exit 1, "stale-item: F-1189 changed since base c7d19d74: gap, note, status"; with the file of this commit: see below; 3 of 3 links found | missed as registered, see below |
| P2 | 0 failures but a generated file that is only not current | 1 failure: "generated file is not current: docs/adr/index.md" | met (left to the lead) |

Deviations.

- M7. The amendment foresaw a stale base and registered that only `base` would change. That is not enough: main now
  holds the tier part's status, note and gap of F-1189, and a gap replaces the one before it, so this part's gap would
  have deleted the tier's and still named the reader and the weekly run as missing. The proposal file of this commit
  has the new `base` f60a6422d, a gap that keeps what the tier part still lacks and adds this part's, and a note with
  one more clause on the amendment. Its check, run before this commit:
  `python scripts/roadmap_proposals.py check --start 1198 docs/roadmap/proposals/1139-F-1189.json`, with the result in
  the report. M7 is recorded as a miss of what was registered.
- The decision rule. Amendment 1 ends with an amended decision rule. A decision rule is not changed after a run, so
  that sentence is withdrawn here: the rule of the registration stands, and by it an amended check makes the part
  partial.
- The new assertion counts any attribute that holds "ignore" as ignored, as the amendment words it; a test under
  `cfg_attr(debug_assertions, ignore = ...)`, which runs in a release gate, would be refused a row. None of the four
  rows is one. The line is marked in the test.
- The acceptance clause "the list is empty when this item is merged" is checked by no test now (amendment 1); it is
  the maintainer's to restate.

Size (agent), actual: partial; 0; 4; 3; 230000

### Decision

By the registered rule: **partial for this part**: S1 and L1 were replaced by amendment 1, and M7 missed as
registered. Every other check of addendum 1 stands as recorded; M1 to M6 and P2 are met. F-1189 is proposed partial.

### Open questions for the maintainer

The three of addendum 1 stand unchanged (1: `a2t_c1` and `a3`, recommendation (a), a row for `a2t_c1`; 2: `d5c`,
recommendation (a), retire; 3: rows for `t3d`, `d1_to_d8` and the ADR 0060 Blasius test, recommendation (a)). One
more:

4. The acceptance of F-1189 says "the list is empty when this item is merged"; the list now has four rows on answer
   (2) of ADR 1137. (a) Restate the clause as "a row is added only on the maintainer's word for that test"
   (recommended); (b) take the four rows out until the item is done.

### For the lead: roadmap entries

Status proposed: partial. These replace the two paragraphs of addendum 1 and are the proposal file's.

> ADR 1139, 2026-12-16, partial: the table of the 30 longest tests (46.56 % of run 49646095945) is written; four printed records of ADR 0193 M3 are the first rows of scripts/gate_schedule_only.tsv on the maintainer's answer (2); a2t_c1 and a3 print the same 61 numbers in one run each, and d5c and d5d the same torque, but none of the three tests of answer (3) is retired: a2t_c1 makes four assertions a3 lacks, d5c two that d5d lacks, and the ADR 0060 Blasius test solves other meshes than its successor; one amendment: the list is joined with the tier's, and the test of the committed list checks the header and each row instead of that there is no row (the maintainer, 2026-12-16).

> Missing: the realised longest shard within a margin of the even share (the four machines of one run differ up to 1.6x in speed; ADR 1138 open question 1); a run that shows whether another test covers it, for 26 of the 30 longest tests; the acceptance's empty list is no longer checked (ADR 1139 amendment 1). The three tests of the maintainer's answer (3) are kept, with open questions in ADR 1139, as are t3d and d1_to_d8. Both parts ended partial by their rules.

## Addendum 3: an existing script test fails with the four rows (2026-12-16)

Written by the same agent after the lead's report that the branch was dropped from a merge batch. Nothing above is
changed. `origin/main` 5e699d995 was merged into the branch first (b8038f117, no conflict). No file other than this
ADR is changed by this addendum, and nothing was edited to make a test pass.

**The finding.** With the four rows in `scripts/gate_schedule_only.tsv`, the existing test
`scripts/test_gate_hooks_f761.py`, `NoDoc.test_n2_default_still_runs_the_doc_tests`, ends in an error:
`SystemExit: gate_test: the schedule-only row pressure_interp_f246::m3_w_levels_16_32 names no test of this run (4
such rows)`. It calls `gate_test.main()` with a faked cargo and no selection from the repository's root, so
`schedule_default` gives the committed list, the faked run has none of the listed tests, and `schedule_filter` ends
the run as ADR 1138 registers it. With the list empty the test passed. `python -m unittest discover -s scripts -p
"test_*.py"` at b8038f117: 449 tests, 1 error (that one), 6 skipped; no other test fails. `python
scripts/test_gate_schedule_only.py`: 12 tests, OK. `python scripts/test_gate_test.py`: exit 0. The proposal check
with `--start 1209`: exit 0.

**Not seen by this registration.** Amendment 1 registered M1 and M2 (two script test files), not every script test;
the failing one is outside them. M1 to M6 stand as recorded.

**No way without the maintainer's word.** The rule of the tier (a row that names no test of the run ends the run),
the default list of a run without a selection, and a faked whole-workspace run of other tests cannot all hold with a
row in the committed list. Each way out changes the tier's registered rule and its committed mutation, or an
existing test, or takes back rows the maintainer allowed. None is this work's to take; the branch is left as it is,
with that test failing, and is not fit to merge until the question is answered.

### Open questions for the maintainer

5. With rows in the committed list, `test_gate_hooks_f761.py::test_n2_default_still_runs_the_doc_tests` fails.
   (a) Allow that test to pass an explicit empty `--schedule-only` list to `main()`: one line of an existing test,
   the tier's rule untouched; (b) restate the tier's rule so that a row ends the run only when its crate is built in
   the run: changes a registered check of ADR 1138 and its committed mutation, and a row with a wrong test name in a
   crate that is not built would pass unseen; (c) take the four rows out until the item is done: nothing is edited,
   and the four records (1,448 s) stay in every gate. Recommendation: (a).

## Amendment 2 (2026-12-16): the faked run of the hooks test passes an explicit empty list

Written and committed alone, before the edit it covers and before any run of its checks. Nothing above is changed.
The head before it is 216b8a4d5.

**The maintainer's word**, as the lead reports it to this agent (2026-12-16). To the lead's question "May I have line
36 or so of `scripts/test_gate_hooks_f761.py` edited so the faked run passes an explicit empty `--schedule-only`
list?" (option (a) of question 5), and to the lead's recommendation of option (a) of question 4 (the acceptance
clause restated as "a row is added only on the maintainer's word for that test"), the maintainer answered: "take your
reccomendations". Questions 1 to 3 stay open.

**The edit**, the only one, in `scripts/test_gate_hooks_f761.py`, line 50, in the one test that needs it
(`NoDoc.test_n2_default_still_runs_the_doc_tests`); no assertion and no other line of the file changes:

    old:         code, calls = self.cargo_calls()
    new:         code, calls = self.cargo_calls("--schedule-only", os.devnull)

How `--schedule-only` takes an empty list today: `read_schedule_only` skips empty lines and reads the first other
line as the header, so a file with no line at all reads as no row and raises nothing; `os.devnull` is such a file on
every system, and `os` is already imported by the test file. No temporary file is needed. The faked run still has no
selection, so it is still the whole-workspace run with the doc-tests that the test is about.

**The clause.** "The list is empty when this item is merged" is restated by the maintainer's answer as "a row is
added only on the maintainer's word for that test". The roadmap is the lead's to edit; the proposal file's note
records the restatement for the lead to apply.

**Checks**, each run once after the edit's commit:

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| H1 | `python -m unittest discover -s scripts -p "test_*.py"` at the head | 0 failures, 0 errors; the counts recorded | the lead; rule 2 | 449 tests, 0 failures | exact | unchanged default output |
| H2 | negative control: on a copy of the head in S with the edit reverted, `python -m unittest scripts/test_gate_hooks_f761.py` | fails in `test_n2_default_still_runs_the_doc_tests`, naming a schedule-only row | rule 16; addendum 3 | fails | exact | code verification |
| H3 | the tier's committed patch on a copy of the head in S, then its `# expect-fail:` command | `git apply` exits 0; the command fails | rule 16 | fails | exact | code verification |
| H4 | `git diff 216b8a4d5 HEAD -- scripts/` | the one line above | the maintainer's word | as stated | exact | unchanged default output |
| H5 | `python scripts/roadmap_proposals.py check --start 1209 docs/roadmap/proposals/1139-F-1189.json` | exit 0 | rule 9; the lead | pass | exact | code verification |
| P3 | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current | rule 7 | as stated | exact | code verification |

The decision rule of the registration stands: the part is partial (amended).

## Addendum 4: results of amendment 2 (2026-12-16)

Written after the edit and its runs, by the same agent. Nothing above is changed. Commits after the amendment
a5c929394: 041ccc8ad (the one line), then this addendum with the proposal file.

| Id | Limit | Measured | Met |
|---|---|---|---|
| H1 | every script test: 0 failures, 0 errors | at 041ccc8ad: "Ran 449 tests", OK (skipped=6), exit 0 | met |
| H2 | with the edit reverted the hooks test fails | ERROR in `NoDoc.test_n2_default_still_runs_the_doc_tests`: "the schedule-only row pressure_interp_f246::m3_w_levels_16_32 names no test of this run (4 such rows)"; the copy as committed: OK | met (the control held) |
| H3 | the tier's patch applies; its command fails | `git apply` exit 0; FAILED (failures=1), `Filter.test_a_row_that_names_no_test_ends_the_run` | met (still caught) |
| H4 | the one line | one hunk, line 50 of `scripts/test_gate_hooks_f761.py`, as listed | met |
| H5 | the proposal check with `--start 1209` exits 0 | "F-1189: partial -> partial; gap set; note + 993 characters", exit 0 | met |
| P3 | 0 failures but a generated file that is only not current | 1 failure: "generated file is not current: docs/adr/index.md" | met (left to the lead) |

Deviations: H1 ran while the proposal file of this commit was being written in the working folder; no script is
changed by it. The six skipped tests are skipped at `origin/main` as well as here (449 tests, 6 skipped in addendum
3's run). The proposal file's `base` is now 5e699d995, the `origin/main` merged in b8038f117; its gap no longer names
the empty-list clause, which the maintainer's answer restates, and its note carries the restatement for the lead.

Size (agent), actual: partial; 0; 4; 3; 250000

### Decision

By the registered rule: **partial for this part** (two amendments; M7 of amendment 1 missed as registered). Every
script test passes at the head with the four rows in the list. F-1189 is proposed partial.

### Open questions for the maintainer

Questions 4 and 5 are answered (amendment 2). Questions 1 to 3 of addendum 1 stay open, unchanged, with their
recommendations.

### For the lead: roadmap entries

Status proposed: partial. These replace the paragraphs of addendum 2 and are the proposal file's. The acceptance
clause to restate, on the maintainer's answer quoted in amendment 2: "the list is empty when this item is merged"
becomes "a row is added only on the maintainer's word for that test".

> ADR 1139, 2026-12-16, partial: the table of the 30 longest tests (46.56 % of run 49646095945) is written; four printed records of ADR 0193 M3 are the first rows of scripts/gate_schedule_only.tsv on the maintainer's answer (2); a2t_c1 and a3 print the same 61 numbers in one run each, and d5c and d5d the same torque, but none of the three tests of answer (3) is retired: a2t_c1 makes four assertions a3 lacks, d5c two that d5d lacks, and the ADR 0060 Blasius test solves other meshes than its successor; two amendments: the list is joined with the tier's, and the test of the committed list checks the header and each row instead of that there is no row (the maintainer, 2026-12-16); the hooks test's faked run passes an explicit empty list (the maintainer, 2026-12-16: "take your reccomendations"). For the lead to apply: the maintainer's same answer restates the acceptance clause "the list is empty when this item is merged" as "a row is added only on the maintainer's word for that test".

> Missing: the realised longest shard within a margin of the even share (the four machines of one run differ up to 1.6x in speed; ADR 1138 open question 1); a run that shows whether another test covers it, for 26 of the 30 longest tests. The three tests of the maintainer's answer (3) are kept, with open questions in ADR 1139, as are t3d and d1_to_d8. Both parts ended partial by their rules.
