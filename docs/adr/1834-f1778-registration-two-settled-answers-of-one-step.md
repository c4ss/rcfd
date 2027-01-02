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

## Amendment 2 (2027-01-01): results of D1 to D6

Hosted run 53110019486, trial file and one switch on a run-only branch. An earlier run (53103908121) did not compile and measured nothing.

| Row | Result | Limit | |
|---|---|---|---|
| D1 `compressible` | mass open by 2.6e-4 of the largest face flux in step 10 and 1.3e-5 in step 50, energy the same, momentum up to 1.7e-5, k and omega up to 7.1e-5; **`net` and `kept` alike** | 1e-8 | **missed** |
| D1 `low_mach` | steps that settled: at most 2.9e-9 | 1e-8 | met |
| D2 | they part in step 1, in the first pass, in flux, pressure and speed | reported | |
| D3 | one step from one start, tolerance 1e-8, 1e-11, 1e-13: the distance is the same in the two digits printed | meet, or change below 1 % | **they do not meet** |
| D4 | friction and heat at most 7300 times the disturbance of 1e-13 and 50 times that of 1e-9. The pressure passes the limit for 1e-13 (14,000 to 650,000 times, over what it varies by), and not for 1e-9 (49 at most) | 1e4 | no split in friction and heat; **missed** in the pressure at 1e-13, where the passes leave as much over |
| D5 | `kept` with the face flux of `net`, against `net`: friction 7.2e-12 (limited), 2.8e-8 (upwind), 5.1e-10 (`low_mach`), heat less | 1e-6 | **met** |
| D6 | below | reported | |

Distance of `net` and `kept` at one and the same time, over the largest value of a wall face:

| Cells on a side | limited: friction, heat | upwind: friction, heat | `low_mach`: friction, heat |
|---|---|---|---|
| 16 | 0.136, 0.055 | 0.205, 0.091 | 2.5e-4, 1.1e-4 |
| 32 | 0.044, 0.011 | 0.197, 0.048 | 1.0e-4, 1.8e-5 |
| 64 | 0.034, 7.4e-4 | 0.173, 3.9e-3 | 2.0e-4, 1.0e-5 |
| 128 | 2.6e-3, 3.4e-4 | 5.4e-3, 7.7e-4 | 1.6e-3, 2.7e-5 |

### What it means

**Two answers, one cause.** The cause is the pressure-damping term of the face flux, which carries the diagonal. With that one term made as in `net`, `kept` gives the answer of `net`. The two forms are two discretisations; neither is a matter of tolerance, and the flow does not split.

**The distance falls with the mesh in `compressible`,** by no clear order. In `low_mach` it is small and does not fall: the friction rises to 1.6e-3 with 128 cells. I have no explanation for that. The total heat of this box doubles with every halving of the cells (231, 395, 767, 1578 in `limited`), so nothing in it is converged, and which form is nearer to the truth stays unknown.

**The percentages are of a small friction.** In a closed box nothing drives the gas. The largest y+ of the same box in run 53092637806, 22.6, means a friction velocity of 0.06 m/s, so the gas runs along the walls at about 1 m/s, where it started at 20.

**With upwind a switch makes it larger.** From step 3 on omega of a wall cell differs by 0.98 of the largest. That fits a cell beside y+ 5 whose omega one form holds and the other does not; it was not looked at in the cell.

**10.6 percent there, 4.4 here.** ADR 1646, amendment 14, had another number for the same box. That trial took the first of two equally near walls and this one the faster. It is the only difference I know of; not shown.

### The miss of D1

By the meaning registered above, D1 over its limit says that "settled" does not mean solved, and that holds in `compressible`. It is not the cause of the two answers, since both forms have it alike and D5 meets. Nor is it the test that ends the passes: that was the suspicion registered, but a tolerance a hundred times tighter changes nothing in D3.

The likely cause is known. `fluid.pressure_upwind` is `predicted` by default, and ADR 1705 found that a run then converges with a mass error between two neighbouring cells, while the total balances. `low_mach` has no such term, and there D1 holds. Row D7 tests it.

### Which form is the better one

`net`, in principle. `kept` adds the mass equation times the speed to both sides of the momentum equation. That adds nothing to what is solved, and the flux through a face should not notice it. With `net` it cannot; with `kept` it does.

