# ADR 1558: F-1434 registration: should `newton` be the default linearisation of the SA destruction term?

Status: **REGISTERED 2026-12-25, written before any code of F-1434 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1434-sa-newton-study.md` ([the brief](briefs/f1434-sa-newton-study.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1434-sa-newton-study` on f61180a0a.

Size (agent): done; 0; 6; 1; 65299

**No default is changed here.** The result is a table and a recommendation.

## The question

`turbulence.sa.destruction` chooses how the destruction term of the Spalart-Allmaras (SA) model enters the matrix: `lagged` (default) or `newton`. Both have the same converged discrete equations ([ADR 1484](1484-f1384-registration-sa-destruction-term-with-the-derivative-of-fw.md), Design). They differ in whether a run gets there, in how many iterations, and, for a run that stops at a residual target, in the digits below that target.

The acceptance, from the follow-up of [ADR 1541](1541-f1420-registration-sa-wall-mode-without-the-step-at-y-plus-5.md):

> The committed steady Spalart-Allmaras cases and SA-a15 of ADR 0760 with turbulence.sa.wall_switch = "blend" are run with sa.destruction = "lagged" and "newton"; iterations to the residual targets, runs that do not converge and the change of every reported force are tabled. Where both converge the forces agree within a limit registered before the run. The table ends in a recommendation to the maintainer on the default; the default itself is not changed by this item.

## What is known before the runs

From ADR 1484, addendum 1, and ADR 1541, addendum 1, on this mesh: SA at 13 degrees 795 (`newton`) on 777 iterations; 14 degrees 993, `lagged` does not converge; 15 degrees neither; **16 degrees `newton` does not converge in 8000 iterations and `lagged` does in 2011**; RN at 13 and 16 degrees only `newton`; at 16 degrees with `relax` 0.60 to 0.80 `newton` converges at 4 of 5 values and `lagged` at 2 of 5; plates 0.95 to 1.10 times the iterations; SA-a15 with `blend` only `newton` (1163). The decision rule below is written with this knowledge. These runs are made again, so that the whole table comes from one build and one kind of machine.

## The committed steady SA cases

Every case file in the repository with `model = "spalart_allmaras"`, and every test that solves a steady SA flow. Cost: hosted `windows-latest`, four runs side by side, together about 14 iterations per second on the 32768-cell mesh (measured in run 51741863301 of ADR 1541 with three). "Most" takes the cap of 8000 for every run.

| Set | Cases | Pairs | Hours, expected / most | Runs? |
|---|---|---|---|---|
| SA | `f868-naca0012-lift-curve`, 0 to 17 degrees (ADR 0760) | 12 | 1.1 / 3.8 | yes |
| RN | `f887-naca0012-lift-curve-relax-nut`, the same with `relax_nut` 1.0 (ADR 0772) | 12 | 1.3 / 3.8 | yes |
| K | `f884-naca0012-17-steady`: KC, KG, KS, KU at 15 and 17 degrees (ADR 0770) | 8 | 2.0 / 2.5 | yes |
| KT | the same folder, KT-a15 and KT-a17 | 2 | - | no: ADR 0772 states that they equal RN-a15 and RN-a17 bit for bit |
| D | `f1384-sa-destruction` (ADR 1484) | 16 files | - | as pairs of the sets SA, RN and S; the other files repeat them |
| P | the flat plates of ADR 0014, 0168, 1027, 1167 and 1476, in tests | about 20 grids | 1.5 / 3 | yes, by their own tests with either default (T) |
| B | SA-a15 with `wall_switch = "blend"` (ADR 1541, addendum 1, table 1) | 1 | 0.2 / 0.3 | yes |
| U | `f868-naca0012-17-degrees-unsteady` | 2 | - | no: transient |
| - | cases that `w48y_aoa_sweep.py`, `w49a_sa_drag.py`, `w49d_aoa_sweep_fixed.py` and `w49h_te_divergence.py` write | - | - | no: not committed as files; the set SA replaced them |

