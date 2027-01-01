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

## Amendment 1 (2027-01-01, before the hosted run): the valve, whose steps do not all settle

Run 53103896380 of F-1585 shows that the valve with `barth_jespersen` and 0.9 uses up its 100 passes in nearly every step once it has opened a little, and with upwind in about half of them. So A8 cannot compare settled steps alone. Limits stay. Changed:

- A8 and A9 run with both convection schemes, and A8 is judged for each. At most 100 passes and a tolerance of 1e-8, as in F-1585.
- Beside each number stands how many steps settled, for each `alpha_u`. If fewer than nine in ten settle in one of the two runs of a comparison, A8 is given as the two effects together and not as that of `alpha_u` alone.
- A6 does not count the valve. Whether 1.0 settles in more or fewer steps than 0.9 is reported in A9.

## Amendment 2 (2027-01-01, before the hosted run): why the steps of the valve do not settle

Asked by the lead. Amendment 1 compared valve runs whose steps do not settle. This one looks for the reason and replaces the valve rows A8 and A9 by B1 to B6. Only measurements; a cure is an item of its own.

**Case.** The valve of F-1585, 22344 cells, with the model. The disc goes from 3 to 4 mm in 5 ms and stays until 12 ms; steps of 1e-4 s, at most 100 passes, tolerance 1e-8. `base` is exactly the set-up of V1 with `barth_jespersen`, so with `pressure_upwind = "predicted"` and `alpha_u` 0.9. Each run changes one thing:

| Run | Changed |
|---|---|
| `base_300` | 300 passes |
| `flux` | `pressure_upwind = "flux"` |
| `limited_rho` | density upwind, speed and energy as in `base` |
| `smooth` | a smooth limiter (Venkatakrishnan over the range of the field) in place of Barth and Jespersen; it has no case key |
| `van_albada` | `tvd_van_albada`, a smooth limiter a case file can choose; density upwind |
| `upwind`, `upwind_300` | `convection = "upwind"` as in V1. The density stays second order **without a limiter** there, which I had not noticed: `fluid.density_scheme` has a default of its own |
| `upwind_rho` | `upwind`, density upwind too |
| `alpha_1`, `alpha_0.7`, `alpha_1_300`, `upwind_alpha_1` | `alpha_u` |
| `half`, `alpha_1_half` | half the step |
| `all`, `all_300` | upwind for speed, energy and density, `flux`, `alpha_u` 1 |

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| B1 | every run: how many steps settled, and passes | reported | | `base` under half; `upwind_rho` and `all` nearly all | - | code verification |
| B2 | every step: the largest change of pressure, temperature, speed, k, omega and eddy viscosity in the last 20 passes, which of them is the largest, and in which cell: gap, moving disc, seat, port, chamber, outlet | reported | | the speed or omega, in the gap | - | code verification |
| B3 | Cd after the first 2 ms, 100 against 300 passes, `base` and `upwind` | 0.3 percent | a tenth of the limit of V1 | 0.05 percent: V1 itself came out at 0.16 to 0.44 | 6 | solution verification |
| B4 | Cd, `alpha_u` 0.9 against 1.0: `base`, `upwind`, and `base` with 300 passes | 1 percent | A8 | not known | none | code verification |
| B5 | Cd of every other run against `base`; `half` against `base`, `alpha_1_half` against `alpha_1` | reported | | | - | solution verification |
| B6 | the mass error of a step, in every run | reported, with the limit of V2, 1e-10, beside it | V2 of ADR 1774 | below it where all steps settle | - | code verification |

**What each outcome means.**

- B3 holds: V1 of ADR 1774 can be trusted as far as the unsettled steps go, and says so. B3 misses: V1 is marked as not trustworthy until it is run again, although it met its limit.
- One change alone makes at least nine in ten steps settle: that is the cause, or the way round it, and becomes an item, with its effect on Cd from B5.
- Only `all` does: the cause is not one thing, and B2 says where to look next.
- Not even `all`: none of these is the cause. Then it is the model, the law of the wall or the motion, and the next measurement is the same valve laminar and the same valve at rest.
- The cell of B2 stays at one place in most steps: that place is looked at first, before any change of a scheme.
- B4 is read as said under A8; the rule of nine in ten of amendment 1 stays.

