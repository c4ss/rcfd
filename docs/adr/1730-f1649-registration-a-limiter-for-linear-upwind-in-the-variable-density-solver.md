# ADR 1730: F-1649 registration: a limiter for linear_upwind in the variable-density solver, and a set-up that says when it is needed

Status: **REGISTERED 2026-12-28, written before any code of F-1649 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. The lead's message of 2026-12-28 is the brief. Brief: [docs/adr/briefs/f1649-vd-linear-upwind-limiter.md](briefs/f1649-vd-linear-upwind-limiter.md). Base: 51d5a401a.

Size (agent): done; 0; 0; 0; 300000

Read: `varden.rs`, `gradient.rs`, the limiter in `simple.rs` and `pimple.rs`, the rules SV302 and SV306, [ADR 0081](0081-wave36b-solver-robustness-follow-ups.md) part L, [ADR 0172](0172-job49j-set-up-warnings-sv301-at-the-settled-step-one-warning-path-linear-upwind-wall-risk-sv302-guard-hint-and-correctors-in-the-plots.md) D3 and D4, and [ADR 1663](1663-f1504-registration-the-variable-density-solver-on-a-mesh-that-stretches.md) amendment 2.

## The question

On very flat tetrahedra a run of the variable-density solver ends with "diverged" at the default `solver.convection = "linear_upwind"`, with a mesh at rest too. A diagnosis made before this text (three meshes of a closed drum, 2520 tetrahedra, 40 steps, compressible and low Mach):

| Smallest cell / mean | `linear_upwind`, compressible | low Mach | `upwind`, `tvd_minmod`, `tvd_van_leer` |
|---|---|---|---|
| 0.013 | ends in step 2 | ends | 40 steps |
| 0.052 | step 9 | ends | 40 steps |
| 0.095 | step 10 | 40 steps | 40 steps |

A quarter of the time step, more relaxation and SIMPLE in place of SIMPLEC did not help. First order had to act on momentum **and** energy.

**Why.** The matrix holds the first-order part. The rest, `grad(u)_U . (x_f - x_U)`, is taken from the last inner iteration. On a flat cell the least-squares gradient is a difference over the thickness `h`, while `|x_f - x_U|` is of the size of the cell's width `w`. An error `e` of one cell comes back as about `(w/h) e` on its faces, and the iterations grow where that is more than the implicit part takes away. With a smaller time step the same holds as long as the flux through a face is large against `rho V / dt`, and `V` is small in just these cells. A limiter bounds the face value by the cell's neighbours, so `(w/h) e` cannot appear.

## Design

- **D1, the solver.** `VdSettings::linear_upwind_limiter: Option<Limiter>`, `None` by default. With a value and a `linear_upwind` scheme the gradient is multiplied by its limiter factor in the convection of each velocity component, in the convection of the energy (total enthalpy, or temperature in the low-Mach mode), and in the density at the faces. The laplacians keep the full gradient, as in `simple.rs`. With `None` no operation is added, so all bits stay.
- **D2, the case.** `solver.linear_upwind_limiter = "barth_jespersen"` is accepted with a gas of variable density, steady and in time, on fixed and moving meshes. With another scheme it stays an error at the key. No new key.
- **D3, the set-up.** A new warning **SV323**: variable density, `linear_upwind` without limiter, and an internal face whose angle between its normal and the line between the two cell centres is at or above a level. It names the angle, the place and the three ways out. No automatic fix, since each costs accuracy.
- **D4, the level is measured, by this rule and not by judgement.** Family A: the drum of the diagnosis (24 faces around, 4 rings, 5 layers, radius and length 0.05 m), inner points moved by 0 to 1.6 mm in steps of 0.2 mm, four seeds, two modes, 40 steps, start velocity (10, 3, 5) m/s, step 1.5625e-4 s. The level is the largest whole number of degrees that is not above the steepest face of any run of A that ends early. It is then tried on family B, which had no part in it: 16 around, 3 rings, 8 layers, radius 0.03 m, length 0.1 m, points moved by 0 to 2.0 mm in steps of 0.25 mm, four other seeds, start velocity (30, -5, 12) m/s, step 6e-5 s.
- **D5, the message.** A run in time or steady that ends with "diverged" names the limiter, a TVD scheme and `upwind` where SV323 holds for the mesh at that moment, and says that a smaller time step does not help. In every other case the text stays as it is.

