# ADR 1381: F-1312 registration: the flow of the 120 mm fan on the seam-offset mesh

Status: **REGISTERED 2026-12-23, written before any code of F-1312 and before any flow run.** The meshes were probed and the reduced-order model was evaluated beforehand; both are disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1312-first-fan-flow.md` ([the brief](briefs/f1312-first-fan-flow.md)) under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1312-first-fan-flow` at 90b6e4ad9. Scratch folder `E:/projects/cfd/w49i-work/f1312-first-fan-flow-scratch`.

Size (agent): done; 0; 2; 1; 250000

**No validation.** No measured data of either fan exist, and neither is a real product. The runs are compared with the reduced-order model of this repository ([ADR 0119](0119-wave46b-reduced-order-axial-fan-tier.md)), which is itself not validated. Agreement would show consistency of two models, no more.

This item changes no solver code, no default, no shipped case and no recorded number.

## What was read

- [ADR 1368](1368-f1300-registration-fan-passage-seams-that-match-with-an-offset.md): both fans come below 70 degrees and a skewness of 4 with `c_grid_construction = "offset_seam"`. No flow with a blade was run on these meshes.
- ADR 1377 (F-1310, on its branch, still open) and the logs of its first matrix. On the default `h_slit` passage (73 degrees, laminar) the shipped settings, `simplec` with `alpha_p` 1, grow by 2 to 3 % per iteration with a change of the pressure that flips its sign every iteration. `velocity_correction = "face_flux"` stops it, and so does `alpha_p` 0.5 or 0.95. Capped span cells slow it. The passage of `cases/axial_fan_sector` (69.6 degrees) converges with the shipped settings.
- ADR 0084 (through `docs/milestone-fan.md` and the text of the key): this mode makes sheared channels diverge from 55 to 60 degrees at `alpha_p` 1.
- `docs/milestone-fan.md` on FAN-01. *It stalls* with second-order convection, in limit cycles at the blade root and the hub, whatever the coupling; with first-order `upwind` it converges. *It under-predicts* for a numerical reason: `upwind` convection of the large swirl of the relative frame makes angular momentum that no wall supplies (the balance was open by 168 % of the wall torque on `h_slit`). The rotor then sees pre-swirl and is unloaded: torque 38 % low. The error falls with refinement; on C-grids the balance of the bladed runs closed.

## The case

One periodic passage of seven, in the frame of the rotor, steady, incompressible air (`nu` 1.5e-5, `rho` 1.2), 3000 rpm: the state in which ADRs 0639 and 0643 evaluated these fans. Set-up as in `example-projects/axial-fan/cases/fan01-passage-upwind.toml`: `rotating_frame` source, uniform axial inflow in the absolute frame, fixed pressure at the outlet, blade and hub at rest in the frame, the shroud as a moving wall, k-omega SST with 1 % inlet turbulence and a length of 0.07 hydraulic diameters, `simplec`, `convection = "upwind"`, start from the uniform inflow. The domain is that of ADR 1368: 30 mm before the 25 mm frame, 40 mm behind.

First-order `upwind` is a choice for this first run, since it is the only scheme with which a FAN-01 run has converged. Its known error is the one named above, so the angular momentum balance is reported with every run. The chord Reynolds number is 2e4 to 4.5e4, where a real blade has laminar separation; SST treats the layers as turbulent.

**Operating points.** The repository names no design flow of these fans. Taken here from the reduced-order model with its default constants (a Python copy of `fan_rom.rs`, checked against the free deliveries 0.0765 and 0.028259 m^3/s of ADRs 0639 and 0643):

| Fan | Point | Flow [m^3/s] | Share of free delivery | Why | total rise [Pa] | static rise [Pa] | blade torque [N m] | total efficiency |
|---|---|---|---|---|---|---|---|---|
| `default` | design | 0.065025 | 0.85 | best total efficiency of the model | 69.32 | 23.37 | 0.017258 | 0.831 |
| `default` | stall | 0.0459 | 0.60 | the model stalls below 0.78; 38 of 40 strips stalled here | 41.06 | 11.33 | 0.011805 | 0.508 |
| `rom_reference` | design | 0.01836835 | 0.65 | best total and static efficiency | 32.64 | 22.38 | 0.0034734 | 0.549 |
| `rom_reference` | stall | 0.0113036 | 0.40 | lower end of the range of ADR 0643; no strip stalled, incidence 8.2 of 10.0 degrees | 45.87 | 26.30 | 0.0033076 | 0.499 |

**Meshes** (probed with `rcfd check` of the build of F-1300, on case files, no flow):

