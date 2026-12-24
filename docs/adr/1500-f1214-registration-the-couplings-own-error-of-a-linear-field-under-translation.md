# ADR 1500: F-1214 registration: the coupling's own error of a linear field when the component only translates

Status: **REGISTERED 2026-12-24, written before any code of F-1214 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1214-overset-linear-error.md` ([the brief](briefs/f1214-overset-linear-error.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1214-overset-linear-error` at a9ab9a151.

Size (agent): done; 0; 1; 1; 200000

## What is asked

The acceptance of F-1214: on the run RT of [ADR 1164](1164-f369-registration-the-couplings-share-of-the-linear-field-error-on-b3.md) (`E` 3.06e-4; the component alone 6.8e-15) the part of the coupling that makes the error is named by runs that each give one part its exact value: at least the fringe velocity, the interpolated `HbyA` and `rAU` of the fringe cells and the values of the cells that change kind. Each share of `E(RT)` is measured and `E` is printed per class of cell.

No earlier work on F-1214 exists in any branch. I read the roadmap entries, ADR 1164, [ADR 0264](0264-f359-registration-linear-shear-flow-on-a-warped-overset-mesh.md) up to its registration's end, `overset_f369.rs`, and in `overset.rs` and `convection.rs` the step and the operators. Nothing was run.

## My guess, from the code

The central convection of the predictor is split: upwind implicit, and `central - upwind` explicit, from the cell values the step **starts** from. A constant shift of all these values does not matter, since only differences between neighbours enter. The step starts from two kinds of value:

- a calculated component cell holds its value of the old time, at its **old** position, `u_ex(x - w dt)`;
- a fringe cell gets a new interpolant at its **new** position (step M9). For a component fringe cell the donors rest, so it holds `u_ex(x)`. For a background fringe cell the donors are component cells with old values, so it holds `u_ex(x - w dt)`, while its calculated background neighbours hold `u_ex(x)`.

So on every face between a calculated and a fringe cell the explicit difference is wrong by `A w dt`, on both parts. Its size is `0.5 * 0.1118 * 0.005 = 2.8e-4`, or 2.4e-4 of `abs(U0)`, and `E(RT)` is 3.06e-4. The component alone has no such face, which fits its 6.8e-15. ADR 0264's derivation (items 1 to 6) overlooked it: it says a cell takes an exact value, but not of which time.

Everything else keeps F by that derivation: the fringe rows, `HbyA` (equal to `u` where `p = 0`), and `rAU`, which multiplies a zero gradient. If the guess is right, the fringe start value alone takes the error to round-off, and the other parts change `E` only by damping it.

This is a guess until the runs. If it is wrong it stays here as wrong.

## The runs

All on RT: B3, the component translating with ADR 1164's motion, 40 steps of 0.005, its settings. Each differs from RT in one part.

| Run | The one part changed | How |
|---|---|---|
| SB | start value of the background fringe cells (M9) | `u_ex` at the cell's own old centre |
| SC | start value of the component fringe cells (M9) | the same |
| S | SB and SC: the start value of all fringe cells | the same |
| V | fringe velocity: the predictor's fringe rows and the values after each corrector (M5, M8) | `u_ex` at the new centre |
| H | `HbyA` of the fringe cells (M6) | `u_ex` at the new centre |
| A | `rAU` of the fringe cells (M6) | the cell's own row, `V / a_P`, as on the component alone |
| K | values of the cells that change kind | before the step, `u_ex` at the old centre |
| O2, O3 | outer iterations 2 and 3, an existing switch | the explicit part is taken again from new values |
| W | the repair below | no exact field used |

S and its two halves are the only pair; the halves are run because the two frames differ. O2 and O3 do not give an exact value: they are an independent witness, since they shrink an error of the explicit start only.

**New code**, opt-in and off by default: `OversetSolver::set_exact_coupling_parts(Option<ExactParts>)`, a measuring switch with one flag per part, and the repair. K needs none: the test sets the public field.

**The repair W**, `OversetSolver::set_own_frame_fringe_start(true)`: a fringe cell starts from the value of its own old time and place, like its neighbours. A cell that was not a hole keeps its own last value. A cell that was a hole has none: it takes the interpolant of the donors' old values, moved by the donors' gradient `G . (x_c,old - sum w_k x_k,old)`, with `G` the least-squares gradient over the donor's neighbours that were not holes. Both are exact for a linear field. The rule needs no exact solution; whether it helps for a field that is not linear is not claimed.

The classes for `E`: calculated background next to a fringe cell and away from it, fringe background, and the same three of the component.

P3 (turning) is run with W and printed beside P3 and PC1 of ADR 1164, as a hint for F-369. It has no limit here.

The share of a run is `s = (E(RT) - E(run)) / E(RT)`.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K0 | set-up | `abs(E(RT) - 3.0557e-4)` | <= 5e-9 | tolerance table, published value: the published digits; ADR 1164 | 1e-15 | 5e6 | unchanged default output |
| N1 | cause named | `E(S)` | <= 1e-10 | ADR 1164 T1 | 1e-14 | 1e4 | code verification |
| N2 | cause named | largest share among V, H, A, K | < 0.5 | ADR 1164, branch C: a share of 0.5 names a part | 0.2 | 2.5 | code verification |
| N3 | shares | SB, SC, S, V, H, A, K each run and share printed, `E` per class | all | acceptance | all | exact | code verification |
| N4 | witness | `E(O2) / E(RT)`, `E(O3) / E(O2)` | <= 0.5 each | an error of the explicit start shrinks with each pass; 0.5 as ADR 1164's branch C | 0.1 | 5 | code verification |
| N5 | switches act | largest velocity change against RT at step 40, over `abs(U0)`, of SB, SC, V, H, K | >= 1e-12 | tolerance table, two routes: above rounding | 1e-6 | 1e6 | code verification |
| W1 | repair | `E(W)` | <= 1e-10 | ADR 1164 T1 | 1e-14 | 1e4 | code verification |
| C1 | all runs | continuity of the calculated cells, every step | <= 1e-9 | ADR 0264 A3 | 2e-14 | 5e4 | code verification |
| X1 | control | `E(W)` with every weight times 1.001 | >= 3e-4 | ADR 0264 N1 | 1.4e-3 | 4.6 | code verification |
| D1 | defaults | `baseline_hashes`, `overset_fingerprints_adr0748`, `overset_f359`, `overset_f369` | pass, files unchanged | rule 3 | pass | exact | unchanged default output |

A has no limit in N5: with a zero pressure it may change nothing.

## Mutations

Each alone on a scratch copy; the named check must fail.

| Id | Mutation | Must fail |
|---|---|---|
| M1 (committed) | the repair keeps the interpolant for a component fringe cell | W1 |
| M2 | SC's value taken at the new centre | N1 |
| M3 | every stencil weight times 1.001 in `overset_system` | W1 (ADR 1164's MU3 could not be counted, as its check missed anyway) |
| M4 | the repair without the gradient term for a cell that was a hole | W1; not sure, only if such a cell touches a calculated one |

## Decision rule

Done if K0, N1 to N5, C1 and D1 are met: the cause is then the start value of the fringe cells. If N1 misses but one other part reaches a share of 0.9, that part is named, my guess is recorded as wrong, and the item is partial until the lead agrees that the clause is met. If no part reaches it, partial with the shares. A miss of W1 or X1 alone leaves the diagnosis standing and the repair reported as not working.

## Not covered

One flow, one mesh pair, one translation, Euler in time. No claim on a field that is not linear, on BDF2, or on the repair together with the geometry corrections or a prescribed fringe flux. The default does not change.
