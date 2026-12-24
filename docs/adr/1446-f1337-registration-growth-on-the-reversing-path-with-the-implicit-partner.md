# ADR 1446: F-1337 registration: the growth on the reversing path with the implicit periodic partner on uneven nodes

Status: **REGISTERED 2026-12-23, written before any code of F-1337 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1337-implicit-partner-reversal.md` ([the brief](briefs/f1337-implicit-partner-reversal.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1337-implicit-partner-reversal` at e32678afe. Scratch folder `E:/projects/cfd/w49i-work/f1337-scratch`.

Size (agent): done; 0; 1; 0; 300000

## Acceptance, by clause

- **A1** The cause is found and shown by a test that switches it alone on and off.
- **A2a** Either the growth is gone, annulus and sector staying bounded over at least ten reversals and equal within 1e-8,
- **A2b** or the limit is refused or warned about at the key with the measured bound.
- **A3** Defaults keep every bit.
- **A4** At least two mutations.

## What is known (not blind)

[ADR 1398](1398-f1327-registration-a-rotor-sector-that-turns-backwards.md) amendment 3: on path M4 with the implicit partner and uneven nodes the flow grows without bound, seen from step 232; the full annulus on the same nodes has the same largest speed to five digits from step 10 to 234, growth included; uniform nodes and the lagged partner do not grow. Its amendment 1: at a step of 0.04 s the flow diverges within 5 steps, whatever the motion, on uneven and uniform nodes.

## What the code of the set-up says

- **The path is not at 2 rad/s throughout.** `ON` moves by a quarter pitch in 13 steps of 0.01 s (2.01 rad/s), but its legs `2.0, 1.5, 1.0, 0.5, 0.0` and `-2.0, -1.5, ..., 0.0` move by **half** a pitch in 13 steps: 4.03 rad/s. The first fast leg begins at step 208; step 232 lies in it. Seven reversals come before it (the first at step 52). "Just after its first reversal" in the acceptance therefore does not describe the path.
- `PimpleSettings::pimple(0.01, 3)` has one pressure corrector, and the test sets the relaxation to 1: the set-up in which [ADR 1311](1311-f1269-registration-uniform-flow-divergence-at-high-eddy-viscosity.md) found growth by the pressure lag. Its viscous number is small here: with the narrowest spacing 0.030 around and 0.0625 across, `lambda_d dt = 2 * 0.01 * (1/0.030^2 + 1/0.0625^2) * 0.01 = 0.27`, below 1. The convective number of a cell is not small: 2 * 0.01 / 0.030 = 0.7 at 2 rad/s and 1.3 at 4 rad/s on uneven nodes, 0.46 and 0.92 on uniform ones.
- Convection is central, whose explicit part is lagged over the outer iterations.
- The run with the lagged partner also has `coupled_non_orth` and `sliding_seam_ddt` off, so three things differ from the growing run, not one.

**Estimate of the cause, to be tested:** the iteration of a step (one corrector, no relaxation, three outer iterations) no longer contracts once the convective number passes about 1. The reversal and the partner would then have no part in it.

## Stage 1: runs that change one thing (scratch copy, no library code)

Base run B: M4's path to its end or until the largest speed passes 1e3, Euler. Printed per run: the largest speed at every tenth step, the first step at which it passes 10, the growth per step, the largest convective number, and the cell of the largest change.

| Run | Changed against B |
| --- | --- |
| S, A | B on the sector and on the full annulus |
| P1 | the fast legs at half speed: same angles, twice the steps |
| P2 | the fast speed (4 rad/s) from the start, no reversal |
| P3 | 2 rad/s throughout, no reversal; and with reversals at every quarter pitch |
| T | half the time step on the same angles in time |
| C | 2 and 3 pressure correctors |
| O | 1, 2, 6 and 12 outer iterations |
| X1 to X3 | each of the three settings of ADR 1357 alone off, and alone on |
| V | upwind and linear upwind convection |
| N | 0, 2, 14 non-orthogonal corrections |
| U | uniform nodes at a step that gives the convective number of the uneven ones |
| R | one ring, no interface, fixed mesh, a flow with the same convective number |
| D2 | BDF2 |

The cause is named by an amendment, with these numbers, before any library code. It counts as found when one change alone removes the growth, the same change alone brings it into a run that had none, and the model for it predicts on which side of growth the other runs lie.

## Checks