| Mesh | Keys | `default`: cells, angle, skewness | `rom_reference` |
|---|---|---|---|
| M | the counts of ADR 1368: 14, 40, 20, 14, 4, 2, 30, 12, 4; first cell 5e-5 m | 102420, 67.4, 1.41 | 121572, 59.0, 2.29 |
| C | 10, 28, 14, 10, 3, 2, 21, 9, 3; first cell 7e-5 m | 36675, 66.4, 1.55 | 43305, 57.0, 1.55 |
| H | the present default mesh (`h_slit`), every count at its default, first cell 5e-5 m | 138192, 78.0, 3.88 | 138192, 81.0, 2.78 |

The counts are `n_up`, `n_chord`, `n_down`, `n_side`, `n_nose`, `n_core`, `n_span`, `n_gap`, `n_bl`. C is M with every count divided by about 1.41 and the first cell multiplied by it: a ratio of 1.41 in length. Four other sets were probed (31024 to 66862 cells), all within 70 degrees and a skewness of 4.
C was chosen for the ratio, not for its quality. **H is not quite the default:** with every key at its default the generator refuses both fans, because the wall layers (2.9 mm) do not fit into the 1 mm tip gap. The first cell of M is the one key changed.

## The runs

| Fan | Points | Meshes | Settings | Runs |
|---|---|---|---|---|
| both | both | M, C | G, F | 16 |
| both | design | H | G, F | 4 |

G is `simplec` as it is by default; F adds `velocity_correction = "face_flux"` and nothing else. 3000 iterations each, or until both residuals are below 1e-9, the guard on divergence trips, or 320 minutes have passed. Each run is made once.

The runs are hosted: a temporary workflow on `gate/f1312-fan-flow`, one build, at most 6 jobs at a time, `ubuntu-24.04`, four threads. This machine only checks that the code compiles. Each job writes its case file, which `rcfd run` can also run, a table of every iteration, and a checkpoint. Estimate from F-1310 (1.5 s per iteration on 138192 cells, laminar) with 40 % added for SST: 1 to 2 hours for M and H, half an hour for C, about 30 hours of runner time, 6 hours elapsed.

## Definitions

- **Rotor torque** `T = -7 (M_blade + M_hub)`, moments of the fluid about the axis; **blade torque** `-7 M_blade`. The hub of the domain turns over its whole length of 95 mm, which the reduced-order model does not have; its model torque is compared with the blade torque.
- **Static rise** `rho (p_out - p_in - c_z^2 / 2)`, area averages, `c_z` the inflow speed: static at the outlet less total at the inlet, as the model's. **Total rise** the same with the absolute kinetic energy at the outlet, all averaged with the mass flow through the face, at outlet and inlet.
- **Efficiency** `Q * total rise / (T omega)`. The stationary shroud does no work, so in a steady flow this is at most 1 and, for a fan, above 0.
- **Angular momentum balance**: flux of `rho r c_theta` out less in, less the torque of blade, hub and shroud, as a share of `T`. What is left over was made by the numerics (or by a flow that is not steady).
- **Settled**: over the last 1000 iterations of a run of at least 2000, (a) the residuals of velocity and pressure stay at or below 1e-4; (b) the largest less the smallest `T` is at most 5e-3 of its mean; (c) the same for the static rise, at most 5e-3 of the model's total rise at that point (its own mean may be near zero). A run that ends below 1e-9 is settled. **Diverged**: the guard trips, a value is not finite, or a speed passes 180 m/s (ten times the tip speed). Anything else is **not settled**.
- **Alternation**: mean over the last 100 iterations of the normalised product of successive changes of the pressure (-1: a period of two iterations, the mode of ADR 1377).

## Checks

