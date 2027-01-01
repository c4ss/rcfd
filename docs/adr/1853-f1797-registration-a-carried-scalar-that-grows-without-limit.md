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
