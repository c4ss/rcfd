# ADR 1802: F-1746 registration: the diffusion of k, omega, epsilon and nuTilda on slanted cells

- Status: registered 2027-01-01, before the code of the key and before every run named in the rows. What was measured before with a throwaway program stands under "Known before"
- Item: F-1746, first stage: the steady solver with constant density
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`. The places in the code were found by the agent that had the item before
- Branch `f1746-diffusion-of-turbulence`, on `f1752-change-along-the-wall` (ADR 1808 (not on main)), which stands on F-1747 (ADR 1803 (not on main))

Size (agent): medium, one pull request

Brief: [docs/adr/briefs/f1746-slanted-turbulence-diffusion.md](briefs/f1746-slanted-turbulence-diffusion.md)

## The fault

Where the line between two cell centres is not normal to the face, the diffusive flux has a part that follows from the gradient of the cells. The turbulence equations form that gradient only if their *convection* scheme needs one. `turbulence.convection` is `upwind` by default, which needs none. So **by default the part is left out**, without a message, and the error does not vanish on a finer mesh.

| Code | Left out |
| --- | --- |
| `sst.rs`, `komega_wilcox.rs` (`k`, `omega`), `kepsilon.rs` (`k`, `epsilon`), `sa.rs` (`nuTilda`) | with `upwind`, `central`, `blended` |
| `rsm.rs` | with every scheme |
| `sst/variable_density.rs` | with `upwind`, its default |

The energy equation has the same fault (F-1745, ADR 1801, on a branch of its own); the key here follows that one.

## Known before, and a doubt about what it is worth

ADR 1808, amendment 2, suspects this fault behind a mean speed that is 7 % too high in a turbulent channel on tetrahedra. The evidence was a run with `turbulence.convection = "linear_upwind"`, which adds the part **and** changes the convection. The two were then separated with a throwaway program. Periodic channel driven by a fixed force, k-omega SST with wall function, half-height Reynolds number 1000, `solver.face_velocity = "face_centre"`, `solver.change_along_wall = "wall"`; distance from bricks at the same mean y+ (19.64 to 19.65 and 19.41):

| Mesh | Convection of k, omega | Slanted part | Mean speed |
| --- | --- | --- | --- |
| split bricks, 8 cells across | `upwind` | out, as today | 19.182 (-2.4 %) |
| | `upwind` | in | 19.185 (-2.4 %) |
| | `linear_upwind` | out | 19.311 (-1.7 %) |
| | `linear_upwind` | in, as today | 19.325 (-1.6 %) |
| split bricks, 16 | `upwind` | out, as today | 20.818 (+7.2 %) |
| free mesh, 8 (measured for ADR 1808) | `linear_upwind` | in, as today | 20.237 (+3.0 %) |
| free mesh, 16 (measured for ADR 1808) | `linear_upwind` | in, as today | 20.793 (+7.1 %) |

At 8 cells the part is worth 0.01 to 0.08 %, the convection scheme 0.7 %. In another channel, 20 cells, without F-1747, the part moved the speed by 0.1 % and the mean eddy viscosity by 1 %.

**Two readings, both kept until the rows have run.**

1. The part belongs in the equations. They are wrong without it, and the exact solutions below show by how much.
2. It may not be what moves this channel. "Nothing changes along this channel, so the convection counts for nothing" does not hold on tetrahedra: the flow crosses slanted faces, and the cell upstream lies at another height, so `upwind` mixes `k` and `omega` across the channel. That is a guess. And on the free mesh 7 % are left at 16 cells with `linear_upwind`, which has the part and the better convection, so there something else is at work. One candidate: its wall cells differ in height, and some lie below y+ 30, where the wall law is weak.

## Decision

- **D1.** Key `turbulence.slanted_diffusion` = `"by_scheme"` (default, as today) or `"always"`: the diffusion of the turbulence quantities has its slanted part whatever `turbulence.convection` is. The convection keeps its scheme and does not see the gradient.
- **D2, bounded.** `k`, `omega`, `epsilon` and `nuTilda` must not fall below zero. The part `S` of a cell is known from the last iteration. Where it brings something in (`S >= 0`) it goes to the right side. Where it takes something out, it goes to the diagonal as `-S / q_old`, so the cell loses in proportion to what it has. With `upwind` the matrix then has positive diagonals, no positive entries beside them and a right side that is not negative, and its solution can not be negative. When the values stand still, `q = q_old`, and the two forms are the same: **the limiting does not change the settled solution**. Price: between iterations the equation is not exactly conservative, and it may settle more slowly. With `central` and `blended` the convection itself can give negative values; there the floor of the models stays, as today. The negative form of Spalart-Allmaras takes `S` to the right side whole, because its quantity may be negative.
- **D3.** With `linear_upwind` and the limited schemes the part is there already; `"always"` then gives the same bits as `"by_scheme"`.
- **D4.** Walls and given values: as with `linear_upwind` today, from the gradient of the wall cell. A wall function for `k` gives no such part, as its slope at the wall is zero.
- **D5.** Served: `simple` and `simplec` with constant density, and `k_epsilon`, `k_omega_sst`, `k_omega_wilcox`, `spalart_allmaras`. Refused at the key elsewhere, as untried: `rsm`, laminar and large-eddy models, runs in time, the coupled solver, gas. Those are later stages.
- **D6.** Hash and written case as before when the key has its default; with the default no operation is added.

## Exact solutions for the models

Without flow, far from walls and with the molecular viscosity negligible, each model has an exact solution that depends on `s = 1 + n.x` alone. The direction `n = (1, 2, 2)/3` is not along any side. Each was put into its equations with 60 digits; what is left is below 1e-29.

| Model | Solution | Exponents and factor |
| --- | --- | --- |
| standard k-epsilon | `k = s^a`, `eps = B s^(1.5a - 1)` | a = -4.974496, B = 1.827747 |
| SST, outer set | `k = s^a`, `omega = B s^(a/2 - 1)` | a = 0.2831454, B = 1.155936 |
| Wilcox 2006 | the same form | a = 0.5086636, B = 1.608536 |
| Spalart-Allmaras | `nuTilda + nu = s^q` | q = 1 / 2.622 |

## Rows

"Split bricks": bricks cut into six tetrahedra, inner points moved by a tenth of a cell. Errors are root mean squares over the cells, relative to the root mean square of the solution.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| M1 | the four exact solutions in the unit cube, exact values on all sides, split bricks 6, 12 and 24, `"always"`: order of the error of each quantity from 12 to 24 | at least 1.5 | second order expected, a quarter off for the moved points | 1.9 | 0.4 in the order | code verification |
| M1c | the same with `"by_scheme"`: order | at most 0.5 | the error does not vanish | 0.1 | 0.4 in the order | code verification (control) |
| M2 | the error at 24 cells with `"always"` over that of `"by_scheme"` | 0.2 | as M1 | 0.05 | 4 times | code verification |
| M3 | bricks that are not cut: the two values of the key | 1e-10 relative | no slant, no part | 1e-14 | 1e4 times | code verification |
| B1 | D2 alone: parts a thousand times the values, both signs, on tetrahedra: smallest solution of the system | above 0 | D2 | met | none needed | code verification |
| B2 | D2 alone: the residual at `q = q_old` against the whole part on the right side | 1e-12 relative | D2 | 1e-16 | 1e4 times | code verification |
| B3 | M1 from a start a thousand times too small and too large: cells on the floor of the model at any iteration | 0 | D2 | 0 | none needed | code verification |
| H1 | channel above, fixed force, split bricks 16, `upwind`, part in: distance of the mean speed from bricks over that of today | **decides**: at most 0.5 = the part is the third error of ADR 1808 | half, as P1 there | 1.0 | decides, no margin | solution verification (diagnosis) |
| H2 | the same with `tvd_van_leer` and with `linear_upwind`, part out | **decides**: at most 0.5 = the convection scheme is | half | 0.2 | decides, no margin | solution verification (diagnosis) |
| H3 | `upwind`, `linear_upwind` and `tvd_van_leer`, each with the part in and out, on split bricks 8 and 16 and on the free mesh 8 and 16: 24 runs, all reported with the lowest, mean and highest y+ | H1 and H2 on the free mesh too | as above | neither met on the free mesh | decides, no margin | solution verification (diagnosis) |
| F1 | plate, length 2, speed 1, viscosity 1e-6, wall function, split bricks: mean friction over the second half against Schlichting's `(2 log10 Re_x - 0.65)^-2.3`; distance with the key less that of today | 1 percentage point | "does not harm" | 0.1 | 10 times | validation (no harm) |
| F2 | backward-facing step of Driver and Seegmiller, split bricks: distance of the point of reattachment from the measured 6.26 step heights, with the key less that of today | 0.2 step heights | twice the scatter of the measurement | 0.05 | 4 times | validation (no harm) |
| C1 | H1, F1 and F2: iterations until the friction stays within 0.1 %, over those of today | 1.5 | an estimate | 1.1 | 1.4 times | solution verification (cost) |
| C2 | H1: time per iteration over that of today | 1.15 | one gradient and one sum per quantity | 1.03 | 0.12 | solution verification (cost) |
| C3 | H1, F1 and F2: residual of the velocity at the end over that of today | 3 | "settles no worse" | 1 | 3 times | solution verification (cost) |
| R1 | default against written default: hash, text, fields; `"always"` with `linear_upwind` against `"by_scheme"`: fields; every refusal of D5 | same bits; same bits; an error at the key | D3, D5, D6 | met | none needed | unchanged default output |
| R2 | `baseline_hashes`, case hashes, schema and inventory tests | unedited, green | D6 | green | none needed | unchanged default output |

M1 to M3, B1 to B3 and R1 become tests. H1 to H3 run with the throwaway program, which can take the part out of every scheme; F1, F2 and C1 to C3 with the real key. All on generated cases.

`turbulence.convection` has no limiter for `linear_upwind`; `solver.linear_upwind_limiter` acts on the momentum only. The limited scheme in H2 and H3 is therefore `tvd_van_leer`.

**Planted fault:** the part is left out with `"always"`. M1 and M2 must fail.

**Decision rule.** The key is accepted on the exact solutions: it is done if M1, M2, M3, B1, B2, B3, R1 and R2 hold, and F1, F2 and C1 to C3 show no harm. H1 to H3 do not judge the key but the claim about the channel:

- H1 met, H2 not: the part is the third error, and the channel has its cure here.
- H2 met, H1 not: the convection scheme is. The key stays, but it is **not** the cure of the channel; ADR 1808 and the documentation then say so, and the documentation names the scheme to use on tetrahedra.
- Both or neither: written down as open, with the numbers.

**Follow-up, not in this item:** if H2 is met, a warning of `validate` for `upwind` convection of the turbulence quantities on tetrahedra, and the question of the default.

**Not claimed:** solvers in time, coupled and gas solvers, `rsm`, large-eddy models, periodic pairs (they keep the straight part unless `periodic_scheme` treats them as inner faces), very flat cells, a change of the default.

## Amendment 1 (2027-01-01): a prediction for M1, before its first run

No limit changes. Reading the models while writing the tests showed one more place that is not exact on slanted cells. The cross diffusion of `omega` in SST and the term `cb2 |grad nuTilda|^2` of Spalart-Allmaras take their gradients from `green_gauss` without its correction for skewed faces. On tetrahedra that gradient is not exact even for a linear field, and it does not get better on a finer mesh. So:

- **k-epsilon and Wilcox**: no such term acts in their exact solutions. M1, M1c and M2 judge the key alone.
- **SST and Spalart-Allmaras**: M1 and M2 may be missed because of that term, with the slanted part right. This is a guess until the run.

The tests therefore judge each model on its own and print the error of both gradients of the exact values beside it, which judges nothing. A miss stays a miss; the gradient would be an item of its own.

The models refuse a mesh without a wall. The cube of M1 therefore comes with one separate cell, a million sides away, which carries the wall and is left out of every error.

## Amendment 2 (2027-01-01): row F2 is missed, and the step again with F-1760

**F2 is missed.** Hosted run 53066768433, the step as registered: reattachment at 6.427 step heights today and at 6.696 with the key, measured 6.26. The distance grows by 0.269, the limit is 0.2. The limit stays. By the decision rule the key is then not without harm: it stays off by default, and the item is partial at most.

**What is asked now.** F-1760 ([ADR 1816](https://github.com/c4ss/rcfd/tree/f1760-convection-of-omega/docs/adr)) changes how the convection rebuilds `omega` on a face. ADR 1808, amendments 7 and 8, found `omega` near the wall too high by false convection. Today's 6.427 may contain that error, and it may cancel a part of the error that this key removes. **That is a guess.** The two rows below were written after the two values of F2 were known, and before any run of the step with F-1760. They do not judge F2 again.

Same mesh, same case, same number of iterations; `T` = 6.427 today, `S` = 6.696 this key alone, `O` = F-1760 alone, `B` = both, `d(x)` = distance from 6.26. All four are run with one program, so that `T` and `S` are repeated; if they differ from the values above by more than 0.01 the program is not the same and nothing is judged.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| F3 | `d(B) - d(O)`: what this key adds on top of F-1760 | at most 0.2 | that of F2 | 0.27, as in F2 | none: a miss is expected if the two act apart | validation (no harm) |
| F4 | the guess that the two errors cancel today: `O` is at least 0.1 from `T`, and `d(B)` is at least 0.1 below `d(S)` | **decides**: both = the guess holds here; else it does not | half the limit of F2 | no estimate | decides, no margin | validation (diagnosis) |

If F4 holds, the two keys belong together and the documentation says so. If it does not, 6.696 stays as harm of this key on this case, with no excuse. One flow on one mesh with one model is no proof either way: the mesh has not been refined.

## Amendment 3 (2027-01-01): the rows after the first runs

Hosted runs 53062549787 (tests) and 53066768433 (channel, step). No limit has changed.

| Row | Found | Limit | Result |
| --- | --- | --- | --- |
| M1, M1c, M2 k-epsilon and Wilcox | every quantity within the limits | as registered | met |
| M1 SST `k` | order 1.79, error over that of today 0.018 | 1.5; 0.2 | met |
| M1, M2 SST `omega` | order -0.10, ratio 0.748 | 1.5; 0.2 | **missed** |
| M1, M1c, M2 Spalart-Allmaras | order -0.03, control 0.67, ratio 0.784 | 1.5; at most 0.5; 0.2 | **missed** |
| M3 | met | 1e-10 | met |
| B3 | k-epsilon from a start a thousand times too small: 1020 hits of the floor | 0 | **missed**; the cause is open |
| R1 | no result: the case text of the test was not valid | same bits | to be run again |
| H1 | split bricks 16: mean speed 20.732 with the part, 20.826 today, bricks 19.411: distance over that of today 0.93 | 0.5 | **not met** |
| H2 | `linear_upwind`: 19.450, 0.03. `tvd_van_leer`: `omega` runs away at step 42 | 0.5 | met with `linear_upwind`, no value with `tvd_van_leer` |
| H3 | free mesh 16: H1 0.99, H2 with `linear_upwind` 0.25, but today's run there had not settled | 0.5 | reported |
| F2 | amendment 2 | 0.2 | **missed** |

**The misses of M1 are as amendment 1 expected.** The Green-Gauss gradient of the exact values is 0.70 off on each of the three meshes, relative to the gradient itself; the least-squares gradient is 0.010 off for `omega` and 0.003 for `nuTilda` on the finest and halves with the cells. The cross diffusion of SST and the term `cb2 |grad nuTilda|^2` use the first. That this alone explains the misses has not been shown: nobody has run the models with the other gradient. It is an item of its own.

**The channel.** By the decision rule the convection scheme is the error there, and the part of the diffusion is not. Leaving out the part is a true error, as M1 shows for k-epsilon, Wilcox and the `k` of SST, but it moves this channel by 0.5 percent only.

**A limit to the advice.** The record meant to name the scheme for tetrahedra. `linear_upwind` was nearest here, but it is no safe default: between two plates with an inlet, on a coarse free mesh (the case of R1), `omega` ran away in the second iteration with SST, and Wilcox failed there too, with and without this key. In the periodic channel it settled on all four meshes. `tvd_van_leer` ran away on both meshes of 16 cells. The documentation says both. F-1760 works on the cause.

**B3** now prints the hits without the key beside those with it, so that the next run tells whether the model reaches the floor by itself. The limit stays at 0 with the key. **R1**: the text of the case is corrected. With `linear_upwind` the test compares after one iteration, for the reason above, and it compares the eddy viscosity too.

## Amendment 4 (2027-01-01): meshes that are all cut the same way, and the step on a mesh that is not

The agent of F-1752 found (ADR 1808, amendment 10) that split bricks cut alike give the mesh a preferred direction. Periodic across, the channel drifts sideways by 3.5 against 21.7 along. Between symmetry planes, as in every row here, the drift becomes a roll, and the mean speed depends on the width: 19.33, 18.53 and 18.80 for 4, 8 and 16 cells. This was measured there and not repeated here.

**What that does to the rows of amendment 3.**

- **H1 and H2 on split bricks are doubtful.** The distances of 1 to 7 percent from the bricks are as large as what the roll does. The ratio 0.03 of H2 says nothing.
- **The reading "the convection and not the diffusion" rests on the free mesh alone** (H3: 0.99 and 0.25), which does not drift. Today's run there had not settled, so the two ratios are rough.
- **M1 to M3 are not touched**: no flow in them.
- **F1 and F2 use meshes that are cut alike, between symmetry planes.** They may have a roll too; nobody has looked. F2 stays missed as registered.

**The step again.** The mesh is cut so that each brick is the mirror image of its neighbours, in all three directions; nothing else changes. This is written before any run on it, and before any run of F3 and F4.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| F5 | F2 on the mirrored mesh: `d(S) - d(T)` | 0.2 | that of F2 | no estimate | unknown | validation (no harm) |
| F6 | largest speed across, in the plane of the samples, over the speed of the inlet, today's keys: both meshes | reported, judges nothing | shows whether there is a roll | larger on the mesh that is cut alike | none | solution verification (diagnosis) |

**F3 and F4 are judged on the mirrored mesh**, with `T` and `S` from there. They are run on the first mesh as well and reported. F5 does not undo F2: if F5 holds, the record says that the harm of F2 depends on the mesh, and the item stays partial.

## Amendment 5 (2027-01-01): which fit the rows of the step use, before the runs of F3 to F6

F-1760 depends much on how the gradient is fitted: its agent found the channel at -3.4 percent with `solver.linear_upwind_gradient = "point_neighbours"` and at +9.1 percent without. **Every row of the step and the plate in this record has had that wider fit from the start**, today's too, and so F-1760 in F3 and F4 is the set that users would get. To show what the fit does here, one setting is added on both meshes: F-1760 with the default fit. It is reported and judges nothing (F7). "Both keys" stays, since F3 and F4 need it.

The runs use the program of `f1760-convection-of-omega` at 3766a9d82, ten in all: five settings on two meshes.

## Amendment 6 (2027-01-01): B3 and R1

Hosted run 53073173752.

- **R1 is met**: hash, text and fields of the written default; `"always"` with `linear_upwind`; every refusal.
- **B3 is missed for one case of eight**: k-epsilon from a start a thousand times too small touches the floor 1020 times on the way, counted over all cells and iterations; without the key 38 times. So the model does it by itself, and the key makes it much worse. The other seven cases never touch it. The run settles, and the settled solution is that of M1. The cause has not been looked for. The case is an ignored known-miss test; the other seven are still judged.

## Amendment 7 (2027-01-01): without F-1747

F-1747 (`solver.face_velocity`) is parked: on a large mesh with layers it runs away, and two bounds did not stop it. This item was built on top of it and of F-1752. It now stands on `main` alone, with its own commits in their order; the reasons for a refusal (D5) are a copy in the file of the key. What this changes:

- **The channel, step and plate (F, H and C rows, F3 to F7) were run with `face_velocity = "face_centre"` and `change_along_wall = "wall"`.** They stand as measurements with two keys that `main` does not have. Nobody has run them without.
- **M, B and M3 rows** use the models alone, without the flow solver, so they do not depend on it.
- **R1 and R2** have to pass again on this branch. They compare bits on one program.
- The free mesh of R1 is the same file under a name of its own.

## Amendment 8 (2027-01-01): on the mirrored mesh every run with F-1747 runs away

Hosted run 53074784948, the job with the mirrored mesh: the plate and the step run away within 32 to 335 iterations in **all** settings, today's included. So F3 to F6 have no result there, and nothing is said about this key or F-1760.

The plate was then run by hand on the mirrored mesh, today's setting, one key left out at a time, 600 iterations at most:

| Left out | End |
| --- | --- |
| nothing | runs away at 332 |
| `face_velocity = "face_centre"` (F-1747) | settles at 346, residual 1e-8 |
| `linear_upwind_gradient = "point_neighbours"` | runs away at 44 |
| `change_along_wall = "wall"` (F-1752) | runs away at 350 |
| all three | runs away at 35 |
| all three, and `convection = "upwind"` for the velocity | settles at 282 |

So on this small general mesh F-1747 makes a run fail that settles without it, as on the large mesh for which it was parked. And the default fit of `linear_upwind` fails here with or without F-1747; the wider fit is needed.

**The rows have to be run without F-1747**, which `main` does not have either. Before that run: F3 to F7 keep their limits, and every setting of them leaves out `face_velocity` and `change_along_wall`.

## Amendment 9 (2027-01-01): the last runs of the step, before they start

Program: `main` with F-1746 and with F-1760 (branch `f1760-omega-times-distance` at 047702467), without F-1747 and F-1752. Case: that of F2 without `face_velocity` and `change_along_wall`. Meshes:

- **Free tetrahedra** from a mesher, 0.5 step heights deep, cells at the walls and behind the step of 0.12, 0.08 and 0.055 step heights: 60 048, 154 566 and about 415 000 cells. Cells grow away from there.
- **The mirrored mesh** of amendment 4, one size.

Settings: `T` = today with the wider fit (`point_neighbours`); `D` = today with the default fit, on the two coarser free meshes only; `O` = `T` and F-1760, the set its users would get; `S` = `T` and this key; `B` = `T` and both. On the mirrored mesh `T`, `O` and `B`.

A run counts only if it ends with a residual of the velocity of at most 1e-5 and one point of reattachment. A run that does not is written down as such.

| Row | Check | Limit | Estimate | Kind |
| --- | --- | --- | --- | --- |
| F8 | `d(S) - d(T)`, free mesh 0.055 (F2 again, on a mesh without a preferred direction) | 0.2, as F2 | unknown | validation (no harm) |
| F3 | `d(B) - d(O)`, free mesh 0.055 | 0.2 | unknown | validation (no harm) |
| F4 | `O` at least 0.1 from `T`, and `d(B)` at least 0.1 below `d(S)`, free mesh 0.055 | decides | unknown | validation (diagnosis) |
| F9 | does this key improve what F-1760 alone does not reach: `d(O) - d(B)`, free mesh 0.055 and mirrored mesh | **decides the item**: at least 0.1 on both, else the key is parked | not met | validation |
| F10 | reattachment of every setting on the three free meshes; change from 0.08 to 0.055 | reported. Above 0.2 the mesh is too coarse for F3, F4, F8 and F9, and they are then open | unknown | solution verification |

Row W5 of ADR 1816, `d(O) - d(T)` at most 0.2, is read from the same runs on the free mesh 0.055 and belongs to that record. F5 is dropped: F8 takes its place. F2 stays missed. **There are no further runs for this item**; if F9 is not met or is open, the key does not go to `main`, and this record does.

## Amendment 10 (2027-01-01): the last runs of the step; the key is parked

Hosted run 53081879522, 5000 iterations at most. The time limit of the run, 350 minutes for a job and just below the six hours that GitHub allows, stopped all three jobs with free meshes. `d` is the distance from the measured 6.26.

| Mesh | Setting | Residual of the velocity | Reattachment | `d` | Counts |
| --- | --- | --- | --- | --- | --- |
| free 0.12 | T | 5.6e-7 | 6.907 | 0.647 | yes |
| | D | runs away at iteration 291 | | | no |
| | O | 2.8e-6 | 5.703 | 0.557 | yes |
| | S | 3.2e-6 | 6.577 | 0.317 | yes |
| | B | 3.4e-6 | 5.349 | 0.911 | yes |
| free 0.08 | T | 6.3e-7 | 6.888 | 0.628 | yes |
| | D | 7.3e-3 | none | | no |
| | O | 1.2e-6 | 5.633 | 0.627 | yes |
| | S, B | stopped by the time limit | | | no |
| free 0.055 | T | 5.3e-4 | 7.325 | 1.065 | no |
| | S | 3.3e-4 | 6.968 | 0.708 | no |
| | O, B | stopped by the time limit | | | no |
| mirrored | T | 2.5e-6 | 6.188 and 6.299 | below 0.08 | no, two points |
| | O | 3.3e-6 | 5.894 and 5.990 | 0.27 to 0.37 | no, two points |
| | B | 2.5e-9 | 6.169 and 6.277 | below 0.1 | no, two points |

**F8, F3, F4, F9 and F10 are open:** no run on the finest free mesh counts, and every run on the mirrored mesh has two changes of sign close together. By amendment 9 the key therefore does not go to `main`.

What the other runs show, without deciding a row:

- With F-1760 the key moves the point the wrong way on the free mesh 0.12: `d` grows from 0.557 to 0.911. On the mirrored mesh it moves it the right way. So it is no cure that can be relied on.
- Alone, on the free mesh 0.12, it brings the point closer, from 0.647 to 0.317.
- F-1760 and this key both move the point upstream. On the free meshes F-1760 alone already goes from 0.65 too long to 0.56 and 0.63 too short.
- The default fit does not hold on these meshes at all. `point_neighbours` does.

**Decision.** F-1746 is parked. The code, its tests and the exact solutions that it meets stay on the branch `f1746-slanted-diffusion`. This record goes to `main`. To take it up again, the finest mesh needs a start from the result of the coarser one and more than six hours.
