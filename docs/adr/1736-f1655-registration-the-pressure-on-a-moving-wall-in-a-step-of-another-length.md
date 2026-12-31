# ADR 1736: F-1655 registration: the pressure on a moving wall in a step of another length

Status: **PARTIAL 2026-12-31. The repair works behind the key `dynamic_mesh.uneven_steps`, off by default; every check is met.** N6 is shown with a program of its own, not yet by a hosted run (addendum 6). Open: the default, sliding meshes with a cut last step, BDF2 after its first step, and a change of mesh with variable density. Nothing registered is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `uneven-steps`, first `moving-wall-uneven-steps` on top of batch 43 (ADR 1673); since amendment 3 on main without batch 43.

Size (agent): unknown before part A

## The task, as the lead gave it

> A moving wall gets a false force in a step that is shorter than the one before, as at an end time that is no whole number of steps. First show it with one small run of the program: incompressible and variable density, implicit Euler and BDF2, adaptive step too, since there the step changes all the time. If it is there, find the right form of the mesh flux or the time derivative for uneven steps rather than only equal steps; the default bits of runs with even steps stay. If default results of uneven steps would change, say which cases of the repository, before they are changed.

## Where it comes from

ADR 1673 amendment 11 found it in check W1 and went round it with equal steps. Over a step from `t0` to `t0 + h2` the fluid beside a wall takes the velocity `(x1 - x0)/h2`, because the volume must fit the way of the wall. That is the velocity in the middle of the step. Implicit Euler divides the difference of two such velocities by `h2`, but they are `(h1 + h2)/2` apart in time. With the acceleration `a` the pressure is off by the factor

    (h1 + h2)/(2 h2) - 1 = (h1 - h2)/(2 h2)

It does not get smaller with `dt`. With even steps it is zero.

BDF2 on a moving mesh (F-345, [ADR 379](0379-f345-registration-bdf2-for-the-library-moving-mesh-step-and-the-follow-conditions.md)) takes the wall velocity from two swept volumes with weights for uneven steps. That is the velocity at the end of the step to second order, so the fault should be absent there. A case file does not reach it: `[dynamic_mesh]` takes `euler` only.

## Part A: set-up

A straight channel, 1 m long, 10 x 2 x 1 cells of a box, sides `symmetry`. The wall `xmin` moves as `x = 0.01 (1 - cos(2 pi t))` m; at `xmax` the pressure is given. The fluid moves as one piece with the wall, so the pressure at `xmin` less that at `xmax` is `rho L(t) a(t)`, with `L(t) = 1 - x`, whatever the viscosity. The column needs no resolution in space.

`dt = 0.01`, first acceleration `a = 0.395 m/s2`. The pressure is read on the wall `xmin` in every step and divided by `rho L a` at the middle between the two velocities. Runs end at 0.105 s, so the last step has half the length.

| Id | Run | What is expected at the uneven steps | Counts as "the fault is there" |
|---|---|---|---|
| A1 | incompressible (`pimple`), Euler, last step 0.005 | 1.50 | above 1.25 |
| A2 | variable density, `low_mach`, Euler, the same | 1.50 | above 1.25 |
| A3 | variable density, `compressible`, Euler, the same | near 1.5, blurred by sound | above 1.25 |
| A4 | incompressible, Euler, step from a Courant target | `(h1 + h2)/(2 h2)` in every step | follows it within 2 percent |
| A5 | incompressible, BDF2, own program on the library, one step of half the length | 1.00 | above 1.05 |

The even steps before are the control: they must give 1 within 2 percent.

**Decision rule.** If A1 to A4 do not show it, the item is closed with that result. If they do, part B looks for the form of the scheme and lists the cases of the repository whose results it would change, before any code.

## Addendum 1: results of part A (2026-12-28)

Run on Windows from commit 0cb4e9fff with a program of its own that is not kept. One difference to the set-up: the box has 10 x 2 x 2 cells, and the pressure difference is read between the first and the last cell of the channel over their distance, not on the wall, so that the level of the pressure plays no part.

