# ADR 1853: F-1797 registration: a carried scalar that grows without limit

- Status: registered 2027-01-01, before any code of this item
- Item: F-1797
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): one watch of values, one rule for the relaxation, log and status; 0; 0; 0; 64000

Brief: [docs/adr/briefs/f1797-a-carried-scalar-that-grows-without-limit.md](briefs/f1797-a-carried-scalar-that-grows-without-limit.md)

## The fault

A user's large case: steady `simplec` with k-omega SST and a carried scalar between 0 and 1, `linear_upwind`, prism layers under tetrahedra, steep faces. With `relax = 1`, the default, the scalar grew from one iteration to the next with changing sign, far beyond any sensible value. The flow was right. rcfd said nothing and ended as if only the tolerance had been missed.

## The cause, measured before this registration

The diffusion through a face has a part along the line between the two cells, which is solved, and a slanted part, which is taken from the iteration before. So one iteration multiplies an error by the matrix `A^-1 B`, with `A` the solved part and `B` the slanted one. The error grows when an eigenvalue of it is beyond 1 in size.

Both matrices were built outside rcfd for a box of 750 tetrahedra pressed flat, and rcfd was run on the same mesh (scalar with `equation = "diffusive"`, 1 on one side, 0 on two others, `linear_upwind`, `relax = 1`):

| Diffusivity | Steepest face | Most negative eigenvalue | Most positive | Growth per iteration in rcfd |
|---|---|---|---|---|
| even | 75 degrees | -0.66 | 0.66 | not run |
| even | 82 | -0.92 | 0.69 | not run |
| even | 84.9 | -1.06 | 0.71 | not run |
| changes 1 : 100 across the layers of cells | 75 | -0.71 | 0.63 | settles |
| changes 1 : 100 | 82 | -1.22 | 0.76 | **1.220**, sign changes |
| changes 1 : 1000 | 82 | -1.82 | 1.63 | **1.822**, sign changes |

**The cause is the slanted part where steep cells meet a large jump of the diffusivity.** The angle alone needs about 84.5 degrees; an eddy viscosity that rises from a wall makes the jump. Prisms sheared along a wall reach only -0.77 at 82 degrees.

What was tried on the two last rows:

| Setting | 1 : 100 | 1 : 1000 |
|---|---|---|
| `relax = 0.5` | does not grow | still grows, 1.315 |
| `upwind` | settles; it leaves the slanted part out, so the answer differs | the same |
| `solver.gradient_secondary_limiter = "barth_jespersen"` | bounded, had not settled after 120 iterations | the same |
| `solver.gradient_face_correction = true` | grows, 1.13 | grows, 2.37 |
| `limits.scalar` | held in the band, does not settle | the same |

Relaxation `a` turns an eigenvalue `l` into about `a l + 1 - a`. Low enough, that cures every `l` below -1 and none above 1. So a lower relaxation is a cure for the first case only.

**The residual does not show it.** It is normalised with the size of the values, so it stays near 1 (0.98 with values of 1e29).

## Design

**Measure.** `change` is the largest change of a value in one sweep. `M` is the largest of: `change` in the first 10 sweeps; the range of the start values and of the values set on boundaries or in zones so far; a thousandth of the present range; for a mass fraction 1. In time, `change` of the first steps is counted per second and multiplied with the present step, since a source adds in proportion to it. The rule of F-1796 (`field_growth.rs`) is the base and stays as it is for its caller.

- **D1, without limit:** `change > 100 M` in 10 sweeps in a row, the last not smaller than the first. Then the run ends: state `diverged`, exit code 6.
- **D2, lower relaxation (steady only):** `change > 3 M` in 5 sweeps in a row, the fifth not smaller than the first. Then the relaxation of this scalar is halved, not below 0.05, a warning says so, and both counts start again.
- **D3.** `solver.growth_guard` = `"relax"` (default, D1 and D2), `"stop"` (D1 only), `"off"`. Omitted from hash and file at its default.
- **D4.** It looks at `[scalars]`, transported species and the temperature of laminar runs with constant density. Not looked at: algebraic scalars, and in time a quantity with a source that grows with its own value (negative sink), since that may grow for a good reason.
- **D5.** The message: name, iteration or step, largest value and its cell, range of start and set values, largest source, the cause in plain words (steep cells with a large jump of the diffusivity), and what to do.
- **D6.** `res_<name>` and `range_<name>` (`[smallest, largest]`) for each scalar, and for the temperature `res_T` and `range_T`, in the iteration event and in the status; the log line has the residual and the range too.
- **D7.** `monitors.csv` is written during a run with an output folder, whenever an iteration event is due or every 10 iterations, as a temporary file that is then renamed, and only if at least 100 times the duration of the last writing has passed since it. The file at the end is written as today.