In time the repair of `kept` is the switch of D5: the flux from the diagonal of `net`. ADR 1704 tried the same in steady runs and it diverged, because there that diagonal can go to zero. In time it holds `rho V/dt` and cannot. It ran all cases here. With upwind, step 19 then failed to settle again, exactly as with `net`. So what `kept` does for the settling comes from the changed flux, not from the matrix.

## Amendment 3 (2027-01-01, before any run of its rows): is `net` free of it?

`net` has a diagonal in the same term, with `1/dt` in it, divided by `alpha_u` (0.9 with SIMPLEC). The solver keeps this factor inside a step in time. It changes the diagonal by 11 percent, more than `kept` does here. **Prediction: a settled step depends on `alpha_u`, by about as much as on `kept` or more.** That would concern every run in time of this solver, not only turbulent ones.

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| D7 | D1 in `compressible` with `fluid.pressure_upwind = "flux"`: mass, in steps that settled | 1e-8 | that of D1 | 1e-10 | 100 | code verification |
| D7b | The distance of `net` and `kept`, and of `predicted` and `flux`, 50 steps | reported | | first as before; second about 1e-4 | - | code verification |
| D8 | `net`, 32 cells, 50 steps, `alpha_u` 0.7 and 0.9 against 1.0, with the model and laminar | 1e-6 if the answer is free of it | the answer of a settled step has no place for `alpha_u` | **misses**, by 1e-2 or more | - | code verification |
| D9 | D8 with the step in time 2, 4 and 8 times shorter, to the same end time; and the answers of one `alpha_u` against each other | reported | | the distance of D8 falls with the step or stays; rising would mean that the term does not fade | - | solution verification |

**What each outcome means.** D7 meets: the miss of D1 is the fault of ADR 1705, and `flux` is to be advised for runs in time where each cell counts. D7 misses: another one, which comes first. D8 misses: the face flux of a step in time has to be made without `alpha_u`, as its own item for both turbulent and laminar runs, off by default or not by decision of the lead. D8 meets: the prediction is wrong, and `net` needs nothing.

## Amendment 4 (2027-01-01, before any run of D7 to D10): numbers a user knows, and more meshes for D8

Asked by the lead, in the same run.

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| D8b | D8 with 0.9 against 1.0 at 16, 64 and 128 cells, step in time halved with the cells, with the model and laminar | reported | | falls with the mesh, as D6 | - | solution verification |
| D10 | A sudden widening, steady, `compressible`, SIMPLE: duct 1 m long and 0.1 m high, gas at 300 K enters through the lower half of one end at 50 m/s, walls at 360 K, 0 Pa over 1e5 at the outlet. 100 by 20 and 200 by 40 cells; laminar with a viscosity of 0.02 Pa s, and with the model at that of air. `predicted` against `flux`: loss of total pressure, wall heat, gas that flows back in the middle of the widening, worst open mass of a cell over the flow, number of iterations | reported | | loss and heat apart by less than 1e-3 | - | solution verification |

The flow through D10 is given by its inlet, so it is no result. At a given pressure loss a difference in the loss means about half as much in the flow.

A run of D10 counts as settled when no cell's speed changes by more than 1e-9 m/s in an iteration, at most 6000 iterations; one that does not is reported with what it reached.

## Amendment 5 (2027-01-01): results of D7 to D10

Hosted run 53123591866. Status of the item: **partial**. D1 and D8 missed their limits, and both stay missed.

| Row | Result | Limit | |
|---|---|---|---|
| D7 | mass at most 4.1e-11; energy, momentum, k and omega at most 9.6e-11; `net` and `kept`, `barth_jespersen` and upwind | 1e-8 | met |
| D7b | `net` against `kept`, both with `flux`: as in D6, friction 0.044 and 0.197. `flux` against `predicted`: friction 6.9e-4, heat 2.1e-4 (limited); 2.7e-3, 4.0e-4 (upwind) | reported | |
| D8 | table below | 1e-6 | **missed** |
| D9 | the distance does not fade with a shorter step | reported | |
| D10 | 100 by 20 laminar: loss of total pressure 1143.039 and 1143.032 Pa, 6.2e-6 apart; heat 5.0e-6 apart; 404 iterations both. The other three: below | reported | part |