## Amendment 3 (2027-01-01): results of the valve, B1 to B6

Hosted run 53185557452, its four valve jobs. The rows A1 to A7, A10 and A11 are still to come. Every run has 121 steps, with half the step 241. Cd is that on the curtain, mean from 10 to 12 ms.

| Run | Steps settled | Passes | Mass error | Cd |
|---|---|---|---|---|
| `base` | 51 % | 84 | 1.6e-9 | 0.6205 |
| `base_300` | 71 % | 143 | 1.2e-9 | 0.6205 |
| `limited_rho` | 56 % | 83 | 1.0e-10 | 0.6208 |
| `flux` | 78 % | 74 | 4.4e-12 | 0.6201 |
| `half` | 83 % | 56 | 9.6e-10 | 0.6201 |
| `smooth` | 51 % | 82 | 5.7e-10 | 0.6205 |
| **`van_albada`**, density upwind | **98 %** | 56 | 2.4e-10 | 0.6277 |
| **`upwind`** | **93 %** | 51 | 8.2e-10 | 0.6618 |
| `upwind_300` | 93 % | 66 | 7.8e-10 | 0.6618 |
| **`upwind_rho`** | **98 %** | 49 | 2.4e-11 | 0.6622 |
| `alpha_0.7` | 18 % | 99 | 1.1e-10 | 0.6191 |
| `alpha_1` | 0 % | 100 | 3.3e-9 | 0.6218 |
| `alpha_1_300` | 10 % | 287 | 4.3e-9 | 0.6218 |
| `alpha_1_half` | 49 % | 90 | 1.8e-9 | 0.6213 |
| `upwind_alpha_1` | 0 % | 100 | 8.4e-9 | 0.6634 |
| `all` | 46 % | 85 | 9.8e-9 | 0.6616 |
| `all_300` | 83 % | 138 | 7.4e-11 | 0.6616 |

- **B1.** My expectations were wrong in one point: `all` settles in fewer steps than `upwind_rho`, because it has `alpha_u = 1`.
- **B2.** In `base` the largest change is k or omega (34 of 59 unsettled steps) or the speed (15). It sits in the jet outside the disc (r 20, z -3 mm) or on the axis far down the chamber (r 0, z -38 mm). With `alpha_u = 1` it is omega in the gap (r 12 to 13, z 0 to -3 mm). In `base` 27 of the 59 and in `flux` 25 of the 27 unsettled steps are close: last change below 1e-6.
- **B3 is met:** 0.000 percent for `base` and for `upwind` (limit 0.3). The flow of `base` and `base_300` differs by at most 3.8e-6 of itself. So the unsettled rest does not reach Cd here. **Only for this part:** 3 to 4 mm, 12 ms. V1 opens to 9 mm in 110 ms.
- **B4:** 0.30, 0.29 and 0.30 percent at most, below the 1 percent. By the rule of amendment 1 these are the two effects together, because with `alpha_u = 1` almost no step settles.
- **B5:** largest difference of Cd from `base` after the first 2 ms: `limited_rho` 0.06, `flux` 0.11, `half` 0.25, `smooth` 0.90, `van_albada` 3.3 (1.2 in the mean of the last 2 ms), `upwind` 7.6 percent (6.7 in the mean).
- **B6:** under 1e-10 are `flux`, `upwind_rho` and `all_300`. V2 of ADR 1774 stays missed.

**What follows, by the rules written before.** One change alone makes nine in ten steps settle: first-order convection of speed and energy. So the cause lies in `linear_upwind` with its limiter for these two. It is not the density scheme (51 to 56 percent), and not the kink of Barth and Jespersen (`smooth` is no better). `pressure_upwind = "flux"` helps (78 percent) and closes the mass, but does not pass nine in ten. `alpha_u = 1` makes it worse in every pair.

**Settled is not right.** The runs with upwind settle and give 6.7 percent more flow. First order smears the jet, and nothing here says that its value is the better one. No measured valve has been compared: the NASA server did not answer again on 2027-01-01. How much of the 6.7 percent is the mesh is **not measured**: V3 of ADR 1774 refined with the limiter only, where Cd moved by 0.05 to 0.43 percent.

`van_albada` is of second order too, settles in 98 percent of the steps and ends 1.2 percent from `base`, but is up to 3.3 percent lower on the way. It had the density upwind and the `predicted` pressure. With `flux` it has not been run.