| Id | Even steps | Uneven steps | Expected | Fault |
|---|---|---|---|---|
| A1 incompressible | 0.9997 to 1.0000 | 1.5028 | 1.50 | **yes** |
| A2 `low_mach` | 0.9997 to 1.0000 | 1.5028 | 1.50 | **yes** |
| A3 `compressible` | 0.9989 to 1.0141 | 1.4544 | near 1.5 | **yes** |
| A4 Courant target | no even step | 0.916 while the step grows by 1.2; 1.099 at most while it shrinks; 1.250 in the last step | 0.9167; 1.099; 1.247 | **yes**, follows the formula within 0.3 percent |
| A5 BDF2 | 1.003 from the fourth step on | 0.977 at the half step, 1.018 where the step doubles again | 1.00 | no |

A5 is divided by the acceleration at the end of the step, which BDF2 stands for. The registered measure takes it in the middle between two velocities; it gives 0.949 at the half step, also below the limit of 1.05. The same program with Euler gives 1.503 at the half step and 0.749 where the step doubles.

**Also seen, not asked for:** BDF2 gives 2.01 times the pressure in the second step and 0.75 times in the third. Its first step is an Euler step, whose velocity is that of the middle of the step, and the second step takes the difference to a velocity at the end. It is the same mistake at the change of scheme. It needs a wall that accelerates from the first step on, and only programs on the library reach it.

By the decision rule part B follows.

## Amendment 1, before any run or code of part B: the form of the repair

**What is wrong is only a potential.** The velocity at the end of a step does not depend on the false part: the pressure takes it up. If `u0` is changed by a gradient `grad psi` whose flux through every wall is known, the step returns the same `u1` and a pressure that differs by `rho psi / h2`. So neither the mesh flux nor the time derivative has to change. The mesh flux must stay, or the volumes no longer fit, and another divisor of the time derivative would spoil inlets and all runs without a moving wall.

**The form.** Before an Euler step with `h2` other than `h1`, the old velocity is brought to the time that `h2` before the middle of the new step is:

    u0' = u0 + (V1/V0) grad psi,   phi0' = phi0 + flux of grad psi
    div(grad psi) = 0
    flux of grad psi through a moved face = (m1 - m0) (h1 - h2)/(h1 + h2)
    psi = 0 where the pressure is given, no flux through every other boundary

`m1` and `m0` are the mesh fluxes of this and of the last step on the same face. Then `(m1 - m0')/h2 = (m1 - m0) 2/(h1 + h2)`, which is the difference over the right time. The old wall velocity in the wall's pressure gradient is changed by the same amount along the normal.

- A wall in steady motion has `m1 = m0`, in the frame of the face also when it turns. Then nothing is changed. A closed space needs no care, since the sums of `m1` and of `m0` are both zero.
- Density that changes in space: `div((1/rho) grad q) = 0` with `u0' = u0 + grad q / rho`.
- Compressible: the pressure moves the density too, and in a step short against the way of sound only a layer beside the wall answers. There the equation is `div((1/rho) grad q) = q / (rho c^2 h2^2)`, sign and factor to be derived in the item. For long steps it is the one above.
- The step counts as even when `h1` and `h2` differ by less than 1e-9 of `h1`: the last step of an even run differs by rounding. Then the code before runs, bit for bit. The same holds when no `m1 - m0` is above 1e-9 of the largest mesh flux.
- BDF2 is not touched.
- The compressible solver with explicit steps has no such term. That is to be shown by one run (B4).

**Runs of part B1 (own program, no code of the engine changed; the old velocity is changed from outside with the potential solver of the library):**

| Id | Run | Limit |
|---|---|---|
| B1 | channel 1 m x 0.5 m, 20 x 10 cells, wall `xmin` moves as before but by `1 + 0.5 cos(2 pi y)` of the way, so that the flow is not one piece. Ten even steps, then three branches from the same state: an even step, a half step as today, a half step with the repair. The pressure field over the acceleration, against the even branch, largest difference over the largest value | today above 0.25; repair below 0.02 |
| B2 | the same: velocity of the half step with and without the repair, largest difference over the largest velocity | below 0.01 |
| B3 | a closed square box that turns at constant speed with its fluid, ten even steps, then a half step as today: pressure against the even step before | below 0.02, so today's step is right there and the repair does nothing |
| B4 | the channel of part A with the explicit compressible solver and a last step cut to half | recorded: ratio of the pressure to that of the step before |

## Addendum 2: results of part B1 (2026-12-28)

