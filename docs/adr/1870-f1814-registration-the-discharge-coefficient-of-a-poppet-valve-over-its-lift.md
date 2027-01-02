# ADR 1870: F-1814 registration: the discharge coefficient of a poppet valve over its lift

Status: **REGISTERED 2027-01-01, written before any code of F-1814 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1814-valve-discharge-coefficient.md` ([the brief](briefs/f1814-valve-discharge-coefficient.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 1; 0; 1; 60000

Partial is expected because stage 2 waits for F-1503.

## Question

Does rcfd give the measured mass flow through a valve at several openings? F-1498 compares the velocities behind a ring gap and cannot judge a loss. F-1499 reports a discharge coefficient, and no agreement with a measured opening has been shown. This case adds that: a steady, choked air flow through a round valve in a straight port, with the measured coefficient at seven lifts.

## Source

**[W]** P. M. Winroth, C. L. Ford, P. H. Alfredsson, "On discharge from poppet valves: effects of pressure and system dynamics", Experiments in Fluids 59:24 (2018), doi:10.1007/s00348-017-2478-8. Read: the whole text; Figs. 3, 6, 7, 9 and 10 in the images of the PDF (sha256 `b1b380b3365250ed0dedba2de85e1884870924f079568e34b50c71452bdb5df4`). **Terms: CC BY 4.0**, stated in the article. No figure is copied; the values read are in `docs/reference-data.d/1870-f1814.part`.

Only the **static** single-valve measurements (sections 2.1 and 3.1) are used. The moving valve of the same paper is another case.

**Definition** (Eqs. 1 and 4, pp. 1 and 2): `C_D = m / m_ideal` with, for choked flow,

    m_ideal = A_T p0 sqrt(gamma / (R T0)) (2 / (gamma + 1))^((gamma + 1) / (2 (gamma - 1)))

`p0` and `T0` are total pressure and temperature in the cylinder upstream. `A_T` is the smallest conical ring between valve and seat (Eq. 8, p. 6), so it depends on the lift. No pressure downstream enters.

**Measured values used**, from Fig. 10 (p. 9), at the point nearest to 270 kPa; the half width is the 95 % interval of the source:

| Lift over port diameter | Lift | `p0` | `C_D` | `p0 / p_seat`, Fig. 9 (p. 8) |
|---|---|---|---|---|
| 0.057 | 2 mm | 273 kPa | 0.919 +- 0.004 | 1.74 |
| 0.114 | 4 mm | 268 kPa | 0.914 +- 0.006 | 2.20 |
| 0.171 | 6 mm | 268 kPa | 0.941 +- 0.004 | 2.52 |

*Reading.* The figures are pixel images: one pixel is 0.0014 in `C_D`, 0.0046 in the pressure ratio and 0.5 kPa. I take +- 0.002, +- 0.005 and +- 1 kPa. At 0.057 the lower half of the error bar lies under another curve; its centre is taken from the line and the upper cap. Nothing is tabulated in the source.

**Uncertainty of the measurement.** Stated: flow meter 0.7 % (p. 4), pressure sensors 0.1 % of 500 kPa (p. 5, for the other rig; I assume the same sensors), thermometer 0.3 K (p. 5, same assumption), and the intervals above. Root of the sum of squares with the reading: **0.9 %**. **Not stated: how exactly the lift was set.** `A_T` changes by 2.5, 1.3 and 0.9 % for 0.05 mm at the three lifts, and the coefficient would follow.

## Geometry

Lengths in mm, `r` from the axis, `x` along the axis into the port, 0 at the cylinder's top plate. The valve stands in the cylinder and opens away from the port.

*Stated* (p. 4): cylinder 120 in diameter and 177 long, port 35, valve 41, seat 45 degrees, valve 45.5 degrees, pressure tap 0.9 behind the leading edge of the seat's cone. Outlet pipe of about 15 port diameters to the atmosphere, with a three-armed stem guide.

*Read from Fig. 3 (p. 4)*, which is drawn to scale with both axes in mm; one pixel is 0.05:

| Part | Points (r, x) |
|---|---|
| Plate to seat | (60, 0), (24.6, 0), (22.0, 2.65), (22.0, 2.90) |
| Seat cone | (21.09, 2.90) to (18.57, 5.41), 3.56 wide |
| Seat to port | arc of radius 10.27 about (27.77, 10.07), then straight at 17.5 |
| Valve at zero lift: cone | (18.35, 5.59) to (20.50, 3.48) |
| Valve rim and face | straight down for 1.13, radius 0.9, flat face 4.14 below the upper end of the cone |
| Valve back at zero lift | (17.49, 5.96), (15.75, 6.95), (14.45, 7.94), (13.37, 8.93), (12.47, 9.92), (10.95, 11.90), (9.72, 13.88), (8.27, 16.85), (7.49, 18.83), (6.55, 21.80), (6.04, 23.78), (5.45, 26.74), (5.19, 28.72), (4.98, 30.70), by a smooth curve |
| Rod below the valve | radius 5 |

**Zero lift** is where the cone of the valve touches the outer edge of the seat's cone. The drawing, made at 6 mm by comparison with Fig. 7, then shows a lift of 5.99.

**Test of this reading against the source**, done before any run. The smallest ring by Eq. 8 on these points:

| Lift over diameter | 0.029 | 0.057 | 0.086 | 0.114 | 0.143 | 0.171 |
|---|---|---|---|---|---|---|
| `A_T`, mm2 | 85.9 | 170.9 | 258.1 | 347.4 | 438.9 | 532.2 |
| over the curve of Fig. 6 (p. 6), mm2 | 789 | 797 | 804 | 803 | 807 | 806 |

Fig. 6 gives `A_T` over its largest value, so the second row has to be constant. From 0.086 on it is, to 0.5 %; at 0.057 it is 1 % and at 0.029 2 % lower, where the curve itself is near the foot of the figure. The ring jumps to the inner edge of the seat at 0.193 of the diameter; the source says 0.198 (p. 6). An error of scale hardly touches `C_D`: the calculated flow and its `A_T` come from the same points.

*Assumptions, none of them stated by the source:*

- A step of 1 mm between seat and port at x = 10.4 to 11.4 is filled. It lies behind the throat, in choked flow.
- The stem is 4.5 in radius from x = 35 (at zero lift) on. The source does not give it. It is behind the throat too.
- The stem guide and the long outlet pipe are left out: the port ends at x = 140. Row K1 shows whether this decides anything.
- The cylinder ends at x = -60 with total pressure and total temperature on its whole section. The Mach number there is below 0.03.
- `T0` is 293 K ("room temperature", p. 3). It cancels in `C_D` but for the Reynolds number.
- Smooth, adiabatic walls. Roughness is not given.

## What the lifts span

The Reynolds number of the gap, on its width (1.44, 2.86 and 4.29 mm) and the sonic state, is 59 000, 116 000 and 174 000. At 0.057 the smallest ring lies behind the pressure tap and the tap sees subsonic flow; at 0.114 and 0.171 it lies ahead and the tap sees supersonic flow (p. 8). At 0.171 the ring has reached the leading edge of the seat (p. 6). These are the regimes that the source documents. **It names separation only as a possible cause and shows no bubble**, so this case does not prove where the flow separates.

**The three judged coefficients lie within 3 % of each other.** The flow triples from 2 to 6 mm, but nearly all of that is `A_T`. So V1 to V3 test the level of the coefficient and not its course over the lift.

That course shows below 2 mm: 0.735 +- 0.009 at 1 mm (266 kPa) and 0.5 to 0.58 at 0.5 mm. Row V7 calculates 1 mm and does not judge it, because 0.05 mm of lift is 5 % of the flow there. I expect 0.85 to 0.90, far above the measurement: two boundary layers take about 5 % and the contraction 5 to 10 %. An opening 0.15 mm smaller than stated would explain such a gap as well as a fault of the model would, and the source gives no means to tell.

## Two stages

**Stage 1, now: without friction.** The density-based solver (`solver.algorithm = "compressible"`) solves the Euler equations. This gives the contraction of the jet alone. Friction can only take flow away: a boundary layer over the 4 mm of the seat has a displacement thickness of about 0.017 mm on each wall (`1.72 L Re_L^-0.5`, `Re_L` = 160 000), so 2.4, 1.2 and 0.8 % of the gap. The result has to lie between the measured value and 1.

**Stage 2, after F-1503: with friction.** The pressure-based variable-density solver with k-omega SST. Without F-1503 rcfd has no turbulence in a gas of variable density, and stage 2 does not start. Laminar flow is no substitute at these Reynolds numbers. The settings of that solver for choked flow on tetrahedra (F-1623, F-1624 and F-1649 bear on them) go into an amendment before the first run of stage 2.

## The case

**Mesh.** Free tetrahedra by `build_mesh` from a closed surface file with 96 facets around, cut to a quarter by `symmetry` at y = 0 and z = 0. No mesh builder is used or written. The edge in the gap follows its width `s`:

| Mesh | Edge in the gap | 2 mm | 4 mm | 6 mm | Jet, to x = 35 | Port | Cylinder |
|---|---|---|---|---|---|---|---|
| coarse | s / 5.33 | 0.27 | 0.54 | 0.80 | 1.2 | 2.2 | 6 |
| medium | s / 8 | 0.18 | 0.36 | 0.54 | 0.8 | 1.5 | 4 |
| fine | s / 12 | 0.12 | 0.24 | 0.36 | 0.53 | 1.0 | 2.7 |

*Gap* is the ring r 17 to 22.5 between the two cones with 1 mm around it.

**Wall layers**, stage 2 only, on valve, seat, plate and port. The friction velocity on the seat is about 16 m/s (flat plate, `c_f = 0.0592 Re_L^-0.2`, 313 m/s), so 1 in y+ is 0.5 micrometres:

| Mesh | First height | Growth | Count | All layers | y+ of the first centre |
|---|---|---|---|---|---|
| coarse | 0.0060 mm | 1.36 | 9 | 0.25 mm | 6.2 |
| medium | 0.0040 mm | 1.24 | 13 | 0.26 mm | 4.2 |
| fine | 0.0027 mm | 1.16 | 19 | 0.27 mm | 2.8 |

They hold the boundary layer of the seat, about 0.13 mm. Stage 1 has no layers. For V7 the gap is only 0.74 mm wide: edge 0.14 mm, first height 0.0060 mm, growth 1.2, 9 layers, 0.12 mm in all.

**Gas.** Air, `gamma` 1.4, R 287 J/(kg K), Sutherland viscosity. Ends: total pressure of the table above and 293 K at the cylinder; 101 325 Pa at the port's end. Stage 2: turbulence intensity 1 % and a length scale of 1 mm at the inlet, my assumption; the gas is almost at rest there.

**Second order** in space for all equations of the flow in both stages, `k` and `omega` with their defaults. Stage 1: `hllc`, `rk_order` 2, limiter `minmod`, `cfl` 0.4.

**Settled:** the mass flow through the inlet changes by less than 1e-3 of itself over the last fifth of the run, and inlet and outlet agree to 0.5 %. A run that does not settle is reported and not judged, and its row is a miss.

**Evaluation.** `C_D = 4 m / m_ideal`, with the flow of the quarter and `A_T` of the table. The report `discharge_coefficient` refuses choked flow, so the test does the division itself.

## The limit

**3 % of the measured `C_D`.** Derivation: a calculation is of use if it can tell two ports apart. [W], p. 2, reports for a changed port a gain of 6 to 7 % in steady measurements (Decker 2013, not read by me). Half of the smaller number is 3 %, three times the uncertainty of the measurement. **That half is my choice.** The tolerance table leaves the limit of a measured case to the maintainer, so it is the open question below.

An answer of `C_D` = 1, flow without any loss, misses it at each lift: it is off by 8.8, 9.4 and 6.3 %. A constant 0.93 would meet it at all three ("What the lifts span").

## Checks

| Id | Stage | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | 1 | `C_D` without friction at 2, 4 and 6 mm is at most 1 | 1 | `rho u` is largest at the sonic state, so no flow through the ring exceeds `m_ideal` | 0.93 to 0.97 | 1.03 | code verification |
| E2 | 1 | the same is not below the measured value less its uncertainty | measured x 0.991 | [W], uncertainty above | 1 to 3 % above the measured value | 2 | validation |
| E3 | 1 | 4 mm, coarse against medium: change of `C_D` | 1 % | a third of the limit of V1 | 0.6 % | 1.7 | solution verification |
| V1 | 2 | 4 mm, fine: `C_D` against 0.914 | 3 % | "The limit" | 2 % | 1.5 | validation |
| V2 | 2 | 2 mm, medium: against 0.919 | 3 % | as V1 | 2 % | 1.5 | validation |
| V3 | 2 | 6 mm, medium: against 0.941 | 3 % | as V1 | 2 % | 1.5 | validation |
| V4 | 2 | 4 mm, medium against fine: change of `C_D` | 1 % | a third of the limit of V1 | 0.5 % | 2 | solution verification |
| V5 | 2 | coarse against medium at all lifts; the observed order at 4 mm where the three values fall in one direction | reported | none | 1 % | none | solution verification |
| V6 | 2 | `p0` over the wall pressure at the tap, mean over its 1 mm | reported beside Fig. 9; not judged: the pressure falls steeply there | [W], Fig. 9, p. 8 | within 10 % | none | validation (not judged) |
| V7 | 2 | 1 mm, coarse, 266 kPa: `C_D` beside 0.735 | reported, not judged: the setting of the lift decides it | [W], Fig. 10, p. 9 | 0.85 to 0.90 | none | validation (not judged) |
| K1 | 2 | 4 mm, medium, 130 kPa at the port's end: change of the mass flow | 0.5 % | choked flow does not depend on it ([W], p. 8); below the 0.7 % of the flow meter | 0.1 % | 5 | code verification |
| Q1 | both | every mesh: largest angle 85 degrees, share above 70 degrees at most 2 %, volume within 1 % of the exact quarter | as stated | ADR 1623, D5 | 80; 1 %; 0.5 % | 2 | solution verification |
| Q2 | 2 | area with full layers on the cones of valve and seat; mean y+ there | reported | none | 0.8; 3 to 6 | none | solution verification |
| C1 | both | the evaluation itself: `A_T` from the points at three lifts, and `C_D` of a made-up flow of `m_ideal` | 0.1 mm2; 1e-12 | this record; closed form | equal | exact | code verification |
| F1 | both | fast, not ignored: a very coarse mesh and a few steps on the whole path from the surface to `C_D` | ends, finite, patches as named | rule 7 | 1 minute | 2 | code verification |

**Mutation,** committed: the factor 4 of the quarter is left out; C1 must fail. **Planted, not committed:** the lift 0.5 mm too large with `A_T` of the right lift; V1 must miss, since the flow rises by about 13 %.

**Tests:** `crates/rcfd-cli/tests/valve_discharge_f1814.rs`, by the command line as a user does it. E, V, K and Q are ignored heavy records.

## Runs and cost

Each registered run is made once, on hosted machines, and stores its results as they come. Within a mesh study the coarse one goes first.

| Stage | Runs | Cells of a quarter, my estimate |
|---|---|---|
| 1 | 2 mm coarse; 4 mm coarse and medium; 6 mm medium: **4** | 0.15, 0.1, 0.2 and 0.2 million |
| 2 | 4 mm coarse, medium, fine; 2 mm coarse, medium; 6 mm coarse, medium; K1; V7: **9** | 0.12, 0.4, 1.3; 0.3, 0.9; 0.1, 0.3; 0.4; 0.6 million |

For the time I assume 5000 iterations of 6 s for a million cells: about 37 hours for stage 2, the fine run alone about 11, longer than a hosted job. It is split by a restart; that a restart of this solver gives the same bits with turbulence is checked before it is used. Stage 1: 10 to 20 hours, very uncertain, since its time step is the same in all cells. The coarse run of each stage corrects these numbers.

## Decision rule

- **Done:** E1 to E3, V1 to V4, K1, Q1 and C1 hold and the reported rows are there.
- **Partial:** stage 1 is complete and stage 2 not; or a run does not end or settle; or V1 holds and another row misses. A miss of V2 alone by up to 2.5 points is stated with the unknown setting of the lift beside it and stays a miss.
- **A miss of V1** on settled runs with V4 held is a miss of the model and is recorded as such. No limit, lift, pressure or dimension is changed after it.
- If E1 or E3 misses, stage 2 waits until the cause is known.

## Not covered

Subsonic flow through the valve: the source gives no coefficient for it. The course of the coefficient below 2 mm, as a validation. Lifts above 0.171 of the diameter. Flow from the port into the cylinder. A moving valve, two valves, curved ports, heat transfer, and the place of separation.

## Other sources

| Source | Result |
|---|---|
| A. M. Y. A. Ahmed, PhD thesis, Imperial College (enlarged axisymmetric valve and port) | not read: on 2027-01-01 the host answered with a test for humans |
| P. M. Winroth, thesis, KTH, diva2:1078357 | not read: HTTP 403 |
| NACA reports 19930081967 and 19930081426 | not read: no connection to the host |

By its abstract, as the lead gave it, the first would show separation by lift. If it becomes readable, it is the better source for that question, and a case of its own.

## Open questions for the maintainer

1. The limit of V1 to V3. (a) 3 %, as derived above; (b) 2 %, about twice the uncertainty of the measurement, which the unknown setting of the lift alone can use up at 2 mm; (c) 5 %, which comes close to the 6.3 % of a flow without any loss at 6 mm. Recommended: (a).

## For the lead: roadmap entries

> F-1814, title: The mass flow through a poppet valve at three lifts, compared with measured discharge coefficients. Deps: F-1499, F-1503, F-1523. Acceptance: Every limit not stated here is registered in the ADR before the run. Choked steady air flow through a round valve with published dimensions and measured discharge coefficients is calculated on free tetrahedra, first without friction and then with k-omega SST and wall layers, at three lifts and on three cell sizes at one of them. The discharge coefficient is compared with the measured one by a limit registered before the run; each miss is reported.

> Proposed status: todo.

> Note: ADR 1870, 2027-01-01, registered: the discharge coefficient of a poppet valve at lifts of 2, 4 and 6 mm against Winroth, Ford and Alfredsson 2018 (CC BY 4.0), limit 3 %. Stage 1 without friction can start now; stage 2 with k-omega SST waits for F-1503. No run yet.

## Amendment 1 (2027-01-02, before any code and any run): settings of stage 2

F-1503 reached main on this day (pull request 1572), so k-omega SST exists in a gas of variable density. Its item is partial: its heat transfer is not compared with measurements ([case schema](../case-schema.md)). The walls here are adiabatic. No check, limit, lift or decision changes.

- **Solver:** `solver.algorithm = "simplec"`, `fluid.density = "ideal_gas"`, `fluid.mode = "compressible"`, `turbulence.model = "k_omega_sst"`. `linear_upwind` for velocity and density with `linear_upwind_limiter = "barth_jespersen"` (F-1649); `k` and `omega` at their defaults.
- **Closing each cell:** `fluid.pressure_upwind = "flux"` (F-1624), `fluid.convective_diagonal = "kept"` with `solver.simplec_boundary_compensation = true` (F-1623). The jet widens suddenly behind the seat, the case those keys are for.
- **Energy:** `energy.viscous_heating = true`, adiabatic walls.
- **Inlet:** `inlet = "stagnation"`, which asks for `turbulence_spec = "values"`. 1 % and 1 mm at 5.6 m/s, the speed in the cylinder at 4 mm, give `k` = 4.7e-3 m2/s2 and `omega` = 125 1/s (`sqrt(k) / (0.09^0.25 L)`). The same values are used at all lifts.
- **Outlet:** the registered pressure from the start. If the coarse 4 mm run does not settle so, one further attempt starts at 200 kPa and goes down to the registered pressure in three parts, each continued from the last. Only the end state is judged, and the record names the way that was taken. What works there is used for all other runs.
- **Not known before the first run:** whether this solver settles a choked flow on tetrahedra with wall layers; what an iteration costs with SST, so the hours above stay a guess; and whether a run continued from its checkpoint gives the same bits with SST in this gas. The last is checked on a small case before the fine run is split.

Stage 1 comes first, as registered: a miss of E1 or E3 holds stage 2.

## Amendment 2 (2027-01-02, before any run): how the mesh is made, sizes that fit one hosted job, the end of a run

No limit, lift, pressure or dimension changes. The limit of V1 to V3 is still the maintainer's open question; until it is answered no run is made that gives a `C_D`.

**The mesh.** `build-mesh` on main has neither sizes inside the volume, nor wall layers, nor `symmetry`. So the test calls the library that lies under it, `rcfd_mesh::surface_volume::volume_mesh`, and runs the finished mesh by the command line. The prism layers come from F-1749 and F-1788 (ADR 1805, ADR 1844; pull request 1850, open today). **This item cannot go to main before that one.** Three things differ from the text above:

- The quarter is not cut out of the whole. The closed surface of the quarter is made directly, 24 facets around, with the planes y = 0 and z = 0 as regions of their own.
- Every wall has the layers, also rod, stem and cylinder: they end cleanly only on a plane or on another wall with layers. Where there is no room they are thinner or stop; the mesh is then made all the same, and every such place is reported.
- The upper end of the valve's cone is where it touches the seat at zero lift, x = 5.593 instead of the rounded 5.59, and the lower end follows at 3.480. With the rounded numbers the ring is 0.2 mm2 larger than the registered one; with these it is the registered one to 0.05.

**Sizes.** No run may take longer than one hosted job (5 hours), and none is split; so the check of a continued run in amendment 1 falls away. The ratio of the edges of two neighbouring meshes is now **1.31 instead of 1.5**, the same everywhere, which is 2.25 in cells. The coarse mesh stays as registered.

| Mesh | Edge in the gap | 2 mm | 4 mm | 6 mm | Jet | Port | Cylinder | First height | Growth | Count | All layers |
|---|---|---|---|---|---|---|---|---|---|---|---|
| coarse | s / 5.33 | 0.27 | 0.54 | 0.80 | 1.2 | 2.2 | 6 | 0.0060 | 1.36 | 9 | 0.25 |
| medium | s / 6.98 | 0.21 | 0.41 | 0.61 | 0.92 | 1.7 | 4.6 | 0.0046 | 1.25 | 12 | 0.25 |
| fine (4 mm) | s / 9.15 | none | 0.31 | none | 0.70 | 1.3 | 3.5 | 0.0035 | 1.18 | 16 | 0.25 |

These are **provisional**. The time of an iteration is measured first, on the coarse mesh at 4 mm with the settings of stage 2. That run prints seconds and cells, and neither the flow nor the coefficient. Then an amendment fixes the sizes by this rule: the largest mesh has to end 5000 iterations in 4 hours. If it does not, all meshes get coarser together and the ratio stays.

**What the smaller ratio costs.** The error band of the finer mesh is `1.25 d / (1.31^p - 1)`, with `d` the change between the two meshes and `p` the order. At the limit of V4, `d` = 1 %, it is 1.7 % for second order and **4.0 % for first order, more than the 3 % of V1**. With the ratio of 1.5 it would have been 1.0 and 2.5 %. So V4 alone no longer carries V1, and a row is added:

| Id | Stage | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V8 | 2 | 4 mm: the band above, with the order of the three meshes held between 1 and 2, and 1 if they give none | 3 % | not wider than the limit of V1 | 1.5 % | 2 | solution verification |
| Q3 | 2 | every mesh: share of the area with the full count of layers, on the cones of valve and seat | 90 % | my choice; the layers need 0.25 mm of a gap of 1.44 mm, and 0.12 of 0.74 in V7 | 99 % | 1.1 | solution verification |

If V8 misses, V1 is not decided, whichever way it falls, and the item is partial. At 2 and 6 mm there are two meshes and no order. First order is assumed there and the band is reported: V2 and V3 then say only as much as it allows.

**End of a run.** `[convergence.<name>]` on the mass flow of inlet and of outlet, each `type = "window_range"`, `relative = true`, 1e-3 over 1500 iterations, `stop_when = "all"`; the residual targets are set to 1e-12 so that they never end a run. This replaces "over the last fifth of the run". A residual can stand still for ever through the limiter while the flow is steady (ADR 1864, addendum 29). `solver.min_iterations` is 3000, not the 6000 used there, because 6000 iterations may not fit the job. Inlet and outlet still have to agree to 0.5 %. Stage 1 has the same rule on the outlet, over 1500 of its steps; whether that is long enough for its short global time step is looked at in its first run, and corrected by amendment before any other.

**Known risk for stage 2.** The two settings that made flow on layered tetrahedra settle in ADR 1844, `linear_upwind_gradient = "point_neighbours"` and `velocity_correction = "face_flux"`, are refused for a gas of variable density. The run may therefore not settle, or not hold at all.

**The setting of the lift is not known.** The two theses that may state it cannot be read from here, and this item does not wait for them. A miss at 2 mm is read with that beside it, as the decision rule says.

## Addendum 1 (2027-01-02): the coarse mesh is built, and the start of stage 2 does not hold

Hosted runs on `gate/f1814`, Ubuntu. No flow or coefficient was printed, and no registered run was made.

- **Run 53227429730: no mesh.** The test wound both symmetry planes in the same direction; one has to face the other way. Corrected, and row C2 added: the surface is closed, turned alike and holds the quarter to 0.2 % at all four lifts (found: 0.07 %).
- **Run 53233154946: C1, C2 and the mesh at 4 mm, coarse, pass; F1 fails.** The fault of the mutation patch is caught.

| Coarse mesh at 4 mm | Found | Limit |
|---|---|---|
| Cells | **308 388** (178 986 tetrahedra, 129 402 in layers) | none; expected 120 000 |
| Largest angle | 84.3 degrees | 85 (Q1) |
| Share of faces above 70 degrees | 0.06 % | 2 % (Q1) |
| Volume over the exact quarter | 0.998 | within 1 % (Q1) |
| Area with the full count of layers, on the cones of valve and seat | 100 % | 90 % (Q3) |
| Height of the first cell there | 0.0060 mm | as asked |
| Time to build | 254 s, second try | none |

**The sizes of amendment 2 do not stand.** With the ratio 1.31 the medium mesh would have about 0.7 and the fine one about 1.6 million cells. For about 0.12, 0.27 and 0.6 million all edges have to grow by about 1.4. They are fixed only after the time of an iteration is known.

**F1 fails in stage 2.** Ten steps of stage 1 run through on a mesh of 37 774 cells. Stage 2 runs away at its first iteration, at the outlet (6.9e6 m/s), and ends at the third. The start was mine and not registered: gas at rest at the total pressure, with the registered 101 325 Pa at the outlet. The schema warns of just that start. The choked nozzle of ADR 0005 (a2) converges in this solver with a start at 0.98 of the total pressure that goes down to the exit pressure in 40 parts of 100 iterations, with relaxation 0.7, 0.5 and 0.7. The fallback of amendment 1, 200 kPa and three parts, is far bolder than that. The way of starting has to be found, on the mesh of F1 and without looking at the flow, before the time of an iteration can be measured.

## Amendment 3 (2027-01-02, before any run that gives a coefficient): the start of stage 2

**Every run of stage 2 starts with 100 m/s along the axis,** at the total pressure and 293 K, with the registered outlet pressure from the first iteration, and has relaxation `alpha_u` 0.5, `alpha_p` 0.3 and `energy.relax` 0.5. No limit changes.

**The mesh is not the cause of the runaway in addendum 1.** The same settings without turbulence run away in the same way on the regular mesh of `nozzle_2d` (120 x 24 cells, throat 3 mm, the pressures of the valve): 3.5e6 m/s at the first iteration beside the outlet. Without flow the diagonal of the momentum equation is almost empty, and a pressure step gives a speed without bound. Small runs on that mesh, wall without slip unless stated:

| Start | Relaxation | Result |
|---|---|---|
| at rest, total or outlet pressure | default | out of range at iteration 1 |
| at rest, upwind for all | default | the same |
| at rest | 0.5, 0.3, 0.5 | out of range at iteration 1 |
| 100 m/s | default | out of range at 64 |
| 100 m/s | 0.7, 0.5, 0.7 | out of range at 454 |
| **100 m/s** | **0.5, 0.3, 0.5** | holds 3000; flow in 9.475e-4 kg/s, 9.48e-4 by the formula for choked flow; the flow out still swings by 1.4 % |
| the same, wall with slip | 0.5, 0.3, 0.5 | holds; 9.482e-4, moves by 4e-5 of itself |
| the same, wall with slip, `convective_diagonal = "net"` | 0.5, 0.3, 0.5 | out of range at 295 |
| the same, upwind for all | 0.5, 0.3, 0.5 | settles to 1e-14; flow 1.9 % too large |

So `kept` is needed, as amendment 1 has it. First order settles best, but its error is two thirds of the limit; it is not taken. **A risk stays:** behind the shock the flow along a wall may swing, and then the outlet does not meet the rule of 1e-3. That would be a miss by "Settled" and is not hidden by looking at the inlet alone.

F1 asks for exit code 5, for no value out of range, and for bounded flows and tap pressure. A new ignored test runs the same mesh for 1500 iterations, since two of the starts above broke only late.

## Addendum 2 (2027-01-02): who will meet the runaway from rest

Gas at rest, a total pressure at one end and a much lower pressure at the other is the first thing a user of this solver will try, and it runs away at the first iteration on a regular mesh too, with the default relaxation and with a lower one. It is a fault of the start in this solver and not of this case. F-1839 (ADR 1895, on its branch) lets the warning name the start at rest and `initial.velocity`. It does not cure the runaway.

## Amendment 4 (2027-01-02, before any run that gives a coefficient): the start follows the walls

**The start of amendment 3 does not hold on the valve.** Run 53237498639: C1 and C2 pass and the planted fault is caught, but F1 and the run of 1500 iterations leave the range at the first iteration (density 1.9e4 kg/m3) and end at the fourth. **Amendment 3 concluded wrongly that the mesh plays no part.** What it had shown is that a start at rest runs away on a regular mesh too. From that it took that a start that holds on the nozzle holds on the valve. It does not follow: the walls of the nozzle lie along the flow of 100 m/s, and those of the valve lie across it in several places, with first cells of 0.05 mm. The nozzle had neither, so it could not show this fault.

**The likely cause is a wall across the start.** The cell is at x 2.88 mm, r 21.67 mm, in the first layer (0.05 mm) in front of the ring face of the plate at x 2.90 mm, which 100 m/s along the axis meets head on. The nozzle does the same when its start points at its wall. Laminar, relaxation 0.5, 0.3, 0.5:

| Start | Cells across | Result |
|---|---|---|
| 100 m/s along the duct | 24, 120 | holds 50, holds 400 |
| 100 m/s across, at the wall | 24 | density out of range at iteration 3 |
| 100 m/s across, at the wall | 120 | density out of range at iteration 1, ends at 8 |
| 10 m/s across, at the wall | 24, 120 | holds 50, holds 20 |
| at rest, then along the duct up to 100 m/s before the outlet | 24, 120 | holds 2000, holds 400 |

**Every run of stage 2 now starts at rest up to x = 40 mm, and from there the speed along the axis grows evenly to 100 m/s at x = 100 mm.** There the port is a straight ring, so no wall lies across. Pressure, temperature, outlet and relaxation stay as in amendment 3. No limit changes.

Shown on the valve only when F1 and the run of 1500 iterations pass.

**Tried on the valve itself before the next hosted run.** Lift 4 mm, 38 092 tetrahedra without layers, made from the same surface with `project build-mesh --family surface` (size 6 mm, 0.8 mm at the least). Settings of stage 2 with k-omega SST, without any report of a flow:

| Start | Result |
|---|---|
| at rest (amendment 2) | speed out of range at iteration 2, at the outlet; ends at 3 |
| 100 m/s everywhere (amendment 3) | density out of range at iteration 1, at x 2.87 mm, r 21.87 mm, in front of the same ring face; ends at 3 |
| this amendment | holds 100 iterations, nothing out of range |

Not shown by it: the layers, and anything after iteration 100.

## Addendum 3 (2027-01-02): the start of amendment 4 does not hold on the mesh with layers

Run 53245743338: C1, C2, clippy and the planted fault pass. F1 and the run of 1500 iterations fail: density out of range at iteration 6, k at 8 (exit 6). No coefficient was read or printed.

**It is not the machine.** The mesh of that run, loaded here, leaves the range at the same iteration in the same cell. The mesh on which the start held 100 iterations was another one, without layers:

| | With layers (F1) | Without layers (amendment 4) |
|---|---|---|
| Cells | 37 774 | 38 092 |
| Largest angle | 84.3 | 77.1 |
| Inner faces above 70 degrees | 383 | 42 |
| Largest volume ratio of two neighbours | 117 | 28 |
| Inner faces with a ratio above 10; 30; 100 | 1531; 50; 3 | 38; 0; 0 |

**Where.** The first cell out of range is the outermost prism at the chamfer of the plate, x -0.16 mm, r 25.5 mm; the volumes of it and of the tetrahedron beside it differ 17 times. Other starts left the range first at x -1.4 and -1.5 mm, r 21.6 to 21.9 mm, in tetrahedra among the faces with the largest ratios (the ten largest all lie at x -5.7 to -1.2 mm, r 19.3 to 22.4 mm, in front of the gap). The cells that fail are not themselves the worst of the mesh.

**What was tried on that mesh,** at most 100 iterations, one change at a time: laminar, 10 and 30 m/s, and an outlet at 200 and 260 kPa leave the range at iteration 4 to 6. First order for the velocity alone fails at 3, for the density alone at 4; for both it holds 100. `alpha_p` 0.1 alone fails at 6, and relaxation 0.3, 0.1, 0.3 at 77, both first **at the outlet** (x 139 to 140 mm), 0.3 among ordinary prisms with ratios of 1.1 to 1.3.

So turbulence, speed and outlet pressure of the start do not decide it. There are two weak places, in front of the gap and at the outlet. The jumps in cell size may explain the first and cannot explain the second. Neither is shown: a mesh with layers and without such jumps has to be tried first.

## Amendment 5 (2027-01-02, before any further mesh and any stage run): a limit on the jump from cell to cell

**Q4, new: the volumes of two neighbouring cells differ by at most 10 times,** at every inner face of every stage mesh. Without it there is no stage run on that mesh. No other limit changes.

**Why 10.** Free cells whose edges grow by 1.3 from one to the next differ 2.2 times in volume, and by 1.5, already coarse, 3.4 times; the scatter of a free mesh comes on top. Above 10 the edges of neighbours differ more than 2.15 times, which no grading asks for. The limit is not taken from a run that held.

**What it asks at the edge of the layers.** A prism of height `h` under a tetrahedron, both with edge `a`, gives a ratio of `0.27 a / h`. So `a` may be at most 37 times the last layer. By calculation with the registered sizes of amendment 2:

| Mesh | Last layer, mm | Gap | Jet | Port | Cylinder |
|---|---|---|---|---|---|
| coarse | 0.070 | 2.1 | 4.7 | 8.5 | **23** |
| medium | 0.054 | 2.1 | 4.7 | 8.5 | **23** |
| fine | 0.042 | 2.0 | 4.5 | 8.3 | **23** |
| F1 | 0.085 | 4.2 | 8.4 | **14** | **39** |

So the registered meshes would miss Q4 at the wall of the cylinder by this alone. Besides, the sizes lie in boxes beside each other, 0.54 mm at the gap next to 6 mm in the cylinder, with nothing between. The sizes have to be graded in steps, and the layers of the cylinder or its size have to change. The new sizes are registered by an amendment of their own before the first stage run, together with the largest ratio measured on each mesh.

## Addendum 4 (2027-01-02): what goes cold first, and a mesh on which the start holds

At most 100 iterations each, with the settings of stage 2, without any report of a flow and without a coefficient.

**No gas comes back in through the outlet at the start.** With the start of amendment 4 on the mesh of run 53245743338, 0 of 80 cells at the outlet flow back in over iterations 1 to 5, at 249 to 296 K. With `alpha_p` 0.1 alone some do from iteration 4 in the samples taken (2, 4, 5), after cells inside had reached the floor of 1 K at 2.

**The first cold cells are too fast, and the energy equation is not at fault.** A steady run carries the total enthalpy and takes `T = T0 - u^2 / (2 cp)`. After iteration 1 the coldest cell has 40.2 K and a speed worth 252.8 K, together 293.0 K; over the whole mesh the sum is 292.5 to 298.4 K. The six coldest cells are tetrahedra at rest at the start, with a pressure within 1 % of that of the start, all between x -0.4 and 5.1 mm, in the gap and close to it. There is no pressure work in a steady run. With nothing flowing, the diagonal of the momentum equation is almost empty, as amendment 3 says for the outlet.

| Mesh | Start | Coldest at 1; 2 | Result |
|---|---|---|---|
| F1, largest ratio 117 | amendment 4 | 40 K; 1 K | out of range at 6 |
| F1 | the same and 100 m/s through the gap along the seat | 1 K; 1 K | out of range at 3, beside the plate's ring face, at the edge of the flow |
| graded, largest ratio 46 | amendment 4 | 93 K; 168 K | **holds 100** |
| graded | with flow in the gap | 63 K; not looked at | **holds 100** |

The graded mesh has 91 314 cells, 5 layers and a last layer of 0.25 mm. So flow in the gap is not what decides, and the start of amendment 4 stays. The graded mesh differs from F1 in the jumps and also in the number of cells and the height of the layers; which of them cures it is not separated.

## Amendment 6 (2027-01-02, before any further mesh and any stage run): sizes graded in space

- **In the gas** the wanted edge was a function of x alone, so that 6 mm was allowed right in front of the gap. It now grows from the gap, the jet and the port by 0.25 of the distance from there, in every direction, up to the edge in the cylinder. On the surface the same 0.25 holds.
- **On the surface** outside gap and jet the edge is 2.0 mm on the coarse mesh in place of 2.2 in the port and 6 on the cylinder, so that it fits the last layer (ratio 7.8 by the formula of amendment 5). Inside the cylinder it stays 6.
- **F1** has edges of 1.3, 2.6, 3.0 and 12 mm, 3.0 on the surface, and 5 layers of 0.05 mm growing by 1.5.
- The gap, the jet, the layers of the stage meshes and the ratio of 1.31 between meshes stay. The sizes stay provisional until the time of an iteration is known, as amendment 2 says.

One hosted run builds and measures, and calculates no flow: the coarse and the medium mesh at 4 mm and that of F1 against Q1, Q3 and Q4, and the coarse one of amendment 2 for comparison. A mesh that misses Q4 is not used for a stage, and the limit stays.

## Amendment 7 (2027-01-02, before any mesh of amendment 6 and any stage run): the mesh at 1 mm

Run 53261752935 built no mesh: the test did not compile, since the mesh of V7 sets its sizes itself and had not been given the edge on the walls that amendment 6 brought in. With its layers (growth 1.2, the last 0.026 mm) it would also miss Q4 by the formula of amendment 5: 13 in the jet and 21 on the walls. It now has a growth of 1.3, 9 layers and 0.19 mm in all, the last 0.049 mm, and 1.5 mm in the port and on the walls: 6.7 and 8.3. In the gap of 0.74 mm that leaves 0.36 mm between the layers, where it was 0.49. V7 stays a reported row, without a limit on the coefficient.