No committed case has SA in three dimensions or in a rotating frame. The lead asked for one of each, so two variants are made:

| Set | Case | Pairs | Hours | |
|---|---|---|---|---|
| F | FAN-01, one blade passage, `example-projects/axial-fan/cases/fan01-passage-upwind.toml`, 4920 cells, **3D and in the rotating frame** of the blade | 2 | 0.2 / 0.4 | SA in place of SST with the default inlet value; targets 1e-6 and at most 8000 iterations; once with its first-order scheme and once with `linear_upwind`, which stalls with SST (ADR 0110, S10) |

And for the cold start:

| Set | Case | Pairs | Hours, expected / most |
|---|---|---|---|
| S | SA at 4, 10, 13 and 16 degrees with `turbulence.relax` 0.5, 0.6, 0.8 and 0.9 (default 0.7) | 16 | 2.5 / 5.1 |

Every run of these sets starts from the uniform stream but KS, which starts from potential flow. Together, with builds and the test runs of T: about 10 hours expected, 19 at most; the budget is 20. If the sum of the finished jobs passes 15 hours, the set S is cut to the angles 13 and 16 before its start.

## Set-up

- `scripts/f1434_sa_newton_study.py` makes each case text from the committed file: the mesh path, the one line `sa.destruction`, the `relax` or `wall_switch` line of the set, nothing else. Before a set runs, each text goes through three iterations, so that a wrong text shows itself at no cost.
- Mesh M1w-far500, built by `scripts/w49d_aoa_sweep_fixed.py mesh`. Release `rcfd`, one thread for each run. Both runs of a pair on the same machine.
- A run **converges** if it ends with exit code 0, its residual targets met, within 8000 iterations. Its force is the last value. For a run at its cap the table gives the range of `cl_eff` over the last 1000 iterations and calls it steady by ADR 0167's D5 (range of cl_eff at most 0.005, of cd_eff at most 0.0005).
- Hosted, from a gate branch that is deleted afterwards, one job at a time.

**T, what a changed default would move.** A patch on the gate branch, never on this one, makes `newton` the default in the schema, in the set-up check and in `SpalartAllmaras`. Every test binary of `rcfd-api` and `rcfd-turb` that names the SA model, `baseline_hashes`, and the binaries that hold the schema, its page, its golden files and the case hashes are run without and with it, the ignored plate tests included, one test at a time with their output. Listed are: each test that fails with it, with its message; each printed number of a passing test that differs; each committed record (`results.json`, ADR table) whose case runs in SA, RN, K or P, with old and new value.

Not run in T: the four ignored diagnosis tests of ADR 1027 on 32768 cells (44000 iterations); their cases are in SA and RN at 13 and 16 degrees. Binaries that name neither SA nor the schema.