| Id | Result | Limit | |
|---|---|---|---|
| B1 today | 0.503 | above 0.25 | met |
| B1 repair | 0.0022 | below 0.02 | **met** |
| B2 | 8.05e-5 | below 0.01 | **met** |
| B3 | 0.0005 at the half step; the mesh flux of the walls changes by 1.25e-5 of its largest value there, by 1e-13 in even steps | below 0.02 | **met** |
| B4 | pressure drop 0.00763 before the short last step; 0.00858 to 0.00866 after it, for four lengths of that step; the trend before gives 0.0085 | recorded | no false part |

The first run of B1 and B2 failed: 0.5032 with the repair and 1.1e-2 for the velocity. The program had changed the velocity and the flux of the solver, but the step reads the old values from its history. With the history changed instead (`hist_u`, `phi_hist`) the numbers are those above. Form and limits are as registered. For the code this means: change the history only. The flux that carries momentum and the first guess stay as they are.

**What this does not show.** Only constant density with a real potential field was run with the repair. For `low_mach` the form is derived, not run. For `compressible` the equation of amendment 1 is a proposal and must be derived first. B3 gives another limit for "steady motion": 1e-9 is too tight, since a box that turns steadily changes its mesh flux by 1.25e-5 from one step length to another. That difference is of second order in the angle of a step and belongs to the motion. A repair of that size changes the last digits of steadily turning walls in uneven steps.

## The cases of the repository whose results would change

Found by reading the texts of the cases, the tests and the examples, not by a run. A case counts when it uses the implicit solver with a moving wall whose speed through the mesh changes, and takes a step of another length.

- **`cases/`, examples, bench, goldens, `baseline_hashes`: none.** No file in `cases/` has a moving mesh. `bench/speed/c11_sliding_annulus.toml` has a last step of another length, but its walls are round and turn steadily.
- **Tests on main: none found.** The cases with a moving wall end after a whole number of steps, are stopped before their last step, or only check what is refused. The tests with steps of alternating length (`ale_bdf2_f345`, `overset_f338`) use BDF2, which stays as it is. The tests with steps from `max_dt` use the explicit solver.
- **Tests of batch 43 (F-1509), not on main:** `mesh_list_f1509` (W1: steps of 0.01, 0.405/41 and 0.395/40 s, so the pressure of the first step after a change moves by up to 0.6 percent; W3: 0.0155/16, 0.0185/19 and 0.016/16 s, up to 1.3 percent) and `mesh_change_inflow_f1509` (0.833e-3 s and 0.875e-3 s; its wall has constant speed, so at most the last digits). The limits have room for it.
- **Runs of users:** every implicit run with an accelerating wall and `max_courant`, `max_courant_rms` or `error_tolerance`, and the last step where `end_time` is no whole number of steps. Pressures and forces change, the velocities practically do not. With `six_dof` or solved motions the force feeds the motion, so the motion changes too.

The reading is to be checked by a hosted full run in which the new branch of the code stops the test: only the tests named here may stop.

## What part B2 has to settle, before its code

- After a change of mesh (F-1509) the faces of the last step are gone. `m0` must then come from the wall velocity.
- The overset solver has its own Euler step on a moving mesh. It should show the same fault; it was not run here.
- BDF2 after its Euler first step (addendum 1).
- One more Laplace equation is solved in every uneven step with an accelerating wall. Its cost is to be measured on an adaptive run.

## Amendment 2, before any code: part B2

**The decision of the lead (2026-12-28):** a changed default result is a question for the maintainer. Until the answer the repair sits behind a key, so that the answer changes one line. BDF2 after its Euler first step becomes an item of its own.

**The key.** `dynamic_mesh.uneven_steps`: `"plain"` (default, every earlier result) or `"corrected"`. It is left out of the hash and the text at its default, so every case that does not write it keeps both. One constant holds the default. It is refused, at its path, where no code reads it: with `solver.algorithm = "compressible"` (explicit, no false part) and with `[mesh.sliding]`.

**The warning.** With `"plain"` a run says once that a step has a false part. It does so in the first step in which the part `(h1 - h2)/(2 h2)` is above 1 percent either way and the wall speed has changed by more than 1e-3 of the largest mesh speed. The text gives that part in percent, both step lengths, the time and the key. A steady wall and even steps give no warning.

**The equation, derived.** Let a wrong jump `d` of the normal wall speed enter one implicit step of length `h`. Its answer `(u', p')` obeys the momentum equation `rho u'/h = -grad p'` and the mass equation `psi p'/h + div(rho u') = 0`, with `psi = d rho/d p`, and `u' . n = d` on the wall. So with `q = -h p'`, the potential of `rho u'`:

    div(grad q) = psi q / h^2,    dq/dn = rho d on the moved walls,    q = 0 where the pressure is given

