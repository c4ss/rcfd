# ADR 1586: F-1449 registration: why the pitching section takes less lift and damping than Theodorsen

Status: **REGISTERED 2026-12-26, written before any code of F-1449 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1449-theodorsen-causes.md` ([the brief](briefs/f1449-theodorsen-causes.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1449-theodorsen-causes`, stacked on `f1055-theodorsen` at 3690267eb. Hosted runs only, at most 12 job hours; the estimate is 8.

Size (agent): done; 0; 1; 0; 91954

## Acceptance, by clause (numbered here)

- **B1** A prediction is registered before each series.
- **B2** One change at a time: how much of the difference in lift and `Xi` comes from the tail, the thickness, the Reynolds number and the domain.
- **B3** Whether what is left goes to zero; an extrapolation only where at least three values lie on a line that was predicted, else "not shown".
- **B4** A flow without viscosity on slip walls, if the solver can do it, with what a sharp and a round tail do said beforehand.
- **B5** One table for a user.

## What ADR 1576 measured at `k = 0.5` (lift; `Xi`, against the closed form)

Round tail `d = 0.02`, 4.3 percent thick, Re 4e4: -14.8 %; -24.5 %. `d = 0.005`, 3.0 percent thick: -9.3 %; -15.6 %. The same at Re 1.6e5: -7.1 %; -10.8 %. Half the domain at `k = 0.2`: -1.4 %; -2.6 %. ADR 1576 changed tail and thickness together in both of its tail runs. That is a fault of its design and is not repeated here.

## Design

- **D1, the base.** The section of ADR 1576 with `d = 0`: the circle passes through the critical point of the map, so the tail is a **cusp**, with no radius at all. The mesh has a point on it. Thickness 4.285 percent as before (`e = 0.034124`), Re 4e4, outer radius 100 (50 half chords), `k = 0.5`, 64 steps, second-order step, 5 cycles, 0.5 degrees.
- **D2, one change at a time.** Each series changes one number of the base; the thickness is held when the tail changes, by solving for `e` (0.030704 at `d = 0.005`, 0.027220 at 0.01, 0.02 at 0.02). When radius or first cell change, the number of radial cells changes with them (102, 112, 123) so that the growth, 1.0687, and the mesh near the wall stay.
- **D3, without viscosity.** The product's slip walls have no wall velocity normal to themselves, and the test needs one. The boundary condition is a public trait, so the test brings its own: the normal velocity of the wall, the tangential velocity of the cell. Viscosity 1e-12. Central convection has nothing to damp its shortest waves there, so these runs use second-order upwind (`LinearUpwind`), and one viscous run with that scheme (C1) shows what the scheme alone does.
- **D4, what a tail does without viscosity.** Smooth flow without viscosity has no unique circulation. On the cusp every other circulation than Kutta's asks for an infinite velocity; the dissipation of any scheme forbids it, and the wake forms. So the sharp tail must give the closed form, but for thickness and domain. On a round tail nothing in the equations picks the circulation. What comes out is set by the dissipation of the mesh and is **not a property of the flow**: S2 is recorded for that and used for no correction.
- **D5, trial runs.** As D7 of ADR 1576: stability, residuals, times and differences between iteration counts for the cusp and the slip wall, no force and no comparison. They may set the outer iterations and the base run. What they choose is an amendment before the first registered run. If the slip runs cannot be made stable, B4 is reported as not possible with the reason.
- **D6.** No product code changes.

## Series and predictions (difference of the lift amplitude; of `Xi`; `k = 0.5` unless said)