Meshes of the tests: the pressed box above, made by the test.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| A1 | 1 : 100 at 82 degrees, `relax = 1`, `"stop"`: ends as `diverged`, exit code 6, all values finite, message with every part of D5 | within 120 iterations | growth 1.22 passes 100 M after about 40 and is then seen for 10 | 2 | code verification (behaviour) |
| A2 | the same with flow through the box (`equation = "transport"`) | as A1, within 200 | judgement | not stated | code verification (behaviour) |
| A3 | the same in time (`pimple`), step so large that the time term does not hold it | as A1, within 200 steps | judgement | not stated | code verification (behaviour) |
| A4 | laminar temperature, 84.9 degrees, `energy.relax = 1`, `"stop"` | as A1, within 600 | growth 1.06 | not stated | code verification (behaviour) |
| A5 | 1 : 1000, default key: no relaxation cures it; ends as `diverged`, exit code 6, values finite | within 300 | the eigenvalue 1.63 | not stated | code verification (behaviour) |
| B1 | A1 with the default key: goes to a residual of 1e-10 and says what it did | within 3000 iterations | judgement | not stated | code verification (behaviour) |
| B2 | B1 against the run with `relax = 0.5` from the start: largest difference of the values over their range | 1e-7 | both settled to 1e-10; the error left is larger by 1 over the rate of settling | not stated | code verification |
| B3 | runs that do not grow: 75 degrees, with and without flow, with a source, in time; default key against `"off"` | the same bits, no warning | nothing is touched | exact | unchanged default output |
| B4 | made-up series: a source that fills slowly, an ignition after 50 sweeps, an overshoot, a settled start: no verdict | none | the order | exact | code verification (control) |
| C1 | `"off"`: the run of A1 goes on to its limit of iterations as before | exit code 5 | the order | exact | code verification (behaviour) |
| D1 | iteration event, status and log line hold residual and range of each scalar, equal to the field | equal | the order | exact | code verification (behaviour) |
| D2 | `monitors.csv` read at every event of a run: whole lines, no temporary file left; at the end the same bytes as `to_csv` | exact | the order | exact | code verification (behaviour) |
| U1 | all tests and `baseline_hashes` that exist | unedited, green | | not stated | unchanged default output |

**Planted faults.** The relaxation is not lowered (B1 must fail). The range of start and set values and the 1 of a mass fraction are left out of `M` (B4 must fail). The count of D1 does not ask that the change still grows (B4 must fail, with a series that comes back).

**Decision rule.** Part A is done when A1 to A5, C1, D1, D2 and B3 hold; part B when B1 to B4 hold. A miss of B3 or U1 stops the item. No limit changes after a run.

**Not covered.** The cause itself: a way to solve the slanted part that also holds at 1 : 1000 is item F-1801 (ADR 1857). Turbulent temperature: F-1796. The gas solver takes its temperature the same way; that was only read, not run. `k` and `omega` too; they start from a relaxation of 0.7 and have a watch of their own.

## Amendment 1 (2027-01-01): first runs by hand, misses, and a rule for slow growth

The first program of this item was run on the cases of the tests, not through the tests. Written down before the program was changed.

| Row | Result | Verdict |
|---|---|---|
| A1, A2, A3 | ended after 37 and 38 iterations and 37 steps, exit code 6 | hold |
| A4 | not run: the mesh has a boundary face of 85.4 degrees, which rcfd refuses (I had only looked at inner faces) | case invalid |
| A5 | five times a lower relaxation, then 900 iterations to the end with values of 5e18, exit code 5 | **miss** |
| B1 | one lower relaxation (1 to 0.5, iteration 19), bounded from there; residual 3.6e-8 after 3000 iterations, not 1e-10 | **miss** |
| B2 | 1.9e-4, with the run from 0.5 still at 6e-7 | **miss** |

**A5 is a fault of the rule.** With the relaxation at 0.05 the field still grows, by 1.9 % per iteration. Such a change is 2 % of the range the growth has made, and D1 asks for 10 % (100 times a thousandth). So growth below about 10 % per iteration never ended a run. That is the silence this item is to end. New, beside D1:

- **D8, slow growth:** let `M0` be `M` without the present range, but at least 1e-6 of the largest value. The run ends as in D1 when `change > 100 M0` in 50 sweeps in a row, the last at least 1.1 times the first, and the range of the values is above `1e4 M0`. The count starts again when the relaxation is lowered. A source can also make values far larger than `M0`, but it does not make each change larger than the one 50 sweeps before for that long. 1e-6 keeps rounding and a late start from a uniform field out.