- This is in mass form. Amendment 1 had `div((1/rho) grad q)`; that is the same for a uniform density only, and it is replaced.
- Constant density and `low_mach`: `psi = 0`. A closed `low_mach` space takes up the net flow by its uniform pressure, so there `div(grad q) = rho s` with one `s` for the space.
- The old momentum gets `+ grad q` with `d = (w1 - w0)(h1 - h2)/(h1 + h2)`, and the old face flux gets the face gradient of `q`. For `psi = 0` the false pressure then cancels exactly. With `psi > 0` and steps long against sound it cancels too. In steps short against sound `q` lives in a layer of thickness `h c` beside the wall and the change is of the order of `h`, as the false part itself is there.
- The wall gradient `-n . a` gets `+ d/h2`. The load on a body must use the changed one.

**After a change of mesh** the faces of the last step are gone. There `w1 - w0` comes from the wall gradient, `-h2 (dp/dn)`. For a wall that turns this holds the change of direction too, so that one step is right to `(h1 - h2)/(h1 + h2)` of that part.

**Limits for "even" and "steady":** `|h1 - h2| <= 1e-9 h1`, or no change of a wall flux above 1e-9 of the largest mesh flux.

**Not part of it:** BDF2, the explicit solver, sliding meshes (they refuse an adaptive step, so only a cut last step is left; it stays named as open).

| Id | Check | Limit | Source of the limit |
|---|---|---|---|
| R1 | the channel of B1 with the code: pressure of the half step over the acceleration, against the even branch; the velocity against `plain` | 0.02; 0.01; `plain` above 0.25 | B1, B2 |
| R2 | `corrected` with even steps, one of them longer by 1e-13 of itself: velocity, pressure and flux are those of `plain`, bit for bit | equal | by design |
| R3 | the box of B3 with `corrected`: pressure of the half step against the even step before | 0.02 | B3 |
| R4 | `low_mach` channel with a density that falls by half along it, half step: pressure drop over `a` times the integral of `rho` | 1 within 0.02; `plain` above 1.25 | closed form |
| R5 | the same in `compressible` mode with uniform temperature, dt long against sound | 1 within 0.05; `plain` above 1.25 | closed form; A3 has 1.4 percent in even steps |
| R6 | a closed box of gas pushed by one wall, both modes: pressure less its mean, over the acceleration, against the even branch | 0.05; `plain` above 0.25 | even branch |
| R7 | `compressible`, `h c` = 0.2 cells, half step: error of the pressure against a run with steps of a tenth | not above 1.1 times that of `plain` | the change must do no harm there |
| R8 | a corrected step taken back and taken again gives the same bits | equal | strong coupling repeats steps |
| R9 | an accelerating wall with a change to a mesh of other cells and steps of 0.01 s before and 0.006 s after it: pressure drop of the first step after the change, both kinds of solver | 1 within 0.05; `plain` above 1.25 | closed form |
| R10a | overset: a cylinder on its own mesh that accelerates over a background, ten even steps and a half step, as today: pressure drop round the cylinder over the acceleration, against the even step before | the fault is there above 1.25 | (h1 + h2)/(2 h2) = 1.5 |
| R10b | the same with the repair, if R10a shows the fault | 1 within 0.05 | even step |
| R11 | the key: absent and `"plain"` are one text and one hash; refused at its path where named above | equal | F-1600 |
| R12 | the warning: once in a run with a Courant target, with the number of the formula to 1e-6; none for `"corrected"`, a steady wall and even steps | as said | the lead |
| R13 | a case with a Courant target and `"corrected"`: pressure ratio of part A in every step | 1 within 0.02 | A4 |
| R14 | a body on a spring-free start (`six_dof`, strong coupling) with a half step: its acceleration against the step before | 0.05; `plain` above that | the load must use the changed gradient |
| T1 | own run, no test: time of R13's kind of run on about 1e5 cells, `corrected` over `plain` | recorded | the cost |

Planted faults, one patch each: N1 the sign of `d` (R1), N2 the wall gradient left as it was (R1), N3 no term in the variable-density solver (R4), N4 the old faces used after a change of mesh (R9), N5 the overset term left out (R10b), N6 the load with the old gradient (R14), N7 the warning in every step (R12).

