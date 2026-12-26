# ADR 1577: F-1053 registration: aeroelastic stability table and the zero crossing

Status: **REGISTERED 2026-12-26, written before any code of F-1053 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1053-stability-table.md`. Rules: `docs/process/agent-rules.md`, version 8. Branch `f1053-stability-table` from bd3a90985. Item: F-1053, scoped by [ADR 0933](0933-frequency-domain-flutter-milestone-plan.md), section 4.

Size (agent): done; 0; 0; 1; 182080

## What was read

[ADR 1567](1567-f1052-registration-aerodynamic-damping-per-mode-and-operating-point.md) (driver, signs, step share), ADR 0933 (method and items 1 to 4), F-396 with its gap, F-499, F-500; `aerodamp_points.rs`, `aerodamp_case.rs`, the tables and the tracking in `rotating.rs` and `rotating/whirl.rs`; `docs/process/tolerances.md`; NACA Report 496 (Theodorsen, 1935; [NTRS 19930090935](https://ntrs.nasa.gov/citations/19930090935)), pages 4, 5, 8 and 9: C(k) by equations (XI) to (XIII) and the moment by equation (XX).

F-396's gap (two clauses on the flap-lag identity) does not touch this item: the table reads frequencies and modal assurance, it computes no mode.

## Design

- **D1. Place.** New module `rcfd_post::stability_table`. It reads the Campbell tables of `rcfd_fem::rotating` and the results of `aerodamp_points::run_points` and changes neither. No case key, command, tool, setting or schema entry (F-1058 has them). One `pub mod` line and a section of `docs/cosimulation-protocol.md` change.
- **D2. Tracked mode.** `TrackedMode` names a track of a table (plain, whirl or one index of a cyclic sector), the harmonic index of the wave it was driven with, and the structural damping ratio stated by the user (finite, `>= 0`; not stated is 0 and is written as not stated). Its name is the name of the driven mode. Waves `k` and `N - k` are two tracked modes of one track.
- **D3. Row.** One per tracked mode and operating point: frequency of the track at the speed, modal assurance, whirl direction, `zeta_s`, `zeta_a`, `zeta = zeta_s + zeta_a`, the step share `zeta_step` (`step_damping_estimate`), `zeta - zeta_step`, `W`, `k_a`, `w_eff`, marks. A mode or point without a result keeps its row with the reason.
- **D4. Refusals, per mode, with the speed; the other modes go on.** The modal assurance is not above 0.9 (F-396's threshold) at any speed of the table up to the largest speed used; no frequency at a used speed (loss of stiffness); a used speed that is not in the table (no interpolation of modes); the driver ran at a frequency other than the track's (relative `1e-9`): the modes were exchanged. Speeds above the largest used one do not matter. Two equal operating points, two equal names and lists of different lengths are errors of the whole table.
- **D5. Lines.** A crossing is sought along inflow speed at equal rotation speed and along rotation speed at equal inflow speed, wherever at least two points agree in the bits of the other speed. Points are sorted by the speed. A list where both speeds change together has no such line; the table then says so.
- **D6. Crossing.** Between neighbours with `zeta` of opposite sign, `p = p_a + (p_b - p_a) zeta_a/(zeta_a - zeta_b)`; the frequency by the same fraction. Positive to negative is the **onset**, negative to positive the return to stability. A point with `zeta = 0` between opposite signs is itself the crossing, with its own bits; of several zeros in a row the one on the stable side (the first before an onset, the last before a return). Zero touched without a change of sign, or at the end of the line, is no crossing. Nothing is extrapolated. Across a point without a result nothing is interpolated: a change of sign there is reported as not located, with the two points. Every line reports its smallest `zeta` and where; without a crossing it says "no crossing in range".
- **D7. Step share.** The estimate is contained in `zeta_a` and is not subtracted from `zeta`. A row where the sign of `zeta` is not that of `zeta - zeta_step` (zero counts as a sign of its own) carries the mark `SIGN_FROM_TIME_STEP`. The crossings of `zeta - zeta_step` are reported beside those of `zeta`. A row whose frequency the flow changes too much (`flagged` of the driver) carries `FLOW_CHANGES_FREQUENCY`, and so does a crossing next to it.
- **D8. Files.** `to_csv` (rows), `onset_csv` (crossings, or no crossing, per mode and line), `to_json` (all). `write_beside(campbell)` writes `<stem>_stability.csv`, `<stem>_onset.csv` and `<stem>_stability.json` next to an existing Campbell file. Numbers in the shortest form that reads back to the same bits.

**What the share is worth.** It is `tan(w dt)/2` times the measured in-phase force read as a mass (ADR 1567 D4, `step_damping_estimate`). At a low reduced frequency most of that force is aerodynamic stiffness, which the step does not lag in this way, and the estimate is then far too large; where mass and stiffness cancel it is too small. A mark therefore says "repeat with half the step", and no mark is no proof. The proof is two runs and their extrapolation (ADR 1265 D4).

## Theodorsen's onset

One unknown, the pitch `alpha` about the leading edge (`a = -1`), nose up. Equation (XX) without aileron and heave, for `alpha e^(i w t)`, `k = w b/U`, `z = i k`, divided by `rho U^2 b^2`:

`m(k) = pi [-z (1/2 - a) - z^2 (1/8 + a^2)] + 2 pi (a + 1/2) C(k) [1 + z (1/2 - a)]`.

The fluid's generalised force is `rho U^2 b^2 m alpha`, so `Q_p = rho U^2 b^2 q0 Re m`, `Q_q = rho U^2 b^2 q0 Im m`, and by ADR 1567 D4, with `M = m_s + rho U^2 b^2 Re m/w^2`,

`zeta(U) = zeta_s - rho U^2 b^2 Im m(w b/U)/(2 w^2 M)`.

For `zeta_s = 0` the onset is the root of `Im m(k) = 0`, whatever the masses: `k* = 0.040342507908`. Values: `rho = 1.2 kg/m^3`, `b = 1 m`, `w = 10 rad/s`, `m_s = 1e6 kg m^2/m` (heavy, so that the flow changes `w` by 0.11 % and 0.15 % at the two onsets):

| `zeta_s` | Onset `U`, m/s | `k` |
|---|---|---|
| 0 | 247.877499901 | 0.040342507908 |
| 1e-5 | 289.728060649 | 0.034515124209 |

Computed before the run by bisection with C(k) from two routes, the quadrature of F-1055 and the power series of `J_0, J_1, Y_0, Y_1` in equations (XII) and (XIII); they agree in all digits shown. `zeta` rises at first, so the mode is stable from 50 m/s up to the onset.

**Points.** 50 to 550 m/s by 50, and 247.5, 247.75, 248, 248.25, 289.5, 289.75, 290. The error of the interpolation is `h^2 |zeta''|/(8 |zeta'|)`; computed from the closed form it is 3.2e-8 of `U` at a spacing of 5e-4 of `U` and grows with the square: 1.3e-7 at 0.25 m/s.

**Mock.** A rigid plate of 8 faces from the leading to the trailing edge. From its displacements it takes the angle at the steps; for a harmonic motion the velocity over `w` is exactly `(a_n cos(theta) - a_(n-1))/sin(theta)`; the faces get forces whose moment about the axis is `rho U^2 b^2 (Re m alpha + Im m alpha'/w)`. The driver of F-1052 runs on it with 48 steps per cycle and 3 cycles, and the table is built from its results. The mock has no time step error, so its onset is the closed form's; the driver reports its step share all the same.

**One place for C(k).** Agreed with the agent of F-1055: `crates/rcfd-post/tests/common/theodorsen.rs` holds that item's complex helpers, C and the lift and moment, and both branches carry the same bytes of it.

## Checks

`crates/rcfd-post/tests/stability_table_f1053.rs`. The rows of results in S, K and V are set by the test (`ModeResult` has public fields); T runs the driver; R takes tables from real rotating parts.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | `zeta = a - b p` along inflow and along rotation speed, uneven points, three pairs `(a, b)`: onset `a/b`, relative; its frequency on a linear track, relative | `<= 1e-12` | acceptance | 1e-15 | 1e3 | code verification |
| S2 | negative to positive: one return, no onset; plus, minus, plus: an onset and a return in this order at their places; exactly on a point: the bits of the point, once; three zeros in a row: the stable side; zero touched, zero at an end: none; all positive and all negative: "no crossing in range" with the smallest `zeta` and its point | exact, places `<= 1e-12` | acceptance and the brief, point 3 | met | exact | code verification |
| S3 | a range that ends before `a/b`: no crossing | exact | acceptance | met | exact | code verification (negative control of S1) |
| S4 | a point without a result between two signs: not located, both points named, its row kept with the reason | exact | D6 | met | exact | code verification |
| K1 | modal assurance 0.9 refused and just above accepted; not a number refused; the message holds the speed; the other modes keep their rows; a break above the used speeds changes nothing | exact | acceptance | met | exact | code verification |
| K2 | loss of stiffness at a used speed, a speed not in the table, a driver frequency off by 1e-6: refused with the speed; equal points and names: errors | exact | D4 | met | exact | code verification |
| V1 | `zeta` 3e-3 with a share of 5e-3, 3e-3 and 2e-3; -1e-3 with -2e-3; 0 with 1e-3; 3e-3 with 0: marked, marked, not marked, marked, marked, not marked, in CSV and JSON | exact | brief, point 2 | met | exact | code verification |
| V2 | a share that moves the crossing: both crossings, that without the share at its own place | `<= 1e-12` | brief, point 2 | 1e-15 | 1e3 | code verification |
| R1 | a radial beam (F-396), the same with Coriolis coupling (F-499) and a cyclic sector at index 1 (F-500): one row per mode and point, the frequency with the bits of the table, the whirl direction and the index in the row | exact | acceptance | equal | exact | code verification |
| R2 | the Campbell files of R1, written before and read after `write_beside`: the same bytes | exact | acceptance | equal | exact | unchanged default output |
| R3 | every number of the CSV and of the JSON reads back to the bits of the row | exact | D8 | equal | exact | code verification |
| T1 | Theodorsen: both onsets against the table above, relative; one onset per line, no return | `<= 1e-6` | acceptance | 1.3e-7 | 7 | code verification |
| N1 | the same mock with `C = 1` (no wake): `Im m = -pi 1.5 k - pi 1.5 k < 0` at every speed, so no crossing in range | exact | negative control of T1 | met | exact | code verification (negative control) |
| Q1 | fmt, clippy, the pull request's checks; no existing test edited | pass | rules 3 and 7 | pass | exact | unchanged default output |

**Mutation**, committed: the direction of a crossing is swapped (`to_unstable` negated); S1 must catch it on Windows and on Linux.

**Tests that pin counts.** No key, setting, feature, command, tool or schema entry is added, so the registry, the inventory, the schema digests and the tool list have nothing new to count.

**Decision rule.** Every row met: done. A miss of S1, S2, K1, V1, R2 or T1: todo. Any other miss: partial.

**Not covered.** A command, a case file and tools (F-1058); a crossing along a schedule where both speeds change; an onset that takes the frequency with the flow into account; the extrapolation in the time step; any real flow (F-1055, F-1056, F-1057).

## Addendum 1 (2026-12-26): results

**Every row is met on Windows and on Linux.** Theodorsen's onset is found within 1.3e-7, a linear family's within 1.4e-16. The mark for the time step works as registered, but the driver's estimate behind it is poor at a low reduced frequency (below).

Hosted run 51901697174, `windows-latest` and `ubuntu-24.04`: 7 tests passed, then the planted fault. Both systems gave the same printed numbers in S, T, N and V.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | `<= 1e-12` | onset 1.33e-16, frequency 1.21e-16, over three pairs and both speeds | yes |
| S2 | exact, `<= 1e-12` | return, two crossings, on a point, three zeros, touched, at an end, none: as registered | yes |
| S3, S4 | exact | no crossing beyond the points; across a missing point not located | yes |
| K1, K2 | exact | refused with the speed; the other mode keeps its rows | yes |
| V1 | exact | marked, marked, not, marked, marked, not | yes |
| V2 | `<= 1e-12` | 1.78e-16 with the share, equal bits without it | yes |
| R1, R2, R3 | exact | 12 rows each for the beam, the whirl table and the sector (waves 1 and 5); Campbell files unchanged; bits read back | yes |
| T1, `zeta_s = 0` | `<= 1e-6` | 247.8774679 m/s, 1.29e-7 | yes |
| T1, `zeta_s = 1e-5` | `<= 1e-6` | 289.7280532 m/s, 2.58e-8 | yes |
| N1 | no crossing | none; smallest `zeta` 2.8e-5 at 50 m/s | yes |
| Q1 | pass | fmt, clippy and process check pass; the rest in the pull request's checks | open until they end |

**Planted fault:** S1 fails on both systems, as registered (the onset is printed as a return); S2, S4, T1 and V fail with it.

### What T shows about the share of the time step

The mock has no error of the time step. The driver still estimates one, -1.4e-4 at the onset, where `zeta` itself is 0, because at `k = 0.04` the in-phase force is aerodynamic stiffness and the estimate reads it as added mass. So **every truly unstable row of T carries the mark, and `zeta_without_step` has no onset at all.** The mark asks for a repeat, which is the safe side; `zeta_without_step` taken alone would call a fluttering mode stable. The page says so in these words. The measured share needs two runs per point; that is the proposed follow-up.

### Deviations

None from the registration. The page got one sentence after the run, on the paragraph above.

### What is not proven

Any real flow: all damping here is set by the test or by a closed form. A real track that breaks (K1 sets the assurance). A schedule where both speeds change gives rows and no onset.

**Tests that pin counts.** No key, setting, feature, command, tool or schema entry; none edited, no golden edit.

### Decision

**done** by the registered rule, if the pull request's checks are green.

Size (agent), actual: done; 0; 0; 0; not measured

## For the lead: roadmap entries

F-1053: done. Note:

> ADR 1577, 2026-12-26, done: rcfd_post::stability_table joins the tracks of a Campbell table (plain, whirl, cyclic index) with the results of the damping driver: one row per mode and operating point with frequency, zeta_s, zeta_a, zeta, W, k_a, w_eff and the driver's share of the time step, as CSV and JSON beside the Campbell file, whose bytes stay. The onset is interpolated between neighbouring points only: a/b within 1.4e-16, Theodorsen's onset for pitch about the leading edge within 1.3e-7 (limit 1e-6). A track with modal assurance not above 0.9 is refused with its speed. A row whose sign hangs on the time step is marked; the driver's estimate is rough and marks true instabilities at low reduced frequency too.

Follow-up `aerodamp-step-extrapolation`, "Measured share of the time step in the aerodynamic damping, by two runs per point", deps F-1052, F-1053:

> Every limit not stated here is registered in the ADR before the run. The driver of F-1052 runs a mode at one point with N and 2 N steps per cycle and returns the impedance extrapolated to a step of zero (ADR 1265 D4) and the measured share of the step in the damping ratio, in place of the estimate tan(w dt)/2. On a mock with a set first-order error of the step both are recovered within 1e-10; on Theodorsen's section of ADR 1577, which has no such error, the share is below 1e-10 of the damping ratio and no row is marked. The stability table takes the extrapolated damping and marks a row by the measured share. Without the option every result keeps its bits.

## Addendum 2 (2026-12-26): taken out, and brought back

The merge of F-1053 was reverted on 2026-12-26: `ModeResult` had got the field `step_share_estimate` on main in the meantime, and the test file of this record did not compile with it. The code comes back unchanged by a revert of that revert. One line is added in `stability_table_f1053.rs`, `step_share_estimate: share / zeta_a`, the driver's own formula; the maintainer's yes to that line reached this branch through the lead. No limit changes. The closed form `common/theodorsen.rs` had stayed on main with F-1055 and is the same file.

The share it gives is not read by the table. Where a row of the tests sets `zeta_a = 0` it is not a finite number, as the driver's would be.

The status stays as above: **done**, no registered limit missed, if the pull request's checks are green.
