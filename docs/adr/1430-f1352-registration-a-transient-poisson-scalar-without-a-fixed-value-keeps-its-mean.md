# ADR 1430: F-1352 registration: a transient Poisson scalar without a fixed value keeps its mean

Status: **REGISTERED 2026-12-23, written before any code of F-1352 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1352-transient-poisson-level.md` ([the brief](briefs/f1352-transient-poisson-level.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1352-transient-poisson-level` at a16e85d69.

Size (agent): done; 0; 0; 0; 200000

## Acceptance, by clause

- **a** a transient run with `equation = "poisson"` and no fixed value keeps the volume mean of its start to 1e-12 in every step,
- **b** or is refused at its key if its sources do not balance;
- **c** runs with a fixed value keep their bits.

## What is known

A transient run (`piso`, `pimple`) advances a `poisson` scalar once per step by the steady sweep `ScalarTransport::iterate`, without a time derivative and without convection. The case of ADR 1401, row T1, falls from 0.5 to 1.4e-35 in 200 steps. The cause is that of ADR 1401, stage 1: with `relax` 1, the default, the matrix is singular if nothing fixes the level. `transport` and `diffusive` scalars have a time derivative, which makes their matrix regular.

Two things differ from the steady case of F-1330:

- Each step has one sweep, and its result is the field of that time. F-1330 lowers the relaxation to 0.9, which needs hundreds of sweeps to reach the solution; here the field would lag behind its source. So the matrix must be made regular in another way.
- Sources may depend on time. They can cancel at the start and not later, which no check before the run can see.

## Design

- **D1, which scalars.** `[scalars.<n>]` with `equation = "poisson"` in a `piso` or `pimple` run, without a `fixed` patch, a fixed zone value or a linear sink (`level_of` gives `Level::Start`). A user source leaves the level open; such a scalar is left as it is, as in F-1330.
- **D2, holding the mean, `relax` 1.** The matrix has one free constant. One cell is held at its present value for the solve, which makes the matrix regular; with sources in balance this gives a solution of the equation in every cell, that one too. The field is then shifted uniformly to the mean of the start, if it is off by more than 1e-12 of the largest value. `relax` stays 1, so each step solves its equation completely.
- **D3, `relax` below 1.** The line of the lead for F-1330 (ADR 1401 amendment 2) is applied: the matrix is regular, the result is plausible and its mean is off, so the bits stay, `SV311` warns, and `solver.level_without_value = "start_mean"` holds the mean by the shift. **So clause a is met there only with the key.** I read "defaults bit-identical except what the acceptance asks" this way because the lead drew that line for the same fault; if the lead reads clause a literally, the default changes for `relax` below 1 too.
- **D4, refused before the run**: a net source or prescribed gradient at t = 0 above 1e-8 of the sum of the magnitudes, at the key of the source, for any `relax`. Through-flow does not matter, since the equation has no convection.
- **D5, sources that stop balancing later**: the run ends at the first step where the net source is above the limit of D4, before that step's solve of the scalar, with a failure that names the key, the net source and the time. A remainder below the limit is taken out uniformly.
- **D6**: `rcfd check` warns with `SV310` (held) or `SV311` (not held) at `scalars.<n>`; the texts and the page say that it applies to these transient scalars too.

## Checks

Cases: a lid-driven cavity of 12 x 12 cells, `piso`, dt 0.01, diffusivity 0.1. P1: start 0.5. P2: start x. P3: start 0.5, source `cos(pi x) cos(2 pi t)`, zero in the sum at every time.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | a | P1, P2, P3 at the default, 200 steps: change of the volume mean over the start's, at every step | <= 1e-12 | acceptance | 1e-12, the code shifts from there on | 1 | code verification |
| A2 | a | P1, P2: largest distance of a cell from 0.5 at every step, over 0.5 | <= 1e-8 | ADR 1401 row A2 | 1e-12 | 1e4 | code verification |
| A3 | a | P3 against `0.5 + cos(pi x) cos(2 pi t) / (0.1 pi^2)` at every one of 50 steps: order of the largest rms error over 8, 16 and 32 cells | 1.5 to 2.5 | ADR 1401 row A4 | 2.0 | 0.5 | code verification |
| A4 | a | P2 with `relax` 0.9 and `start_mean`: as A1 | <= 1e-12 | acceptance | as A1 | 1 | code verification |
| A5 | b | a source of 1, and a gradient on one wall: refused by the set-up at the key, `relax` 1 and 0.9 | refused | acceptance | refused | exact | code verification |
| A6 | b | source `cos(pi x) + max(0, t - 0.055)` in 1/s: the run ends in the first step with t above 0.055, naming `scalars.c.source_expression` | step 6 | D5 | step 6 | exact | code verification |
| A7 | a, b | `SV310` for P1, `SV311` for P1 with `relax` 0.9, none for the closed `transport` and `diffusive` scalars of a transient run, nor with a fixed value | as said | D6 | as said | exact | code verification |
| B1 | c | old program against new, 50 steps, fields and history: `poisson` with a value on a patch, in a zone, and with a linear sink only | 0 differing bits | acceptance | 0 | exact | unchanged default output |
| B2 | rules | the same for closed `transport` and `diffusive` scalars, P2 with `relax` 0.9, and three steady cases of ADR 1401 (D1, D4b, R2 with a source) | 0 differing bits | default bits | 0 | exact | unchanged default output |
| W | lead | end mean of P2 with `relax` 0.9 at the default, for the maintainer | measured | F-1330 | 1e-3 off | none | solution verification |
| H | rules | `baseline_hashes` | unchanged | rules | unchanged | exact | unchanged default output |
| S | rules | existing tests that use scalars, the setup rules, the pages and the MCP goldens, unedited | 0 failed | rules | 0 | exact | unchanged default output |