**B1 and B2 are a wrong guess of mine about the speed.** The relaxation acts on the diagonal of the matrix, so smooth parts of the error shrink slowly: the residual falls by 0.9966 per iteration. From that, 1e-10 needs about 4800 iterations, and 5600 when started with 0.5. The two rows stay as missed. What they were to show is checked by new rows with the same limits and a length taken from this measurement:

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| A4b | A4 on a mesh that is valid at its boundary too (press 9.90, seed 13, smallest eigenvalue -1.056) | within 600, as A4 | A4 | not stated | code verification (behaviour) |
| A5b | A5 with D8 | within 300, as A5 | A5 | not stated | code verification (behaviour) |
| B5 | B1 and B2 with at most 8000 iterations | residual 1e-10, difference 1e-7, as B1 and B2 | the measured speed, 5600 iterations | 1.4 | code verification (behaviour) |
| B6 | made-up series: growth of 1 % per sweep ends the run; the same size without rise, and falling by 0.1 %, gives no verdict | within 200 sweeps | 1.01 passes `1e4 M0` after about 45 sweeps | not stated | code verification (behaviour) |

A4b was run once before this was written, with the first program: ended at iteration 422. The decision rule asks for A4b, A5b, B5 and B6 in place of A4, A5, B1 and B2. The fault "the relaxation is not lowered" must fail B5.

## Amendment 2 (2027-01-01): what the rule must leave alone, before the run of D8

Asked for by the lead: a healthy run whose range still widens while it develops must be neither stopped nor relaxed.

Thinking it through showed a case D1 and D8 would have stopped wrongly: in time, a source that gets stronger. With a source that rises with the square of time, each step changes more than the one before, and after about 150 steps all three conditions of D8 are met. New part of `M` and `M0` in time: the largest source of the step, times the step. A source cannot change a value by more than that.

In steady runs a set source is the same in every sweep, so the first 10 sweeps hold its largest change.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| B7 | 75 degrees, start 0: a plume from the inlet and a source of 50, both steady with `relax = 0.05` over 400 iterations; in time a source `1e6 t^2` over 300 steps. Default key against `"off"` | no warning, not stopped, the same bits of values and ranges | the order of the lead | exact | code verification (control) |

**Planted faults, added.** D8 is left out (B6 must fail). The source is left out of the measure (B7 must fail).

## Amendment 3 (2027-01-01): what a trial of the lead showed

The lead ran the program on own meshes: tetrahedra pressed 4 and more to 1, a turbulent flow with a high eddy viscosity at the inlet. With `"off"` the values reached 1e71 and the run ended as not converged; `"stop"` ended it at 34 iterations and the default at 219, both with exit code 6. Two weak points:

- With a flow that broke down itself, the scalar went from 12 to 5e10 in ten iterations and the guard still waited for its ten sweeps in a row. New **D9:** once the first 10 sweeps are over, `change > 100 M0` together with a range of the values above `1e6 M0` ends the run at once.
- The lower relaxation rescued neither case, and the message of `"stop"` recommended it as if it always helped. It now says that it cures a part of the cases only.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| B8 | made-up series that grows by 9 to a sweep from sweep 11 on: ends the run | before sweep 19 | `9^7` is above 1e6, ten sweeps in a row would take until sweep 22 | not stated | code verification (behaviour) |

**Planted fault, added.** D9 is left out (B8 must fail). The log writes values from 1e5 on with an exponent (in the test of A1).

## Amendment 4 (2027-01-01): results by hand

The program with all rules (D1 to D9) on the cases of the rows, run by hand on Windows. The tests themselves run hosted.

| Row | Result |
|---|---|
| A4b | ended at iteration 422 of 600, exit code 6 |
| B5 | one lower relaxation at iteration 19; residual 1e-10 at iteration 4731; difference to the run from 0.5 is 8.6e-12 (limit 1e-7) |
| B7 | plume, source and growing source: not stopped, not relaxed, the values of `"off"` |
| A1, A2, A3, A5b | with the program before amendment 3: ended after 37 and 38 iterations, 37 steps and 86 iterations, exit code 6 |

The mesh pressed 4 to 1 of amendment 3: `"stop"` now ends at iteration 32 (34 before). With the default the guard of the flow itself ends the run at iteration 40, exit code 6.

A relaxation from 0.7 down to 0.02 set by hand does not save that case either. Lower relaxation cures the milder cases only, and slowly: about 5000 iterations to 1e-10. The cause is F-1801.

## Amendment 5 (2027-01-01): two unit tests failed in the checks of the request

- **B8, a miss of the rule.** The made-up series ended at sweep 20, not before 19: D9 never acted, D1 ended the run. `M0` is at least 1e-6 of the largest value, and D9 asks for a range above `1e6 M0`. So a field that grows to one side could not meet it at all; one with both signs met it only just, which is why the trial by hand looked right. D9 now takes `M0` without that floor. In its place it acts only where the start and set values differ by more than 1e-6 of their size, or for a mass fraction. After a uniform start any value is "far outside", so there D1 and D8 alone decide. The test has two more series for that: a quantity that sets in late from a uniform 300 and from 0 gets no verdict.
- **B6, a wrong series.** Its changes of 200 a sweep, with a range of 1 to begin with, are above 100 `M` from the start, so D1 ended all three variants after ten sweeps, as registered. The row is about changes that are small beside the range. The series now makes a range of 5e4 first. Rates and limit (200 sweeps) are unchanged.

