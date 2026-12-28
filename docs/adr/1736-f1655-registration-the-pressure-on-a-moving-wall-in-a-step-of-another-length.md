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
