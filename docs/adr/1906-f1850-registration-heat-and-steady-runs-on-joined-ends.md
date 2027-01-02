# ADR 1906: F-1850 registration: heat and steady runs on joined ends

Status: **REGISTERED 2027-01-02, written before any code of F-1850.** The runs under "Seen before" were made before this was written. Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1850-heat-on-joined-ends](briefs/f1850-heat-on-joined-ends.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the main branch.

Size (agent): done; 0; 0; 0; 120000

## What happens today

A steady run (`simple`, `simplec`) at constant density on a piece with joined ends (a periodic pair along the flow) takes the cell across the joined faces from the last iterate, for velocity, temperature, scalars, k and omega. Heat put in by a source then leaves the piece once per iteration and no faster. `res_T` measures the change from one iteration to the next, so it gets small while much of the heat is still missing.

## Seen before

Laminar channel of 4 cells along the flow, main: `res_T` below 1e-4 after 14,564 iterations with 45 percent of the heat missing at the wall, below 1e-5 after 59,525 with 11.7 percent missing. One factor e takes 33,200 iterations; on a piece of twice the length, half of that.

**The rule.** For a wall at fixed temperature, with the mass flow `m`, the mean heat transfer `h` over the wall area `A` and the relaxation `a = energy.relax`, one factor e takes

`N = (S + (1 - a) / a * P) / (h A)`

iterations. `S` is the sum of the matrix entries across the joined faces (`m cp` and conduction there, both sides), `P` the sum of the diagonals of all cells. In a pipe of diameter D on a piece of length L with n cells along it this is about

`N = D / (4 St L) * (1 + c n (1 - a) / a)`, `c` about 1.4 on the mesh below, more with finer cells at the wall.

Checked on half a turbulent channel, SST, 7 cells along a piece of 0.3 hydraulic diameters, with a program that carries the turbulent heat of F-1796 (main refuses it). The prediction for 0.9 and 0.7 was written before those runs, that for 1.0 after:

| `energy.relax` | predicted | measured |
| --- | --- | --- |
| 1.0 | 347 | 330 to 364 |
| 0.9 | 650 to 670 | 680 |
| 0.7 | 1510 to 1590 | 1605 |

**What follows.** The second part comes from the relaxation and stays when the cell across is in the matrix. That takes away the first part only. So a user gains most with both: the cell across in the matrix, and `energy.relax` near 1.

The mean speed under `physics.body_force` settles the same way: in the first of these runs by about a factor 4 per 1000 iterations, 720 per factor e.

## Design

Two requests.

**Request 1, the warning and the rule.** No number of any run changes.

- **D1, the balance.** At the end of a steady run with `energy.enabled` at constant density on a mesh with a joined pair: `in` and `out` are the sums of the positive and of the negative heat flows over the walls and the sources (zone sources, heat sources, sinks, viscous heating), each patch and each source one term. `gap = |in - out| / max(in, out)`.
- **D2, the limit is 1 percent**, fixed here before any run of the code. The warning names both flows in watts, the gap, and that `res_T` does not show this. It is a line at the end and an entry of the run report. The run's state and exit code stay as they are, also for a converged run.
- **D3, not judged**, without a word: runs in time, meshes without a joined pair, runs with an opening (heat leaves with the flow there), cells held at a temperature, radiation, solids with a contact of their own, and heat flows below 1e-9 of what the flow carries through the joined faces over the range of temperature.
- **D4, the rule goes into the docs** (`docs/run-control.md`, a section on joined ends) with both parts, the advice of S1 to S3 below, and the check by hand: heat at the walls against heat put in.

**Request 2, the cell across in the matrix.**

- **D5, a key of its own**, `solver.steady_periodic_partner = "lagged" | "implicit"`, default `lagged`. Not `solver.periodic_partner`: a test on main holds that it is refused with `simple`. Outside steady runs at constant density, without a translational pair, and with a model whose quantities would stay behind (`k_epsilon`, `spalart_allmaras`, `rsm`) it is a located error.
- **D6, what it takes**: velocity, temperature, scalars, k and omega. The equations stay the ones of today, only the iterate changes, so both values have the same end state. It uses the operator of F-1831 (`seam.rs`), so this request stands on that one.
- **D7, no default changes.** Whether `implicit` becomes the default is a question for the maintainer, with the count of row K8.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| W1 | laminar channel with a heat source, stopped as converged at `tolerance_u` 1e-4: the warning comes, its gap against wall flow and source worked out in the test | 1e-9 of the gap | rounding | gap 0.45 | | pass/fail |
| W2 | the same channel settled (gap below 1e-3): no warning | none | D2 | | 10 | pass/fail |
| W3 | gaps of 0.9 and 1.1 percent given to the judging function | no, yes | D2 | | | pass/fail |
| W4 | each row of D3: no warning | none | D3 | | | pass/fail |
| W5 | fields and monitors of W1 with and without the check | equal bytes | no number changes | | | pass/fail |
| W6 | two walls at fixed temperature, no source, settled: no warning | none | D1 | gap below 1e-6 | | pass/fail |
| K1 | key left out against `lagged` and against main | equal bytes | D7 | | | pass/fail |
| K2 | laminar channel, both values run to rest: velocity, temperature, a scalar | 1e-6 of the range | same equations | 1e-8 | 100 | pass/fail |
| K3 | the same with `k_omega_sst`, also k and omega | 1e-5 of the range | same equations | 1e-7 | 100 | pass/fail |
| K4 | `implicit`, `energy.relax = 1`: iterations until the gap is below 1e-6 | 300 | as L3 of ADR 1887 | 50 | 6 | pass/fail |
| K5 | `implicit`, `energy.relax = 0.9` and `0.7`: iterations per factor e against the second part of the rule alone | 15 percent | the rule met 4 percent above | 5 percent | 3 | pass/fail |
| K6 | `lagged`, the same two: against the whole rule | 15 percent | the same | 5 percent | 3 | pass/fail |
| K7 | 1 and 2 threads | equal bytes | rule of the project | | | pass/fail |
| K8 | tests whose numbers move with `implicit` as the default | counted | D7 | | | report |
| K9 | each refusal of D5 at its key | named | D5 | | | pass/fail |
| S1 | `energy.relax = 1` on joined ends, laminar, bricks: settles | gap below 1e-6 | D4 | yes | | report |
| S2 | the same on slanted cells, `linear_upwind` | gap below 1e-6 | D4 | yes | | report |
| S3 | the same, with conductivity that depends on temperature | gap below 1e-6 | D4 | yes | | report |

S1 to S3 decide the advice: the docs recommend `energy.relax = 1` on joined ends for the kinds of run that settle, and say where it did not. They run before the docs are written, with the program of main.

Planted faults, each of which counts only if the tests pass without it: the source left out of the balance (W1 or W2), the limit at 2 percent (W3), one side of the pair left lagged (K4).

## Not claimed

Heat that leaves by openings; runs in time; gases (F-1831); turned pairs; the mean speed controller; a wall with a given heat flow and a sink, where the slow part is the mixing across the section and the rule was not checked.

## For the lead: roadmap entries

- F-1850, two requests. The rule is in the docs with request 1. Request 2 waits for F-1831.
- Main refuses a turbulence model with `energy` at constant density, so on main the complaint reaches laminar heat, and scalars, k and omega of any steady run.

## Addendum 1, 2027-01-02: rows S1 to S3, program of main

Half a laminar channel, height 0.5, piece of 0.6 by 0.6 with both pairs of sides joined, `nu` 0.005, heat from `zone_sources`, wall at a fixed temperature, `simplec`, `linear_upwind`, 6000 iterations. The gap is the heat flow of the wall over the source, less 1. Bricks: 833 cells. Slanted: layers at the wall and tetrahedra above them.

| Cells | `energy.relax` | more | gap after 200 | after 1000 | at the end | `res_T` at the end |
| --- | --- | --- | --- | --- | --- | --- |
| bricks | 1.0 | | 1.3e-3 | -2.3e-8 | -1.1e-12 | 4e-13 |
| bricks | 0.9 | | 2.3e-2 | 4.5e-7 | 9.5e-13 | 5e-13 |
| bricks | 1.0 | conductivity linear in T | 3.3e-4 | -1.8e-8 | -5.9e-13 | 4e-13 |
| slanted | 1.0 | | 6.0e-3 | 7.9e-4 | 7.7e-4 | 1e-13 |
| slanted | 0.9 | | 1.0e-1 | 1.9e-3 | 7.7e-4 | 3e-13 |
| slanted | 1.0 | `barth_jespersen` | 5.9e-3 | 7.9e-4 | 7.8e-4 | 2e-8 |
| slanted | 1.0 | conductivity linear in T | 5.9e-3 | 7.1e-4 | 7.0e-4 | 1e-13 |

- **S1 met. S3 met on bricks. S2 missed**, and S3 on slanted cells too: these runs are at rest, and a gap of 7 to 8 in ten thousand stays. It is the same at 0.9 and 1.0, so it is not the slowness of this item. Where it comes from (the joined faces or the heat report on slanted cells) is open.
- `energy.relax = 1` was stable in all of them and never slower than 0.9. The docs may advise it, for laminar runs at constant density, as far as these seven runs go.
- The limit of D2 stays at 1 percent, 13 times this gap. A coarser slanted mesh may have a larger one, so W2 gets a slanted case as well, and the words of the warning must not claim that slowness is the only cause.

## Addendum 2, 2027-01-02: where the gap on slanted cells comes from

Same slanted mesh, `energy.relax = 1`, 1500 iterations, program of main.

| Run | gap | largest mass error of a cell, `continuity` |
| --- | --- | --- |
| no flow, conduction only | 4.7e-10 | 0 |
| `linear_upwind` | 7.8e-4 | 3.1e-4 |
| `upwind` | 8.0e-4 | 3.5e-4 |
| `linear_upwind`, tighter linear solves | 7.8e-4 | 3.1e-4 |
| bricks, for comparison | -1e-12 | 4e-13 |

- **Not the heat report.** It was the first suspect, since it leaves out the slanted part of the gradient at a wall. The cells at this wall stand straight on it, and without flow the balance closes. On meshes with slanted cells at the wall the report may still add an error of its own.
- **The two joined ends do not carry the same mass flow.** -0.2820011 kg/s on one, 0.2819970 on the other: 4.1e-6 kg/s are missing, 1.5e-5 of the flow. At the temperatures of this case, 1 to 2, that is the 7.0e-6 W of the gap. The ratio, 1.70, lies within the range of the field. The pair across the flow, which carries little, matches to rounding.
- So at rest the flow itself is not closed over joined ends on slanted cells. The heat that goes with it is the lost mass flow times cp times the **absolute** temperature. In a gas at several hundred kelvin, warmed by a few kelvin per pass, it can reach percents of the heat put in.
- Seen on the way, not followed: `non_orthogonal_correctors` of 1, 3 and 10 made this case diverge.

## Amendment 1, 2027-01-02, before any code: the balance takes the solver's own fluxes

- **D1 changes.** `in` and `out` are formed from the fluxes the temperature equation has assembled, at the walls too, not from the printed `heat_flow`. What is missing is also formed at the joined faces directly, pair by pair, and split in two: the part from the two sides having different mass flows, `cp T` times the difference with `T` the mean of the two values, and the rest, which is the lag.
- **D2 changes.** The limit of 1 percent holds for each part. The warning names the part that is above it: the lag ("more iterations, a longer piece or `energy.relax` nearer 1"), or the mass flows that do not match, for which more iterations do not help.
- **W2** gets the slanted mesh of S2 at rest: no warning. **New row W7**: the same with temperatures of 900 in place of 1 to 2 and a small source, settled, so that the mass part is above 1 percent: the warning names the mass flows and not the lag. **New row W8**: the two parts add up to `in - out`, to 1e-9 of the larger.
- The warning changes nothing in the flow. That the two ends carry different flows is a fault of its own and not part of this item.

## Amendment 2, 2027-01-02, with the code of request 1 and before it was compiled or run

- **D1, how it is formed.** The cells' residuals of the temperature equation at the last state, without relaxation, summed: between cells all fluxes cancel, so the sum is the heat still on its way. The part of the flows that differ is the sum over the joined faces of flow times the value at the face. `heat_in` and `heat_out` take the sources cell by cell, in place of one term per source, since the equation holds only their sum.
- **D3**: "1e-9 of what the flow carries" is taken with the largest absolute temperature in place of the range, which is zero in a uniform field.
- **W1** has 4 by 16 cells. **W7 and the slanted case of W2** use 8 by 8 bricks with shifted inner nodes, made in the test, in place of the mesh of S2, which is a file. Tried before with the program of main: both at rest, the flows differ by 9.1e-5, the wall heat is 0.4 percent off with the wall at 1 and 256 percent with the wall at 900.

## Amendment 3, 2027-01-02, after the rows of request 1 were tried as plain cases, before any judged run

The cases of the tests were run with a program of this branch on a local machine. W2, W6, W7, W8 and the control of W4 came out as registered, and the fields of all cases that ran have the bytes of the program of main. Four things were wrong:

- **D3, the floor goes from 1e-9 to 1e-6 of what the flow carries.** The row "no heat" of W4 raised a false alarm: after 20 iterations the flow does not close its mass yet, which alone moves 3e-7 of the carried heat at one temperature. At 300 K the new floor is a warming of 0.3 mK per pass; heat below that is not judged.
- **W1 could not stop as converged.** Along straight walls the velocity across and the pressure correction are zero, and their residuals are rounding over rounding: `res_u` stays near 0.5. That is so without this item. W1 gets a porous block in the middle, and its check becomes: more than 10 percent still on their way, and both parts together equal the source against the wall flow to 1e-9. W2 and W6 no longer ask for a stop by the residuals; their checks of the heat stay.
- W4 asked for `body_force` in a run in time, which is refused, and for a `kind` that does not exist. Its cells held at a temperature now have the heat source as well, or the new floor alone would keep the row silent.
- **The flows of the two ends also differ on bricks**, where the cells at the two ends differ in their momentum coefficient: with the block touching one end by 2.9e-3, which takes 97 percent of the heat put in, and with the block in the middle by 1.3e-4. So the docs must not name slanted cells as the only case.