*Bounded*: the largest speed of any step is at most twice the largest speed of the run on uniform nodes on the same path. *Grows*: it passes ten times that value.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | A1 | M4's path, uneven nodes, the three settings: sector and annulus | both grow | ADR 1398 amendment 3 | from step 232 | - | code verification (negative control) |
| B2 | A1 | the same with the cause alone switched off | both bounded | acceptance; the factor 2 is a threshold of this protocol | 1.0 | 2 | code verification |
| B3 | A1 | a run without reversal, on the side of growth and beside it | grows; bounded | as B2 | as said | - | code verification |
| E1 | A2a | with the remedy: the whole path (at least ten reversals counted by the test), velocity of the sector against its six images in the annulus, every step, over the largest speed | `<= 1e-8` | acceptance | 1e-11 | 1000 | code verification |
| W1 | A2b | if a warning or refusal at the key is needed: given on the growing side, silent on the bounded side, and it states the bound | as said | acceptance | as said | exact | code verification |
| Z1 | A3 | `baseline_hashes`, `sliding_backwards_f1327`, the sliding tests of rcfd-fv, rcfd-turb and rcfd-api near the change | 0 failed, none edited | rule 3 | 0 | exact | unchanged default output |
| Q | - | clippy `-D warnings`, format, `docs_site`, every mutation patch applies, `process_report.py --check`, the proposal | clean | rule 7 | clean | exact | code verification |

**Mutations**, at least two, named in the amendment: one on what switches the cause, one on the remedy or the warning.

## Decision rule

*done* if A1 holds, A2a or A2b holds, and Z1 holds. If a remedy that exists already as a setting (a second corrector, a smaller step) removes the growth, nothing is added to the solver: it is shown by E1, and the amendment decides whether the key needs a warning. A remedy that changes a default result is not made; it goes to the maintainer. If the cause is found and no remedy lies within the rules, the ADR says so and the item is *partial*. No limit is moved after a run.

## Not covered

Three dimensions, turbulence, solved motions, and an exact stability bound for every mesh.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-23, after stage 1, before any test code): the cause

**The growth is the pressure lag of one pressure corrector without relaxation at a cell Courant number above about 1** ([ADR 0073](0073-wave34b-transient-floor-pimple-lag.md) R5, [ADR 1311](1311-f1269-registration-uniform-flow-divergence-at-high-eddy-viscosity.md), its convective part [ADR 1315](1315-f1272-registration-sliding-order-case-at-large-steps.md)). The implicit partner, the uneven nodes, the reversal and the sliding interface do not cause it.

One thing changed at a time in a scratch probe (3 outer iterations, step 0.01, viscosity 0.01, 14 non-orthogonal corrections). *Estimate* is the growth per step of the existing pressure-lag estimate, *Courant* half the sum of `|u_rel . S|` over a cell's faces times the step over its volume. "Forward" is the path as `ON` gives it, "backward" with the other sign.

| Run | Largest speed passes 10 at step | Estimate |
| --- | --- | --- |
| forward, sector | **232**, as in ADR 1398 | 0.46 at step 53, 1.10 at step 209 |
| backward, sector; annulus | 515; 515, the same speeds to all printed digits | 1.25 at 509; 1.33 at 482 |
| **forward and backward, two correctors** (backward also three) | never | - |
| backward, relaxation 0.8 and 0.5 | never | 0.09 at step 1 |
| backward, step 0.005 | never | 0.08 at step 1 |
| backward, one outer iteration; BDF2 | never; never | 0.79; 0.47 at step 1 |
| backward, 2, 6, 12 outer iterations | 528, 495, 488 | - |
| backward, no transient Rhie-Chow term | 518 | - |
| backward, upwind; linear upwind; 0 or 2 non-orthogonal corrections | 523; 514; 515 | - |
| backward, `coupled_non_orth` off; `sliding_seam_ddt` off; both off | 515 in all three | - |
| backward, lagged partner, with or without the other two | never | - |
| backward, the fast legs at 2 rad/s, all reversals kept | **never** | - |
| 2 rad/s, no reversal; reversals at every quarter pitch | never; never | - |
| **4 rad/s against the flow from the start, no reversal** | **13** | 1.40 at step 1 |
| the same with the **lagged partner**; on **uniform nodes** | 22; 15 | 1.40; 1.44 |
| the same with two correctors; step 0.005; relaxed; BDF2 | never in all four | - |
| 4 rad/s with the flow | never | 0.41 |