**Mutations**: MU1 the shift is gone (A1). MU2 no cell is held (A1 or A2). MU3 no refusal before the run (A5). MU4 no check in the step (A6). MU5 `diffusive` counts as well (A7). MU6 the relaxation is lowered to 0.9 as in F-1330 (A3).

**Decision**: done if every row but W is met; partial otherwise, a missed row as an ignored `*_known_miss` test. If an existing test or golden would change, I stop with its text.

**Not covered**: a moving mesh, where the volume mean is taken with the volumes of each step; parallel runs of `rcfd-dist`.

## Amendment 1 (2026-12-23, after the first run of the new tests, `log/01-new`)

A1, A2, A3, A5, A6 and A7 were met in that run. Row W could not show what it is for: P2 starts from x, which is antisymmetric about the middle, and without convection the mean weighted with the matrix diagonal is then 0.5 too. My estimate "1e-3 off" was wrong for this case, and the test that expected a difference failed. No limit moves. Added: **P4**, the start `x^2`, with `relax` 0.9: row W measures its end mean at the default, and row A4 is run for it as well as for P2, same limit. B2 runs P4 too.

## Amendment 2 (2026-12-23, after the mutations, before the runs below)

MU2, no cell held, was not caught: on the 12 x 12 cavity the conjugate gradients solve the singular but consistent system, and the shift takes out the constant. The held cell must earn its place. I expect it to matter where the incomplete factorisation of the matrix is exact, because its last pivot is then the zero of the singular matrix: a mesh of one row of cells. Added rows, same limits:

- **A1, A2 for P5**: P2 on 32 x 1 cells.
- **A1 for P6**: P3 on 32 x 1 cells.

MU2 must be caught by one of them. If it is not, the held cell is taken out of the code, since nothing shows that it is needed.

## Addendum 1: results (2026-12-23)

Old program: a16e85d69. New program: this branch.

| Row | Result |
| --- | --- |
| A1 | P1, P2, P3, P5, P6: mean off by at most 3.3e-14 at any of 200 steps; limit 1e-12 |
| A2 | P1, P2, P5: cells off 0.5 by at most 3.6e-14; limit 1e-8 |
| A3 | largest rms errors 9.279e-3, 2.306e-3 and 5.757e-4 on 8, 16 and 32 cells: order 2.01 and 2.00 |
| A4 | P2 2.1e-14, P4 9.6e-13; limit 1e-12. P4 comes near the limit because the code shifts only from there on |
| A5 | the source and the gradient refused at their key, `relax` 1 and 0.9; accepted with a fixed value, and for `transport` and `diffusive` |
| A6 | the run ends in step 6 at t = 0.06, names `scalars.c.source_expression`, and leaves the scalar as it was |
| A7 | as said |
| B1, B2 | 10 cases, 50 steps: 0 differing bits in fields and history. The case T1 differs, as it must |
| W | P4 (start `x^2`), `relax` 0.9, default: the mean goes from 0.33275 to 0.32697, as before; with `start_mean` it stays. P2 does not move |
| H | `baseline_hashes` unchanged: 3 passed, 1 ignored |
| S | API 406 passed, CLI 12, MCP 55; 0 failed, 44 ignored; Clippy and rustfmt clean. No existing test or golden changed, and the Studio inventory stays the same |

**Mutations**: 6 of 6 caught. MU2, no cell held, passed at first; on one row of cells (amendment 2) the mean is lost without the held cell, so it stays.

**Decision by the rule: done**, with clause a read as in D3: for `relax` below 1 the mean is kept only with `solver.level_without_value = "start_mean"`. The default `relax` is 1.

**Not proven**: a moving mesh, where the mean is taken with the volumes of each step; `rcfd-dist`; a diffusivity that varies by orders of magnitude or follows the turbulence; meshes other than a square box. That the missing pivot is the reason for MU2 on one row of cells was predicted, not looked at in the solver.

Size (actual): done; 2 amendments; 0 heavy runs; 0 questions; the bytes read were not measured.

### For the lead: roadmap entries

> status: done

> ADR 1430, 2026-12-23, done: in a transient run (piso, pimple) a scalar with equation = "poisson" that no value fixes keeps the volume mean of its start in every step, and each step solves its equation for that time (order 2). Before, its level fell to 0. Sources that do not cancel are refused at their key before the run; if they stop cancelling later, the run ends at that step and names the key. With relax below 1 results keep their bits and may move off the mean; rcfd check says so (SV311), and solver.level_without_value = "start_mean" holds it. Scalars with a fixed value, a linear sink or a time derivative keep their bits.
