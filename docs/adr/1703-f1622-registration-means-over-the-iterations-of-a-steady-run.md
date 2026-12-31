# ADR 1703: F-1622 registration, means over the iterations of a steady run

Status: **REGISTERED 2026-12-27, written before any code of F-1622 and before any run of its checks.** Results go in addenda at the end; the limits below are not changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`) for the brief `docs/adr/briefs/f1622-means-over-the-iterations-of-a-steady-run.md`, under `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 146000

## Acceptance first

1. With the new table, a steady run writes for each report the mean, the smallest and the largest value over the chosen iterations, and the period where the series shows one; where it shows none, the reason.
2. The means of the chosen fields stand in `solution.vtu` beside the last state, under names of their own.
3. The guide says what such a mean is and is not.
4. A restart never gives a mean with a silent hole in it.
5. Without the table every result, file and hash is what it was.

## What was read

rcfd has nothing of the kind for a steady run:

- `[statistics]` (`crates/rcfd-api/src/stats.rs`) makes time-weighted means of cell fields, only for `piso` and `pimple`. It makes no means of reports. `docs/run-control.md` lists steady runs under "Not covered".
- The monitors (`monitors.json`, `monitors.csv`) hold every value of every report. Nobody averages them.
- The field store keeps snapshots every N iterations and makes no means.
- The conditions of `[convergence]` look at the last change of a report or at its range in a window. They stop a run; they write no value.

## Design

**D1, the table.** `[iteration_means]`, optional, absent from every case that does not write it.

| key | meaning |
| --- | --- |
| `from` | the first iteration of the window; 0 = not given |
| `last` | the window is the last N iterations; 0 = not given |
| `reports` | names of `[reports]`; empty = all |
| `fields` | cell fields to average; empty = none |

Exactly one of `from` and `last` is given. `fields` needs `from`: nobody knows beforehand at which iteration a run stops, so the last N states of a field could be averaged only by keeping all N. Reports are single numbers and are kept, so `last` serves for them. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

**D2, the mean.** The plain sum over the iterations of the window divided by their number, each iteration with the same weight. Reports are taken where the monitors take them, fields at the same place, after the iteration is complete.

An iteration of a steady solver is a step of a numerical method with under-relaxation. It has no length in time, and its order of events is not that of the flow. So the mean is a mean over the states that the solver passes through. It is no time average, its spread is no measure of the turbulence or of the unsteadiness of the real flow, and the period is a number of iterations and no frequency. It also need not satisfy the steady equations: they are not linear, so the mean of several states is not a state of the solver. It is useful to read a report that circles about a value without depending on where the run happened to stop. If the real flow is unsteady, a run in time with `[statistics]` is what answers the question.

**D3, the period.** For a series of n values and a lag L let

r(L) = sqrt( mean over i of (y[i+L] - y[i])^2 / (2 s^2) ), with s^2 the variance of the n values.

For values without any relation r is 1, since the variance of a difference of two independent values is 2 s^2. For a series that repeats after L iterations r(L) = 0. For a sine of period P it is sqrt(2) |sin(pi L / P)| over whole cycles, so a period that is no whole number (at most half an iteration off) still gives r <= sqrt(2) pi / (2 P). For a straight line, s = a n / sqrt(12) and r(L) = sqrt(6) L / n, which only grows.

The period is found so: go through L = 1, 2, ... up to n/2 + 1; wait until r has been above 0.5 once (a smooth series has a small r at small lags too); then take the first unbroken run of lags with r <= 0.1, and in it the smallest r. That lag is the period if it is at most n/2, so the window holds at least two whole cycles. Otherwise there is no period, and the file gives the reason: too few values, a constant series (range at most 1e-12 of its largest magnitude), values missing, or no repeat within half of the window. No lag above 5000 is looked at, which bounds the work; the reason then says so. The two numbers 0.5 and 0.1 are fixed here from the formulas above and are not settings.

With a period P there is also the mean over the last k P values, k = floor(n / P), which has no part of a cycle left over. The difference to the plain mean is at most of the order of the amplitude times P / n.

The field means are over the whole window, whole cycles or not. The guide says how to get whole cycles: read the period, then choose `from` and `solver.max_iterations`.

**D4, output.** `iteration_means.json` in the output folder: the window (first and last iteration, number, and whether a window of `last = N` was filled), and per report unit, number of values, mean, smallest, largest, period, number of cycles, mean over whole cycles, r at the period, or the reason for none. `solution.vtu` and the snapshots get `<name>_iteration_mean` for each field once the window has begun, whatever `output.fields` selects, since the table names them. The names differ from the `<name>_mean` of `[statistics]`. `Simulation::field` knows the same names, so windows, probes and pictures can show them.

**D5, restart.** Sums are not in a restart file. A run that continues from iteration M is refused if `from` <= M: the iterations from `from` to M are lost to it. With M < `from` nothing is lost and it runs. With `last` it runs, and the file says if fewer than N iterations were made since. If the iteration number of a simulation does not go up by one (a new start in the same process), everything collected is dropped.