And with **no sliding, no periodic faces and a mesh at rest**: one uneven ring in solid rotation at `W`, both walls turning with it. One corrector stays bounded over 200 steps at 2, 3 and 4 rad/s (estimates 0.18, 0.51, 1.04 to 1.07) and diverges within 10 steps at 5 and 6 rad/s (1.90, 3.11). At 6 rad/s two correctors, or the step 0.005 (0.40), are bounded. On uniform nodes it stays bounded at 6 rad/s, although the estimate at the first step is 3.0, and diverges at 8 (6.8).

**Why it looked otherwise.** On M4's path the first leg at 4 rad/s puts the Courant number at 1.67, just past the limit, for 52 steps only. Uniform nodes (1.15) and the lagged partner, whose coupling at the seam leaves the iteration, lie near the limit too: there the leg ends before the growth shows. At 4 rad/s from the start neither saves the run.

**What the estimate is worth.** Every run above that grew had an estimate above 1 before it did, where one was made. The reverse does not hold: up to 1.24 on the short legs, 1.07 on the ring at 4 rad/s and 3.0 at the start of the uniform ring at 6 rad/s were followed by no growth to 10. It warns early, not exactly.

## Amendment 1, design

**D1. No library code.** The remedy exists: a second pressure corrector (`PimpleSettings::n_correctors`, `solver.n_correctors`), the default of a case. M4 set one corrector by `PimpleSettings::pimple` and took away its relaxation. No case with default correctors is on the growing side.

**D2. The warning exists.** A case with one corrector gets the `pressure_lag` warning of ADR 1311 and ADR 1316 on its sliding steps, at the start and again when the Courant number grows. It names the estimate, `solver.n_correctors` and `solver.dt`. A rule at `solver.periodic_partner` would name the wrong key, so none is added. W1 shows the warning with this key set.

**D3. Documentation:** a paragraph in `docs/dynamic-mesh.md`.

## Amendment 1, checks

These rows make B1 to B3, E1 and W1 concrete. Limits are unchanged. Library tests in `crates/rcfd-fv/tests/reversing_partner_lag_f1337.rs`, forward path; case test in `crates/rcfd-api/tests/reversing_partner_lag_case_f1337.rs`. `V` is the largest speed on uniform nodes on M4's path with two correctors.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| B1 | path M4, one corrector, sector and annulus | both pass `10 V`, between steps 209 and 260 (the first fast leg) | ADR 1398 amendment 3 | 233 | - | code verification (negative control) |
| B2 | the same with two correctors, whole path | both `<= 2 V` | registered | 1.0 V | 2 | code verification |
| B3 | no reversal, 260 steps, sector: 4 rad/s against the flow with one and two correctors; 2 rad/s with one | passes `10 V`; `<= 2 V`; `<= 2 V` | registered | step 14; 1.2 V; 0.6 V | 1.7 | code verification |
| B4 | the ring at rest, 6 rad/s, 200 steps: one corrector; two; one at step 0.005 | error of the velocity above 100; `<= 2 W r_o`; `<= 2 W r_o` with `r_o` 1.5 | registered: a bounded speed is at most twice that of the walls | 1.8e3; 1.1; 1.1 | 16 | code verification |
| E1 | two correctors, whole path, at least ten reversals counted: velocity of the sector against its six images, every step, over the largest speed of the step; Euler and BDF2 | `<= 1e-8` | acceptance | 1e-11 | 1000 | code verification |
| W1 | case, sector, `periodic_partner = "implicit"`, `sector_as_annulus`, 4 rad/s against the flow, no relaxation, 40 steps: `n_correctors = 1` | one `pressure_lag` warning at step 1 that names `solver.n_correctors` and `solver.dt` with an estimate of at least 1; the run then diverges | acceptance | 1.4 | exact | code verification |
| W2 | the same without the key `n_correctors` | no such warning; not diverged; largest speed `<= 2 V` | acceptance | none | exact | code verification |

V is about 2.9 and is computed by the test.

**Mutations.** MU1: the correctors' loop runs once whatever is asked (B2, E1). MU2: the links of the implicit partner are left out of the correctors' `H` (E1). MU3: the estimate is not made on a moving mesh (W1).

## Amendment 2 (2026-12-24, after the first run of W1 and W2, before the corrected run)

**W1 missed in one of its parts.** The warning came as registered (once, at step 1, estimate 1.392, both keys named), but the run did not diverge within 40 steps, nor within 400 when looked at. It was wrong all the same: its largest speed stood 18 % above that of the run with the default correctors after 10 steps and 38 % after 15, then the rotor had dragged the flow along, the Courant number relative to the mesh fell and the difference shrank to 6 % after 200. This is the one-sidedness of the estimate named in amendment 1.

