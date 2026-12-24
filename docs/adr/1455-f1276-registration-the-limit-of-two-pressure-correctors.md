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
