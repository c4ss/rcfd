# ADR 1576: F-1055 registration: a pitching thin section against Theodorsen's closed form

Status: **REGISTERED 2026-12-26, written before any code of F-1055 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1055-theodorsen.md` ([the brief](briefs/f1055-theodorsen.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1055-theodorsen` from 1163bbe4a. Tests run hosted only, at most 15 job hours; the estimate is 5.

Size (agent): done; 0; 1; 0; 174035

## Acceptance, by clause (numbered here)

- **A1** A thin symmetric section of registered thickness pitches rigidly at small amplitude about a registered axis in a uniform stream, laminar at a registered Reynolds number, at three registered reduced frequencies.
- **A2** After the time-step extrapolation, amplitude and phase of the first harmonic of lift and of moment match the closed form within registered limits, not looser than 10 percent and 5 degrees.
- **A3** So does `Xi = -C_w/(pi alpha0^2)`.
- **A4** The sign of `Xi` matches at every frequency.

## What was read, and the gaps of the dependencies

[ADR 0933](0933-frequency-domain-flutter-milestone-plan.md) (method, sign, item 6), [ADR 1265](1265-f1050-registration-energy-method-for-a-general-wall-mode.md) and [ADR 1567](1567-f1052-registration-aerodynamic-damping-per-mode-and-operating-point.md) whole; F-063; `solid_aerodamp.rs`, `aerodamp_points.rs`, `cosim.rs`, `ale.rs`, `pimple/moving.rs`. NACA Report 496 was not read again: the scan has a poor text layer (ADR 0933). The form below is the textbook form **from memory** and is therefore checked by limits that are derived here (T rows). No flow was run; the numbers below are from a Python script of the closed form.

- F-1050: missed rows for a curved wall that moves along itself (wall stress from the owner cell, first order). It enters here with the viscous stress, `1/Re` of the pressure: not seen.
- F-1052: a rotation speed cannot be set in a flow case. Not needed. Its finding on the implicit Euler step is needed: D3.
- F-063: moving meshes are first order in time by default. The three-level step exists as an opt-in of the library (ADR 0379) and is not reachable from `FlowWall` or a case.

## The closed form

Half chord `b`, speed `U`, `k = w b/U`, pitch axis `a` half chords behind mid-chord, `alpha` nose up, `h` down, `z = i k`, lengths in `b`, `U = rho = 1`:

    q = z h + alpha + (1/2 - a) z alpha
    L = pi (z^2 h + z alpha - a z^2 alpha) + 2 pi C(z) q                                      (up)
    M = pi (a z^2 h - (1/2 - a) z alpha - (1/8 + a^2) z^2 alpha) + 2 pi (a + 1/2) C(z) q      (nose up, about the axis)
    C(z) = K1(z)/(K0(z) + K1(z))

Work of the fluid per cycle: `W = pi alpha0^2 Im(M)` for pitch alone, `W = pi alpha0^2 Im(M - L conj(h))` with heave. `C_w = W/(rho U^2 b^2)`, so `Xi = -Im(M)`, `M` per radian and per `rho U^2 b^2`. `K0`, `K1` hold for complex `z`, so the closed form of a time scheme is had by putting its symbol for `z`: Euler `(1 - x)/dt`, BDF2 `(3/2 - 2x + x^2/2)/dt`, `x = e^(-i w dt)`.

About mid-chord (`a = 0`):

| k | C | L/(2 pi) | M | Xi |
| --- | --- | --- | --- | --- |
| 0.2 | 0.7276 - 0.1886 i | 0.7466, -1.2 deg | 2.4562, -16.0 deg | 0.6782 |
| 0.5 | 0.5979 - 0.1507 i | 0.6826, 21.4 deg | 2.2387, -20.6 deg | 0.7892 |
| 1.0 | 0.5394 - 0.1003 i | 0.8920, 48.6 deg | 2.4735, -24.8 deg | 1.0385 |

**The axis is mid-chord.** About the quarter chord the wake has no moment, `Xi = pi k` whatever `C` is, and a shift of the centre of lift by 1 percent of the chord turns the moment by 8 degrees at `k = 0.2`. About mid-chord `Xi` depends on `C`, and the shift is small beside the arm of half a half chord.

