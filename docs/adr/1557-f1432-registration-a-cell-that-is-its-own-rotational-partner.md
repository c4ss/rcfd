# ADR 1557: F-1432 registration: a cell that is its own rotational partner takes its turned velocity at the new level

Status: **REGISTERED 2026-12-25, written before any code of F-1432 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1432-self-partner-cell.md` ([the brief](briefs/f1432-self-partner-cell.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1432-self-partner-cell` from f61180a0a. Tests run hosted only.

Size (agent): done; 0; 0; 1; 60000

## Acceptance, by clause (numbered here)

- **A0** With `solver.periodic_partner = "implicit"` a cell whose two periodic faces are partners of each other has its turned velocity in the matrix, not from the last iterate.
- **A1** The quarter box of [ADR 1544](1544-f1411-registration-a-key-for-the-scheme-at-periodic-faces.md) R3 equals the whole box to 1e-10 with one outer iteration (1.52e-6 there).
- **A2** Meshes without such a cell keep their bits.

## What the solver does with such a cell today (read in the code, not measured)

Two kinds of mesh have one: a sector that reaches its axis (the cell in the corner), and a sector of one cell around (every cell).

| Path | Today | This change |
| --- | --- | --- |
| Momentum, `piso` / `pimple`, `"implicit"` | `RotationalLinks::build_with` leaves the pair out (`row == col`), so the predictor and the `H` operator of the correctors take `R u` from the last iterate or, with BDF2 in the first outer iteration, from the extrapolated field. ADR 0664 chose this ("not self-partnered") without a reason | **reached** |
| The same with `central_implicit` | `linked_faces` calls the face not linked, so its central part stays deferred | **reached** |
| Momentum, `"lagged"` (default), and the fractional step | every rotational partner is lagged, this one too | no |
| Momentum of a translational pair one cell wide | `PeriodicLinks` leaves the pair out too. There `R` is the identity, so the convective part of the two faces is `F u - F u` and the diffusive one zero up to the lag | no, not in the acceptance |
| Pressure equation | implicit: the two entries of the pair go to the diagonal and cancel `gamma |S| / span` there, as they must, since both sides are one cell | no |
| Flux after the pressure solve, time term of ADR 1505 | formed from the new `HbyA` and pressure of the cell, turned; the flux of the pair is one value with two signs | no line; it takes the new `H` |
| Gradients, deferred corrections, non-orthogonal parts | explicit for every face, inner ones too; the turned value of the iterate, as the whole mesh has | no |
| k and omega at the new level (`sst/moving.rs`) | `pair_links` has no such exception; the entry goes to the diagonal | no |
| Moving meshes and sliding sectors | the moving step takes the same `RotationalLinks`, for the side seams and the wrap pairs | **reached**, with `"implicit"` only, which `mesh.sliding` with BDF2 or `sector_as_annulus` asks for |
| Steady, coupled, compressible, VOF, variable density | do not read the key | no |

## Design

**D1.** `RotationalLinks::build_with` keeps the pair. Its entry `coef R_kj` then goes from component `j` to component `k` of the same cell. All users of the links stay right:

- the block system sums entries of one place (`CsrMatrix::from_triplets`), so `coef R_kk` adds to the diagonal of the solve;
- the stored diagonal `a_P`, and with it `rAU`, stays without it, and `H` has `- coef R u`. That is what the whole mesh has, where the turned cell is another cell and its entry is off the diagonal;
- the relaxation and the consistent correctors count its magnitude as that of any other link.

The solve stays solvable: with `coef <= 0` and `|sum_j R_kj x_j|` bounded by the length of the vector, the entry takes at most what the same faces put on the diagonal.

**D2.** `linked_faces` calls such a face of a rotational pair linked, so that `central_implicit` puts its central part in the matrix as well. For a translational pair it says no, as before.

**D3.** The comment of `gradient_scheme_value` in `convection.rs` names both users since ADR 1544.

**A2 by construction:** the only changed conditions are `row == col` of a rotational pair and its twin in `linked_faces`. Without `"implicit"` neither is read.

## Checks

