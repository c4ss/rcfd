# ADR 1497: F-1391 registration: the order in time on periodic faces with the central convection in the matrix

Status: **REGISTERED 2026-12-24, written before any code of F-1391 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1391-periodic-order.md` ([the brief](briefs/f1391-periodic-order.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1391-periodic-order` at c31a4b3e0. Scratch folder `E:/projects/cfd/w49i-work/f1391-scratch`.

Size (agent): done; 0; 0; 0; 120000

## Acceptance, by clause

- **A1** Every limit not stated by the acceptance is registered here before the run.
- **A2** On a periodic box of 32 x 32 cells the last measured order of BDF2 falls to 1.4 to 1.8 with `central_implicit`, against 1.7 to 2.0 without. The term that causes it is isolated by switching one at a time, the Rhie-Chow flux of the coupled faces first.
- **A3** Either it is corrected behind an option to at least 1.9, or the docs name the cause.
- **A4** Defaults keep their bits.

## What is known

**From the scratch runs of [ADR 1471](1471-f1380-registration-bdf2-with-central-convection.md)** (its `order.txt`; five runs, step halved each time, orders from the differences): the last order with the option is 1.74 (one outer iteration) and 1.49 (three) at `nu = 1e-5` and t = 0.25, and 1.69 and 1.37 at t = 0.5; without it 2.00, 1.73, 1.98, 1.73. Four correctors or ten outer iterations change nothing. `rhie_chow_step_consistent` changes nothing with the option. Between walls 1.96 and 1.97.

**From the code.** With `ddt_correction` every internal face carries on the old difference between its flux and the interpolated velocity, `rAU / dt (c1 D^n - c2 D^(n-1))`. The coupled faces do not by default (`pimple.rs`, `for f in 0..n_int`). Without that term a face flux converges to one that depends on the step, by a part of first order in `dt`. The library has had an option that gives the coupled faces the term since [ADR 0675](0675-f754-registration-rhie-chow-ddt-correction-on-coupled-faces.md): `coupled_ddt_correction`. It was checked against an unrolled twin, never for the order in time, and never with `central_implicit`.

**Not known, and not run before this text:** what `coupled_ddt_correction` does to these orders. My expectation: it is the cause, and the option brings the order to 1.95 to 2.0. If so nothing new needs to be built. The checks with that option are predictions, not confirmations.

## The case

The box of ADR 1471's scratch runs: 32 x 32 x 1 cells on 1 x 1 x 0.1, periodic in x and y, velocity `(0.5 + sin(2 pi x) cos(2 pi y), 0.25 - cos(2 pi x) sin(2 pi y))`, pressure 0, central convection, BDF2, two correctors, linear solves to 1e-13, `periodic_partner_extrapolated = true`. Runs to t with `8, 16, 32, 64, 128` steps per 0.25; the order is the binary logarithm of the ratio of the last two differences (root mean square of the velocity).

**On this box every face is alike.** Apart from the coupled faces nothing marks a place, so a flow that starts half a box further must be the same flow half a box further. How far it is not is the error of the seam itself, whatever the order.

## Checks

"As it is" means `central_implicit = true` and nothing else.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D1 | A2 | Last order as it is, `nu` 1e-5, t 0.25, 1 and 3 outer iterations | within 1.4 to 1.8 | acceptance | 1.74, 1.49 | 0.06 | not blind |
| D2 | A2 | One switch at a time from D1 with 3 outer iterations: (a) `coupled_ddt_correction` on; (b) `ddt_correction` off, on all faces; (c) `rhie_chow_step_consistent` on; (d) four correctors; (e) `periodic_partner_extrapolated` off | the cause is the switch that alone brings the order to `>= 1.9`; (c), (d), (e) change it by less than 0.05 | A2, A3 | (a) 1.97; (b) below 1.8; the others 1.49 | - | validation |
| D3 | A3 | With `coupled_ddt_correction`: `nu` 1e-5 and 1e-3, t 0.25 and 0.5, 1 and 3 outer iterations, eight orders | each `>= 1.9` | acceptance | 1.95 to 2.05 | 0.05 | validation |
| D4 | A2 | The flow started 16 cells further in x and in y, moved back: largest velocity difference after 32 steps to t 0.25, 3 outer iterations, as it is and with `coupled_ddt_correction` | with it `<= 1e-10`; as it is `>= 1e-6` | symmetry; solves to 1e-13 | 1e-13; 1e-4 | 1e3; 1e2 | exact |
| D5 | A3 | Stability with `coupled_ddt_correction`: `nu` 1e-5, Courant number 1 (`dt = dx / 1.75`), 400 steps, 1 and 3 outer iterations: largest speed over the largest at the start | `<= 1.5` | first principles: nothing feeds this flow | about 1 | 1.5 | validation |
| Z1 | A4 | No library line changes, or if one does, only behind a new option; `baseline_hashes`, `coupled_ddt_correction_f754`, `bdf2_central_f1380` unedited | pass | A4 | pass | exact | unchanged default output |
| Q | - | clippy of the touched crates with all targets, format, `docs_site`, every tracked mutation patch still applies, `process_report.py --check` (only `docs/adr/index.md` may be out of date), the proposal check | pass | rules 7, 9, 16 | pass | exact | code verification |

**If D2 (a) or D3 misses**, the next switches are registered by an amendment before they are run; if no option of the library reaches 1.9 the docs name what was found, by A3's second way.

The docs then say it at `solver.central_implicit` in `docs/case-schema.md` and at the periodic faces in `docs/dynamic-mesh.md`. `coupled_ddt_correction` has no key in a case file. One is not added here; if the option is the answer, a key is proposed as a follow-up.

