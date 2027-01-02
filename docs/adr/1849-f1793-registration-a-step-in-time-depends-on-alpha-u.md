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

## Amendment 5 (2027-01-02): results of A1 to A7, A10, A11 and C1

Hosted run 53185557452, its two jobs of cavity and channel, and run 53206508681, its first job. C2 to C6 are still to come. 30 comparisons of 0.9 with 1.0: cavity, laminar channel and channel with the model, both modes, five pairs of mesh and step each.

| Row | Result | Limit | |
|---|---|---|---|
| **A1**, speed of the worst cell over 20 m/s | cavity 1.9e-2 to 5.8e-2; laminar channel 5.7e-3 to 1.3e-2; channel with the model 2.2e-3 to 9.3e-3 | 1e-3 | **missed in all 30** |
| **A2** | heat in the cavity 2.5 % with 16 cells and 1.2 % with 32 cells and the shortest step, both modes; everything else below 1 %: cavity friction at most 0.69 %, channel pressure at most 0.12 %, channel heat at most 0.07 % | 1 % | **missed** in the cavity |
| A3, 0.7 | 1.9 to 3.2 times A1; cavity heat up to 4.1 %, friction up to 1.3 % | reported | |
| A4 | below | reported | |
| A5 | below | reported | |
| **A6**, `alpha_u = 1`, 400 passes, 1e-10 | cavity and laminar channel: every step settled. Channel with the model: 1 to 4 steps did not, in 4 of 10 runs (64 cells, and 50 steps per period; both modes) | none | **missed** |
| A7 | passes with 1.0 over those with 0.9: 0.90 to 1.24. With the defaults of a case file 0 to 9 of 300 steps do not settle, 1 to 3 of them with 1.0 and the model | reported | |
| A10 | same bits, with one and with two correctors | same bits | met |
| A11, constant density | `n_outer = 2`, two correctors: 1.9e-3; `n_outer = 30`, one: 6.4e-3 of 20 m/s | reported | |
| C1, `candidate`, opening | 118 of 121 steps settled, mass error 5.2e-12 | 109; 1e-10 | met |

**In one cell much, in the mean little.** A1 takes the worst cell. The root mean square is 0.05 to 0.7 percent of 20 m/s in the cavity and at most 0.2 percent in the channel. What a user reads off as friction, pressure or heat moves by at most 0.7 percent, except for the two cases of cavity heat in the table.

**A4.** It falls with a finer mesh, as expected: in the cavity 5.8, 3.7 and 1.9 percent with 16, 32 and 64 cells, heat 2.5, 0.7 and 0.2. **With a shorter step it rises in the cavity:** 2.5, 3.7 and 5.6 percent with 50, 100 and 200 steps per period. In the channel it has no clear direction.

**A5.** I expected the change from half the step to halve again with 1.0. Friction and heat in the cavity do about that (friction 0.75, then 0.39 percent), and so does the pressure in the channel in `low_mach`; in compressible mode it falls more slowly (3.2, then 2.0 percent; with the model 3.3, then 2.5). The worst cell does not (0.81, then 0.70 percent). Below 1 the change of the worst cell in the cavity grows with the shorter step: 1.5 to 1.9 percent with 0.9, and 2.0 to 3.0 with 0.7. So there the speed is not settling on one value.

**By the table of outcomes:** A1 and A2 miss and A6 misses, so `alpha_u = 1` is no general remedy, and a face flux free of `alpha_u`, as in ADR 0811, becomes an item of its own. It is proposed with this record. The docs now say that a shorter step does not help, and give the sizes. In the valve `alpha_u = 1` let no step settle (amendment 3); there it must not be used.

**C1 is met,** so `candidate` goes on to the held valve. Its Cd from 10 to 12 ms is 0.6273, 1.1 percent above `base` (0.6205). Whether that is better or worse is not known.

**What a user of a valve may take from this record so far:** the limiter with `pressure_upwind = "flux"` closes the mass and leaves Cd within 0.11 percent, but it settles **78 percent of the steps, not all**. Shown for one valve, from 3 to 4 mm. C5 can still withdraw the advice.

## Amendment 6 (2027-01-02): results of C2 to C6, and two runs that never ran

Hosted run 53206508681, its six held jobs, all green. Valve at 4 mm, 250 steps, value and swing over the last 10 ms.

**Two runs are missing.** `upwind_rho` on the coarser and the present mesh shared a job with `flux`, found its results file and read that in place of running. Its numbers are those of `flux` to the last digit. The job was green because it only asked whether the program ended well. This is a fault of my workflow. It hits no other run: every other job had one scheme.