`crates/rcfd-api/tests/first_fan_flow_f1312.rs`. "Row n" is the row of [the tolerance table](../process/tolerances.md).

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| A1 every one of the 20 runs has a verdict: settled, not settled or diverged | a verdict for each | acceptance ("whether the iteration settles") | see below | none | solution verification |
| the thresholds of "settled" | 1e-4; 5e-3; 5e-3 | 1e-4: the target of the FAN-01 smoke runs (`docs/milestone-fan.md`, ADR 0084); 5e-3: the monitor criterion of ADR 0075, here on the whole range over the window, which is stricter than its difference of two iterations | | | |
| A2 mass balance of every settled run, `abs(m_in + m_out) / abs(m_in)` | `<= 1e-3` | the criterion of ADR 0075 | 1e-6 | 1000 | solution verification |
| A3 efficiency of every settled run | `> 0` and `<= 1` | first law, as derived above | 0.4 to 0.8 | 0.2 | solution verification |
| A4 torque and static rise on C and on M, and their difference, for each fan and point where both settle | stated | acceptance; two meshes give no order and no error band | 5 to 20 % in torque | none | solution verification |
| A5 mesh H beside mesh M, design point | stated | acceptance | see below | none | solution verification |
| A6 the reduced-order model beside every settled run: ratio of blade torque, total and static rise | stated, no limit, no validation | acceptance | see below | none | solution verification |
| A7 angular momentum balance of every run | stated | `docs/milestone-fan.md`; no row of the table fits | 5 to 30 % on M | none | solution verification |
| A8 G and F, where both settle on the same mesh: relative difference of `T` | `<= 1e-2` | the two have the same converged solution (ADR 0084); twice the 5e-3 by which a settled run may still move | 1e-4 | 100 | code verification |
| P1 the reduced-order model of the crate at the four points | within 1e-3 of the table above | row 3, continuum | 1e-5 | 100 | code verification |
| P2 every case is accepted, survives a round trip through its text, carries the setting of its run and builds its mesh C | as said | acceptance ("from a case file") | as said | exact | code verification |
| P3 the criterion on made-up series: a settled one, one that drifts by 1 %, one that swings by 1 %, a residual of 2e-4, a growing one | settled; the other four not | negative control of A1 | as said | exact | code verification |
| P4 the sign: a flow at rest in the absolute frame that is given a positive torque and a rise has a positive efficiency, one with the torque reversed has not | as said | negative control of A3 | as said | exact | code verification |

P1 to P4 stay in the suite. The flow runs are one ignored test, chosen by the environment.

**Mutation** (committed): the solver line of setting F is not passed on; P2 must fail.

## What I expect

1. **G on M and C, `default`** (66 to 67 degrees): the mode of period two appears. The passage of 69.6 degrees that converges is laminar at a low Reynolds number, where viscosity damps; here nothing does. I expect G to diverge or to stay unsettled. **`rom_reference`** (57 to 59 degrees), just above the threshold of the sheared channel: open, leaning to settled.
2. **F** removes the mode on every mesh. At the design points it settles, because the scheme is `upwind`. Towards stall I expect `default` not to settle: the model has nearly the whole span stalled, and a separated flow need not be steady. `rom_reference` at 0.40 settles.
3. **H**: G diverges for both fans (78 and 81 degrees); F settles, more slowly.
4. **Size**: blade torque 20 to 40 % below the model at the design points, as FAN-01 fell short with `upwind`, and the static rise of `default` below half the model's, perhaps negative: it is a small difference between the total rise and an outlet kinetic energy of 28 Pa or more. In its stalled point the model is a flat plate in deep stall, and the flow computed here should carry more than that.
5. **Mesh**: torque rises from C to M, as it did on FAN-01.

## Decision rule

**Done** if all 20 runs have their verdict, P1 to P4, A2, A3 and A8 are met, and for each fan the design point is settled on both C and M with at least one of the two settings, so that a difference between two mesh sizes exists. **Partial** otherwise, with what is missing named. That a run does not settle is a result and is reported as one. Nothing is tuned: no run is repeated with another setting. The addendum names the one change to try next.

## Not covered

Any statement about a real fan; frame, struts, inlet bell and the finite hub; transition; an error band (two meshes); second-order convection; the empty passage, which would isolate the spurious swirl; a fan curve; noise.

## Amendment 1 (2026-12-23): no checkpoint; what the smoke run showed

Written before any registered run. Hosted run 51234495089 stopped in its build job, so none of the 20 runs started. The job makes a short run of 20 iterations (`default`, design, mesh C, setting F) to find a broken harness, and it did: the harness saved a checkpoint at the end, and the solver has none for a case with a turbulence model ("the k-epsilon / k-omega SST state is not part of a checkpoint yet"). The fault is mine. The final fields are written as a VTU file in its place, so that swirl ahead of the blade can be looked at afterwards; the case file and the table of every iteration stay. A run can therefore not be continued, only made again.

P1 to P4 passed and the mutation was caught in the same run.

The smoke run printed numbers, which I have seen: after 20 iterations blade torque 0.0126 N m (0.73 of the model's), total rise 49.6 Pa, static rise 6.6 Pa, efficiency 0.81, angular momentum not from the walls 16 % of the rotor torque, y+ at most 6.4 on the blade. They are not a result. No limit, run, setting or expectation is changed by them.
