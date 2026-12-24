# ADR 1455: F-1276 registration: the limit of two pressure correctors at the Courant numbers of a fan

Status: **REGISTERED 2026-12-24, written before any code of F-1276 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1276-two-corrector-limit.md` ([the brief](briefs/f1276-two-corrector-limit.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1276-two-corrector-limit` at de68088c0. Scratch folder `E:/projects/cfd/w49i-work/f1276-scratch`.

Size (agent): done; 0; 1; 0; 250000

## Acceptance, by clause

- **A1** For the order case of [ADR 1286](1286-f1047-registration-bdf2-on-the-sliding-mesh.md) with `nu = 1e-5` and two correctors, the largest Courant number at which a run stays bounded: Euler and BDF2, `piso` and `pimple` with 3 outer iterations, the turning pair and its joined mesh at rest. Eight set-ups.
- **A2** SV301 is compared with that limit from both sides,
- **A3** also when the estimate rises during the run.
- **A4** Either SV301 or a run-time check warns by name above the limit, or the docs name the Courant number and the settings that raise it.
- **A5** (the lead's) No new warning on a stable shipped example or on a case whose defaults are fine; every bit of a result stays.

## What is known (not blind)

- The probe of [ADR 1315](1315-f1272-registration-sliding-order-case-at-large-steps.md), Euler, two correctors, `nu = 1e-5`: at Courant 6 stable with estimates 0.1 to 0.7 (`pimple`) and 0.56 to 0.8 (`piso`); at 11 growth that saturates, 0.8 to 6 and 1.4 to 1.9.
- With one corrector the limit is about 1.5 ([ADR 1446](1446-f1337-registration-growth-on-the-reversing-path-with-the-implicit-partner.md): somewhat above 1 relative to the mesh).

From the code, by reading:

- SV301 needs `n_correctors >= 2`, a fixed count and no `[dynamic_mesh]`. It warns at an estimate of 1.3. A `[mesh.sliding]` case is not excluded, but its trial step is the ordinary step of the solver on the mesh at rest: the Courant number relative to the turning mesh is not seen.
- During a run `LagWatch` ([ADR 0172](0172-job49j-set-up-warnings-sv301-at-the-settled-step-one-warning-path-linear-upwind-wall-risk-sv302-guard-hint-and-correctors-in-the-plots.md) D1) looks again **only when the time step changes**. With a fixed step a flow that speeds up is never looked at. That is the gap of A3.
- Its message gives one remedy, `solver.corrector_control = "adaptive"`. By [ADR 1316](1316-f1273-registration-pressure-lag-check-at-later-steps-and-on-every-moving-mesh.md) and the comment at `PimpleSettings::moving_mesh_lag` the adaptive count is not made on a sliding step unless that flag is set; whether the case path sets it is to be looked up. If it does not, the remedy named does nothing for a rotor.

## Definitions

- **Courant number**: the solver's own of the first step, largest over the cells, from the flux as the solver holds it; the number relative to the turning mesh is printed beside it.
- **Bounded**: the largest speed of every one of 200 steps is at most 4, twice the speed of the turning wall (limit A of ADR 1315). **Grows**: it passes 4. The probe saw growth that saturates, so 'passes 20' would miss it.
- **The limit** of a set-up is bracketed by two steps in the ratio of at most 1.15, the lower one bounded, the upper one growing, with every smaller step of the ladder bounded too. If the ladder is not monotone, every rung is reported and the limit is the lowest growing rung.

## Stage 1: scratch runs, no library code

Ladder of the steps: Courant numbers from 3 to 24 in the ratio 1.15 or less, eight set-ups, two correctors, 200 steps. Printed: the first step past 4, the largest speed, the estimate with 60 iterations on the start field, its largest value over the run, looked at every tenth step, and the Courant number at that time.

Then, on the growing side only, one thing changed: three and four correctors; `corrector_control`; relaxation 0.8 and 0.5; the step at the bounded rung. **A run with more correctors at the same step is the control that the growth is the pressure's and not that of the flow or of the time scheme**; at `nu = 1e-5` the start flow may be unstable by itself, and at a Courant number of 10 the convection scheme is far from accurate. If no number of correctors keeps it bounded, the cause is another one and the ADR says so.

A3: the order case started from rest or at a fraction of its speed, so that the Courant number rises at a fixed step.

An amendment with these numbers fixes, before any code: the limits of the eight set-ups, the remedy, and the concrete rows below.

## Design, as far as it can be fixed now

- **D1.** If the estimate tells the two sides apart (1.3 or another level that needs no change of SV301), the run-time watch looks again also when the flow has grown, not only the step: a cheap number per step (the largest lag or Courant number), a growth factor since the last look, and a budget of estimates. The look is made on a copy, as today. Same rule id, `SV301`.
- **D2.** If it does not, no warning is added, and `docs/case-schema.md` and `docs/dynamic-mesh.md` name the Courant number and the settings that raise it.
- **D3.** Where the remedy that the message names does nothing (see above), the message must not name it. A text that an existing test pins is not changed; it goes to the lead with file, line, old and new text.
- **D4.** The level 1.3, the pre-run estimate, the defaults and every existing key stay.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| L1 | A1 | eight set-ups, the rung below the limit, 200 steps: largest speed | `<= 4` | ADR 1315 A | 2.1 | 1.9 | code verification |
| L2 | A1 | the rung above, at most 1.15 times as large: largest speed | passes 4 | as L1 | as said | - | code verification |
| L3 | A1 | the rung above with the remedy that stage 1 finds | `<= 4` | as L1 | 2.1 | 1.9 | code verification (control) |
| S1 | A2 | the estimate of SV301 on the start field: at a step safely below (0.7 of the limit) and safely above (1.4 of it) | below 1.3; at least 1.3 | the level of SV301; the factors are a threshold of this protocol | 0.6; 1.8 | 1.4 | code verification |
| S2 | A2 | the same on the two rungs of L1 and L2 | recorded; every wrong answer named | acceptance (from both sides) | - | - | code verification |
| R1 | A3, A4 | a case file at a fixed step whose flow speeds up past the limit | one warning by name before the largest speed passes 4 | acceptance | as said | exact | code verification |
| R2 | A3, A5 | the same that stays at 0.7 of the limit | no warning | A5 | none | exact | code verification |
| N1 | A5 | every tracked `*.toml` case with `piso` or `pimple` that the build can start, 60 steps or its end: warnings of the base and of the branch | equal lists | A5 | equal | exact | unchanged default output |
| N2 | A5 | the runs of R1, R2 and of three cases of N1, with the watch and with `pressure_lag_check = "off"` | velocity, pressure and flux bit-identical | A5 | equal | exact | unchanged default output |
| N3 | A5 | number of estimates of a run of 1000 steps whose flow changes all the time | at most 5 and one more per 500 steps, the budget of ADR 1316 | ADR 1316 K | 7 | exact | code verification |
| Z1 | A5 | unedited: `baseline_hashes`; the test files that name SV301 or the watch (`setup_warnings_w49j`, `sv301_service_w48z`, `lag_stop_f1335`, `w48v_adaptive_correctors`, `cancel_inside_lag_f1303`, `w48v_coupling_warning`, `w49j_warnings`, `check_only_rules_f1320`, `point_rules_f1329`, `sv301_mcp_w48z`, `design_rules_f1334`), `sliding_large_step_f1272` and `lag_follow_f1273` of both crates; `--lib` of the crates touched | 0 failed | rule 3 | 0 | exact | unchanged default output |
| Q | - | clippy `-D warnings`, format, `docs_site`, every mutation patch applies, `process_report.py --check`, the proposal | clean | rule 7 | clean | exact | code verification |

R1, R2, N1 to N3 fall away if D2 is taken; then a check of the documented numbers against the constants of the test of L1 and L2 stands in their place.

**Mutations**, at least two, named in the amendment: one on the second corrector (L1 must fail), one on the look at a grown flow (R1 must fail); a third on the budget (N3).

## Decision rule

*done* if L1 to L3 hold for the eight set-ups, S1 holds or its misses are the reason for D2, and either R1, R2 and N1 to N3 hold or the docs carry the numbers. A miss stays recorded with its limit as an ignored `*_known_miss` test. No limit is moved after a run. A change of a default, of the level or of a pinned text goes to the maintainer.

## Not covered

Three dimensions, turbulence, a blade tip, a measured case, an exact bound for other meshes, `[dynamic_mesh]`, which SV301 excludes.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-24, committed before any library code and before the registered run): stage 1 and the concrete rows