**The sign.** With pitch alone about an axis between the quarter chord and the trailing edge the fluid always takes energy. Ahead of the quarter chord it gives energy only below `k = 0.044` (searched over all axes), where the wake is more than 70 chords long and the moment is one degree from the change of sign. Such a run would show the domain and the viscosity, not the method. It is not made. Inside the range the sign turns when the section also heaves: with `h = i` (one half chord, a quarter cycle ahead of the pitch) at `k = 0.5` the fluid gives energy, `W/(pi alpha0^2) = +1.563`, against `-0.789` for the pitch alone. That is the control (E1).

## Design

- **D1, section.** A conformal image of the circle of radius `1 + e + d` about `-e`, `z = s + 1/s`: symmetric, blunt nose, a thin rounded tail that needs no special cell. `e = d = 0.02`: chord 4.004, thickness 4.3 percent. The mesh is the image of `cylinder_ogrid`, so its cells are orthogonal: 256 around, 112 to `|s| = 100` (25 chords), first cell 0.004 in `s`.
- **D2, flow.** Laminar, incompressible, `Re = 4e4` on the chord, `U = 1`, `alpha0 = 0.5` degrees. Outer boundary: free stream velocity where it enters, `p = 0` where it leaves. Central convection.
- **D3, the time step.** Second order: `ale::set_follow_conditions_bdf2` with `PimpleSolver::set_moving_mesh_time_scheme(Bdf2)`, in a `Fluid` of the test. Runs with 64 and 128 steps per cycle and the extrapolation `(4 Z_128 - Z_64)/3`. The share of the first-order step is shown by one Euler run (S1).
- **D4, driver.** `converge_base`, then `drive_wall_mode` with the pitch shape and the heave shape as a projection, then `mode_result`: the code that a user of F-1052 runs. 5 cycles.
- **D5, mesh motion.** The mesh turns with the section near it and is at rest at the outer boundary, by a smooth weight of `|s|`.
- **D6. No product code changes.** Everything is in one test file.
- **D7, trial runs.** The step is far above the viscous and Courant numbers at which the pressure correctors were checked. Trial runs may set the outer iterations, the correctors, the relaxation, the first cell and the step of the base run. They print whether the run is stable, the residuals, the times and by how much twice the outer iterations change the force, and **no force, moment or comparison**. If the base run has no steady state at `Re = 4e4`, the Reynolds number becomes 1e4 and V2 becomes 4e3. What they choose is written down as an amendment before the first registered run.

## What moves the comparison (estimates made before any run)

| Effect | Estimate | Run that varies it |
| --- | --- | --- |
| Thickness | lift slope of this section without viscosity `4 (1 + e + d)/c` = +3.9 percent; the moment about mid-chord changes less, the centre of lift moves forward by the same share | V1: `e = 0.06, d = 0.04`, 10.6 percent thick, +9.4 percent |
| Viscosity | loss at the tail of the order `Re^(-3/8)` = 1.9 percent of the lift, and a displacement thickness of 0.9 percent of the chord | V2: `Re = 1e4`, 3.2 percent |
| Amplitude | odd in `alpha0`: below 1e-3 unless the flow separates | V3: `alpha0 = 1` degree |
| Domain | the image of the circulation `(b/R)^2` = 4e-4; the wake leaves after `50 k/(2 pi)` wave lengths: 1.6 at `k = 0.2` | V4: outer radius halved, at `k = 0.2` |
| Mesh | 1 percent | V5: 1.5 times the cells both ways |
| Start | cycle to cycle change below 5e-3 in the fifth cycle | the change is recorded |

