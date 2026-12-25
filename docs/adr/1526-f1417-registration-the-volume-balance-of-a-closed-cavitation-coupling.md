# ADR 1526: F-1417 registration: the volume balance of a closed cavitation coupling

Status: **REGISTERED 2026-12-24, written before any code of F-1417 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1417-volume-balance.md) (`docs/adr/briefs/f1417-volume-balance.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1417-volume-balance` from baede2eba (f1416-cavity-at-the-outlet, its registration only), called the base. All runs are hosted, one job at a time.

Size (agent): done; 0; 0; 1; 85612

## Acceptance (written by the agent, as the lead asked)

"On the venturi of ADR 0056 the three steps of ADR 1498's runs whose global volume balance is 8.9e-4 to 1.5e-3 of the inflow while the coupling differs by less than 1e-18 are explained: the part of the flux that causes the balance is computed cell by cell and equals it, and one thing changed in that step alone closes it; with the repair, an opt-in whose default keeps its bits, check N5 of ADR 0056 is run again at half its time step and its worst balance is at or below its limit of 1e-6, or the reason why it is not is shown; every limit not stated here is registered in the ADR before the run."

## The guess

The pressure solve uses the source as a straight line in the pressure, `S_lin(p) = S_0 + K (p - p_a)`, without its bounds. The flux therefore satisfies `div phi = S_lin(p)`. After the solve the loop delivers `clamp(S_lin(p))`, and the test for its end compares **this clipped value** with the exact source.

When a collapsing cell lands beyond the pressure where its lower bound begins, the exact source is the bound, and the clipped line is the bound as well. The difference is then zero, or rounding, and the loop ends. But the flux carries the unclipped line, a larger sink. The vapour does not deliver it, and the balance is off by `sum (S_lin - clamp(S_lin))`. That fits a difference of 3e-19, which is rounding of equal numbers and not a converged iteration.

Another solve would settle it: at the new pressure the cell is at its bound, its line is flat, and the flux gets the bound.

## Diagnosis

| Case | Chord | Band law | `dt`, s | Inlet speed | Step | Balance there (ADR 1498) |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | yes | yes | 2.5e-5 | as registered | 3604 | 8.907e-4 |
| P2 | yes | yes | 5e-5 | +1e-7 | 1693 | 9.240e-4 |
| P3 | no | yes | 5e-5 | +1e-5 | 1934 | 1.530e-3 |

Each is run unchanged to the step before; then that one step is taken with one thing changed.

| Arm | Changed in that step |
| --- | --- |
| B0 | nothing; the unclipped excess `sum (S_lin - clamp(S_lin))` of the last corrector is recorded |
| B1 | the pressure solver's relative tolerance 1e-14 in place of 1e-12 |
| B2 | the test for the end compares the unclipped line |

## Repair

**D1, `VofSettings::cavitation_flux_law`, `false` by default**, is B2: the loop ends when the line that the flux has used agrees with the source it is compared with. The delivered source stays clipped. With the other two switches a cell beyond its bound costs one more solve. If the table refutes the guess, D1 is not built, and another cause is registered.

## Checks

New test file `crates/rcfd-fv/tests/cavitation_balance_f1417.rs`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| E1 | explained | B0 of P1 to P3: the balance of the step repeats ADR 1498's three digits; the balance from the excess, `abs(sum (S_lin - clamp)) / inflow`, against the measured one, relative | `<= 1e-3` | derivation; the balance rests on 1e-12 solves, `1e-10 / 9e-4` | 1e-7 | 1e4 | code verification |
| E2 | one thing | B1 and B2 of P1 to P3 | B1 leaves the balance within 1 %; B2 `<= 1e-6` | the guess; N5's limit | 1e-9 for B2 | 1000 | code verification |
| K1 | N5 | ADR 0056's venturi at `dt` 2.5e-5 s to 0.30 s, the three switches on: worst global balance after step 10 | `<= 1e-6` | N5 of ADR 0056 | 1e-7; steps at the cap may add | 10 | code verification |
| K2 | defaults | digests of the wedge venturi of ADR 1493 (two steps, with and without AMG) and of 200 steps of ADR 0056's venturi, base against tip | equal | tolerance table, bit-identity | equal | exact | unchanged default output |
| K3 | a small case | a committed test of the normal suite: a case whose cell lands beyond its bound in a few steps; the worst balance of a step without and with the switch | `> 1e-5`; `<= 1e-6` | N5's limit | | 10 | code verification |
| R1 | unchanged | unedited: `baseline_hashes`; `--lib` of rcfd-fv; `cavitation`, `cavitating_venturi`, `cavitation_stall_f1387`, `cavitation_collapse_f1392`, `mixture_cavitation_tree` | 0 failed | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean | rules 7, 9 | clean | exact | code verification |

**Recorded, not judged:** K1's steps above 1e-9 and its re-linearisations, against ADR 1498's 5 and 222 300; the same run with the band law and the new switch without the chord; N4'. K3's case is not known yet; an amendment names it before its run.

### Mutations

MA the switch compares the clipped line again: K3. MB the unclipped line is delivered as well as compared: K3 or the bounds of the vapour fraction in it. **MA is committed beside the test.**

## Decision rule

**done** when E1, E2, K1 to K3, R1 and Q are met and both mutations are caught. If K1 is missed, the worst step is explained as in E1: **done** if the acceptance's second half is met by that, **partial** otherwise. A differing bit in K2 stops the change.

## Not covered

N5 at its registered time step of 5e-5 s, whose runs can be lost (F-1416); N3 and N4 of F-127; the change of a default; the AMG.

## Addendum 1: the first checks (2026-12-24, hosted run 51644851198)

**E1 is met.** Balance of the step, and the same from the unclipped excess in the flux:

| Case | Balance, B0 | From the excess, relative difference | Coupling | B1, solver at 1e-14 | B2, unclipped line compared |
| --- | --- | --- | --- | --- | --- |
| P1 | 8.907e-4 | 1.8e-10 | 3.3e-19 | 8.907e-4 | 8.4e-14 |
| P2 | 9.240e-4 | 4.0e-10 | 2.7e-19 | 9.240e-4 | 1.5e-13 |
| P3 | 1.530e-3 | 2.2e-10 | 2.7e-19 | 1.530e-3 | 1.9e-13 |

**E2 is met.** The guess holds: the flux carries the unclipped line, and the loop compared the clipped one. B2 costs **one** more solve in each case. The tolerance of the solver has no part.

**K1 is met: the worst balance is 1.02e-11 against N5's limit of 1e-6.** 5 of 12000 steps are above 1e-9, no wrong signs, 222 313 re-linearisations; ADR 1498 had 8.907e-4, 5 and about 222 300.

Recorded: without the chord the worst balance is 3.95e-5, in a step whose loop ended at its cap (coupling 9.0e-5), with 490 steps above 1e-9 and 52 wrong signs. There the excess is again the whole balance, but the loop has not closed. **So N5 needs the chord as well as this switch.** In the runs with neither switch at 5e-5 s the balance of 4.888e-6 is of this second kind.

**K2 is met:** the eight digests are equal, base (27273005a) and tip.

## Amendment 1: the case of K3 (2026-12-24, before its code and its run)

A duct of 20 cells, 1 m by 0.05 m, slip walls, inlet 1 m/s, outlet at `p_sat + 1e4 Pa`; at the start 1 % vapour everywhere, 1 m/s and `p_sat`. Densities, nuclei and coefficients of ADR 0056's venturi. 40 steps of 1e-3 s, band law and chord on. The outlet pressure closes the cells one after another, and the one that closes should land beyond its bound: `dt^2 dp / (rho dx^2)` is 0.4 % a step. Without the switch: the worst balance among the steps whose coupling is at or below 1e-9, limit `> 1e-5`. With it: the worst of all steps, limit `<= 1e-6`. Not known before the run is whether a cell lands there; if none does, another case is registered.

MB is seen by the part without the switch: with the unclipped line delivered, its balance would close.

## Amendment 2: N5 at its own time step (2026-12-25, before its run)

The branch has merged `f1416-cavity-at-the-outlet` and with it origin/main at 34ac1badb. With `open_inflow_alpha` of ADR 1525 a run at N5's own time step of 5e-5 s is no longer lost, so N5 can be judged there. **K1b:** ADR 0056's venturi at 5e-5 s to 0.30 s, band law, chord, flux law and liquid at the outlet: worst global balance after step 10 `<= 1e-6` (estimate 1e-11, margin 1e5; code verification). K2 is run again on the merged state against origin/main.

## Addendum 2: the checks on the merged state (2026-12-25, hosted run 51707251035)

**K1b is met: worst balance 1.157e-11** at step 1564, 4 of 6000 steps above 1e-9, no wrong signs. **N5 of ADR 0056 so meets its limit of 1e-6 at its own time step.** K2 is met on the merged state: eight digests equal, tip and 34ac1badb. R1 is met: the library tests (123), the four named files, `mixture_cavitation_tree` and `baseline_hashes`, 0 failed.

**K3 is missed with the case of amendment 1:** without the switch 2.5e-10 against `> 1e-5`. No step ends beyond a bound. Both mutations fail in that test, but so does the unchanged code, so they prove nothing yet.

The reason is in the loop. A cell beyond its bound leaves an excess only if the loop ends in that same solve. With twenty cells closing at once another cell keeps it going, and the next solve gives the first one its bound. And the second and third corrector of a step start from the collapsed state, where the line is flat.

## Amendment 3: another case for K3 (2026-12-25, before its code and its run)

The duct of amendment 1, but one cavity cell and one corrector a step: 1 % vapour is replaced by 0.1 % in the 19th cell alone, which starts at `p_sat - 100 Pa`; the other cells are liquid at `p_sat + 1e4 Pa`; outlet at `p_sat + 2e4 Pa`; 5 steps of 1e-3 s. The flow towards the cavity can fill 0.5 % of the cell in the first step, five times its vapour. The first line runs from the evaporating state through saturation, so its solve lands beyond the bound, and nothing else keeps the loop going. Limits as registered: without the switch `> 1e-5` among the steps with a coupling at or below 1e-9, with it `<= 1e-6` in all steps. Estimate 0.2 and 1e-10. The mutations are run again on it.

## Addendum 3: K3 (2026-12-25, hosted run 51710857725)

**K3 is met.** Without the switch the balance of the first two steps is 1.388e-1 and 1.735e-1 of the inflow with a coupling of 5.4e-20, and it equals the excess in the flux; with the switch the worst of the five steps is 5.2e-16. The first step took five solves in place of three.

**Both mutations are caught by K3.** MA: with the switch 1.735e-1. MB: without the switch 7.9e-12, so the part without the switch fails.

**All rows are met; status proposed: done.** N5 of ADR 0056 meets its limit at half its time step (1.02e-11) and, with the liquid at the outlet of ADR 1525, at its own (1.16e-11). It needs the chord, the band law and this switch together. The defaults still miss it: 4.888e-6, in a step whose loop ends at its cap.

Not proven: other cavitation numbers and meshes, 3-D cases; the switch without the chord does not meet N5 (3.95e-5). N3 and N4 of F-127 were not looked at.