D8 and D8b, `alpha_u` 0.9 against 1.0, friction and heat over the largest value of a wall face:

| Cells on a side | 16 | 32 (D8) | 64 | 128 |
|---|---|---|---|---|
| model, limited | 0.74, 0.42 | 0.87, 0.49 | 0.92, 0.33 | 0.47, 0.10 |
| model, upwind | 0.71, 0.41 | 0.86, 0.46 | 0.84, 0.21 | 0.62, 0.15 |
| model, `low_mach` | 0.87, 0.55 | 0.94, 0.59 | 0.89, 0.35 | 0.98, 0.15 |
| laminar, limited | 0.40, 5.9e-4 | 0.57, 5.8e-4 | 0.73, 1.6e-3 | 0.88, 0.034 |
| laminar, upwind | 0.41, 5.8e-4 | 0.57, 5.7e-4 | 0.74, 6.4e-3 | 0.87, 0.033 |
| laminar, `low_mach` | 0.39, 5.7e-8 | 0.54, 9.9e-6 | 0.67, 4.9e-3 | 0.79, 0.083 |

With 0.7 the friction is further off, up to 0.97. Steps that did not settle do not explain it: all laminar runs of D8 settled in every step, and the worst change left in `low_mach` with the model at 32 cells is 1.6e-9. Some runs with the model at 16 cells, and upwind at 32, 64 and 128, have single steps that did not settle.

### D7: the miss of D1 is the fault of ADR 1705

`flux` closes the mass of every cell, in about as many passes (16 to 24). That goes on as F-1785, ADR 1841.

### D8 and D9: the answer of a step in time depends on `alpha_u`

Shown: in this box it does, with and without the model, in both modes, and not less on finer meshes. I expected it to fall with the mesh; that was wrong. `low_mach`, laminar, friction:

| Step | `alpha_u` 1.0 against itself with the step twice as long | 0.9 | 0.7 | 0.9 against 1.0 |
|---|---|---|---|---|
| 1/2 | 2.7e-4 | 0.38 | 0.41 | 0.67 |
| 1/4 | 1.0e-4 | 0.40 | 0.41 | 0.76 |
| 1/8 | 1.3e-5 | 0.41 | 0.42 | 0.83 |

With 1.0 the answer settles as the step gets shorter; below 1 it does not. The compressible runs show no such order for any `alpha_u`.

Read in the code, not measured: the flux through a face keeps its difference from the mean of its two cells from one step to the next. In the relaxed equation this memory is multiplied by `alpha_u` once in every step. Halving the step takes the product twice as often, so a shorter step loses more of it. With 1.0 nothing is lost. The constant-density solver has the same property: [ADR 0810](0810-f885-registration-the-fixed-points-of-the-relaxed-and-unrelaxed-outer-iterations.md) found it, and [ADR 0811](0811-f885-registration-a-face-flux-independent-of-alpha-u-then-check-h.md) has a term against it, in the library only.

**The size does not carry over to an ordinary flow.** A uniform stream in a closed box is a pure potential flow. In `low_mach` the walls stop all of it in the first step, so what is left is small and is mostly the difference between face and cell, the very part that `alpha_u` acts on. In compressible mode the stream turns into sound. The percentages are of this small remainder; its absolute size was not printed. The same holds for the percentages of D6. This box was a bad choice for the size of an effect, and a flow that lasts has to be measured before anything is said about one.

**Who has it.** A case file run in time (`pimple`) passes `solver.alpha_u` on, 0.9 by default, so every such run of this solver. `solver.alpha_u = 1` avoids it. That value settled in all laminar runs here; whether it does in a real case is open.

### D10: three of the four pairs of runs give no answer

With the model at 100 by 20 the run did not settle in 6000 iterations (last change 0.012 m/s); the two values are then 8.3e-5 apart in the loss and 1.1e-5 in the heat. At 200 by 40 all four runs diverged, laminar after 33 and 35 iterations and with the model after 1123 and 1145, with `predicted` as with `flux`. So the setup of the case is at fault, and there is no second mesh. ADR 1841 repeats it.