## Checks

Tests: `crates/rcfd-fv/tests/varden_limiter_f1649.rs`, a unit test in `varden.rs`, and `crates/rcfd-api/tests/vd_limiter_f1649.rs`. The sweep of D4 is a script with the program; its table goes into the results.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L1 | six drums as in A, made by the test: with the limiter 40 steps in both modes; without it at least one ends early in each mode | all; at least 1 | the brief | all; 4 | exact | code verification |
| L1m | the same limited runs: change of the mass over the run | 1e-9 | tolerance table, closed form exact for the discrete problem | 1e-12 | 1000 | code verification |
| L1s | the sweep: no run of A or B ends early with the limiter where `upwind` goes through | 0 | the brief | 0 | exact | code verification |
| L2 | the closed cylinder of F-1504 with the limiter, both modes: C1, C2, C3 as in ADR 1663 | 2 percent; 1e-12; 2 percent | ADR 1663 | 0.4 percent; 3e-15; 0.2 percent | 5 | code verification |
| L3 | order, smooth flow without extrema, squares, 20, 40, 80 cells a side: L2 error of speed and temperature, order of the finer pair | at least 1.5 each | tolerance table, within 0.5 of the formal order 2 | 1.9 | 1.3 | solution verification |
| L3x | the same with a profile that has a maximum and a minimum inside | at least 1.5 each | the same | 1.8 | 1.2 | solution verification |
| L3t | the flow of L3 on triangles: L2 error with the limiter against that of `upwind`, finest mesh | at most 1/2 | the brief ("not first order everywhere") | 1/5 | 2.5 | solution verification |
| L3u | control: `upwind` in L3, order of the finer pair | at most 1.2 | formal order 1 | 0.95 | 1.3 | solution verification |
| L4 | the density at the faces beside a jump of 1 to 3: within the values of the neighbours with the limiter, outside them without | met | D1 | met | exact | code verification |
| L5 | the key: accepted with an ideal gas, steady and in time; refused with `upwind` and `tvd_minmod` at the key | met | D2 | met | exact | code verification |
| L6 | SV323 on a drum of L1, silent with the limiter, with `upwind`, with `tvd_minmod`, at constant density and on a box of hexahedra | met | D3 | met | exact | code verification |
| L7 | family B: share of the runs that end early whose steepest face is at or above the level of A | at least 0.9 | the brief; the share is mine | 1 | 1.1 | code verification |
| L8 | the message of an early end on a drum names the limiter, `tvd_minmod` and `upwind`, and not a lower `solver.dt`; an early end with `upwind` keeps the old text | met | D5 | met | exact | code verification |
| L9 | unedited: the hash test of the ideal gas, the tests of the solver, `baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |

**The flow of L3.** Inviscid gas at constant pressure, all of it moving in one direction `d` at 30 degrees to the axis; speed and temperature depend on the distance across `d` only. Then `u . grad u = 0`, `u . grad T = 0` and `div(rho u) = 0`, so it is an exact steady solution for any two profiles, and momentum, energy and density are all convected. Speed 20 (1 + 0.3 s) m/s and temperature 300 (1 + 0.2 s) K with `s = sin` of the distance across: less than half a wave without an extremum for L3, a full wave for L3x. Values on the two inflow sides, exact gradients on the two outflow sides, the pressure given there.

**Reported without a limit.** How many runs of A and B at or above the level go through all the same (false alarms); inner iterations of the limited runs beside `upwind`; the ratio of the limited to the unlimited error in L3.

**Planted faults**, each committed as a patch. M1: the energy is not limited; L1 must fail. M2: the factor is 0, which is first order; L3 must fail. M3: the density is not limited; L4 must fail. M4: the message always names the time step; L8 must fail.

**Decision rule.** Done if every row is met on Linux and on Windows and every planted fault is caught. If L1 or L1s is missed, the limiter is kept as an option only if L2 to L5 hold, SV323 and the message name the schemes that did run and not the limiter, and the item is partial.

## Not covered

- The default scheme is not changed: that would change every result of the solver.
- The explicit viscous flux on faces far from orthogonal has a limit of its own at a large viscosity (seen at 0.018 Pa s). No convection scheme cures that.
- `linear_upwind` for the density alone, beside another scheme for momentum, stays without limiter; it ran on the three meshes of the diagnosis.
- Limiters other than Barth-Jespersen, and a check of the level on meshes of other kinds than drums.
- No comparison with a measurement.

## Addendum 1, 2026-12-28: the sweep of D4

Made with a release build of the program on Windows after the code of D1 stood. 66 meshes, two modes, four schemes, 528 runs. The program refused nine meshes itself (a cell turned over, or a face above 85 degrees); 57 meshes were run. "Ends early" counts a run that says "diverged".

| Scheme | A, 58 runs | B, 56 runs |
|---|---|---|
| `linear_upwind`, no limiter | 10 end early | 6 end early |
| `linear_upwind`, limiter | 0 | 0 |
| `upwind` | 0 | 0 |
| `tvd_minmod` | 0 | 0 |

**The level.** The runs of A that end early have their steepest face at 72.50, 74.40, 75.45, 77.29, 78.35 (twice), 80.17 (twice) and 81.93 (twice) degrees. By the rule of D4 the level is **72 degrees**.

- **L7 met:** all six early ends of B are at or above it (81.25 to 84.92 degrees; 1.0 against 0.9).
- **L1s met:** no limited run ends early.
- **False alarms:** 46 runs of the default scheme lie at or above the level, 20 of A and 26 of B; 16 end early and 30 go through. Below it all 68 go through. The angle alone does not decide: in B nothing ends early between 72 and 81 degrees. The warning therefore gives these numbers and calls itself a risk.

**Inner iterations**, mean over a run, then over the runs that went through (cap 200):

| Scheme | below 72 degrees | 72 degrees or more | worst run |
|---|---|---|---|
| `linear_upwind`, no limiter | 20.4 (68 runs) | 47.2 (30 runs) | 161 |
| `linear_upwind`, limiter | 21.9 | 32.4 (46 runs) | 136 |
| `tvd_minmod` | 13.8 | 24.0 | 141 |
| `upwind` | 11.1 | 15.5 | 79 |

Single steps reach the cap with every scheme, `upwind` too. The limiter costs no more iterations than the unlimited scheme, and about twice those of `upwind`.

**Choice made after the sweep, before the tests ran.** The six drums of L1 have moves of 1.4 and 1.5 mm and are picked by the mesh alone (77.5 to 84.5 degrees, no cell turned over), since most meshes at 1.6 mm have cells turned over.

## Amendment 1, 2026-12-28: two set-ups were wrong, before the corrected run

The first run of the tests (52286487733, Windows) met L1, L1m, L2, L3t, L3u, L4, L5 and L6 and missed L3 and L8.

**L3, missed:** order 1.08 for the speed (limit 1.5) and 1.69 for the temperature. The limiter is not the cause: without it the orders are the same, 1.08 and 1.69, and the errors at 80 cells differ by 0.05 percent (6.351e-5 and 6.354e-5). L3x did not run after this.
The cause, by reading: at a side with a given pressure the solver takes the volume flux from the cell and not from the face (`boundary_hby_a`: "the owner value elsewhere"). That is exact only where the velocity does not change along the normal of that side. The flow of L3 leaves at 30 degrees, so its velocity does change there, and an error of first order enters through the outlet with every scheme. This is a limit of the outlet that was there before; it is not changed here.

**Corrected set-up.** The flow goes along x and depends on y only, so nothing changes along the normal of the outlet. The mesh is bent instead: `y -> y + 0.1 sin^2(pi x) sin(pi y)`, which is straight at the inlet and the outlet and oblique to the flow between them. Speed and temperature have the same two profiles across y, with waves of 2 (no extremum) and 2 pi. The two long sides have the exact values and no flux through them. The checks L3, L3x, L3t and L3u keep their limits. The first set-up stays as an ignored record.

**L8, half missed:** the default scheme gives the right message on the four drums that end early. No drum ended early with `upwind` at 0.018 Pa s, so the control showed nothing. That viscosity ended a run on another mesh. A trial with the program found no early end up to 1 Pa s on these drums, but one at a start velocity of (600, 180, 300) m/s, faster than sound.
**Corrected control:** `upwind`, 1.8e-5 Pa s, that start velocity. The limit stays, and the first control stays as an ignored record.

## Addendum 2, 2026-12-28: unfinished

F-1649 is **not done**. Run 52286487733 gave numbers for Windows only and was cancelled on Linux. Met there: L1, L1m (at most 1.3e-13), L2 (C1 0.363 percent, C2 2.7e-15 at most, C3 2.0482 for 2.0445), L3t (0.35 and 0.02 of the error of `upwind`), L3u, L4, L5 and L6, and the tests of the solver that ran beside them. L3t and L3u are to be met again on the bent mesh.

Open: run 52292743067 has the set-ups of amendment 1 on both systems, `clippy`, `baseline_hashes` and the four planted faults. Its results are not in yet, and nothing here is judged without them.

## Amendment 2, 2026-12-31: L3t missed, a fault of the limiter on triangles; before the code of the repair and before its run

**Run 52292743067** (Linux and Windows, set-ups of amendment 1): every row is met and every planted fault caught, except **L3t**. On the bent triangles with 80 cells a side the limited scheme has 0.95 of the error of `upwind` for the speed and 0.42 for the temperature; the limit is 0.5. Its order is 0.98 and 1.05. On squares it is 2.00 and 2.40.

**The cause.** Two calculations, both outside the tests.

1. The exact profile was put on the mesh and the limiter factor worked out by hand (a script, no solver). The factor bounds a face value by the range of the cell and its neighbours *across faces*. A triangle has three of them, and on a bent mesh they need not lie on both sides of the cell in the direction of the gradient. So 8 to 12 percent of the cells are cut although the profile has no extremum, and that share does not fall with the mesh. The error of the face values is then of first order, 5.2e-5 at 80 cells where the unlimited scheme has 5.7e-6. If the range takes in every cell that shares a **point** with the cell, only cells at the edge are cut (1.3 percent at 80 cells, falling with the cell size) and the error is that of the unlimited scheme.
2. The program was run on the same meshes. At 40 cells the error of speed and temperature against `upwind` is 0.28 and 0.10 without a limiter, 0.74 and 0.44 with it, and 0.89 and 0.71 with `tvd_minmod`.

So the check can hold and the scheme is at fault. A tetrahedron has four neighbours across faces and is worse off in the same way.

**D1a, the repair.** A new `Limiter::BarthJespersenPoints`: the factor of Barth and Jespersen with the range over all cells, and all given boundary values, that touch a point of the cell. A linear field is then not cut inside the domain on any mesh whose cells around each point surround it. The variable-density solver uses it for `solver.linear_upwind_limiter = "barth_jespersen"`; the key had no meaning there before, so no result of a released version changes. The constant-density solvers keep the range across faces, bit for bit.

**What could go wrong.** A wider range is a weaker bound. On very flat cells the runs must still go through. So L1, L1m, L1s and L2 are made again, the sweep of addendum 1 included, with the limits they have. L4 holds for the new factor on its row of cells. L3, L3x, L3t and L3u are made again with their limits.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L10 | a linear field on bent triangles and on tetrahedra with moved points: factor of the new limiter in every cell that touches no edge of the domain | 1 less 1e-9 | exact by the derivation | 1 | exact | code verification |
| L10c | control: the range across faces cuts some of these cells on both meshes | at least 1 | cause 1 | 8 percent | | code verification |

**Planted fault M5:** the variable-density solver takes the range across faces; L3t must fail.

**Decision rule.** As registered. If a flat drum ends early with the wider range, D1a is taken back, L3t stays a recorded miss, and the item is partial.

## Amendment 3, 2026-12-31: what the repair gives, and L3t for the speed cannot be met; before the hosted run

Made with the program after D1a stood, as trials to find the cause; the hosted run judges.

**Flat drums.** The sweep of addendum 1 again, the same 57 meshes in two modes: none of 114 limited runs ends early, and the unlimited scheme ends early in the same 16. Inner iterations of the limited runs, mean: 18.2 below 72 degrees and 34.2 from there on (21.9 and 32.4 with the range across faces); worst run 179.

**Bent triangles**, L2 error of speed and temperature:

| Scheme | 40 cells a side | 80 cells a side | against `upwind` at 80 |
|---|---|---|---|
| `linear_upwind`, no limiter | 1.234e-3, 1.68e-4 | 6.153e-4, 6.1e-5 | 0.546, 0.071 |
| limiter over the points (D1a) | 1.232e-3, 1.76e-4 | 6.181e-4, 6.8e-5 | 0.549, 0.079 |
| limiter across faces (before) | 2.121e-3, 7.48e-4 | 1.072e-3, 3.6e-4 | 0.952, 0.420 |
| `upwind` | 2.252e-3, 1.71e-3 | 1.126e-3, 8.6e-4 | 1 |

The limiter now costs nothing on this flow. **The limit of L3t, one half, is still missed for the speed, by the scheme without a limiter too.** No limiter can be better than that, so the check cannot hold as registered. It is not moved: it stays as an ignored record, and the item is **partial**.

**Where the rest comes from.** The speed is of first order on these triangles with every scheme. The solver takes the velocity to a face by the distance-weighted mean of the two cells. On triangles the line between the centres does not pass through the middle of the face, and the mean is then off by the gradient times that distance, which is of first order. The run with the central density supports this: density and speed have their errors on opposite sides there, and the error of the speed falls to 2.3e-4. That the skewness is the whole of it is inferred, not shown. It concerns the mass flux and not the convection scheme, it was there before, and a repair changes results of the default. It is a matter for an item of its own.

**Added row**, for what the limiter itself answers for. Its numbers are known from the table above, so it guards the repair and proves nothing new.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L3v | bent triangles, 80 cells a side: error of speed and temperature with the limiter against that without | at most 1.25 | the brief ("not first order everywhere"); the number is mine | 1.005; 1.10 | 1.1 | solution verification |

L3t is judged for speed and temperature together as registered. M5 must fail L3v (1.7 and 5.9 with the range across faces).

## Amendment 4, 2026-12-31: two checks showed less than registered; before the code of the change and before its run

**Run 52899196094** (Linux and Windows, code of D1a): L1 to L6, L8, L3v, the tests of the solver, `clippy` and `baseline_hashes` pass, and four of five planted faults are caught. Two things are red. The solver code is not the cause of either and does not change.

1. **L10c is missed on the tetrahedra.** The range over the points cuts no cell on either mesh, as registered. The control, the range across faces, cuts 130 of 648 cells on the triangles and **0 of 1296** on the tetrahedra. The field rises along (0.2, 1, 0), and these tetrahedra have neighbours on both sides in that direction. A script with the same mesh gives 111 of 1296 along (1, -1, 0.3), and none over the points for thirty pairs of direction and movement. So amendment 2 said too much: whether tetrahedra are cut depends on the direction and on how far the points move.
2. **M1 is not caught.** With the range over the points the six drums run 40 steps although the energy is not limited. L1 therefore does not show that the energy is limited, and no other row does.

**Changed set-up of L10c:** the field on the tetrahedra rises along (1, -1, 0.3). Mesh and limit stay. The number is known, so this row guards and proves nothing new.

**Added row.** The flow along x of amendment 1 at one speed, 20 m/s, with a step of the temperature from 300 to 600 K at y = 0.503. Trials with the program, largest overshoot as a share of the jump:

| Mesh, 40 cells a side | no limiter | limiter | limiter, energy not limited (M1) | `upwind` |
|---|---|---|---|---|
| bent squares | 0.103 | 0.000 | 0.103 | 0.000 |
| bent triangles | 0.452 | 0.142 | 0.429 | 0.000 |

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L11 | temperature step on bent squares, 40 cells a side: overshoot and undershoot with the limiter | at most 0.01 of the jump | D1: the limiter bounds the energy; the number is mine | 0.000 | | code verification |
| L11c | control: the same without a limiter, the larger of the two | at least 0.05 | the trial | 0.10 | 2 | code verification |

**M1 must now fail L11** instead of L1.

**A limit for the user:** on triangles the limiter lowers the overshoot of a step to a third and does not remove it (0.18 at 20 cells a side, 0.14 at 40). Barth and Jespersen bound the values at the faces, which does not bound the solution. Where no overshoot is allowed, `upwind` had none here.

## Addendum 3, 2026-12-31: results

Run 52899196094 (Linux and Windows: all rows, the tests of the solver, `clippy`, `baseline_hashes`, five faults) and, after amendment 4, run 52904892765 (the rows of `varden_limiter_f1649.rs`, `clippy`, four faults). No file under `src` changed between them. Linux and Windows agree in every digit shown unless two numbers are given.

| Row | Result | Limit | Met |
|---|---|---|---|
| L1 | all 12 limited runs go 40 steps; without the limiter 10 of 12 end early on Linux, 9 on Windows | all; at least 1 per mode | yes |
| L1m | at most 1.3e-13; 1.2e-13 | 1e-9 | yes |
| L1s | 0 of 114 limited runs end early, 16 without (program, Windows only) | 0 | yes |
| L2 | C1 0.363 percent, C2 at most 3.3e-15, C3 2.0482 for 2.0445 | 2 percent; 1e-12; 2 percent | yes |
| L3 | orders 2.00 and 2.40 | 1.5 | yes |
| L3x | 1.78 and 1.76; the error at 80 cells is 2.7 and 4.6 times that without the limiter | 1.5 | yes |
| L3t | 0.549 for the speed, 0.079 for the temperature | 0.5 | **no** |
| L3u | 1.00 and 0.99 | 1.2 | yes |
| L3v | 1.005 and 1.10 | 1.25 | yes |
| L4, L5, L6, L8 | met | | yes |
| L7 | 1.0, sweep of addendum 1 | 0.9 | yes |
| L9 | pass, no existing test edited | | yes |
| L10, L10c | over the points 0 cells cut; across faces 130 of 648 and, with the direction of amendment 4, 111 of 1296 | 0; at least 1 | yes |
| L11, L11c | 0.0000; 0.1028 of the jump | 0.01; 0.05 | yes |

**Planted faults**, all caught: M1 by L11 (since amendment 4), M2 by L3, M3 by L4, M4 by L8, M5 by L3v.

**Steady residuals stall.** On the bent triangles at 80 cells a side the limited run stands at a residual of 8.6e-4 (Linux 8.9e-4) after 1500 iterations, where the unlimited one meets 1e-9 after 525. On squares it stands at 9.0e-5. The errors above are taken there. The constant-density solvers do the same with this limiter (`docs/case-schema.md`). A steady run with a tight tolerance then ends at its iteration limit.

**Decision: partial**, for L3t alone. The limit is not moved.

**For a user.** No mesh of the sweep needs `solver.convection = "upwind"`. A mesh with faces of 72 degrees or more (SV323) needs the key set, since the default stays without limiter. `upwind` stays the choice where a steady run on such cells must converge tightly (1.8e-9 on these triangles) or where no overshoot is allowed.

**For the lead: roadmap entries.** In `docs/roadmap/proposals/1730-F-1649.json`: F-1649 partial, one follow-up `mass-flux-skewness`.
