# ADR 1834: F-1778 registration: two settled answers of one step in time

- Status: registered 2027-01-01, before any measurement of F-1778
- Item: F-1778
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Brief: `docs/adr/briefs/f1778-two-answers.md` ([the brief](briefs/f1778-two-answers.md))
- Branch `f1778-two-answers`, on top of the pull request of F-1503

Size (agent): small; a diagnosis, no code that ships

## What was seen

ADR 1646, amendment 14: a closed box, 32 by 32 cells, first cell centre 6e-3 m, compressible, 50 steps in time with a tolerance of 1e-11. `fluid.convective_diagonal = "kept"` and `"net"` both settle in every step with `barth_jespersen`, and the friction of a wall face differs by 10.6 percent of the largest, the heat by 3.5 percent. In `low_mach` it is 8.6e-4. The key only moves `div(m) u` from the diagonal to the right-hand side.

## What the code says (read, not measured)

Once the passes stand still the momentum equation of a cell is the same in both forms. The **flux through a face** is not. It is made from the cells' `H/A` and the pressure:

    u_f = mean(u) + mean(V/A grad p) - mean(V/A) (p_N - p_P)/d

The last two terms damp a pressure that jumps from cell to cell. They are small where the pressure is smooth, and they carry the diagonal `A`. `kept` makes `A` larger by `div(m)` in every cell that loses gas. In time `div(m) = -V d(rho)/dt`, so the change of `A` is about the relative change of the density in one step. Here sound crosses five cells in a step, and the start of the gas against a wall at 20 m/s changes the density by up to 20/347, 6 percent. ADR 1704 saw the same term make about 1 percent in a steady case.

**Prediction, before the run.** The two forms are two different discrete equations, each solved. They part in the first step, in the mass flux. A solution that a tiny change of the start splits is not expected: ADR 1646, amendment 12, has 3.1e-12 for a start disturbed by 1e-13 in this very box, without `kept`. It is not clear to me that 6 percent in a damping term can make 10 percent in the friction; row D5 decides that.

It fits that T1 of ADR 1774 (on its own branch) gives the same heat to seven digits both ways: there the mesh moves with the gas, and little goes through its faces.

## Measurements

Boxes as above: `barth_jespersen` and upwind, compressible; `low_mach` for D2 and D5. Diagnosis on a run-only branch, nothing in the shipped code.

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| D1 | At the end of steps 1, 10 and 50, for both forms: what is left in the equations of momentum, energy, k, omega and mass in each cell, with every coefficient built anew from that state outside the solver, over the largest single term | solved if at most 1e-8 | tolerance 1e-11, a factor of 1000 for the step from a change to a residual | 1e-10 | 100 | code verification |
| D2 | The first step, and the first pass of it, in which the two runs differ by more than 1e-9 in each of mass flux, pressure, speed, temperature, k, omega and eddy viscosity | reported | | step 1, mass flux | - | code verification |
| D3 | One step from the same start, and the step in which they part most, tolerance 1e-8, 1e-11 and 1e-13: the distance of the two forms | they meet if it falls with the tolerance; they do not if it changes by less than 1 percent | the meaning of the question | does not change | - | code verification |
| D4 | 50 steps, start disturbed by 1e-13 and by 1e-9, each form against itself | no split if at most 1e4 times the disturbance | growth of a smooth flow over half a passage | 1e2 | 100 | code verification |
| D5 | `kept` in the equations of momentum and energy, but the face flux made with the `H` and `A` of `net` | the two answers meet at 1e-6 | tol. same problem by two routes, widened for 50 steps | 1e-9 | 1000 | code verification |
| D6 | The distance of the two forms at the same time with 16, 32, 64 and 128 cells on a side and the step in time halved with the cells | reported, with its order | | falls, order unknown | - | solution verification |

## What each outcome means

- **D1 above 1e-8 in either form:** "settled" does not mean solved. Then the test that ends the passes is at fault, in every run in time of this solver. That is the worst outcome and comes first.
- **D1 holds and D3 meets:** the tolerance of 1e-11 is not tight enough here. A lesser fault of the same test.
- **D1 and D3 hold apart, D4 splits:** the flow is sensitive. Then neither form is wrong, and no face value of such a run means anything on its own.
- **D5 meets:** the cause is the damping term of the face flux, and nothing else. The forms are two discretisations. D6 then says what it means: if the distance falls with the mesh, it is an error of the mesh, which `net` has as well, and the 10 percent are a measure of how coarse the box is. If it does not fall, it is a fault of the face flux in time, and needs its own item.
- **D5 does not meet and D1 holds:** there is another difference. Then the parts that take a value of the pass before (limiter, density at the faces, old flux, bound on omega) are frozen one at a time, by amendment first.

**Decision rule.** F-1778 is done when one of these outcomes is shown with its rows. A repair is not part of it.

**Not claimed:** which of the two answers is nearer to the truth, unless D6 shows both going to one value.

## Amendment 1 (2027-01-01, before any result): two questions to answer if D5 confirms the prediction

Asked by the lead while the run of D1 to D6 was queued. No row or limit changes.

1. **Which form is the better one in principle?** The flux through a face should not depend on how a diagonal is written.
2. **Does `net` have the same weakness against the time step?** Its damping term also carries the diagonal, and that holds `1/dt`. The solver adds the part of the old face flux that the old cell speeds do not give (`defect` in `iterate`), which is meant to take care of this. It also under-relaxes the momentum inside a step (`alpha_u`, 0.9 with SIMPLEC), and that divides the diagonal too. So a settled step may depend on `alpha_u`, which it should not.

D1 to D6 do not answer the second question: D6 changes the mesh and the step together. If D5 holds, rows for it (the same mesh with smaller steps, and another `alpha_u`) are registered by amendment before they run.