## Mutations

The tests are to be able to see a fault in the term. In a copy of the tree, each committed as a patch:

| Id | Change | Must be caught by |
| --- | --- | --- |
| 1 | the term of the coupled faces at half its size | D4 |
| 2 | the older time level of the coupled faces left out (`c2`) | D4 |

## Not covered

Rotational pairs and the fractional step (ADR 0687 checked the term there, not the order), moving and sliding meshes (the option is not read there), non-uniform meshes, where `rhie_chow_step_consistent` matters and is not built for coupled faces.

## Open questions for the maintainer

None before the work.

## Amendment 1 (2026-12-24, after the runs): the kinds of two rows

In the words of rule 14; no check and no limit changes.

| Id | Kind |
| --- | --- |
| D1 | validation |
| D4 | code verification |

## Addendum 1 (2026-12-24): results

One run of each check, at the first commit of the test, no amendment of a check (amendment 1 names the kinds of two rows).

| Id | Result | |
| --- | --- | --- |
| D1 | 1.743 with one outer iteration, 1.492 with three | met |
| D2 | (a) time term on the periodic faces **1.998**; (b) time term on no face 1.355; (c), (d), (e) 1.492 each | met |
| D3 | 1.992, 1.998, 1.987, 1.998 (`nu` 1e-5: one and three iterations to 0.25, then to 0.5); 2.007, 1.998, 1.999, 1.999 (`nu` 1e-3) | met |
| D4 | as it is 2.42e-2; with the term 2.04e-14 | met |
| D5 | 1.001 and 1.007 | met |
| Z1 | no library line changed; the three test files named, unedited: 0 failed | met |
| Q | clippy clean on `rcfd-fv` with all targets, format 0 differences, `docs_site` 2 of 2, all 614 mutation patches apply; the proposal check says only that F-1391 is not yet in the roadmap of this branch; `process_report.py --check` names only the generated `docs/adr/index.md`, which is the lead's | met |

| Mutation (both committed) | Caught by |
| --- | --- |
| 1 the term at half its size | D4, 2.18e-2 against 1e-10 |
| 2 the older time level left out | D4, 0.291 against 1e-10 |

**By clause.** A2: D1 shows the fall, D2 (a) that the missing term alone makes it. D2 (b) agrees: without the term anywhere the order falls further. A3: corrected by an option the library has had since ADR 0675, to at least 1.987; the docs name cause and setting. A4: no library line changed.

**Beyond the checks** (scratch, one run each, no limits):

- **The seam shows with the default settings too, and smaller steps do not remove it.** The measure of D4 with one outer iteration and 16, 32, 128 and 512 steps: with `central_implicit` 0.021, 0.024, 0.026, 0.027; with the default BDF2 0.0071, 0.0083, 0.0093, 0.0095; with Euler 0.0059, 0.0075, 0.0090, 0.0095; the largest speed is 1.5. With the term at most 2.4e-13 in all of them. So it is an error of the periodic faces on this mesh, not only of the order.
- **It does not explain the miss of [ADR 1182](1182-f207-registration-decaying-isotropic-turbulence-against-comte-bellot-corrsin.md).** That run with the term has an energy of +14.8 % at tU0/M 98 where the record has +14.9 %; with the term and `central_implicit` +13.1 %, where ADR 1471 had +13.4 % with `central_implicit` alone.

**Not shown.** Meshes that are not uniform, with a different coefficient on the two sides of the seam; rotational pairs; moving and sliding meshes, which do not read the option; flows with walls and a seam, such as the channel LES of ADR 1496, which runs without the term as registered. How the size of the seam's error falls with the cell size.

Size, actual: done; 0 further registrations, 0 amendments; 0 heavy runs; 0 questions; bytes read not measured

### For the lead: roadmap entries

> F-1391 done: the order in time of BDF2 falls on a periodic box because the periodic faces lack the old-difference term of the Rhie-Chow flux that every internal face carries. Switched alone, PimpleSettings::coupled_ddt_correction (F-754, in the library since ADR 0675) brings the last order with solver.central_implicit from 1.49 to 2.00; in eight combinations of viscosity, time and outer iterations it is at least 1.987 (limit 1.9). The step-consistent face coefficient, four correctors and the extrapolated partner value change nothing. The seam shows in the flow without the term, by up to 2.4e-2 on a largest speed of 1.5, and to 2e-14 with it. By scratch runs it shows with the default settings too (about 0.01) and does not go away with smaller steps; the decaying turbulence of ADR 1182 hardly feels it (+14.8 instead of +14.9 percent). No library change; the docs name cause and setting. The setting has no key in a case file. Two of two mutations caught.

> New item, deps F-1391: A case key for the Rhie-Chow time term on periodic faces. Acceptance: Every limit not stated here is registered in the ADR before the run. An optional key of [solver], absent by default, switches on PimpleSettings::coupled_ddt_correction for the transient piso and pimple solvers; a case with it gives the bits of the library run, and the settings that do not read it (moving and sliding meshes, the fractional step without its consistent form, steady, compressible and VOF runs) give located errors. The case schema page says when to use it. On a periodic case with a wall-normal grading the order in time and the flow's independence of the place of the seam are measured with and without it. A case without the key keeps its bits, its hash and its schema apart from the new row.

## Open questions for the maintainer after the work

None. Whether the term should become the default is the question the maintainer has held since 2026-11-18 for the fractional step (the default change moves existing results); the two measurements above are new evidence for it.