**D6, refusals.** Located at the key: neither or both of `from` and `last`; `fields` without `from`; `from` above `solver.max_iterations`; an unknown report or field; a transient run (it has `[statistics]`; steps of different length need weights, and a start in seconds, so this table would not come for nothing); `[mesh.adapt]`, whose number of cells changes.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| V1 | y = 0.262 + 0.0079 sin(2 pi i / 83 + 0.4), 166 values: period and cycles | 83 and 2, exact | D3 | exact | none | code verification |
| V2 | the same series, 200 values: plain mean against the sum of sines in closed form, and mean over whole cycles against 0.262 | relative 1e-12 | tolerances.md, rounding only | 1e-15 | 1e3 | code verification |
| V3 | period 80, phase 0: smallest and largest against 0.262 -+ 0.0079 | relative 1e-12 | the extremes fall on samples 20 and 60 | 1e-16 | 1e4 | code verification |
| V4 | no period: a straight line; a constant; 150 values of period 83; a sine that loses half its amplitude per cycle; numbers without relation | no period and a reason, each | D3 | r = 0.35 or more for the fourth | 3 | code verification |
| V5 | a sine of period 83 on a line that climbs 5 % of the amplitude per cycle, 332 values | period 83, r at it within 1e-3 of the value from the definition by a second sum | D3 | 0.05 | 2 to the limit 0.1 | code verification |
| V6 | a steady run of a cavity with a report and `fields`: mean, smallest, largest against sums over `monitors`; field means against sums made by the test after each iteration; the .vtu holds the names | relative 1e-12 | tolerances.md, rounding only | 0 | all | code verification |
| V7 | the same run with and without the table: velocity, pressure and monitors; without it no new file and no new name in the .vtu | equal bits | rule 3 | equal | none | unchanged default output |
| V8 | the refusals of D6 | an error at the named key, each | D6 | | | code verification |
| V9 | restart: from a file at iteration 20 with `from` 15 refused; with `from` 25 the means have the bits of the uninterrupted run | refusal; equal bits | D5, the restart of a laminar steady run is exact | equal | none | code verification |

Estimate for the fourth series of V4: with the factor q = 1/2 per cycle the difference after one cycle is half of the earlier value, and r = (1 - q) / sqrt(2) times the ratio of the root mean square of the earlier part to that of the whole. Over n = 2 P that ratio is sqrt(2 / (1 + q^2)) = 1.26, so r = 0.45.

Negative controls: V4 (series that must not show a period) and the refused restart of V9.

## Mutation

`iteration_means_f1622.mutation.patch`: the window begins one iteration late (`>` in place of `>=`). V6 must fail.

## Decision rule

Done if V1 to V9 pass and the hashes of the present cases are unchanged. Partial if only V9 or the period fails, with that part taken out. Otherwise todo.

## Not covered

- Field means over the last N iterations, and over whole cycles found by the run itself.
- Sums in a restart file.
- Runs in time.
- A stop condition on such a mean.

## Addendum 1 (2026-12-27): the state without results

The code, the guide, the tests and the mutation patch are written; they compile. No check has been run. Before the registration was committed, a script outside the repository computed r of D3 for the series of V1, V2, V4 and V5; it agreed with the estimates (0.45 for the fourth series of V4, 0.051 for V5), and nothing was changed after it.

## Addendum 2 (2026-12-27): a row in the feature registry

Reading the tests that go through the case schema showed that `feature_registry_f1108` (its row A2) asks every top-level table to be a feature or to be listed as none. `[iteration_means]` is listed as none, with the reason "outputs", as `reports` and `output` are. No existing test changes. Still nothing has been run.

## Addendum 3 (2026-12-27): the case of V6, V7 and V9 is changed before its first known result

A run of the case text of the test with `rcfd run` showed that it diverges: `simple` with the default relaxation factors and the default convection scheme on the cavity ends at iteration 14 by the divergence guard. The case now uses `simplec` and `convection = "upwind"`, as the cavity in the tests of `sim.rs` does. With them the residual of the velocity falls to 2.2e-4 of its start in the 40 iterations of the test, and with targets of 1e-6 the run converges in 92. V6 asserts first that the residual has fallen below 1e-2. The rows and limits stay.

## Addendum 4 (2026-12-28): V6 and V9 missed in their first run, a fault of the code; row V10, registered before its code

First known results: V6 and V9 missed, the other rows passed. In V6 the mean field did not exist after iteration 11 with `from` = 11; in V9 it did not exist at the end. The fault is in `Simulation::step`: an iteration before the window took the collector out of the simulation and did not put it back. So every table with `from` above 1 was dropped at the first iteration, without a word: no `iteration_means.json` and no mean field. Neither the tests nor the restart are at fault. The repair keeps the collector; the rows and limits stay. V7 passed with the fault, since it compares the last states only; it now also asserts that the run with the table has its mean field.

The same silence would remain for a run that converges, or is ended, before iteration `from`. D4 is extended: such a run ends with one `warning` event of `kind = "iteration_means_empty"`, which gives `from`, the last iteration and what to do. `iteration_means.json` is written with an empty window, as before.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| V10 | the cavity with `from` = 30 and a stop condition that ends it before: one warning of that kind, an empty window in the file, no mean field in the .vtu; the same case with `from` = 5 has no such warning | exact | D4 | exact | none | code verification |