| Id | Series | Prediction | Refuted when |
| --- | --- | --- | --- |
| T | tail: `d` = 0, 0.005, 0.01, 0.02 (the last from ADR 1576) | a straight line in `d`: -7.5 % at the cusp, -3.7 points per 0.01; `Xi` -12.6 %, -5.9 points per 0.01 | a value is more than 0.5 points (`Xi` 1) off the least-squares line, or the cusp is not nearer to the closed form than `d = 0.02` |
| R | Re 1e4, 4e4, 1.6e5 (first cell halved) | a line in `Re^(-3/8)`, the loss at a sharp tail in laminar flow (triple deck): -11.2, -7.5, -5.3 %; `Xi` -20.7, -12.6, -7.8 % | as T, or `Re^(-1/2)` fits with half the residual or less |
| D | outer radius 25, 50, 100 half chords | a line in `1/R`: 25 costs 1.4 points, 100 gives 0.7; `Xi` 2.6 and 1.3 | as T |
| H | thickness 2.14, 4.29, 8.57 % | small: without viscosity the lift rises by 0.77 of the thickness, with it the thicker layer takes some back; less than 5 points between the ends | more than 5 points |
| S1 | cusp, no viscosity, `k` = 0.2, 0.5, 1 | thickness +3.3 %, domain -1.4 %: lift +2 %, `Xi` within 5 % | lift or `Xi` more than 5 % off the closed form: then it is **not** viscosity that is left, but the method or the mesh at the tail |
| S2 | round tail `d = 0.02`, no viscosity | lift more than 5 points below S1, and not to be trusted (D4) | within 2 points of S1: then the scheme fixes the circulation at a round tail as an edge does, and the tail costs lift only together with viscosity |
| S3 | cusp, 8.57 % thick, no viscosity | lift +3.3 points on S1 | not between +1.5 and +5 |
| C1 | base with second-order upwind | within 1 point of the base | more: the slip runs then carry that error |
| Z | closure: the limit of R against S1, both at 4.29 % and the same domain | equal within 3 points. My own numbers above give -2.1 % and +1.9 %, 4 apart, so **I expect a miss here or a power other than 3/8** | more than 3 points |

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | B1 to B3 | T, R, D: distance from the least-squares line in the predicted variable, lift; `Xi` | `<= 0.5`; `<= 1` point | a tenth of the limits of ADR 1576, twice that for `Xi` | 0.3; 0.6 | 1.7 | solution verification |
| P2 | B3 | the limit of a series is stated only when P1 is met with three values or more and the slope has the predicted sign; the interval is the largest and least limit over all pairs of its points | stated or "not shown" | the brief | - | - | solution verification |
| P3 | B4 | S1 at `k = 0.5` | `<= 5 %` in lift and `Xi` | table above | 2 %; 3 % | 2 | solution verification |
| P4 | B2 | base with 1.5 times the cells; base with twice the outer iterations | `<= 1.5` points of lift; `<= 0.5` | V5 and I1 of ADR 1576 | 1; 0.1 | 1.5; 5 | solution verification |
| P5 | B2 | work of the faces, every run (X2 of ADR 1576) | `<= 1e-2` | X2 of ADR 1576 | 2e-4 | 50 | code verification |
| P6 | B5 | cusp at `k` = 0.2 and 1 for the three Reynolds numbers: the table for the user | recorded | the brief | - | - | solution verification |
| N1 | B4 | fast, in every pull request: the slip condition on a cylinder that moves at a constant speed through fluid at rest, against the same cylinder at rest in a stream: pressure force and flux through the wall | force `<= 1e-6` of `rho U^2 D`; flux `<= 1e-12` | same flow in two frames; the mesh moves with the cylinder | 1e-8; 1e-15 | 100; 1e3 | code verification |
| Q | - | clippy, format, mutation patches apply, `studio_counts.py`, `process_report.py --check`, the proposal check | pass | rules 3, 7, 9, 16 | pass | exact | unchanged default output |

P1 to P6 are ignored records, run once on Linux. N1 runs on Windows and Linux. **Mutation**: the pressure gradient of a moving wall loses its sign in `set_follow_conditions_bdf2`; caught by F1 of ADR 1576 or by N1, on both systems. The planted fault of ADR 1576 stays.

## Decision

**Done** when every series of the table has been run as registered and each prediction is reported as met or refuted, the shares are given with what is and is not shown, and N1 and the mutation hold. A refuted prediction is a result, not a miss of the item. The limits of F-1055 are not judged again and its status does not change.

## Not covered

Turbulent flow, a mean angle, amplitudes above 0.5 degrees, cambered or cut-off tails, compressibility, any claim on flutter outside the runs, the slip wall as a function of the product.

## Open questions for the maintainer

None before the work.

## Amendment 1 (2026-12-26, before any registered run): the slip wall

Trial runs 51926907212, 51927904101 and 51927994239 (Linux, 0.5 job hours) printed no force. N1 was run with them.