**Two more healthy rows, by hand, written down before they run** (asked for by the lead, since the guard is meant to be on by default). Mesh of 75 degrees, in a flow. Each with the default and with `"off"`.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| B9 | start 0, inlet 1, a source of 1e7 per second in a small spot: steady over 400 iterations with the default relaxation and with 0.05; in time over 300 steps, where the source sets in after 100 steps. The values become more than 1000 times the set range | no warning, not stopped, the same bits | the order of the lead | exact | code verification (control) |
| B10 | start and all set values 300: steady with a source of 50 in the spot; in time with one that sets in after 100 steps | as B9 | the order of the lead | exact | code verification (control) |

**Results by hand with the repaired rule (2027-01-01):** B9 and B10 hold in all five runs: no warning, not stopped, the bits of `"off"`. In B9 the values go from -6.8e4 to 8.5e5 with a set range of 1; in B10 from 299.7 to 304.1. The mesh pressed 4 to 1 with `"stop"` ends at iteration 31 (32 before). The message now also gives the steepest angle of the cell.

**More healthy rows, asked for by the lead, written down before they run** (by hand first, then in the tests; B9 and B10 go into the tests too). Mesh of 75 degrees. Each with the default and with `"off"`; limit for all: no warning, not stopped, the same bits.

| Row | Check |
|---|---|
| B11 | laminar temperature, start and all set values 300: a heat source in a small spot that brings it above 2000, steady with the default relaxation and with 0.05, and in time where it sets in after 100 steps; a wall heat flux with no temperature set anywhere, in time, and steady with a wall that gives heat off to the outside (a steady run with a flux alone has no solution) |
| B12 | a mass fraction that is 0 everywhere and enters with 1, steady and in time |
| B13 | gas of variable density, heated fast in a closed box. The guard does not look at that solver: the key must change no bit there. It refuses `[scalars]` and species |

**First runs of B11 to B13 by hand.** They hold, except the two with a heat flux and no temperature set, which I had built wrongly: gas flowed in through an inlet without a temperature. There an inflow takes the temperature of the cell behind it, which nothing holds. With `"off"` the steady run went to 1e7 K, so the guard was right to speak (five warnings of a lower relaxation). In time the values reached -812 to 1464 K and the guard said nothing. Both runs are no healthy cases. They are replaced by the same fluxes on a closed box at rest, as the row means it; the limit stays.

**Results by hand, 2027-01-01 (values at the end; the same bits as `"off"`, no warning):**

| Row | Values |
|---|---|
| B11, spot, steady / relaxation 0.05 / in time, setting in late | up to 4352 / 4357 / 4352 K from 300 |
| B11, flux on a closed box, in time / steady with heat given off / the same with relaxation 0.05 | up to 2973 / 12249 / 3719 K from 300 |
| B12, steady / in time | 1.0000 everywhere at the end |
| B13 | 2648 to 2669 K after 100 steps; not looked at by the guard |

The runaways again with the repaired rule: pressed 4 to 1 with `velocity_correction = "face_flux"` ends at iteration 34 (`"stop"`) and 219 (default); pressed 7 to 1 without it at 26 (`"stop"`) and, with the default, at 31 by the guard of the flow. All with exit code 6.

## Amendment 6 (2027-01-01), before its code: the message names a second cause

A run of F-1801 (ADR 1857, amendment 2) showed a second cause of such a growth. A turbulent flow over flat tetrahedra made a scalar grow, with and without the slanted diffusion solved with the rest. Without convection of the scalar it stayed bounded, and with `linear_upwind_gradient = "point_neighbours"` it settled to 1.6e-8 within 600 iterations. The cause is the gradient of `linear_upwind` from four neighbours (ADR 1670). The message of the guard names only the steep cells and a jump of the diffusivity, so it sent the user the wrong way. Without `velocity_correction = "face_flux"` the flow of that case ran away itself.

- **D10.** Where the condition of SV320 holds (mostly tetrahedra, `linear_upwind`, the key not set and available) and the quantity is carried by the flow, the message adds what was seen and the key `solver.linear_upwind_gradient`, to be tried first, with `velocity_correction = "face_flux"` where the flow itself runs away. Nothing else changes.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| A7 | the message of A2 (in a flow) names the key; that of A1 (`equation = "diffusive"`) and that of A2 with the key set do not | as written | D10 | exact | code verification (behaviour) |

Planted fault: the sentence is left out (A7 must fail). A2 with the key set need not grow; if it does not, its part of the row is that the run says nothing of the key.
