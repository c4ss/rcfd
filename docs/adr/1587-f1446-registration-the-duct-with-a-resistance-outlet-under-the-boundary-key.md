# ADR 1587: F-1446 registration: why the duct with a resistance outlet blows up under simplec_boundary_compensation

Status: **REGISTERED 2026-12-26, written before any code of F-1446 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers `docs/adr/briefs/f1446-resistance-outlet.md` and follows `docs/process/agent-rules.md`, version 8.

Size (agent): partial; 1; 1; 1; 400000

"The key" is `solver.simplec_boundary_compensation = true`. "Z3" is the duct of `duct_diagnosis.rs`: 100 x 2 cells, 2 m, walls of symmetry, a fan inside, a fixed pressure at the inlet, a network outlet with `R = 1000 Q + 40000 Q^2`, both with `relax = 0.02`.

## What is known

[ADR 1572](1572-f1428-diagnosis-the-cells-beside-an-inlet-into-a-porous-zone.md), amendment 2: with the key Z3 ends with an error of 4e43 in the flow; without it, it settles. [ADR 0102](0102-wave41b-simplec-boundary-compensation-forward-vent.md), R2: with the key a forward vent with `K = 10` becomes non-finite at iteration 2767, `K = 2.5` settles; the rows of cells at the vent drift apart. So "blows up with the key on" has at least two known cases, and they need not have one cause.

## By hand

In a duct of uniform flow every iteration of `simplec` with the key moves the mean velocity by `rAtU` times the pressure that is left over, divided by the length: a time step of `9 h/u` at `alpha_u = 0.9`. The two lagged pressures then form a loop with the gain `g K r`, `K = d(p_out - p_fan)/du = 148 m/s`, `r = 0.02`, `g = 9 h/(u L) = 0.045 s/m`: 0.13. The map `[p += r(K u - p), u -= g p]` has the determinant `1 - r` and is stable up to a gain of about 4. **So the loop of the total flow should not blow up by this estimate**, and the resistance outlet is a suspect only. The others: the fan's jump inside (a change of its rise acts with `rAtU`), the duct without loss (any velocity profile is steady there), a mode across the rows, the inlet cell, whose inflow is lagged (ADR 0042) and which therefore has `rAtU = rAU`.

## Design

**Stage 1, observation, no limit.** Hosted, on a throwaway branch, with a probe that prints the flow, the pressures, the largest difference between the rows and between the columns over the iterations. Each case with and without the key.

- *Parts of Z3, one changed at a time*: the network outlet as a fixed pressure at the operating point; the fan as a fixed pressure at the inlet; both; the inlet as a fixed velocity; one row of cells; a porous jump added; `relax` 0.002 and 0.2; `alpha_u` 0.7; the key acting at the inlet alone and at the outlet alone (a switch in the throwaway branch).
- *Other outlets*, in a channel with walls at rest and a channel with symmetry walls, driven by a fixed velocity and by a total pressure: fixed pressure, vent with `K` 1, 2.5 and 10, opening, fan boundary, target mass flow; in a swirling ring: radial equilibrium at two swirl rates and in a rotating frame.

**Stage 2, the control.** The cause found is written down in an amendment, before its run, with the one change that removes only it.

**Stage 3, the list.** The solver's switch is turned on for every steady `simplec` case that does not write the key, by a switch in the throwaway branch. The six files that ran out of time and the 32 that were not run (list of F-1428) run with it off and on. Then every other test binary whose crate reaches the steady solver, with it on, and off where it fails. Shipped cases not run before: `cavity-re400`, `heated-cavity-ra1e3`, the two `-rotated` wing cases. What does not fit into the budget is named.

**A repair** is built only if it is small, acts only with the key on and moves no existing test. It gets an amendment, a test and a planted fault first. Otherwise it is proposed.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | Z3 with the key and only the named cause removed: flow against the operating point after 6000 iterations | `<= 5e-3` | the registered limit of Z3 (ADR 0012, `duct_diagnosis.rs`) | 1e-6 | 1000 | solution verification |
| Q2 | the same run: patch pressure against `R(Q)` | `<= 1e-4` | the same | 1e-6 | 100 | solution verification |
| Q3 | Z3 with the key, nothing removed: flow error at iteration 6000, or the run is not finite | `>= 1` | negative control of Q1; 4e43 measured | 1e43 | large | code verification (negative control) |
| Q4 | the named cause put into a duct that settles without it: it no longer settles (flow error, or change of the velocity over the last 300 of 6000 iterations, relative) | `>= 1e-2` | negative control: the cause is sufficient | 1 | 100 | code verification (negative control) |

## Decision rule

Cause named: Q1 to Q4 met, on Linux and Windows. Done: that, and the list complete, each file run or named with its reason. Partial: the cause named and the list with gaps, or the reverse. If no single change meets Q1, the record says so.

**Planned mutation**, only with a repair: the repair taken out behind the key; caught by its Q1 test.

## Not covered

`piso`, `pimple` and `coupled` do not take the key. No default changes. The open room of ADR 1570 and the porous inlet of F-1444 belong to other work.

## Open questions for the maintainer

None at registration.