The difference is the largest velocity difference over the largest speed at the start. Settings come from a case text, BDF2, one outer iteration (`piso`), tight solvers.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R3 | A0, A1 | the test R3 of ADR 1544 as it stands, its ignore mark removed | `<= 1e-10` | acceptance | 1e-13 | 1e3 | code verification |
| W1 | A0 | a sector of one cell around (15 degrees, 12 cells across, radius 1 to 1.5) against the annulus of 24 x 12: the swirl `8 (r - 1)(1.5 - r)` between walls at rest, `nu` 1e-3, `linear_upwind`, `periodic_scheme = "internal"`, `periodic_ddt_correction`, 100 steps at a Courant number of 0.6; and the control with `periodic_partner = "lagged"` | `<= 1e-10`; `>= 1e-6` | A1; its control | 1e-13; 1e-4 | 1e3; 1e2 | code verification |
| W2 | A0 | W1 with `convection = "central"` and `central_implicit = true` | as W1 | A1 | the same | the same | code verification |
| L1 | A2 | On a gate branch the solver panics where it builds a link of a cell with itself; every test binary that sets the implicit partner runs once: the tests that panic, so the meshes of the suite that have such a cell and read the change | reported; none by default, else the work stops | the brief | R3 and D1 of ADR 1544 only | - | unchanged default output |
| L2 | A2 | the checks of the pull request, `baseline_hashes` and all recorded bits unedited | pass | A2 | pass | exact | unchanged default output |
| Q | - | clippy of `rcfd-fv` and `rcfd-api` with all targets, format, every tracked mutation patch still applies, `process_report.py --check`, the proposal check | pass | rules 7, 9, 16 | pass | exact | code verification |

## Mutation

The pair of a cell with itself is left out again. Must be caught by W1. Committed as a patch.

## An existing test that must break

D1 of ADR 1544 (`d1_the_miss_of_the_quarter_box_is_the_lag_of_the_cell_at_the_axis`, on main) asserts the defect: that the largest difference after one step is in the axis cell, and that eight outer iterations leave at most a hundredth of what one leaves. With the defect gone both sides are rounding, so it cannot hold. It is not edited without approval; the question went to the lead with this registration.

## Decision

**Done** when R3, W1, W2, L1 and L2 are met and the mutation is caught; else partial. When R3 is met, F-1411 has no missed row left and is proposed as done.

## Not covered

Translational pairs one cell wide; the fractional step; a sliding sector with such a cell, which no check here runs.

## Open questions for the maintainer

None but the test above.

## Amendment 1 (2026-12-25, before any run)

The lead took back the leave to touch R3 of ADR 1544: that is an edit of an existing test on main too, and only the maintainer approves one. So:

- `periodic_scheme_key_f1411.rs` is not edited by this record. **R3 runs as its own test here**, `r3_a_quarter_box_is_the_whole_box` in the new file `self_partner_cell_f1432.rs`: the same meshes, flow, settings, 50 steps and limit (`<= 1e-10` with one outer iteration). Its control is the same run with `periodic_partner = "lagged"`, `>= 1e-6`.
- D1 of ADR 1544 fails with the change, as said above, and the pull request stays a held draft with that one test red until the maintainer has answered. The three edits put to the maintainer (D1 ignored as a record, R3's ignore mark removed, R3 renamed) are a patch outside the repository.
- **L3** (new, reported): existing tests that the change moves, from the survey L1 and the checks of the pull request. Expected: D1 only.
- F-1411 stays partial until that patch is in, and is not proposed as done here.
- **Decision** as above, but L2 is met only with D1 answered: until then F-1432 is not proposed as done.

## Addendum 1: results (2026-12-25)

Hosted run 51785267758, Windows, a gate branch on e02d5a7a5. One outer iteration.

| Id | Limit | Measured | |
| --- | --- | --- | --- |
| R3 | `<= 1e-10`; control `>= 1e-6` | 1.20e-14; 4.39e-3 | met |
| W1 | `<= 1e-10`; control `>= 1e-6` | 6.84e-13; 8.38e-2 | met |
| W2 | `<= 1e-10`; control `>= 1e-6` | 2.69e-13; 2.98e-3 | met |
| L1 | none by default | two tests build such a link, both of ADR 1544 and both with the key: R3 and D1. The 35 test files that name the implicit partner or `sector_as_annulus` ran, their ignored tests too, with the unit tests of `rcfd-fv`, `rcfd-turb` and `rcfd-api` | met |
| L3 | reported | with the change D1 fails, no other test of those files that is not ignored does | D1 only |

- The test of ADR 1544 R3 itself, still ignored on main, passes with the change: 1.20e-14 (1.52e-6 before).
- D1 has 1.20e-14, 6.68e-15, 3.12e-15 and 3.69e-15 with 1, 2, 4 and 8 outer iterations, and its largest difference after one step is 5.14e-15, in cell 39: nothing is left of the lag it records.
- Eleven other ignored tests failed in the survey, ten named known misses and `c_first_setup` of F-1279. None of them reached the assertion, so none has such a cell and the change does not reach them.
- L2 and the mutation run in the checks of the pull request. L2 is open while D1 is red.

## Addendum 2: the checks of the pull request (2026-12-25)

Pull request 1356, tip d0abc1d08, runs 51795515494 and 51795515549: all jobs green but the test shard with D1 and, through it, the required check. 6092 tests ran, D1 alone failed; `baseline_hashes` passed. 338 of 338 mutations are caught, among them the planted fault of this record, by W1. The survey's expectation L3 holds: D1 only.
