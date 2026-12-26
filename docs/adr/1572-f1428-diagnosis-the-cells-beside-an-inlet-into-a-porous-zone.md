# ADR 1572: F-1428 diagnosis: the cells beside an inlet into a porous zone

Status: **REGISTERED 2026-12-26, written before any run of its checks.** No solver code is changed by this record. Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1428-porous-inlet.md`. Rules: `docs/process/agent-rules.md`, version 8. Found in [ADR 1565](1565-f1428-registration-a-residual-norm-that-knows-what-rounding-can-resolve.md), amendment 2: in the converged packed bed the cells beside the inlet have 0.086 m/s instead of 0.15 m/s.

Size (agent): done; 1; 0; 1; 111000

## By hand

The bed lies between symmetry planes, fills the whole channel, and the inlet velocity is uniform. Continuity gives `u = U` everywhere. With a resistance `K` (1/s) the momentum equation gives `dp/dx = -K U` everywhere, **up to the inlet face**. There is no wall layer, no entry length and nothing for the mesh to resolve. So 0.086 m/s cannot be right for any mesh.

What the solver does, read in `simple.rs` and `pressure.rs`: where the velocity is prescribed, `pressure_bc` sets the pressure gradient at the face to **zero**; only a body force changes that, and a porous zone is not one, it is an implicit sink. The first cell takes its gradient from its two faces. The inner one has the right slope, the outer one says "flat", so the cell sees half of `K U`:

`U (u_1 - U) / h + K u_1 = K U / 2`, hence **`1 - u_1/U = (P/2) / (1 + P)` with `P = K h / U`** (upwind; inner slope taken as exact).

- Strong resistance, `P >> 1`: the first cell has **half** the velocity.
- It vanishes only for `P << 1`. In the packed bed `K` is about 1000 1/s, so `h` would have to be far below 0.15 mm in a bed of 1 m.
- The packed bed has `h = 0.025`, `P` about 150: the formula gives 0.5; measured 0.43. The resistance there grows with the cell's own velocity, which the formula leaves out.
- The fluxes through the faces keep `U`: mass is conserved. Wrong are the cell velocity, a resistance that depends on it, and the pressure: the inlet face has the pressure of the first cell centre, so `K U h / 2` is missing from the pressure drop, `1/(2 n)` of it with `n` cells.

It is the same gap that ADR 1539 closed for body forces, left open for a sink.

## Checks

Channel 1 m long, one zone, `darcy_forchheimer` without inertia (`K = nu / permeability`), `U = 1`, 40 cells long, 4 across, symmetry planes, `simplec`, upwind, targets 1e-10.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | control: `K = 0`: largest error of a cell velocity over `U` | `<= 1e-6` | tolerances.md, closed form exact for the discrete problem | 1e-12 | 1e6 | code verification |
| P2 | the fault: `K = 1000`, `P = 25`: error of the first cell | `>= 0.1` | a negative control of P1's row | 0.48 | 4.8 | code verification |
| P3 | the formula: `P` = 25, 2.5, 0.25, 0.025: measured over predicted error | `0.8 to 1.25` | design: the slope of the inner face is taken as exact | 1 | 1.25 | code verification |
| P4 | the control that removes only the cause: on the runner, the pressure gradient at faces of prescribed velocity becomes `-K u_n`, with the flux through them held; `K = 1000`: largest error of a cell velocity | `<= 1e-6` | as P1 | 1e-10 | 1e4 | code verification |
| P5 | the packed bed with P4's change: largest error against 0.15 m/s, and the pressure drop against Ergun over the 1 m | `<= 1e-6` each | as P1 | 1e-8 | 100 | code verification |

Information without limits: the same with `simple`, with `piso`, at a porous zone that begins inside the channel, and the pressure drop with and without the change.

Runs: hosted only, one job at a time, at most 2 job hours. The change of P4 is an environment variable on a gate branch and never on this one.

## Decision rule

**A fault** if P1 and P2 are met; its cause is the pressure condition if P4 is met too. Otherwise the cause is open. A repair is proposed, not made.

## Amendment 1, 2026-12-26, after run 51877442569 and before the next

P4 is missed as registered: with `simplec` the cells beside the **inlet** are exact, and what is left, 1.5e-2, sits in the last cells before the **outlet**. With `simple` the whole channel is exact to 2.4e-12. So the rest is not from the pressure condition at the inlet. Presumed cause: the known gap of SIMPLEC at a fixed-pressure face (ADR 0102), which an existing key closes. The limits stay; one check is added.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P6 | as P4, and as P5 for the packed bed, with `simplec_boundary_compensation = true` too: largest error of a cell velocity | `<= 1e-6` | as P1 | 1e-9 | 1e3 | code verification |