If R5 or R6 misses in `compressible` mode, that mode refuses `"corrected"` and stays open. If R10b misses, the overset solver stays open.

## Amendment 3 (2026-12-31), before any run of the code of part B2

**The base.** The item goes into main before batch 43 (F-1509, a run that changes to another mesh on the way). It now stands on main without that batch, as the branch `uneven-steps`. The link to ADR 1673 at the top became a name, since that page is not on main. Nothing else above is changed.

- **R9** is run with the constant-density solver only, whose `replace_mesh` is on main (layering uses it). The variable-density solver cannot change its mesh on main. That half of R9 goes with batch 43, whose change of mesh must tell the solver that the faces are new (`faces_changed`). The new mesh of R9 has the same number of boundary faces in another order, so that N4 cannot be seen by the count alone.
- **The overset solver in a case.** `[mesh.overset]` refuses `[dynamic_mesh]`, but it has the fault when its component moves and turns at once. It therefore reads `dynamic_mesh.uneven_steps` too, and gives the warning.
- **Overset options of the library** that change its pressure rows (geometry corrections, a prescribed fringe flux, a fixed fringe pressure, exact parts) are refused with the repair. No case reaches them.
- **R7** is set as: a wall that starts from rest with constant acceleration, ten steps of `h` and one of `h/2`; the reference takes the same way with steps of `h/10`.
- **R8** takes another step length in between, as an iteration with a rejected step would.
- **R10** has a cylinder that starts from rest in fluid at rest. The pressure drop is the pressure force on the cylinder.
- **R14** has a body without a spring that falls by its weight against a column of fluid of its own mass, so a load that is 1.5 times too large shows as 20 percent.
- **T1** is measured in the hosted run, as no benchmark runs on the machine of the lead. It is recorded and has no limit.

## Addendum 3: first runs of the code (2026-12-31)

Own program on Windows with the set-ups of the tests, no test run. `plain` is the step as it was.

| Id | `plain` | `corrected` | Limit | |
|---|---|---|---|---|
| R1 | 0.503 | 0.0021; velocity 2.6e-7 | 0.02; 0.01 | met |
| R3 | not run | 0.0022 | 0.02 | met |
| R4 `low_mach`, density falls by half | 1.503 | **0.844** | 1 within 0.02 | **missed** |
| R5 `compressible`, uniform | 1.455 | **1.062** | 1 within 0.05 | **missed** |
| not registered: R4's channel in `compressible` mode | 1.471 | 0.930 | | |
| R6 `low_mach`; `compressible` | 0.503; 0.492 | 0.0021; 0.0179 | 0.05 | met |
| R7 | 0.00925 | 0.00922 | 1.1 of `plain` | met |
| R9 | 1.336 | 1.002 | 1 within 0.05 | met |
| R10a, R10b overset | 1.502 | 1.003 | above 1.25; 1 within 0.05 | the fault is there; repair met |
| R12 | one warning, -8.3 % in the second step, no other | none | | met |
| R13 | up to 0.25 off | 0.0025 off at most | 0.02 | met |
| R14 | 0.668 | 1.0002 | 1 within 0.05 | met |

**Why R4 and R5 missed: the equation of amendment 2 is wrong.** It took the density to answer to the pressure alone, at constant temperature. But the flow also carries the density along, and a compression heats the gas. For a particle `d rho = d p/c^2` with the speed of sound `c`, so the mass equation of the jump is `rho div(u') = -p'/(c^2 h)`. That gives the form that amendment 1 had proposed.

## Amendment 4 (2026-12-31), before the runs with the new equation

    div((1/rho) grad q) = q/(rho c^2 h^2),   (1/rho) dq/dn = d on the moved walls,   q = 0 where the pressure is given

- For `low_mach`: `1/c^2 = 0`, and a closed space gets the same `div` everywhere, `div((1/rho) grad q) = s`.
- For a uniform density it is the equation of before, but with `c^2 = gamma R T` in place of `R T`.
- The old momentum gets `+ grad q` as before.

The limits of R4 and R5 stay. Two checks are added, since the ones before did not try a density that changes in space there:

| Id | Check | Limit |
|---|---|---|
| R5b | R4's channel in `compressible` mode | 1 within 0.05; `plain` above 1.25 |
| R6b | the closed box of R6 with the density of R4, both modes | 0.05; `plain` above 0.25 |

