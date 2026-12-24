# ADR 1493: F-1387 registration: why the cavitation coupling stops at its cap on the wedge venturi

Status: **REGISTERED 2026-12-24, written before any code of F-1387 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1387-cavitation-coupling-stall.md) (`docs/adr/briefs/f1387-cavitation-coupling-stall.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1387-cavitation-coupling-stall` at 18d7d6df5 (lead-batch20-1223), called the base, scratch folder `E:/projects/cfd/w49i-work/f1387-scratch`.

Size (agent): done; 0; 0; 1; 76258

## What is known before

From ADR 1482, and nothing measured since: in step 2 all three correctors end at the cap of 60 with a difference of 2.561e-7 or 2.562e-7 between the linearised and the exact source, a vapour-fraction change per step, against `CAV_TOL = 1e-9`. The pressure no longer moves in about half of the re-linearisations. The value is the same with `per_component_rau` on. Whether it is the same without AMG was not recorded.

**Neighbours.** F-127 (partial): its known miss N5 is a coupling that does not converge in 4170 cycles on another venturi, with a residual of 1e-4 to 1e-3. ADR 0056 reads it as cells that alternate between held and free. That residual is a thousand times larger than this one and moves, so it need not have the same cause. The pressure condition on oblique symmetry planes (F-1226) and the averaged diagonal (ADR 1195, F-1228) act on the flow, not on the source law; `per_component_rau` left the value as it is. Their files are not changed.

## The cause, by arithmetic

Write `d = p - p_sat`. The exact source follows the radius rate `sqrt(2 |d|/(3 rho_l))`, so it goes as `sqrt(|d|)` near saturation. Where `|d| < D`, with `D = CAV_D_REG = 1e-3` Pa, `CavIter::linearise` puts a straight line through `(p_sat, 0)` and the exact source at `p_sat -+ D`. This line is the same whatever the pressure in the band. `CavIter::solve` then compares it with the exact law. With `x = |d|/D` and `A` the exact change at `D`, the difference is

`A (sqrt(x) - x)`, zero at `x = 0` and `1`, with the largest value `A/4` at `x = 1/4`.

A cell that needs a source between 0 and `A` has its solution inside the band. There the pressure settles, the line does not change any more, and the difference stays. **No number of re-linearisations removes it.**

The size: with `n0 = 1e11` and `R = 1e-5` m the vapour fraction of the nuclei is 4.19e-4. In `dt = 1e-5` s the radius grows by `sqrt(2 x 1e-3/3000) dt = 8.16e-9` m, so `A = 3 alpha (1 - alpha) dR/R = 1.025e-6` and `A/4 = 2.56e-7`. The recorded value is 2.561e-7. To get `A/4` below 1e-9, `D` would have to be under 1.5e-8 Pa.

**Other candidates**, each with its own switch: the linear solver's tolerance (`tol_rel = 1e-12`), the AMG, held cells that alternate (ADR 0056's reading of N5).

## Design

**D1, names.** With `cavitation_cost` on, a record also holds each cell whose difference is above the tolerance: cell, vapour fraction before the source, pressure, linearised and exact source and the two bounds (all as vapour-fraction changes per step), and whether the cell is held.

**D2, switch A, the band.** `VofSettings::cavitation_band: f64`, 1e-3 Pa in `VofSettings::new`, in place of the constant.

**D3, switch B, the comparison.** `VofSettings::cavitation_band_law: bool`, `false` in `VofSettings::new`. When `true`, the difference inside the band is taken against the line, which is the law that is solved there, and not against the square root. The linearisation and the pressure systems are the same; only the end of the loop changes.

Both are opt-in. The tolerance and the cap are not changed.

## Checks