In all: amplitude 3 percent, phase 1 degree. A phase error of 1 degree is 6 percent of `Xi` at `k = 0.2`, so `Xi` is the hard row.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T1 | A2 | `C`: against `1 + z (ln(z/2) + gamma)` at `k = 1e-5` (quasi-steady, derived from the small argument series) and `1/2 + 1/(8 z)` at `k = 100` (very fast, from the large argument series) | `<= 1e-6`; `<= 1e-5` | the next terms, `(k ln k)^2` and `1/(32 k^2)` | 1e-8; 6e-6 (script) | 100; 1.6 | code verification |
| T2 | A2 | `L`, `M` at `k = 1e-5`: `2 pi alpha`, `2 pi (a + 1/2) alpha`; at `k = 1e3`: the force and moment of the added mass alone, which is derived from the potential flow about a turning plate, `-pi (1/8 + a^2) z^2` | `<= 1e-3`; `<= 1e-2` relative | tolerances row 3; `1/k` | 1e-4; 3e-3 (script) | 10; 3 | code verification |
| T3 | A3 | the work from `Im(M)` against the sum of moment times turn over a cycle; the three rows of the table above | `<= 1e-12`; 4 digits | rounding | 1e-15 | 1e3 | code verification |
| L1 | A1, A2 | lift, k = 0.2, 0.5, 1: amplitude; phase | `<= 10 %`; `<= 5 deg` | A2 | 3 %; 1 deg | 3; 5 | solution verification |
| M1 | A1, A2 | moment, the same | `<= 10 %`; `<= 5 deg` | A2 | 3 %; 1 deg | 3; 5 | solution verification |
| X1 | A3, A4 | `Xi`, the same; its sign | `<= 10 %`; equal | A2, for an amplitude | 7 % at 0.2, 3 % else | 1.4 | solution verification |
| X2 | A3 | `W` against `work_by_faces` in every run | `<= 1e-2` | the periodicity | 5e-3 | 2 | code verification |
| S1 | A2 | k = 1, 64 steps: the lift of the Euler run over the extrapolated one, against the same ratio of the closed forms (+3.1 %, -1.8 deg) | `<= 1e-2` in the complex ratio | the lag as estimated, row L of ADR 1265 (3e-2), tightened | 3e-3 | 3 | code verification |
| S2 | A2 | 64 against 128 steps: change of `Xi` | `<= 1e-2`; recorded | closed form 1e-3 | 2e-3 | 5 | solution verification |
| E1 | A4 | pitch with heave, `h = i`, k = 0.5, 64 steps: the work is positive; its value | sign; `<= 10 %` | A4; as X1 | 4 % | 2.5 | solution verification |
| V1 to V5 | A2 | one run each at 64 steps, k = 0.5 (V4: 0.2): the change of lift, moment and `Xi` | V3 `<= 2e-2`, V5 `<= 3e-2`; the others recorded | small amplitude; mesh estimate times 3 | the table above | - | solution verification |
| I1 | A1 | twice the outer iterations at k = 1, 64 steps: change of lift and moment | `<= 1e-2` | tenth of the limit | 1e-3 | 10 | solution verification |
| F1 | A2 | fast, in every pull request: 128 x 48 cells to `|s| = 40`, k = 1, 32 steps, 3 cycles: lift, moment, `Xi` against the closed form of BDF2 | `<= 20 %`, `<= 10 deg`, `Xi <= 20 %` | twice the limits of L1 to X1 | 10 %, 3 deg | 2 | solution verification |
| Q | - | clippy, format, every tracked mutation patch applies, `studio_counts.py`, `process_report.py --check`, the proposal check, `baseline_hashes` in the pull request | pass | rules 3, 7, 9, 16 | pass | exact | unchanged default output |

L1 to I1 are ignored records, run once each on Windows and Linux or split between them; T and F1 run in every pull request.

**Mutation**, committed, on Windows and Linux: `drive_wall_mode` records the force of the step before. At 32 steps that turns every phase by 11 degrees and must be caught by F1.

## Decision

**Done** when every row with a limit is met in its registered run and the mutation is caught on both systems. A miss in L1, M1, X1 or E1 is a miss of the item: partial, the row as an ignored `*_known_miss` with its number.

## Not covered

Compressibility, turbulence, thick or cambered sections, large amplitudes, stall, a mean angle, a measured case (F-1056), the second-order step in `FlowWall` or in a case, cascades.

## Open questions for the maintainer

None before the work.

## Amendment 1 (2026-12-26, before the first registered flow run)

Trial runs by D7: hosted runs 51888241203, 51888735887, 51889103327 and 51889579863, Linux, 16 minutes together. They printed stability, residuals, times and differences between iteration counts, and no force or moment. In 51888735887 the name filter also started F1; it diverged in its first step and gave no number.