- **The first slip wall of this test blew up at once in every setting that was reached** (eleven: scheme, viscosity, step, correctors, relaxation). Cause: `pressure::pressure_bc` takes a wall face for impermeable only if the implicit coefficient of its velocity is zero, which on a slip face holds only along an axis. Else the pressure drives a flux through the wall. The wall of the test now enters explicitly, with a zero coefficient; without viscosity the implicit part does nothing. Since then the flow runs, and N1 is met (1.4e-13; 3.7e-15).
- This is the known fault of oblique slip faces (F-1333). Main has an opt-in for PISO and PIMPLE that closes them, `PimpleSettings::implicit_symmetry` of ADR 1573, which names curved patches, deforming meshes and BDF2 as not run. The lead asked for the product's `SlipWall` with it in the series, and for a control on the curved wall.
- **The product's wall cannot carry the series, by its definition:** `SlipWall` projects the normal part of the wall's velocity out, so a wall that moves across itself passes no velocity on to the fluid; and the setting refuses the consistent correctors, which all runs here use. K3 shows the first; the second is an assertion in the code. So the series keep the wall of the test.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | B4 | the ellipse of N1 at rest in the stream, shear-free `SlipWall`, second-order upwind, Euler, 60 steps of 0.02, 20 outer iterations, consistent correctors off, component diagonal on, `implicit_symmetry` off | stops by the divergence guard | the trials | within 20 steps | - | code verification |
| K2 | B4 | the same with the setting on; largest difference of a face force from the wall of this test, in the largest face force | runs to the end; `<= 1e-2` | one equation, two forms of the wall; second order in the lag | 1e-4 | 100 | code verification |
| K3 | B4 | `SlipWall` with the wall velocity (0, 1, 0) on the section: normal velocity on a face over that of the wall | `<= 1e-9` | the projection | 1e-16 | 1e7 | code verification |

K1 to K3 run in every pull request.

Outer iterations: 40 for the cusp at `k = 0.2` and 0.5, since 20 against 40 changes the force by about 0.5 percent of its unsteady part; 20 at `k = 1` and for the base state.

## Amendment 2 (2026-12-26, before the first run without viscosity): the mesh at the cusp

Trials 51929901942 and 51931676146 (Linux, 0.9 job hours) printed no force. On the mesh of the viscous runs the cusp without viscosity diverges, with half the cells around it at once. Its wall cells there are up to a hundred times longer than high. The thin first cell is for a boundary layer, which a slip wall does not have. With a first cell as high as it is long (0.0254 for 256 cells around, 85 outward) the cells stay square into the cusp, and every tail runs, up to a Courant number of 589.

- Series S uses this mesh, 40 outer iterations (20 at `k = 1` and for the base state), and at `k = 0.2` the middle mesh of P7, whose Courant number is lower.
- **P7** (B4, solution verification): S1 at `k = 0.5` on 128, 192 and 256 cells around, all square at the wall. Between the two finer ones the lift changes by `<= 1` point and `Xi` by `<= 2`; source: a fifth of the limit of P3 and twice that; estimate 0.4 and 0.8. The coarse one is recorded.
- S2 gets a second tail, `d = 0.005`, recorded: if D4 is right, the lift does not go to that of the cusp in an orderly way as the tail gets thinner on one mesh.

K1 to K3 and N1 were run with these trials (Linux): without the setting the product's slip wall stops in its first step; with it the run ends and agrees with the wall of this test to 6.9e-13; K3 1.4e-15. All met. The Windows run follows with the mutation.

## Amendment 3 (2026-12-26, before any run with a fault)