The case is ADR 1482's (345 x 20 cells, `sigma = 0.40`, steps of 1e-5 s, 3 correctors) with `amg_pressure = false`. New test file `crates/rcfd-fv/tests/cavitation_stall_f1387.rs`. Values are of the last re-linearisation of each corrector of step 2.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C1 | cells named | default settings: the correctors end at 60 with a difference above 1e-9; the cells above the tolerance that lie in the band and are not held, over all cells above it | 60, 60, 60; share 1 | acceptance | 1 | exact | code verification |
| C2 | proof | for each of these cells: the recorded difference against the closed form, worked out in the test from the vapour fraction and the pressure by the radius update alone | relative `<= 1e-6` | tolerance table, closed form that is exact for the discrete problem | 1e-9 | 1000 | code verification |
| C3 | proof | the largest difference of each corrector over its last 10 re-linearisations: spread over value | `<= 1e-6` | as C2 | 1e-9 | 1000 | code verification |
| C4 | cause, switch A | bands of 1e-4, 1e-5 and 1e-6 Pa: the largest difference over `A/4`, `A` at the nuclei | 0.5 to 1.0 (1 + 1e-2) | derivation above; C2's form gives the upper end, the lower end asks that the size follows `sqrt(D)`, whose steps are a factor 3.2 | 0.9 to 1 | | code verification |
| C5 | a run that ends | switch B alone: re-linearisations and last difference of each corrector of step 2 | fewer than 60; `<= 1e-9` | acceptance | 35 | 1.7 | code verification |
| C6 | defaults | base against tip: digest of the state after each of 2 steps, without and with AMG | equal | tolerance table, bit-identity | equal | exact | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes`; `--lib` of rcfd-fv; `cavitation`, `cavitating_venturi`, `cavitation_venturi_sheet_f127`, `cavitation_cost_f1227` of rcfd-fv | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

**Switches expected to change nothing**, recorded with a verdict on the guess and not on the item: `tol_rel = 1e-14` alone; `amg_pressure = true` alone (from ADR 1482's test); each "is not the cause" when the largest difference stays within 0.5 to 2 times the default's. Held cells that alternate are not the cause if C1 holds.

**Recorded, not judged:** switch A at 1e-7 and 1e-8 Pa. At 1e-8 the bound `A/4` is 8.1e-10, under the tolerance, so the loop could end; but the band is then near the error that the linear solver leaves in a pressure of up to 1.6e7 Pa, and I do not know which wins. The largest difference of p and alpha between switch B and the default after step 2, and the times. 20 steps with the default and 20 with switch B: re-linearisations of each step, last difference, time, and the largest difference of alpha at the end.

### Mutations

MA switch B is ignored (the comparison stays with the square root): C5. MB switch B replaces the exact source everywhere, not only in the band, by the line used in the solve: a fast test that the first re-linearisation of step 1, whose cells are far from the band, has the same difference with and without switch B. MC the band setting is not read (the constant stays): C4. **MA is committed beside the test.**

## Decision rule

**done** when C1 to C6, R1 and Q are met and MA to MC are caught. C1 to C3 are the proof, C5 the run; the acceptance asks for one of the two, and the item is still done if C5 alone is missed, with the miss on record. If C1 or C2 is missed the cause is another one, the derivation above stays on record as wrong, and a further row is registered before it is run. A differing bit in C6 stops the change.

## Not covered

A change of any default; the misses N3 to N5 of F-127; other `sigma`, meshes and time steps; whether the line in the band or the square root is the better model: they differ by at most 2.6e-7 of a vapour fraction per step here.

## Amendment 1 (2026-12-24): a second stall at later steps

Written after C1 to C6 and the recorded runs, and before the code and the run of the row below. Nothing above is changed; the row does not decide the item, whose acceptance is step 2.

With switch B the coupling ends below the cap in 18 of the 20 recorded steps. At step 5 (correctors 2 and 3, 5.9e-6 and 9.2e-6) and at step 15 (all three, 3.2e-5) it does not, and the default gives the same values there. That is another cause. The guess is ADR 0056's: a cell that alternates between held and free.

| Id | Recorded | The guess holds when |
| --- | --- | --- |
| G1 | switch B, the last corrector of steps 5 and 15: the cells above the tolerance in the last 4 re-linearisations with pressure, sources, bounds and the held mark | in both steps the cells above the tolerance change between held and free from one re-linearisation to the next, or lie on opposite sides of the edge of the held range |

Also recorded: 20 steps with a band of 1e-7 Pa and no switch B, which ended each corrector of step 2 against the square root itself.

## Amendment 2 (2026-12-24): G1 prints the worst cells

The first run of G1 printed the first six cells by number, which show a cycle of two re-linearisations but no cell that is held, so it cannot decide the guess. The record now prints the four cells with the largest difference and the number of held cells. G1's rule is unchanged. The runs with the band of 1e-7 Pa stand.
