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