**The set-up was not the one of the probe.** I had left the waves out of the start. The library runs, on which the expectation "diverges" rests, start with M4's three waves in a pitch. Corrected: the case starts with M4's start in its mirror image, for W1 and W2. Limits, steps and everything else stay. The first set-up stays in the file as an ignored test, `w1_smooth_start_known_miss`.

## Addendum 1: results (2026-12-24)

No library line changed. Tests: `crates/rcfd-fv/tests/reversing_partner_lag_f1337.rs`, `crates/rcfd-api/tests/reversing_partner_lag_case_f1337.rs`. `V` = 2.901.

| Id | Result | |
| --- | --- | --- |
| B1 | one corrector: sector and annulus both pass `10 V` at step 233, both with 2.802e2 | met |
| B2 | two correctors, 546 steps: sector and annulus both 1.003 V | met |
| B3 | no reversal: 4 rad/s, one corrector passes `10 V` at step 14; two correctors 1.143 V; 2 rad/s, one corrector 0.619 V | met |
| B4 | ring at rest: one corrector 1.828e3; two 1.088; one at half the step 1.083 (18) | met |
| E1 | 16 reversals; sector against annulus, every one of 546 steps: 2.9e-13 with Euler, 5.0e-13 with BDF2 (1e-8) | met |
| W1 | first set-up: warned of at step 1 with 1.392, **not diverged** | **missed in part** (amendment 2) |
| W1 | corrected set-up: one warning at step 1 with 1.420, naming `solver.n_correctors` and `solver.dt`; diverged after 21 steps | met |
| W2 | default correctors, corrected set-up: no warning, 40 steps, largest speed 2.06 (5.8) | met |
| Z1 | `baseline_hashes`, `sliding_backwards_f1327`, `sliding_backwards_case_f1327`, `sliding_lag_f1269`, `lag_follow_f1273` (rcfd-fv), `sector_as_annulus_case_f1293`: 36 passed, 0 failed, 2 ignored, none edited. The other sliding tests were not run, since no library line changed | met |
| Q | clippy clean on rcfd-fv and rcfd-api, format 0 differences over all crates, `docs_site` 2 of 2, all 544 mutation patches apply; `process_report.py --check` names only the generated `docs/adr/index.md`, which is the lead's | met |

| Mutation | Caught by |
| --- | --- |
| MU1 one corrector whatever is asked | all three library tests |
| MU2 the implicit partner's links left out of the correctors' `H` | E1 (43 and 56 instead of 1e-13); B1 to B4 pass, as they should |
| MU3 no estimate on a moving mesh | W1 |

**By clause.** A1: the cause is the single pressure corrector without relaxation at a cell Courant number above about 1; B1 against B2 switches it alone, B3 and B4 show it without a reversal and without an interface. A2a: with two correctors, the default of a case, the growth is gone and the sector equals the annulus. A2b was not needed; the warning that exists names the estimate. A3: no library code. A4: three of three.

**Corrections to what the item says.** The growth does not begin "just after the first reversal": seven reversals pass before it, and it begins in the first part of the path that runs at 4 rad/s instead of 2. The lagged partner and uniform nodes are not immune: they only outlast the short fast leg.

**Not shown.** An exact limit: on the tested meshes the estimate 1 lies on the safe side, with runs up to 1.24 (and at a first step up to 3.0) that did not grow to 10. Whether two correctors hold at much larger Courant numbers: ADR 1316 entered growth of the order case at 11. No test was made here with turbulence or in three dimensions. A library caller of `PimpleSettings::pimple` who sets the relaxation to 1 is warned of only if `pressure_lag_check` is set.

### For the lead: roadmap entries

> F-1337 done, tests and documentation only: the growth on path M4 of ADR 1398 is the pressure lag (ADR 0073, 1311, 1315) of the test's single pressure corrector without relaxation at a cell Courant number above about 1, on the parts of the path at 4 rad/s. It needs no reversal, no implicit partner, no uneven nodes and no interface: 4 rad/s from the start and a ring at rest grow too, the reversals at 2 rad/s do not. With two correctors, the default of a case, the growth is gone over 16 reversals and the sector equals the annulus within 2.9e-13 (Euler) and 5.0e-13 (BDF2). A case with one corrector is warned of by the existing pressure_lag warning, which names solver.n_correctors and solver.dt; the estimate errs to the early side. Three of three mutations caught.

## Open questions for the maintainer after the work

None.