The registered mutation (sign of the wall's pressure gradient) may pass unseen: N1 moves at a constant speed, where that gradient is zero, and in F1 it acts over a cell of 0.004 only. It is run and reported. A second fault is added and committed as the mutation patch: in `set_follow_conditions_bdf2` the flux through the wall loses its older time level. At a constant speed that makes the wall move half as fast again, which N1 must see (limit 1e-6).

## Amendment 4 (2026-12-26, after the first half of the viscous series, before this run)

In the hosted run 51931756463 the cusp at Re 1.6e5 and `k = 0.2` gave `Xi` 12.0 % **above** the closed form, against the trend of every other value, and its last two cycles differ by 2.0e-2 where the others have at most 2.3e-3. **U1**: the same run over 12 cycles, `Xi` of every cycle printed. Prediction: it does not settle; the flow at the rear sheds by itself at this Reynolds number, which 5 cycles do not average out. Refuted if the last three cycles are within 1 percent of each other. Recorded, no limit; clause B5. 1 job hour.

## Results (2026-12-26, hosted runs, Linux; the fast tests and the faults on Windows too)

Runs: 51931756463 (viscous series, on c61913130), 51936298938 (without viscosity, faults, on 1649d2948), 51964227904 (U1, on 798b655c5). All values are differences from the closed form at 64 steps per cycle, lift amplitude; `Xi`.

**The predictions**

| Id | Measured, `k = 0.5` | Prediction | |
| --- | --- | --- | --- |
| T | `d` = 0: -8.87; -14.97 %. 0.005: -10.47; -17.60 %. 0.01: -12.00; -20.04 %. 0.02: -14.80; -24.46 % | line; -7.5 % at the cusp, -3.7 points per 0.01 | **line met** (0.10; 0.19 points off); the slope is -3.0 (`Xi` -4.7), the cusp 1.4 points lower than said |
| R | Re 1e4: -11.97; -23.28 %. 4e4: -8.87; -14.97 %. 1.6e5: -6.00; -8.16 % | line in `Re^(-3/8)` | **met as registered** (0.42 of 0.5; 0.76 of 1), **but see below** |
| D | 25: -8.78; -15.69 %. 50: -8.87; -14.97 %. 100: -8.90; -14.95 % | 25 costs 1.4 points of lift | **refuted**: 0.1 points, the other way; `Xi` 0.7 points, for 1.3 said between 25 and 50 |
| H | 2.14 %: -7.16; -11.88 %. 4.29 %: -8.87; -14.97 %. 8.57 %: -20.22; -34.60 % | less than 5 points of lift between the ends | **refuted**: 13.1 points |
| S1 | `k` = 0.2: +1.49; +3.52 %. 0.5: +0.51; +1.20 %. 1: -0.02; +0.05 % | lift +2 %, `Xi` within 5 % | **met** |
| S2 | `d = 0.02`: -4.15; -7.83 %. 0.005: -0.58; -0.94 % | more than 5 points of lift below S1; not orderly in `d` | **not met**: 4.65 points, and orderly, 1.1 points at 0.005 |
| S3 | +0.31; +1.92 % | +3.3 points of lift on S1 | **refuted**: -0.2 |
| C1 | -8.50; -15.68 % | within 1 point of the base | met: 0.36; 0.71 |
| Z | lift -3.06 against +0.51 %; `Xi` -0.47 against +1.20 % | within 3 points; a miss expected | **missed** in lift, 3.6; `Xi` 1.7 |
| U1 | `Xi` of cycles 10 to 12: 0.740, 0.722, 0.739 for 0.678 | does not settle | not refuted: 2.4 % apart after 12 cycles. That the flow sheds by itself was not looked at |

**The checks**

| Id | Measured | Limit | |
| --- | --- | --- | --- |
| P1 | T, R as above; D 0.006; 0.15 points off its line | 0.5; 1 | met; the sign of D in lift **missed** |
| P2 | T: -8.95 % (pairs -9.20 to -8.87); `Xi` -15.14 % (-15.63 to -14.97). R: -3.06 % (-4.32 to -1.80); -0.47 % (-2.77 to +1.83). D: lift not shown; `Xi` -14.58 % (-14.93 to -14.24) | - | stated |
| P3 | 0.51; 1.20 % | 5 % | met |
| P4 | mesh 0.10; iterations 0.001 points of lift (`Xi` 1.4; 0.01) | 1.5; 0.5 | met |
| P5 | largest 8.2e-4 | 1e-2 | met |
| P7 | lift 0.08; `Xi` 0.04 points; coarse mesh +0.71; +1.09 % | 1; 2 | met |
| N1 | Windows 1.5e-13; 3.7e-15. Linux 1.4e-13; 3.7e-15 | 1e-6; 1e-12 | met |
| K1, K2, K3 | first step; 6.9e-13; 1.4e-15 on both systems | - ; 1e-2; 1e-9 | met |
| Fault of amendment 3 | N1 0.10; F1 lift phase -14.4 deg; Windows and Linux | caught | met |
| Fault as first registered | **not caught** by N1 or F1 on either system | caught | **missed**: no test here sees the sign of the wall's pressure gradient |

**How much comes from what** (section of ADR 1576, `k = 0.5`, Re 4e4; points of lift; `Xi`)

| Cause | Lift | `Xi` | From |
| --- | --- | --- | --- |
| round tail | -5.9 | -9.5 | T: `d = 0.02` against the cusp |
| viscosity | -9.4 | -16.2 | cusp against the cusp without viscosity (another mesh and scheme; C1 and P4 give them 0.7 points of `Xi` and 1.4 at most) |
| all else: thickness, domain, amplitude, step, the method | +0.5 | +1.2 | S1 |
| sum | -14.8 | -24.5 | ADR 1576 |

- **What is left goes to zero when viscosity and the round tail are taken out**: shown by S1 directly, not by an extrapolation. The solver, the driver and the closed form agree within 1.5 % in lift and 3.6 % in `Xi` at all three frequencies.
- **That it goes to zero as the Reynolds number rises is not shown.** The rule P2 states a limit for series R, and I do not trust it. From one Reynolds number to four times it the lift gains 3.1 points and then 2.9; a power -3/8 gives 3.1 and then 1.8. The values rise almost with the logarithm, and three points within half a point of a line do not tell the two apart. My limit was too wide for the question. S1 at +0.5 % lies outside the interval of the pairs.
- **Thickness costs nothing without viscosity and much with it.** From 4.3 to 8.6 % it takes 11 points of lift at Re 4e4. The likely reason is a layer that separates before the tail. That was not looked at.
- The two tails without viscosity are orderly and P7 does not depend on the mesh, but by D4 their values are still set by the scheme. The tail alone takes 4.7 points there and 5.9 with viscosity.

## For a user (clause B5)

Difference of `Xi` from Theodorsen for a cusped symmetric section, 4.3 % thick, laminar, pitching 0.5 degrees about mid-chord:

| Re | `k` = 0.2 | 0.5 | 1 |
| --- | --- | --- | --- |
| 1e4 | -19 % | -23 % | -25 % |
| 4e4 | -10 % | -15 % | -18 % |
| 1.6e5 | **+7 to +15 %, does not settle** | -8 % | -12 % |
| no viscosity | +4 % | +1 % | 0 % |

At Re 4e4 and `k = 0.5`: 2.1 % thick -12 %; 8.6 % thick -35 %; 4.3 % thick with a tail rounded by `d = 0.02` -24 %.

- With viscosity `Xi` is in no run within 5 % of the closed form. Within 10 % are two: Re 4e4 at `k = 0.2` and Re 1.6e5 at `k = 0.5`.
- **"Too low, so on the safe side for flutter" does not hold in general**: at Re 1.6e5 and `k = 0.2` the damping is above the closed form. Below it are all other runs with viscosity.
- The closed form is a flow without viscosity. A difference from it is not an error of the viscous result, and which of the two is nearer to a measured section was not examined.
- A moving wall with slip cannot be had from `SlipWall` (K3). On a curved wall at rest `SlipWall` needs `implicit_symmetry`; shown for one ellipse, 1152 cells, implicit Euler.

## Status

**Partial.** Done: every series is run, every prediction judged, the shares are given, and N1 holds. Open, three registered limits missed and one fault not caught:

- P1, series D: the lift changes with the domain in the direction opposite to the one predicted, by 0.1 points.
- H: 13.1 points of lift between 2.14 and 8.57 % thickness, limit 5.
- Z: the limit of series R is 3.6 points of lift from S1, limit 3.
- The fault first registered, the sign of the wall's pressure gradient, is caught by neither N1 nor F1. The one of amendment 3 is caught.

The decision above calls a refuted prediction a result. The lead's rule is stricter: a missed registered limit makes the item partial, however well the miss is explained. That rule holds here. Size, actual: 8 hosted runs (one of them cancelled) with 10.0 job hours of 12. No product code changed. Existing file touched: `crates/rcfd-post/tests/common/section.rs`, the helper of ADR 1576, which reached main on the same day; new fields whose defaults are the old values, and one more printed line. Its test file is unchanged.

Question for the maintainer: none that changes a default.
