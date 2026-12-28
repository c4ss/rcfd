# ADR 1736: F-1655 registration: the pressure on a moving wall in a step of another length

Status: **REGISTERED 2026-12-28, part A (does the fault exist) before any run of it; part B (the repair) follows as an amendment before its code.** Results go in addenda; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `moving-wall-uneven-steps` on top of batch 43 ([ADR 1673](1673-f1509-registration-a-run-changes-to-another-mesh-on-the-way.md)).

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