Stage 1 is done: scratch runs of the unchanged library, about 150 runs of one thread. Everything below is therefore **known from a probe, not blind**. The Courant number is that of the first step in the frame at rest; that relative to the turning mesh is 0.89 of it.

### What the probe says

A run lasts 200 steps or 6 s, whichever is longer. The time had to be added: with BDF2 the growth is slow at small steps, and 200 steps of a small step end before it shows.

| Set-up, two correctors | bounded (largest speed) | grows (largest speed) | estimate in the growing step's run |
| --- | --- | --- | --- |
| Euler, piso, turning | 7.0 (2.00) | 7.5 (5.2), 8.0 (59) | 1.33 to 1.4 |
| Euler, pimple 3, turning | 9.2 (3.2) | 9.6 (4.9), 12.2 (126) | 1.5 to 4 |
| Euler, piso, at rest | 21.4 (3.8), 22 (3.9) | 23 (4.9), 24.5 (145) | 2.4 at the start |
| Euler, pimple 3, at rest | 23 (3.6) | 24.5 (50) | 30 at the start |
| BDF2, piso, turning | 0.45 (2.4) | 0.5 (16) | 0.01 |
| BDF2, pimple 3, turning | 1.95 (3.0) | 2.2 (56) | 0.00 |
| BDF2, piso, at rest | 0.26 (3.1) | 0.29 (4.4), 0.38 (53) | 0.01 |
| BDF2, pimple 3, at rest | 1.30 (2.8) | 1.35 (5.0), 1.5 (23) | 0.00 |

