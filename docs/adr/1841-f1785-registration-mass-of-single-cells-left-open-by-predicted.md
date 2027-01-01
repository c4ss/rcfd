# ADR 1841: F-1785 registration: mass of single cells left open by `pressure_upwind = "predicted"`

- Status: registered 2027-01-01, before any measurement of F-1785
- Item: F-1785
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Brief: `docs/adr/briefs/f1785-mass-of-single-cells.md` ([the brief](briefs/f1785-mass-of-single-cells.md))
- Branch `f1778-two-answers`, with F-1778

Size (agent): small; measurements, no code that ships

## What is known

In compressible mode the default `predicted` lets a run settle with mass open between two neighbouring cells; the total balances ([ADR 1705](1705-f1624-registration-the-old-upwind-pressure-of-the-variable-density-solver.md)). Since then, from [ADR 1834](1834-f1778-registration-two-settled-answers-of-one-step.md), so **not blind**:

| Case | `predicted` | `flux` | Effect on the result |
|---|---|---|---|
| closed box in time, turbulent: open mass of the worst cell over the largest face flux | 2.6e-4 | 4.1e-11 | friction 6.9e-4, heat 2.1e-4; with upwind 2.7e-3 and 4.0e-4 |
| widening, steady, laminar, 100 by 20: open mass over the flow | 1.9e-5 | 3.7e-14 | loss of total pressure 6.2e-6, heat 5.0e-6 |

The passes of a step and the iterations of the steady run were about the same. Nothing was measured above a Mach number of about 0.15 at the inlet.

## Can `predicted` be made to close?

Read in the code: only by turning it into `flux`. The pressure equation has the term `phi_d (p_up - p_up_old)`. The mass closes if both pressures are of the same cell. The matrix takes its cell by the sign of `phi_d`, which is what `flux` does for the old pressure too. The other way is to let the matrix take the cell by the predicted flux. Where the signs differ, that is a downwind cell, its coefficient gets the wrong sign, and the matrix loses what keeps its solution bounded. So there is no third value to build. The question for the maintainer is the default alone.

## Measurements

A run-only branch; nothing that ships. Boxes only. Every row with `predicted` and `flux`.

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| M1 | Laminar channel, 60 by 20 cells, 0.3 by 0.1 m, viscosity 0.02 Pa s, steady, inlet at Mach 0.1, 0.5 and 0.8 with fixed outlet pressure, and at 1.5 and 2.5 with everything fixed at the inlet and nothing at the outlet: open mass of the worst cell over the largest face flux, with `flux`, in runs that converged | 1e-8 | D1 of ADR 1834 | 1e-11 | 1000 | code verification |
| M2 | Shock tube, 200 cells, pressure 10 to 1 and density 8 to 1, 100 steps at a flow Courant number of at most 0.5, inner tolerance 1e-11: the same in steps that settled | 1e-8 | D1 of ADR 1834 | 1e-10 | 100 | code verification |
| M3 | Runs of M1 and steps of M2 that settle with `predicted` and not with `flux` | none | a default must not lose a run | none | exact | code verification |
| M4 | Iterations of M1 and passes of M2: `flux` over `predicted` | at most 1.2 | this record: a fifth more time is the most I would propose as a default | 1.0 | 1.2 | code verification |
| M5 | M1 and M2: how far pressure, speed and temperature move, over the largest; in M1 also pressure loss and wall heat | reported | | 1e-5 to 1e-3, most where the flow turns round | - | solution verification |
| M6 | The widening of row D10 of ADR 1834 again, laminar and with the model, 100 by 20 and 200 by 40 cells: loss of total pressure, wall heat, gas that flows back | reported | | below 1e-4 | - | solution verification |
| M7 | The committed tests of the variable-density solver, with the default turned to `flux` on the run-only branch: every test that fails, with its numbers | reported | | only tests of bits and of the defaults | - | code verification |

M6 differs from D10, where four of eight runs diverged: `convective_diagonal = "kept"`, which ADR 1704 made for this kind of flow, and a start at 25 m/s in the whole duct instead of gas at rest. If it still diverges, the row has no second mesh and says so.

A run of M1 and M6 counts as converged when no cell's speed changes by more than 1e-9 m/s in an iteration, at most 6000 iterations.

## What each outcome means

M1 to M4 hold: `flux` costs nothing that was measured, and the maintainer is asked whether it becomes the default, with M5 to M7 as the price. M3 or M4 misses: the default stays, and the docs say where `flux` is to be used. M1 or M2 misses: a second leak, which comes first.

No default changes in this item.

## Amendment 1 (2027-01-01, before the hosted run): set-ups that run

Each set-up was tried small with the program on this machine. Two did not run, with either value, and are changed. What was seen on the way is given, since these rows are **no longer blind**.

- **M1.** Run to a steady state, at Mach 0.5 and above 35 of 36 tries of the channel diverged or did not settle, with SIMPLE and SIMPLEC, `net` and `kept`. The one that settled was at Mach 0.5 with SIMPLEC, `kept`, boundary compensation and `flux`; the same with `predicted` did not. So M1 runs **in time** now: 200 steps from the uniform stream, `alpha_u = 1`, steps of 4e-5, 2e-5, 1.5e-5, 8e-6 and 5e-6 s for Mach 0.1, 0.5, 0.8, 1.5 and 2.5, tolerance 1e-10, at most 400 passes. M3 counts steps, M4 passes. In tries of 40 steps both values took the same passes, and the worst cell was open by 3e-5, 1.4e-4, 0.02 and 0.1 m/s with `predicted` at Mach 0.5, 0.8, 1.5 and 2.5, and by at most 3e-8 m/s with `flux`. Pressure loss and heat are taken at the end.
- **M2.** Runs as registered, with steps of 8e-6 s. Both values give almost the same there.
- **M6.** With `kept` and SIMPLE the finer mesh still diverged. It converges with SIMPLEC, `alpha_u = 0.8`, `kept` and `solver.simplec_boundary_compensation = true`, laminar on the finer mesh and with the model on the coarser one; with the model on the finer mesh it was still settling after 2000 iterations. So M6 uses that, with at most 12000 iterations.
- **Steady runs near and above the speed of sound stay open.** That this solver does not reach them in so plain a channel is a finding of its own, with either value. It is not looked into here.
