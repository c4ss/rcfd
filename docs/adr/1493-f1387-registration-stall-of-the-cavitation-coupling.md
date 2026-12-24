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

## Addendum 1 (2026-12-24): results

All runs on the local Windows machine, release, 2 threads.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | 60, 60, 60; share 1 | 60, 60, 60 with 2.5611e-7, 2.5619e-7, 2.5621e-7; 16 cells above the tolerance in each, all 16 in the band and free | yes |
| C2 | `<= 1e-6` | 2.6e-9, 2.2e-9, 2.2e-9 | yes |
| C3 | `<= 1e-6` | 0 in all three | yes |
| C4 | 0.5 to 1.01 | 0.975, 0.990, 0.641 at 1e-4, 1e-5, 1e-6 Pa | yes |
| C5 | fewer than 60; `<= 1e-9` | **33, 18, 16** with 4.8e-10, 4.7e-10, 6.4e-10 | yes |
| C6 | equal | base and tip equal after both steps, without AMG (`55a8a97763d7de57`, `769d830c5e5d7d2a`) and with it (`98affcedc07096ec`, `4cc59218330af15e`) | yes |
| R1 | 0 failed | rcfd-fv `--lib` 119, the four named files 11, `baseline_hashes` 3 passed; 0 failed | yes |
| Q | clean | rustfmt, clippy with `-D warnings`, `docs_site` clean; all 609 mutation patches apply; `process_report.py --check` names only `docs/adr/index.md`, which the lead generates | yes |

### The cells

The 16 cells lie in the row at the outer wall, in the first columns behind the inlet, not at the throat. All have the nuclei's vapour fraction, 4.187036e-4, and the bounds 0 and 1.0. The five largest differences of the last corrector, sources as vapour-fraction changes per step:

| Cell | Column, row | p - p_sat, Pa | Linearised | Exact |
| --- | --- | --- | --- | --- |
| 6557 | 2, 19 | -2.6385e-4 | 2.7082e-7 | 5.2703e-7 |
| 6558 | 3, 19 | -2.8226e-4 | 2.8972e-7 | 5.4511e-7 |
| 6556 | 1, 19 | -2.8453e-4 | 2.9205e-7 | 5.4730e-7 |
| 6559 | 4, 19 | -3.1013e-4 | 3.1833e-7 | 5.7140e-7 |
| 6560 | 5, 19 | -3.4669e-4 | 3.5585e-7 | 6.0416e-7 |

The derivation holds: the cells rest at `x = 0.26` to `0.35`, next to the `1/4` where the difference is largest, and `A/4` is 2.566e-7. The coupling cannot end there, since the pressure is at rest and the comparison is with another law than the one solved. Why these wall cells reach saturation at all was not looked into. They lie on a straight wall behind a uniform inlet with a no-slip wall; F-1226's side planes were not switched.

### The switches

| Switch, one at a time | Re-linearisations of step 2 | Last difference |
| --- | --- | --- |
| none | 60, 60, 60 | 2.56e-7 |
| `tol_rel` 1e-14 | 60, 60, 60 | 2.56e-7, the same digits |
| AMG on (ADR 1482) | 60, 60, 60 | 2.56e-7 |
| band 1e-4 Pa | 60, 60, 60 | 7.9e-8 |
| band 1e-5 Pa | 60, 60, 60 | 2.5e-8 |
| band 1e-6 Pa | 60, 18, 16 | 5.2e-9 |
| band 1e-7 and 1e-8 Pa | 33, 18, 16 | below 1e-9 |
| comparison with the line (switch B) | 33, 18, 16 | below 1e-9 |

The linear solver and the AMG are not the cause. **One statement of the registration was wrong**: it said that the band would have to be under 1.5e-8 Pa. `A/4` is an upper limit. Under the square root these cells need only about 7e-5 Pa, so they leave a band of 1e-7 Pa, and nothing rests in it. The worry about the linear solver's error at 1e-8 Pa did not come true at step 2.

Switch B changes the state after step 2 by at most 6.2e-4 Pa in p and 5.6e-12 in alpha, after 20 steps by 1.8e-4 Pa and 1.8e-9. A step takes 0.27 to 0.9 s in place of 0.43 to 1.0 s, step 15 (2.2 to 2.4 s) apart.

### 20 steps, and a second cause (G1)