**Correction.** I told the lead after the first job that more passes alone do not help the limiter. That holds for `alpha_u = 1` only; with 0.9, 300 passes raise 51 to 71 percent.

## Amendment 4 (2027-01-01, before its run): how much of the 6.7 percent is the mesh, and one candidate

Approved by the lead. Measurements only; no code that ships, no default changes.

**Runs.** The round valve of F-1585, with the model, steps of 1e-4 s, at most 100 passes, tolerance 1e-8, `alpha_u` 0.9.

| Name | Speed and energy | Density | `pressure_upwind` |
|---|---|---|---|
| `base` | `linear_upwind`, `barth_jespersen` | default | `predicted` |
| `flux` | as `base` | default | `flux` |
| `upwind_rho` | `upwind` | `upwind` | `predicted` |
| `candidate` | `tvd_van_albada` | `upwind` | `flux` |

- First the **short opening** of amendment 2 with `candidate`, 121 steps.
- Then the valve **held at 4 mm**, 25 ms, as V3 of ADR 1774, on three meshes whose cells differ by 1.5 each: coarser (2/3 of the cells along each line), present (22344 cells) and finer. `candidate` is held only if C1 is met.
- `base` on the present and the finer mesh is not run again: V3 of run 53103896380 is the same set-up. **Known beforehand** from it: Cd 0.6260 and 0.6263, the flow swinging by 0.28 and 0.22 percent in the last 10 ms.

**Value and swing.** The held valve should be steady, so the value is the mean flow of the last 10 ms. Beside each value stand its swing (largest less smallest flow in these 10 ms) and its drift (mean of the last 5 ms against the 5 ms before). **A difference between two meshes counts as an effect of the mesh only if it is larger than half the sum of the two swings.** Otherwise it is written as "not told apart from the swing". By this rule the 0.05 percent of V3 at 4 mm is not told apart.

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | `candidate`, opening: steps that settle; mass error | at least 109 of 121; 1e-10 | nine in ten of amendment 1; V2 | 98 percent; 1e-11. Not blind: `van_albada` without `flux` gave 98 percent and 2.4e-10 | - | code verification |
| C2 | `candidate`, held, present and finer mesh: the same | at least nine in ten; 1e-10 | as C1 | met | - | code verification |
| C3 | `candidate`, held: Cd, present against finer mesh | 0.43 percent | the most that the limiter moved at three lifts in V3 | 0.5 percent | none | solution verification |
| C4 | Cd of `upwind_rho` over that of `flux`, on each mesh; the part of it that goes with the finer mesh | reported | | 6 percent on the present mesh, 4 on the finer one | - | solution verification |
| C5 | `flux` against `base`, held, present and finer mesh: Cd | 0.3 percent | B3 | 0.1 percent | 3 | solution verification |
| C6 | every held run: steps that settle, mass, swing, drift; observed order from three meshes where the values go one way and the differences count | reported | | order 1 for `upwind_rho` | - | solution verification |

**What each outcome means.**

- C1 to C3 met: `candidate` becomes an item as a cure, and then also has to open to 9 mm as in V1.
- C1 missed: it is out. C2 or C3 missed: it is no cure; the numbers stay.
- C4: if first order comes near the limiter as the mesh gets finer, the 6.7 percent are its error of the mesh. If it does not, the schemes differ for another reason, and that is said.
- C5 met: the advice stands, limiter with `flux`. Missed: it is withdrawn.

**Which value is nearer to a measurement: what I expect, written before any comparison.** The second-order schemes (limiter, and van Albada close to it), not first order. First order spreads the edge of the jet behind the port as added viscosity does; a broader jet is contracted less and passes more, so Cd comes out too high. I expect this for every valve whose jet separates at an edge.

It can be tested with [W], the measured valve of F-1814 (ADR 1870, on its own branch). **The runs here cannot be shared with it.** That valve is choked at 268 kPa against the atmosphere, has 45 degree cones and other dimensions, and its coefficient is defined with the smallest ring. The valve here has 2.5 percent of overpressure, flat edges, and a coefficient on the curtain. So no number of [W] is set beside a number of this record. The scheme of a case is not chosen by which one comes nearest there.