1. **Euler on the turning pair is the pressure lag.** With 3 or 4 correctors `piso` is bounded up to 21.3 (1.99 at 8), with 3 outer iterations up to 14 (3 correctors) and 21.3 (4). Relaxation 0.8 keeps 10.6 and 14 bounded; **relaxation 0.5 does not** (it grows at once). The adaptive count takes 3 to 4 correctors and is bounded.
2. **BDF2 grows by something else.** Eight correctors change nothing (first passage at step 38 instead of 39 at Courant 3). Upwind convection stops it up to 12.2, 10 outer iterations stop it at 3 and 6.1, `linear_upwind` leaves a growth to 4 to 6. The change of the Rhie-Chow carry-over does nothing. So it is the convection with a lagged flux and no numerical damping, not the pressure. No pressure-lag estimate can see it, and none is asked to. The limits are about 0.26 to 2 and depend on how long one runs.
3. **SV301 before the run** looks at the mesh at rest. For the turning pair it says 0.94 at 7 and 1.06 at 8, and passes 1.3 only at about 10.6 (`piso`) and 8 (`pimple`). At rest it warns from 10.6 and 8 on although the runs stay bounded to 22: the start flow decays and the estimate falls below 1.
4. **During the run the two estimates go opposite ways** on the turning pair. Made in the real step, with the mesh flux, it rises: at 8 from 0.83 to 1.30 at step 30 and 1.40 at step 90, at 7 it stops at 1.26. The estimate of the present watch, a trial step on the mesh at rest, falls from 0.56 to 0.22 over the same steps. **The watch would be blind here even if it looked.** With `pimple` the estimate in the step passes 1.3 from 6.1 on, where the run stays bounded but no longer smooth (from 8 on the speed rises to 2.2 and 3.2): it warns early, by a third of the limit.
5. 20 power iterations instead of 60 give 1.21 for 1.26 at 7, and 1.28 for 1.33 at 7.5.
6. `solver.corrector_control = "adaptive"`, the only remedy that SV301 names, is **refused** for `[mesh.sliding]` (`crates/rcfd-api/src/sim/sliding.rs`, `others`). A user who follows the message gets an error.

### Design

D1 is taken, for the pressure lag. In detail:

- **E1.** The run-time watch gets a second kind of look: the estimate of ADR 0073 made inside a real step of the run (`pressure_lag_check` and `moving_mesh_lag` set for that one step, action `Warn`, 20 iterations; the estimate changes no field). It sees the mesh flux. The settings are put back after the step, and its record is taken out of the list from which the `pressure_lag` warnings of one corrector are made.
- **E2.** When: only if the conditions of SV301 hold, no warning has been given, and the largest Courant number of the last step is at least 4 (the estimate stays below 1 up to 5.3 in every run of the probe). The first look when that is met; then when the steps since the first look have tripled (1, 3, 9, 27, 81, ...) or the Courant number has grown by 1.2 since the last look. At most 5 looks, and one more per 500 steps. A run below Courant 4 makes none and pays one comparison per step. Not for `[mesh.overset]`, whose lag check refuses two correctors.
- **E3.** At 1.3 or more one warning, id `SV301`, as today.
- **E4.** For a `[mesh.sliding]` case the text of SV301, before the run and during it, names what works there: one more corrector (`solver.n_correctors`, with that fix) or a smaller `solver.dt`. For every other case the text, path and fix stay as they are.
- **E5.** `docs/dynamic-mesh.md` and `docs/case-schema.md` get the table's limits, the settings that raise them, and the case of BDF2, which has no warning.