- The first step of the stream over the section at rest needs a small step: 40 steps of 0.02, then the base run at 0.2. With 0.2 from the start it diverges.
- Two pressure correctors, no relaxation, consistent correctors; stable up to a Courant number of 357. The central part of the convection stays the deferred correction (the default). In the matrix (`central_implicit`) the base run diverged at step 21, with 10 outer iterations; not followed up.
- **Outer iterations: 20, and 40 at `k = 0.2`.** From 10 to 20 the force changes by at most 0.7 percent of its unsteady part at `k = 1` after the first three steps, but by 3 to 9 percent at `k = 0.2`, whose step is five times as long. So I1 is made at `k = 0.2` too, with the same limit; V4 uses 40.
- F1: 20 outer iterations, base tolerance 1e-3 (the coarse mesh does not come below 1.5e-4).
- Mesh, first cell, Reynolds number, amplitude and every limit stay as registered. The base run settles at `Re = 4e4`.
- Of the twelve settings of 51889103327 ten stopped before any flow, because the test read the hosted machine's own variable `CI`. They say nothing about those settings.

T1 to T3 are met (51888735887). In the run before it (51888241203) T1, T2 and T3 missed: `K1` was written with the inverse of a root. The limits found it before any flow run.

Estimate of the job time: 5 hours on Linux for the records, 1 hour for F1 and the mutation on both systems.

## Results of the registered runs (2026-12-26, hosted run 51890665857 on 43eb0f046)

Records on Linux, F1 and the planted fault on Windows and Linux. "Low" is against the closed form, after the extrapolation in the time step.

| Row | Measured | Limit | |
| --- | --- | --- | --- |
| T1 to T3 | as estimated; equal on Windows and Linux | | met |
| L1 amplitude, k = 0.2; 0.5; 1 | -8.4 %; -14.8 %; -18.7 % | 10 % | met; **missed**; **missed** |
| L1 phase | -1.18; -5.21; -1.47 deg | 5 deg | met; **missed**; met |
| M1 amplitude | -2.0 %; -3.9 %; -5.0 % | 10 % | met |
| M1 phase | +2.22; +4.56; +7.12 deg | 5 deg | met; met; **missed** |
| X1 | 0.5747 for 0.6782; 0.5961 for 0.7892; 0.7148 for 1.0385: -15.3 %; -24.5 %; -31.2 % | 10 % | **missed** three times |
| X1 sign | equal | equal | met |
| X2 | largest 1.5e-4 | 1e-2 | met |
| S1, the Euler step in the lift | 4.7e-3 | 1e-2 | met |
| S2 | 5.4e-4; 8.3e-5; 1.6e-4 | 1e-2 | met |
| E1 | the fluid gives energy, +1.3685 for +1.5627: -12.4 % | sign; 10 % | sign met; value **missed** |
| I1, k = 0.2; 1 | 4.2e-4; 4.3e-5 | 1e-2 | met |
| V3 amplitude | 2.9e-3 | 2e-2 | met |
| V5 mesh | 1.5e-2 | 3e-2 | met |
| F1 | lift -17.2 %, -1.5 deg; moment -4.3 %, +6.6 deg; `Xi` -28.6 % | 20 %, 10 deg; 20 % | lift and moment met; `Xi` **missed** |
| Fault | F1: lift phase -12.8 deg (Windows and Linux) | caught | met |

Recorded, change of the 64-step run (lift; `Xi`): V1, 10.6 percent thick with a rounder tail: 0.5816 to 0.5148; 0.5962 to 0.3882. V2, a quarter of the Reynolds number: to 0.5747; to 0.5641. V4, half the domain at `k = 0.2`: 0.6838 to 0.6741; 0.5742 to 0.5590.

- **The misses are not numerical error** as far as these runs can tell: step, iterations and amplitude change the result by 0.3 percent at most, the mesh by 1.5 percent, all far below the misses, and the finer mesh is further from the closed form.
- **Two of my estimates were wrong.** The thickness lowers the lift where I expected a rise of 3.9 percent, and the domain acts with 1.5 percent and not 4e-4, so of the 8.4 percent at `k = 0.2` one or two may be the domain.
- X1 passes under the planted fault (+12 percent): the fault and the miss cancel there. The lift phase catches it.
- X2 is registered for every run and was not judged in F1. It is now; it was 3.3e-4 without and 0.36 with the fault.