If one of the two misses in `compressible` mode, the rule of amendment 2 for R5 and R6 holds for it too.

## Addendum 4: the runs with the equation of amendment 4 (2026-12-31)

| Id | `plain` | `corrected` | Limit | |
|---|---|---|---|---|
| R4 `low_mach`, density falls by half | 1.503 | 1.0021 | 1 within 0.02 | met |
| R5 `compressible`, uniform | 1.455 | 1.0472 | 1 within 0.05 | met, by little |
| R5b `compressible`, density falls by half | 1.471 | 1.0335 | 1 within 0.05 | met |
| R6 `low_mach`; `compressible` | 0.503; 0.492 | 0.0021; 0.0136 | 0.05 | met |
| R6b `low_mach`; `compressible` | 0.503; 0.494 | 0.0026; 0.0116 | 0.05 | met |
| R7 | 0.00925 | 0.00922 | 1.1 of `plain` | met |

The rows of addendum 3 for constant density and overset are the same as before. In R5 sound crosses the channel only 1.7 times in the half step, so its pressure is not that of the closed form to better than some percent.

## Addendum 5: the hosted runs (2026-12-31)

Runs 52909762343 (Windows) and 52909764993 (Ubuntu 24.04), both on the state of addendum 4. R1 to R14 are met on both, R2 and R8 (equal bits) and R11 (hash, text, refusals) for the first time; the numbers are those of addenda 3 and 4. The tests of the solvers and of the cases with a moving mesh pass, and the Studio inventory is what the engine writes.

**Both runs are red, because of one planted fault.** N1 to N5 and N7 are caught; **N6, the load with the old gradient, is not.** R14 passes with it. The gradient acts over the half cell beside the wall only. With ten cells along the channel that is a twentieth of the column, so the fault moves the acceleration by about one percent, and the limit is 5.

**T1.** 15 steps with a Courant target, 101,568 cells, median of three: 10.66 s and 13.04 s on Windows (+22 percent), 8.45 s and 10.41 s on Linux (+23 percent). Nearly every step of this run is uneven. Runs with even steps solve nothing more.

## Amendment 5 (2026-12-31), before its run

| Id | Check | Limit |
|---|---|---|
| R14b | R14 with two cells along the channel, so that the half cell is a quarter of the column | 1 within 0.05 |

N6 is set against the test of R14 and R14b. R14 and its limit stay.

## Addendum 6: R14b and N6 (2026-12-31)

Own program on Windows with the set-up of the test, built once as it is and once with the patch of N6:

| Cells | `plain` | `corrected` | `corrected` with N6 |
|---|---|---|---|
| 10 (R14) | 0.6675 | 1.0002 | 0.9816 |
| 2 (R14b) | 0.6675 | 1.0002 | **0.9094** |

R14b is met, and with N6 it misses its limit of 0.05, so the test fails as it should. No hosted run has done this yet: the one run per system for this item was used before. The check of planted faults in the pull request does it.

## Amendment 6 (2026-12-31): the variable-density half of R9, before its code and before its run

Batch 43 gives the variable-density solver a change of mesh (F-1509). Its change keeps the length of the last step and tells the solver that the faces are new. A mesh may have several separate spaces there, so the one number `s` of amendment 4 is found for each closed space from its own walls and its own volume; with one space nothing changes.

R9 is run for this solver as registered: limit 1 within 0.05, `plain` above 1.25, low Mach and compressible. The set-up is the gas channel of R4 with uniform density, 20 x 4 cells, changed to 4 x 20 cells after ten steps of 0.01 s, then one step of 0.006 s. Both meshes have the same number of boundary faces. New planted fault **N8**: the change of mesh does not say that the faces are new. R9 must fail.

## Amendment 7 (2026-12-31): the set-up of the variable-density half of R9

In runs 52917205757 and 52917208443 this check failed before its first number: the two meshes did not fill the same space. `box_2d` makes a layer as deep as a cell is long, so the depth was 0.05 m with 20 cells and 0.25 m with 4. Both meshes now have the depth 0.05 m. Nothing else changes.

## Addendum 7: the variable-density half of R9 (2026-12-31)

Runs 52973576151 (Windows) and 52973579928 (Ubuntu 24.04), the same on both: low Mach `plain` 1.3354 and `corrected` 1.0016, compressible 1.3115 and 1.0254. Limits: above 1.25, and 1 within 0.05. R9 is met. N8 is caught (Linux).