The default ends at the cap in every corrector of steps 2 to 20. With switch B 18 of 20 steps end below the tolerance; steps 5 and 15 do not. With a band of 1e-7 Pa step 4 also misses in one corrector, by little (1.45e-9). So switch B is the more reliable of the two here.

**G1: the guess holds.** In steps 5 and 15 the loop is in a cycle of two re-linearisations, and in each one cell drives it: cell 5614 (column 94, row 16) and cell 1087 (column 52, row 3).

| Cell 1087, step 15 | p - p_sat, Pa | Linearised | Exact | Held |
| --- | --- | --- | --- | --- |
| even | -63.5 | -4.069e-5, clipped to the lower bound | 3.334e-4 | no |
| odd | 1.59 | -8.35e-6 | -4.069e-5 | yes |

Held at its bound, the cell has slope 0, and its pressure falls far below saturation. Free, it is linearised as evaporating, and its pressure rises above saturation, where it is at its bound again. The other 28 to 34 cells above the tolerance follow it. This is what ADR 0056 supposed for N5; N5's own case was not run here. Its remedy, an active set, is not built.

### Neighbours

The cause does not lead to F-1226 or F-1228. Both stalls are in the source's linearisation and its stopping test, in `CavIter` of `vof.rs`. None of their files was changed.

### Documentation

The advice on `amg_pressure = false`, with the numbers of ADR 1482, is in `docs/case-schema.md` under the cavitation settings and at the field itself. **A case file cannot follow it**: `rcfd-api` switches AMG on above 2000 cells and has no key for it (question 2). The same section said that the coupling goes to 1e-10; the code has 1e-9, and the text is corrected.

### Mutations

MA: C5. MB: the test far from the band, and C5. MC: C4. All caught in their first run. MA is committed beside the test.

### Deviations and what was not run

Amendments 1 and 2 add G1 and print its worst cells. The `amg_pressure = true` switch is taken from ADR 1482's run, as registered. Not run: other cavitation numbers, meshes or time steps, more than 20 steps, and N5's own case.

Size (agent), actual: done; 0; 0; 2; 76258

**Decision by the rule: done.** C1 to C6, R1 and Q are met and MA to MC are caught. The acceptance asks for the proof or the run; both are there.

## Open questions for the maintainer

1. Should `cavitation_band_law` become the default? (a) Not yet: decide it with the active set of the follow-up, so that results with cavitation change once. (b) Now. **Recommendation: (a).** Until then it is an opt-in that saves up to about 40 % of a step here.
2. Should a case file be able to switch the AMG of the VOF solver off? (a) Yes, one optional key whose default is today's rule (on above 2000 cells). (b) No, wait for the repair in F-1386. **Recommendation: (a)** if cavitating cases are to be run from files before F-1386 is in, otherwise (b).

## For the lead: roadmap entries

Status proposed: done.

> Note: "ADR 1493, 2026-12-24, done: the coupling cannot end at step 2 of the wedge venturi, because the end is asked of a law that is not the one solved. Within 1e-3 Pa of saturation the source is a straight line in place of the square root; 16 cells at the wall behind the inlet settle there, and their difference, at most a quarter of the change at the edge of the band (2.57e-7), stays however often the source is linearised (closed form met to 3e-9). Two opt-ins, defaults keep their bits: cavitation_band_law compares with the straight line inside the band, and the three correctors then end after 33, 18 and 16 re-linearisations; cavitation_band sets the width, and 1e-7 Pa gives the same ends against the square root itself. A second cause stays at 2 of 20 steps: one collapsing cell at the throat alternates between its lower bound and free evaporation (3e-5), as ADR 0056 supposed for N5."

> Follow-up: "A collapsing cell no longer alternates between its bound and evaporation in the cavitation coupling", deps F-1387. Acceptance: "On ADR 1493's wedge venturi without AMG and with cavitation_band_law on, every corrector of the first 20 steps ends at or below 1e-9 in fewer than 60 re-linearisations, those of steps 5 and 15 included, where one cell alternates between its lower bound and evaporation now; the known miss N5 of ADR 0056 is run again and its worst step recorded against 1e-6; it is an opt-in with the defaults bit-identical; every limit not stated here is registered in the ADR before the run."

The check of the proposal needs F-1387 in the roadmap, which this branch does not have. There the command ends with `unknown-item`, as it must. Its form was checked with the script's own `check_shape`, and it applies to a scratch copy of the roadmap with the item added. The lead has to set `base` to a commit whose roadmap has F-1387.