## Amendment 2 (2026-12-26, before its runs): the tail

These runs look for the cause. **They cannot turn a miss above into a pass**, whatever they give.

Supposed cause: the tail is round. The closed form fixes the circulation by a smooth flow off a sharp edge. On a round tail the two separation points fix it and can move, which costs lift, more at a higher frequency, and more with V1, whose tail is twice as thick. The Reynolds number alone has little effect (V2), which speaks against a mere boundary-layer loss.

- **V6**: `d = 0.005` in place of 0.02, `e` kept (3 percent thick, tail four times thinner), 64 steps, 40 outer iterations, `k = 0.2, 0.5, 1`.
- **V7**: V6 at four times the Reynolds number, 1.6e5, first cell halved, `k = 0.5`.

**Prediction:** the lift of V6 at `k = 0.5` is less than 7.4 percent low, half the miss. If it is not, the tail is not the main cause.

## Results of amendment 2 (2026-12-26, hosted run 51915377208 on da55ca41a)

| Run | Lift | Moment | `Xi` |
| --- | --- | --- | --- |
| V6, k = 0.2 | -4.2 %, -2.12 deg | -2.1 %, +1.16 deg | -9.0 % |
| V6, k = 0.5 | -9.3 %, -4.27 deg | -3.2 %, +2.73 deg | -15.6 % |
| V6, k = 1 | -12.5 %, -2.23 deg | -4.9 %, +4.24 deg | -20.4 % |
| V7, k = 0.5, Re = 1.6e5 | -7.1 %, -3.39 deg | -1.1 %, +2.10 deg | -10.8 % |

**The prediction failed:** the lift of V6 at `k = 0.5` is 9.3 percent low, not less than 7.4. The tail takes away about a third of the miss and is not its main cause. On the thin-tailed section four times the Reynolds number takes away another quarter of the rest, so viscosity matters more than V2 let me say. A thinner tail and a higher Reynolds number both bring the result nearer to the closed form, in every number at `k = 0.5`. That the rest goes to zero with them is **not shown**: V6 and V7 have one time step, one mesh and one domain, and the thickness was not varied apart from the tail. V6 alone would still miss at `k = 0.5` and 1.

F1 without the value of `Xi`, with X2, passes on Windows and Linux; the planted fault is caught on both by the lift phase (-12.8 deg) and by X2 (0.36). `Xi` of F1 is an ignored known miss.

The closed form was compared with NACA Report 496 by the agent of F-1053 (its ADR 1577), not by me: lift (XVIII), moment (XX), `C` (XI) to (XIII), without the aileron, the same signs; and `C` against the Bessel series to 15 digits at `k = 0.1`. Both items use one file, `crates/rcfd-post/tests/common/theodorsen.rs`.

## Status after the runs

**Partial.** Done: the closed form, the driver, the sign in all four cases with a limit on it, the one with the work reversed among them, and the step, which is second order and changes `Xi` by 5e-4 at most. Open: A2 for the lift at `k = 0.5` and 1 and for the moment phase at `k = 1`; A3 at all three.

Size, actual: 7 hosted runs, one of them cancelled, 8.1 job hours (15 allowed). No product code changed. Files: this record, its brief, the proposal, the test, its planted fault, the shared closed form.

Question for the maintainer, recommendation first: (a) leave the item partial and register a follow-up with a section and a Reynolds number chosen from V6 and V7, with a mesh and a domain study of its own; (b) accept wider limits for `Xi`. I recommend (a): `Xi` is a small difference of large parts at a low Reynolds number, and wider limits would say less than the sign does.

## Sources read (2026-12-26)

T. Theodorsen, NACA Report 496 (NTRS 19930090935), pages 8 and 9, read by the author of this record after the runs: `C(k)` in equations (XI) to (XIII), the total force `P` (positive down) in (XVIII), the total moment about `a` in (XX). Without the aileron terms they are the `L = -P` and `M` of "The closed form" above, term by term, heave included. Nothing changes.