### Rows made concrete

- **L1, L2**: the rungs (7.0, 7.5), (9.2, 9.6), (21.4, 24.5), (23, 24.5) for Euler in the order of the table and (0.45, 0.5), (1.95, 2.2), (0.26, 0.29), (1.30, 1.45) for BDF2; 200 steps or 6 s; a growing run may stop at a speed above 4.
- **L3**: Euler at the upper rung with three correctors. BDF2 at the upper rung with upwind convection, and **B1**, new: with eight correctors it still grows, passes 4 (the control that it is not the pressure lag).
- **S1**: known to miss for the mesh at rest (it warns at 0.7 of the limit) and for BDF2 (it is silent at 1.4 of it). The limit stays; those six are the ignored `*_known_miss` test. For the two Euler set-ups of the turning pair: 4.9 and 9.8 for `piso`, 6.44 and 12.9 for `pimple`. By interpolation in the table the estimate at 9.8 is about 1.26, so **`piso` is likely to miss above**; the look during the run is what closes it.
- **S3**, new: the estimate made in the step, at 7 and at 9.2 with `piso`, turning, steps 1 to 81, 20 iterations: below 1.3 and at least 1.3 at or before step 27 of the looks.
- **R1**: the case file of ADR 1315 with `nu = 1e-5`, `piso`, two correctors, at Courant 9.2 (estimate before the run 1.20, so no warning then): one `SV301` during the run, before the speed passes 4 (step 51 in the probe); its fix is `solver.n_correctors = 3`; the case with that fix builds and gives no `SV301` in 60 steps. **R2**: the same at 4.9, 200 steps: none.
- **R3**, new: a case at Courant 24.5 (warned of before the run) does not name `adaptive`; a fixed-mesh case that is warned of keeps the text of today (the existing tests).
- **N1**: warnings of the base (de68088c0) and of the branch from the same driver, at most 60 steps a case. **N3**: the rule of E2 by itself, on a Courant number that grows by 1 % per step and on a constant one, 1000 steps; at most 7.
- **Mutations**: V1 the two correctors run as one (L1 fails); V2 no look after the first (R1 fails); V3 no bound of the number (N3 fails); V4 the look on the mesh at rest, that is without the mesh flux (S3 or R1 fails). V2 and V3 are committed.

Tests that take over 2 minutes are `#[ignore]`d with their time and run once here; the `piso` rungs of the turning pair stay in the ordinary run.

## Amendment 2 (2026-12-24, after the first run of the unignored tests, before the change and the next run)

The first run met R1 to R3, N2, N3, L1 to L3 (`piso`, turning), S3 and S1 but for the miss foreseen (1.259 at 9.8). R1 was met for a poor reason: the warning came at step 42, not at step 28 as the rule of E2 says, nine steps before the growth. The Courant number of the solver is that in the frame at rest. It fell from 9.3 to 3.99 at step 27 while the fluid slowed down, just below the threshold of 4, and the estimate in the step was 1.45 there. **What makes the lag of a turning mesh is the flux relative to the mesh**, which grows while the fluid falls behind the wall; this is also why the two estimates of finding 4 go opposite ways.

- **E2 changed**: on a sliding step the number is the largest Courant number of the flux relative to the mesh, which the solver keeps from the step (one pass over the faces per sliding step, no field changed). Elsewhere it stays the solver's own. Threshold, growth and budget stay.
- **R1 sharpened**: the warning comes at or before step 30. The other limits stay; R1, R2, R3, N2 and N3 are run again.

## Amendment 3 (2026-12-24, before the second run of N1)

N1's driver, a scratch program, did not hand the warnings found before the run to the run, as `rcfd run`, the chain and the service do (`info.warnings`). So the watch did not know that SV301 had been given, and `bench/large/l2_cylinder512_piso.toml` (Courant number 155, estimate 2.17 before the run) got a second one at step 20 on the branch; its fields had the same bits. The other ten cases that build gave equal lists and equal bits. The driver is corrected and N1 run again for all cases; the limit stays.
