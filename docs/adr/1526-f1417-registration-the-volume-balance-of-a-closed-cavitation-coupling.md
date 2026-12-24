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
