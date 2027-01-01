# ADR 1849: F-1793 registration: a settled step in time of the gas solver depends on `solver.alpha_u`

- Status: registered 2027-01-01, before any measurement of F-1793
- Item: F-1793
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Brief: `docs/adr/briefs/f1793-relaxation-in-a-step.md` ([the brief](briefs/f1793-relaxation-in-a-step.md))
- Branch `f1778-two-answers`, with F-1778 and F-1785

Size (agent): small; measurements, no code that ships

## What is known

`solver.alpha_u` is there to keep the passes of a step stable. It should not change what the step settles to. [ADR 1834](1834-f1778-registration-two-settled-answers-of-one-step.md), rows D8 and D9, shows that it does, in a closed box whose flow dies out at once. That box says nothing about the size in a flow that lasts.

Likely cause, read in the code: the flux through a face keeps its difference from the mean of its two cells from one step to the next, and every step multiplies this memory by `alpha_u`.

**The solver of constant density, read in the code.** In `pimple` and `piso` the last pass of every step runs with `alpha_u = 1`, whatever the case says. With `solver.n_outer = 1`, which is the default, that is the only pass, so a case file there does not depend on `alpha_u` at all. With more passes the relaxed ones settle to another state, and the last one only starts from it: [ADR 0810](0810-f885-registration-the-fixed-points-of-the-relaxed-and-unrelaxed-outer-iterations.md) saw it move the speed by 2.8e-3 m/s at a lid speed of 1 m/s. The term of [ADR 0811](0811-f885-registration-a-face-flux-independent-of-alpha-u-then-check-h.md) removes that and has no case key. The gas solver has no such last pass: all its passes are relaxed.

## Cases

All are case files, `pimple`, implicit Euler, `barth_jespersen`, `pressure_upwind = "flux"`, so that the open mass of F-1785 does not enter. Gas at 300 K and 1e5 Pa.

- **Cavity**, 0.1 m, laminar, viscosity 2.4e-3 Pa s (Reynolds number about 1000), one side wall at 330 K. The lid moves with `10 (1 - cos(2 pi t / 10 ms))` m/s, so it starts at rest. 16, 32 and 64 cells on a side; 50, 100 and 200 steps per period.
- **Channel**, 0.4 by 0.1 m, walls at 330 K, inlet `20 + 10 sin(2 pi t / 20 ms)` m/s. 32 by 16, 64 by 32 and 128 by 64 cells; 50, 100 and 200 steps per period. Laminar as above, and with k-omega SST at the viscosity of air.
- **Valve**, the round valve of F-1585 (ADR 1774, on its own branch) on its coarser mesh, about 20000 cells: the disc goes from 3 to 4 mm in 5 ms and stays; 20 ms, steps of 1e-4 and 5e-5 s. With the model, on the moving mesh.

Cavity and channel in both modes, over three periods. Meshes are compared at 100 steps per period, steps on the middle mesh. At most 400 passes, tolerance 1e-10. Ten moments of the last period are compared.

Measures: the largest difference of the speed of a cell in m/s and over 20 m/s; its root mean square; the friction on the lid, the pressure at the inlet over the outlet, and the heat through the hot walls, each over its largest value in the period.

## Measurements

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | `alpha_u` 0.9 against 1.0, every cavity and channel: speed | 1e-3 of 20 m/s | this record: a tenth of a good time step error of 1 percent | not known; 1e-3 on the middle mesh | none | code verification |
| A2 | the same: friction, pressure, heat | 1 percent | this record: what a user would see in a result | not known | none | code verification |
| A3 | A1 and A2 with 0.7 | reported | | about three times A1 | - | code verification |
| A4 | A1 against the mesh, and against the step | reported | | falls with the mesh; rises or stays as the step gets shorter | - | solution verification |
| A5 | each `alpha_u` against itself with half the step | reported | | with 1.0 it halves; below 1 it does not | - | solution verification |
| A6 | `alpha_u = 1`: steps that do not settle, in all cases | none | the remedy has to work | none | exact | code verification |
| A7 | passes of a step with 1.0 over those with 0.9; and the middle mesh once more with the defaults of a case file, 30 passes and 1e-8: steps that do not settle, for each `alpha_u` | reported | | 1.0; some with the model | - | code verification |
| A8 | Valve: flow through the inlet in every step after the first 2 ms, 0.9 against 1.0, over the flow with 1.0 | 1 percent | the limit of A2; V1 of ADR 1774 allows 3 percent in all | not known | none | code verification |
| A9 | Valve: 0.7 against 1.0; 0.9 and 1.0 with half the step; passes; steps that do not settle with 1.0 | reported | | | - | code verification |
| A10 | The cavity at constant density, 32 cells, 100 steps per period, 0.9 against 1.0 with `n_outer = 1` | same bits | the code as read above | equal | exact | code verification |
| A11 | The same with `n_outer = 2` and two correctors, and with `n_outer = 30` and one | reported | | 1e-3 of the lid speed | - | code verification |

## What each outcome means

| A1, A2, A8 | A6 | What follows |
|---|---|---|
| all hold | either | Nothing is built. The docs give the sizes. |
| one misses | holds | `alpha_u = 1` is the remedy a user has today. The docs say so at once. The maintainer is asked, with A7 as the price, which of two things should be built: a last pass with 1, as at constant density, or 1 as the default of this solver in time. |
| one misses | misses | 1 is no general remedy. A face flux free of `alpha_u`, as in ADR 0811, becomes an item of its own. |

If A4 shows that the distance rises as the step gets shorter, the docs say that a shorter step does not help, whatever A1 gives. If A8 alone misses, the results of V1 to V3 of ADR 1774 are marked as made with 0.9, and the valve is run again with 1.0 before anyone uses its discharge coefficient. If A10 misses, I have misread the solver of constant density, and that comes first.

No default changes and no code ships in this item.

## Tried before this was written

Small runs with the program on this machine, only to see that each set-up runs: the cavity with 16 and 64 cells and the channel with 16 and 64 across, both modes, `alpha_u` 1.0 and 0.7, 10 to 20 steps. All settled, in 12 to 17 passes in the cavity and 22 to about 100 in the channel. So A6 and A7 are **not blind** for the first steps. No two runs were compared with each other. The valve was not tried here with 1.0; a short step of the hosted run does that before the long ones start.