| Run | Mesh | Cd | Swing | Drift | Steps settled | Mass error |
|---|---|---|---|---|---|---|
| `base` | coarser | 0.6348 | 0.81 % | +0.32 % | 218 of 250 | 6.6e-10 |
| `flux` | coarser | 0.6339 | 0.76 % | +0.27 % | 242 | 1.5e-11 |
| `flux` | present | 0.6255 | 0.27 % | +0.09 % | 112 | 1.5e-11 |
| `flux` | finer | 0.6260 | 0.22 % | +0.04 % | 1 | 1.4e-10 |
| `candidate` | coarser | 0.6376 | 0.32 % | +0.14 % | 249 | 2.1e-12 |
| `candidate` | present | 0.6274 | 0.23 % | +0.10 % | 162 | 4.2e-11 |
| `candidate` | finer | 0.6269 | 0.16 % | +0.06 % | 7 | 6.1e-11 |
| `upwind_rho` | finer | 0.5889 | 0.39 % | +0.17 % | 50 | 2.9e-10 |

| Row | Result | Limit | |
|---|---|---|---|
| **C2** | settled: 65 percent on the present mesh, 3 percent on the finer one; mass 4.2e-11 and 6.1e-11 | nine in ten; 1e-10 | **missed**, the mass alone is met |
| C3 | 0.09 percent, not told apart from the swing (0.20) | 0.43 percent | met |
| C4 | finer mesh: first order 5.9 percent **below** the limiter; the other two meshes were not run | reported | open |
| C5 | present mesh 0.09 percent, finer 0.04 percent | 0.3 percent | met |
| C6 | above. No observed order: between the present and the finer mesh neither `flux` nor `candidate` can be told apart from its swing | reported | |

- **`candidate` is no cure** (C2). It settled the short opening, but not the valve held on finer meshes. It does not become an item.
- **The advice stands** (C5): limiter with `flux`. But `flux` keeps the mass within 1e-10 on the two coarser meshes only, and on the finer mesh one step in 250 settles. "Closes the mass" holds to 1.4e-10 here.
- **Finer meshes settle less,** with every scheme. That was not expected and has no explanation yet.
- **First order does not simply give more flow.** Amendment 3 had 6.7 percent more in the opening valve on the present mesh; here it is 5.9 percent less, held, on the finer mesh. Either the mesh or the way the valve is opened turns the sign. The two missing runs can tell the mesh part. Until then neither number may be used as the error of first order, and my expectation that first order gives too much flow has no support here.

**Needed:** the two missing runs, each in a job of its own.

**Open finding, "finer meshes settle less".** In the held valve the part of settled steps falls as the mesh gets finer, with both schemes that ran on three meshes: `flux` 97, 45 and 0.4 percent, `candidate` 99.6, 65 and 3 percent. The step, the 100 passes and the tolerance were the same on all three. The cause was not looked for. It stays open and belongs to no item yet.

**Could other runs have read stored results?** Checked on 2027-01-02. In run 53185557452 no: the short openings store nothing and read nothing, and the two halves of row M7 of ADR 1841 run on separate machines.

## Amendment 7 (2027-01-02): the two missing runs, C4 and C6 complete

Hosted run 53253393502, each run in a job of its own, both with 250 steps and with their own results.

| Cd, held at 4 mm | `flux` | `upwind_rho` | First order over the limiter | Steps settled, first order | Swing, first order | Drift | Mass error |
|---|---|---|---|---|---|---|---|
| coarser mesh | 0.6339 | 0.6752 | **+6.5 %** | 248 of 250 | 0.57 % | +0.31 % | 3.8e-11 |
| present mesh | 0.6255 | 0.6110 | **-2.3 %** | 191 | 0.58 % | +0.27 % | 1.3e-10 |
| finer mesh | 0.6260 | 0.5889 | **-5.9 %** | 50 | 0.39 % | +0.17 % | 2.9e-10 |

- **C4: first order does not come nearer to the limiter as the mesh gets finer.** It falls through the limiter's value and moves on away from it, while the limiter stays at 0.626. By the table of amendment 4 the schemes then differ for another reason than the plain error of the mesh. That reason is not known. I expected +6 and +4 percent on the present and the finer mesh; both are wrong in sign.
- **C6, observed order.** The three values of first order go one way, and their differences (10.5 and 3.8 percent) are far above the swings. They give an order of 2.6, where 1 was expected. So these meshes are not yet in the range where the error of first order falls regularly, and no value for an endless fine mesh is drawn from them.
- **The sign of the earlier 6.7 percent.** On the present mesh first order gives 2.3 percent less when the valve is held, and gave 6.7 percent more while it opened (amendment 3). The mesh is the same, so the way the valve is opened matters too.
- **For a user:** the discharge of a valve with first order depends on the mesh by 15 percent over these three meshes, with the limiter by 1.3 percent. First order is not to be used for it, in either direction. Which value is nearer to a measurement is still not shown here.
- **Open finding "finer meshes settle less":** it holds for first order too, 99, 76 and 20 percent of the steps.

With this every row of this record has its result.