**C, the cycling cell of ADR 1541, amendment 4.** The withdrawn code and the test of its amendment 3 are put on the gate branch for one run of 2400 iterations, about three minutes. It prints the cell, its place, whether it is a wall cell and its y+.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | the cases are run | every pair of SA, RN, K, B, F and S has both runs in the record | all | acceptance | all | exact | code verification |
| E2 | tabled | iterations, exit, and every reported force of every run | all | acceptance | all | exact | code verification |
| E3 | the forces agree | for every pair where both converge: each lift-type report | 1e-4 | ADR 1484, table of checks, C7 | 3e-6 | 30 | solution verification |
| E4 | the same | each drag-type report | 1e-5 | E3 scaled by the ratio of the two steady limits of ADR 0167's D5, 0.0005 to 0.005 | 1e-6 | 10 | solution verification |
| E5 | the same, the fan | moments, mass flows and pressures of the set F, relative to the larger of the pair; a value below 1e-6 of the largest of its type is compared with that | 1e-4 | E3, taken relative (a lift coefficient of order 1) | 1e-5 | 10 | solution verification |
| E6 | the plates | the pairs of ADR 1484's C3 and C4, by its own tests | its limits: 1e-8 in Cf, 1.5 in iterations | ADR 1484, table of checks | 1e-12; 1.1 | 1e4; 1.4 | solution verification |
| N1 | negative control | `lagged` does not converge on RN-a13 | not converged | ADR 0772, table | cycles | exact | code verification |
| T1 | what would move | the list of T | reported | the brief, point 3 | - | none (reported) | solution verification |
| C | the cell | as said | reported | the brief, point 4 | a wall cell below y+ 5 | none (reported) | solution verification |
| D1 | defaults | no library source, existing test, golden or patch is edited | empty | rule 3 | empty | exact | unchanged default output |
| Q1 | rule 7 | the hosted checks of the pull request, `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

**The test.** `crates/rcfd-api/tests/sa_newton_study_f1434.rs` judges the committed `docs/investigations/f1434-sa-newton-default/results.json` again: E1 to E5, N1 and the counts of the rule below. No solver runs in it. A miss of E3 to E5 becomes a known miss with its limit.

**Mutations.** V1 (committed): one lift value of a converged pair in the record changed by 2e-4; E3 must fail. V2: a run left out of the record; E1 must fail.

## The recommendation, by a rule fixed now

**Attached** cases: SA, RN at 0 to 14 degrees, S at 4, 10 and 13 degrees, F, and the plates of E6. **Near stall**: all others. Near stall ADR 1484 found that the result depends on the path from the start, so there the cases are counted and not judged one by one.

`newton` is recommended as the default if all four hold:

1. attached: it converges in every case where `lagged` does;
2. near stall: it converges in at least as many cases as `lagged`;
3. over all pairs where both converge, its iterations are at most 1.1 times those of `lagged` in the median and at most 1.5 times in each attached pair (1.10 is the largest factor of the plates in ADR 1484, addendum 1; 1.5 its limit);
4. E3 to E6 hold.

If only 3 fails, both options are put to the maintainer without a recommendation. If 1, 2 or 4 fails, the recommendation is to keep `lagged`. Whatever the rule says, the costs of a change (T) stand beside it.

**Decision rule for the item.** Done if E1 to E6, N1, D1 and Q1 hold, T1 is reported, and the mutations are caught. Partial otherwise.

**Not covered.** Transient runs and DES, a mesh of more than 32768 cells but for the plate of ADR 1476, other systems than Windows, the linearisation of the production term. SA in the fan is a numerical test here and says nothing about the fan.

## Amendment 1 (2026-12-25, before the corrected run of the set F)

The three-iteration trial of the hosted run 51785372453 refused the fan case: the SA wall treatment accepts no moving wall, and the casing moves in the rotating frame. No run of the set F was made. **Corrected:** the casing turns with the blade (`velocity = "fixed"`, at rest in the rotating frame), as in a rotor with a closed shroud. The case stays three-dimensional and in the rotating frame, and it is no longer the FAN-01 geometry in its real motion, which matters for no row here. Everything else in the set and every limit stays. The run of SA-a15 with `blend` was held back by the same trial and goes with it.

**Row C is answered** by the same hosted job: with the withdrawn code of ADR 1541, amendment 4, the cycle sits in **cell 146**, the neighbour along the wall of the cell 147 that cycled before. It is a wall cell at y+ 3.81, below the band, so it had no tie and kept the lagged term. It has the largest change in 400 of 400 iterations, which alternates between 1.7175e-3 and 1.7204e-3. No wall cell crosses y+ 5 or 30.

**What row C says about the switch.** Cell 146 lies in the viscous sublayer, where `blend` and `step` are the same and the cell solves its own equation with either. So this cycle has nothing to do with the wall switch: it is the lagged destruction in a cell that every setting of the switch leaves free. The cycle of cell 147 before it (y+ 8.90, ADR 1541, amendment 3) was the same mechanism in a cell that `step` would have fixed. Curing the cells of the band one by one therefore could not end it, which is why amendment 4 of ADR 1541 failed.

## Addendum 1 (2026-12-25): results

Hosted runs 51785372453 (SA, RN, K, the tests, the cell) and 51791971226 (F, B, S), `windows-latest`, 10.0 job hours of 20. The record is `docs/investigations/f1434-sa-newton-default/results.json`.

**By the registered rule: keep `lagged`.** Point 4 fails: two pairs miss E3. The two runs of each of these pairs are spoiled in the same way, so the miss says nothing about `newton`; see "The miss". Points 1 to 3 hold.

| Id | Limit | Measured | Met |
|---|---|---|---|
| E1, E2 | all | 51 of 51 pairs, both runs, all reports | yes |
| **E3** | 1e-4 | **2.9e-3 on KS-a15, 3.6e-3 on KS-a17**; all other pairs at most 8e-7 | **no** |
| **E4** | 1e-5 | **1.8e-4 on KS-a15, 2.1e-4 on KS-a17** (cd_eff); all other pairs at most 5.3e-8 | **no** |
| E5 | 1e-4 relative | 1.1e-7 (F-upwind); F-linear has no pair that converges | yes |
| E6 | 1e-8 in Cf; 1.5 | 1.4e-11; 0.95 to 1.10 | yes |
| N1 | not converged | 8000 iterations, not converged | yes |
| T1 | reported | below | reported |
| C | reported | amendment 1: cell 146, y+ 3.81 | reported |
| D1 | empty | no library source, existing test, golden or patch is edited | yes |
| Q1 | pass | the checks of the pull request | by the pull request |

### Every pair

Iterations to the residual targets. "no, steady" is a run at its cap of 8000 whose forces stand still by ADR 0167's D5; "**no**" is one whose forces do not.

| Pair | `lagged` | `newton` | factor | cl_eff, `lagged` | cl_eff, `newton` | largest change of a report |
|---|---|---|---|---|---|---|
| SA-a00 | 254 | 255 | 1.00 | -0.000001 | -0.000001 | 3.1e-08 (cl) |
| RN-a00 | 244 | 244 | 1.00 | -0.000001 | -0.000002 | -2.3e-08 (cl) |
| SA-a02 | 299 | 301 | 1.01 | 0.220164 | 0.220164 | 7.4e-08 (cl) |
| RN-a02 | 298 | 300 | 1.01 | 0.220164 | 0.220164 | 8.4e-08 (cl) |
| SA-a04 | 332 | 333 | 1.00 | 0.438753 | 0.438753 | -2.8e-08 (cl) |
| RN-a04 | 331 | 332 | 1.00 | 0.438753 | 0.438753 | -1.8e-08 (cl) |
| SA-a06 | 380 | 380 | 1.00 | 0.653988 | 0.653988 | -9.8e-08 (cl) |
| RN-a06 | 378 | 377 | 1.00 | 0.653988 | 0.653988 | -1.7e-07 (cl) |
| SA-a08 | 459 | 451 | 0.98 | 0.863827 | 0.863827 | -3.5e-07 (cl) |
| RN-a08 | 452 | 441 | 0.98 | 0.863827 | 0.863827 | -5.1e-07 (cl) |
| SA-a10 | 533 | 539 | 1.01 | 1.065594 | 1.065594 | 1.7e-07 (cl) |
| RN-a10 | 536 | 537 | 1.00 | 1.065594 | 1.065594 | 1.1e-08 (cl) |
| SA-a12 | 648 | 652 | 1.01 | 1.255161 | 1.255161 | 7.1e-08 (cl) |
| RN-a12 | 645 | 648 | 1.00 | 1.255160 | 1.255161 | 7.8e-08 (cl) |
| SA-a13 | 777 | 795 | 1.02 | 1.342886 | 1.342886 | -1.9e-07 (cl) |
| RN-a13 | no, steady | 797 | - | 1.342886 | 1.342886 | 2.4e-07 (cd) |
| SA-a14 | no, steady | 993 | - | 1.423470 | 1.423470 | 6.8e-08 (cl) |
| RN-a14 | no, steady | 864 | - | 1.423471 | 1.423469 | -1.5e-06 (cl) |
| SA-a15 | no, steady | no, steady | - | 1.493203 | 1.493204 | 7.1e-08 (cl) |
| RN-a15 | no, steady | no, steady | - | 1.493199 | 1.493204 | 4.5e-06 (cl) |
| SA-a16 | 2011 | **no** | - | 1.543577 | 1.482946 | 8.8e-02 (cd_p) |
| RN-a16 | no, steady | 1627 | - | 1.543566 | 1.543576 | 1.0e-05 (cl) |
| SA-a17 | **no** | **no** | - | 1.420892 | 0.125757 | -1.3e+00 (cl) |
| RN-a17 | **no** | **no** | - | 1.214526 | 1.568004 | 3.5e-01 (cl) |
| KC-a15 | no, steady | 1163 | - | 1.493763 | 1.493764 | 3.4e-07 (cl) |
| KC-a17 | **no** | **no** | - | 1.305035 | 0.120559 | -1.2e+00 (cl) |
| KG-a15 | no, steady | no, steady | - | 1.491941 | 1.491940 | -1.0e-07 (cl) |
| KG-a17 | no, steady | no, steady | - | 1.565945 | 1.565945 | -4.9e-08 (cl) |
| KS-a15 | 3625 | 3662 | 1.01 | 1.410321 | 1.413229 | 2.9e-03 (cl) |
| KS-a17 | 3640 | 3588 | 0.99 | 1.509154 | 1.505539 | -3.6e-03 (cl) |
| KU-a15 | no, steady | 2069 | - | 1.501414 | 1.501405 | -8.4e-06 (cl) |
| KU-a17 | 3517 | 3519 | 1.00 | 1.576773 | 1.576773 | -1.6e-08 (cl) |
| B-a15 | no, steady | 1163 | - | 1.493224 | 1.493224 | 3.2e-07 (cl) |
| F-upwind (moment of the blade, not lift; change relative) | 407 | 413 | 1.01 | -0.136483 | -0.136483 | 1.1e-07 (m_hub) |
| F-linear | guard, 9 | guard, 9 | - | | | |
| S-a04-r50 | 513 | 518 | 1.01 | 0.438755 | 0.438755 | -1.8e-09 (cl) |
| S-a04-r60 | 374 | 378 | 1.01 | 0.438754 | 0.438754 | 4.6e-08 (cl) |
| S-a04-r80 | 321 | 322 | 1.00 | 0.438754 | 0.438754 | 4.1e-08 (cl) |
| S-a04-r90 | 316 | 316 | 1.00 | 0.438754 | 0.438754 | -9.1e-09 (cl) |
| S-a10-r50 | 649 | 662 | 1.02 | 1.065593 | 1.065594 | 2.7e-07 (cl) |
| S-a10-r60 | 600 | 600 | 1.00 | 1.065594 | 1.065594 | -3.1e-08 (cl) |
| S-a10-r80 | 510 | 502 | 0.98 | 1.065594 | 1.065593 | -1.8e-07 (cl) |
| S-a10-r90 | no, steady | 485 | - | 1.065600 | 1.065594 | -7.3e-06 (cd) |
| S-a13-r50 | 918 | 921 | 1.00 | 1.342886 | 1.342886 | -8.8e-09 (cl) |
| S-a13-r60 | 898 | 894 | 1.00 | 1.342886 | 1.342886 | -1.6e-08 (cl) |
| S-a13-r80 | no, steady | 676 | - | 1.342881 | 1.342884 | 2.7e-06 (cl) |
| S-a13-r90 | no, steady | 656 | - | 1.342755 | 1.342884 | 1.3e-04 (cl) |
| S-a16-r50 | **no** | **no** | - | 1.147162 | 1.553951 | 4.1e-01 (cl) |
| S-a16-r60 | 3298 | 5936 | 1.80 | 1.543577 | 1.543576 | -7.9e-07 (cl) |
| S-a16-r80 | no, steady | 1126 | - | 1.543545 | 1.543573 | 2.8e-05 (cl) |
| S-a16-r90 | no, steady | 1150 | - | 1.543184 | 1.543574 | 3.9e-04 (cl) |

### The count

| | `lagged` | `newton` |
|---|---|---|
| attached, converged | 25 of 32 | 31 of 32 |
| near stall, converged | 5 of 19 | 10 of 19 |
| only this one converges | 1 (SA-a16) | 12 |

Of the near-stall counts, two on each side are the KS runs that ran away; without them it is 3 against 8 of 17.

The registered line "SA, RN at 0 to 14 degrees" is read as both sets at 0 to 14 degrees. With all of SA as attached, SA-a16 would fail point 1 as well; the recommendation would be the same.

Where both converge, `newton` costs or saves next to nothing: the factor of the iterations is 1.003 in the median of 29 pairs and at most 1.03 in an attached one. The largest is 1.80, near stall, on S-a16-r60. **It gains runs that otherwise never stop, not speed.** In all 12 cases that only `newton` ends, `lagged` stands still at the cap. In nine of them its lift is within 1.1e-5 of the converged one, so the default costs 8000 iterations instead of about 500 to 2000 and the exit code 5, not a wrong force. In three it is further off: 2.8e-5 on S-a16-r80, 1.3e-4 on S-a13-r90 and 3.9e-4 on S-a16-r90.

### The miss

All four KS runs, with both forms, end with the solver's own message (F-1340): nuTilda has run away, 1.9e9 at steps 921 to 951, in cells about 450 chords from the aerofoil, "the numbers of this run from there on are not a solution". No other run of the record says so. The drag is 0.30 to 0.35 where the same angle has 0.026 and 0.041 in KU. The lift still moves by 1e-3 to 2e-2 over the last 1000 iterations when res_u passes 1e-6. ADR 0770 has KS-a17 as a known miss for that reason. So the pair compares two spoiled runs at two moments. The cause is the start from potential flow, which spoils `lagged` just the same.

The registration counts a run as converged by its exit code alone. That was my mistake: it should have excluded a run that says itself that it is no solution. The limit and the rule stay as registered; the miss is the ignored test `e3_e4_the_pairs_that_ran_away_known_miss`.

### From a cold start

Every run but KS starts from the uniform stream, with `newton` from the first iteration.

- **At 0 to 14 degrees `newton` converges in all 30 runs**, at every `relax` from 0.5 to 0.9. `lagged` converges in 24. It fails at 13 and 14 degrees with `relax_nut` 1.0, at 14 degrees with the defaults, and with `relax` 0.8 or 0.9 at 13 degrees and 0.9 at 10 degrees.
- **Near stall neither is safe.** At 16 degrees, over `relax` 0.5, 0.6, 0.7, 0.8 and 0.9, `newton` converges at 0.6, 0.8 and 0.9 and `lagged` at 0.6 and 0.7. The two `newton` runs that fail there do not settle, so their lift is not usable; of the three `lagged` ones two stand still. The default `relax` 0.7 is the one value where `newton` alone fails.
- Started from potential flow at 15 and 17 degrees both run away.
- The fan passage with the first-order scheme converges from rest with both.

### What a changed default would move

Measured with the default changed on the gate branch in the schema, the set-up check and the model.

**18 tests.** 16 that run and pass today would fail, one ignored diagnosis would fail, and one ignored known miss would pass. `baseline_hashes`, the schema and case-hash tests, the golden files of the interfaces and both `--lib` suites pass unchanged.

| Test | Old | New |
|---|---|---|
| `f286_default_bits::v0b`, SA-DDES piso | 0x5815ab1e8181474b | 0x265f75e77e72e98e |
| the same, SA-DDES pimple with a drive | 0xb22cd2c49440a812 | 0x9abdd05df435622f |
| `f294_default_bits::v0b`, steady SIMPLEC SA channel | 0xfe68bf9b402352b6 | 0xf837d75840e520be |
| the same, automatic wall law | 0x0e47cb237b676340 | 0x277ed0231d40a4e1 |
| the same, SA-DES piso | 0xe59a424a65564884 | 0xb8ea11d468777d8f |
| the same, SA-DDES pimple without a source | 0xf53cf8acd9b6ae13 | 0x5a92346af5bf02db |
| `f296_seam_diffusivity::v0c` (`rcfd-api`), spalart_allmaras | 8714407478050300566 | 13145990228047128010 |
| `f300_default_bits::v0b`, SA pimple bdf2 | 0x0ce33c79d483d023 | 0x021bceb54d233256 |
| `f302_seam_diffusivity::v0c`, euler | 10747056003841064831 | 10851658636101317392 |
| the same, bdf2 | 17615141758521747405 | 4470461567226614087 |
| `des::b6_time_derivative_hand_evaluated_implicit_euler_step` | 1.04e-11 | 1.852, limit 1e-10 |
| `f294_transient_sa::a1b_one_sweep_gives_the_lagged_recursion` | 5.9e-16 | 3.79e-2, limit 1e-12 |
| `f294_transient_sa::ac1_global_nutilde_budget_closes` | passes | fails |
| `f296_seam_diffusivity::a1_sa_sweep_budget_with_negative_nutilde_at_the_seam` | passes | 6.0e-1 |
| `f296_seam_diffusivity::a1p_sa_sweep_budget_with_positive_nutilde` | passes | 8.3e-1 |
| `f302_transient_seam::a1t_transient_sa_sweep_budget_with_negative_nutilde_at_the_seam` | passes | 6.0e-1 |
| `sa_destruction_key_f1384`: `k1_another_model_refuses_it`, `k1_hash_and_text_at_the_default`, `k1_the_key_reaches_the_model_and_keeps_the_solution` | the default is `lagged` | the default is `newton` |
| `naca0012_17_degrees_steady_f884::f884_ft_g_fast_run_keeps_its_lift` | 0.0571143866 | 0.8720820103 |
| `naca0012_17_degrees_steady_f884::f884_ft_t_fast_run_keeps_its_lift` | 0.6849084672 | 0.4865191462 |
| `flat_plate_sa_f1221_mesh_study::g1_diagnosis_of_the_816_cell_limit_cycle` (ignored) | the cycle | converges; the test asks for the cycle |
| `flat_plate_sa_f041_mesh_study::f041_p4_tmr_grids_linear_upwind_s2_power_law_known_miss` (ignored) | misses | passes |

The ten rows of bits are five tests. The six rows of one sweep write the lagged matrix by hand; they would set `lagged` themselves. The two lifts of ADR 0770 are values of runs that are cut after a fixed number of iterations on a coarse mesh, not of a solution.

**Recorded values**, committed value and the value with `newton`. In all other rows that converge with both the lift moves by at most 5.1e-7 and the count by at most 11 iterations.

| Record | Old | New |
|---|---|---|
| ADR 0760, SA-a13 | 777 iterations | 795 |
| ADR 0760, SA-a14 | 8000, not converged; 1.423470 | 993; 1.423470 |
| **ADR 0760, SA-a16** | **2008, 1.542041 (window mean; end value here 1.543577)** | **not converged, not steady; 1.482946 at the cap, range 1.6** |
| ADR 0760, SA-a17 | not steady | not steady |
| ADR 0772, RN-a13 | 8000, not converged; 1.342886 | 797; 1.342886 |
| ADR 0772, RN-a14 | 8000, not converged; 1.423469 | 864; 1.423469 |
| ADR 0772, RN-a16 | 8000, not converged; 1.543568 | 1627; 1.543576 |
| ADR 0772, RN-a17 | 8000, steady; 1.551398 | not steady; `lagged` is not steady here either |
| ADR 0770, KC-a15 | 8000, not converged | 1163; 1.493764 |
| ADR 0770, KS-a17 (ran away, see above) | 3730; 1.50932 | 3588; 1.505539 |
| ADR 0770, KU-a15 | 8000, not converged | 2069; 1.501405 |
| ADR 1027, K10, the 816-cell plate | 14000, not converged | 530 |
| the 816-cell plate, Cf at 0.97 | 2.735268e-3 | 2.736222e-3 |

Plates of 3264 to 52224 cells: Cf moves by at most 4e-7 of its value, the iterations by a factor of 0.95 to 1.14.

**Transient and DES runs move too.** The key has one default for all SA runs, and the hashes above show the change in transient SA, SA-DES and SA-DDES. No row here judges that change. In one unit case a single sweep with `newton` is nearer to the implicit step (2.2e-3 against 3.4e-2).

### Deviations

- Amendment 1: the casing of the fan.
- ADR 0772's steady lift 1.5514 at 17 degrees did **not** repeat: `lagged` ends with a range of 2.2 in lift. The mesh made on the hosted machine has another checksum (58edaa75 for 59e707a8). At 16 degrees 2011 iterations stand for 2008. 17 degrees therefore says nothing for either form, and ADR 0772's claim there holds for its own machine and mesh only.

- F-linear, the fan case with `linear_upwind`, ends at the divergence guard in iteration 9 with both forms. It says nothing for either. F-upwind converges with both in 407 and 413 iterations: the one result in three dimensions and in a rotating frame.

### Not proven

That `newton` is safe in transient SA and DES. That it helps on another aerofoil, another mesh or in a real rotor. Why `newton` fails on SA-a16 with `relax` 0.7; ADR 1484 found it to depend on the path. Any system but Windows.

**Mutations.** Hosted run 51859442991: unchanged, five tests pass and the known miss fails with the numbers above. V1 (committed) is caught by E3, which names KU-a17; V2 by E1, "a run is missing".

**Decision by the rule: partial**, because E3 and E4 are missed. The study itself is complete: every registered pair ran, and the table ends in the recommendation that the rule gives.

Size (agent), actual: partial; 0; 3; 2; not counted

## Open questions for the maintainer

1. **Should `newton` become the default?** (a) No, keep `lagged`: the outcome of the rule. (b) Yes: 16 tests and the record of SA-a16 then need an edit, and transient SA and DES change without a check. Recommendation: (a). The case for (b) is better than the outcome of the rule says, because the miss that decides it comes from two spoiled pairs. Even without that miss, (b) would first need a check of the transient runs. A user who needs `newton` can set it; the page of the key now says when.
2. **Should a run that reports a runaway end with its own exit code?** Today it can end with 0, "residual targets met", as the KS runs do. (a) An item of its own. (b) Leave it: the message is there, and `turbulence.stop_on_runaway` ends such a run if set. Recommendation: (a), as a study of who reads the exit code.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1558, 2026-12-25, partial: 51 pairs of steady Spalart-Allmaras runs with sa.destruction = "lagged" and "newton". At 0 to 14 degrees and in a fan passage newton converges in 31 of 32 cases, lagged in 25; near stall 10 and 5 of 19. Where both converge the forces agree within 8e-7 and the iterations within 3 percent in attached flow, but for two pairs. A changed default would fail 16 tests and change transient SA and DES. By the registered rule the default stays lagged. Hosted runs 51785372453 and 51791971226.

> Gap: The lifts of KS-a15 and KS-a17 (start from potential flow) differ by 2.9e-3 and 3.6e-3, limit 1e-4. In all four runs nuTilda ran away near step 950 and the solver says that the numbers are no solution; they still met the residual targets. The registered rule should have excluded such runs. newton in transient SA and DES is not judged.

> Follow-up: A run whose turbulence ran away does not end as converged. Deps: F-1434. Acceptance: A steady run that has reported a runaway of a turbulence quantity (F-1340) and then meets its residual targets, such as KS-a15 of ADR 0770, no longer ends with exit code 0 and "residual targets met"; the code and the text are named in the registration, with every reader of the exit code in the repository. Runs without a runaway keep their exit code, their text and their bits.
