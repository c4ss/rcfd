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
