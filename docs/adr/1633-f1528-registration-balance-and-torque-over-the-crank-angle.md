# ADR 1633: F-1528 registration: inertia forces, rocking moment and torque over the crank angle, 1 to 6 cylinders

Status: **REGISTERED 2026-12-27, written before any code of F-1528 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/engine-balance.md` ([the brief](briefs/engine-balance.md)).
Rules: `docs/process/agent-rules.md`, version 10. The plan is ADR 1628, not on main yet; conventions are those of ADR 1630 (SI units, crank angle in radians,
0 at the top dead centre of combustion).

Size (agent): done; 0; 0; 0; 45000

## Source

First principles: the slider-crank, Newton's second law and virtual work. No text on engine balance was opened, so none is cited; the closed forms of the
checks are derived below. No engine program or its documentation was used.

## Design

One row of upright cylinders, `r` the crank radius, `l` the rod, `L = r/l`. Cylinder `k` stands at `z_k` along the crankshaft and fires at the crank angle `f_k` in
`[0, 4 pi)`; its own angle is `t = theta - f_k`. The firing angles say everything about crank and order: the throw of cylinder `k` trails by `f_k` modulo `2 pi`. A helper gives
evenly spaced angles for an order written as engineers do, `[1, 3, 2]`. Uneven cranks are given as angles.

**D1, motion.** Piston pin above the crank axis: `s = r cos t + q`, `q = sqrt(l^2 - r^2 sin^2 t)`. Exactly, not as a series:
`s' = -r sin t - r^2 sin t cos t / q`, `s'' = -r cos t - r^2 (cos^2 t - sin^2 t)/q - r^4 sin^2 t cos^2 t / q^3`.

**D2, masses.** Each cylinder has a reciprocating mass `m` at the pin and a rotating mass `mr` at the crank pin; the rod is split between them (the usual two-mass rod, which gets
its force right and its moment of inertia slightly wrong). `mr` is a net value: counterweights count negative.

**D3, force on the block** at constant speed `w`, along the cylinders and across them:
`F = sum(-m w^2 s'' + mr r w^2 cos t)`, `G = sum(mr r w^2 sin t)`. Rocking moments about `z = 0`: the same sums with `z_k`.

**D4, torque on the crank.** Gas: `sum(-(p_k(t) - p0) A s'(t))`, `p_k` given by the caller as gauge pressure over the cylinder's own angle in `[0, 4 pi)`. Inertia: `sum(-m w^2 s' s'')`, the loss of
kinetic energy per radian. Friction and gravity are left out.

**D5, orders.** The amplitude of order `n` (halves allowed) of a quantity sampled evenly over one cycle of `4 pi`, by a discrete Fourier sum.

## Closed forms for the checks

- `-s''/r = cos t + sum over even n of B_n cos(n t)`. With `q/r = sum over j of c_j sin^(2j) t`, `c_j = binom(1/2, j) (-1)^j L^(2j-1)`, and the coefficient `2 (-1)^h C(2j, j-h)/4^j`
  of `cos(2 h t)` in `sin^(2j) t`: `B_2h = 4 h^2 sum_j c_j 2 (-1)^h C(2j, j-h)/4^j`. The first term is `B_2 = L`.
- Order `n` of force and moment of any engine: `m r w^2 B_n |sum exp(-i n f_k)|`, `m r w^2 B_n |sum z_k exp(-i n f_k)|`, `B_1 = 1`.
- Three throws at 120 degrees, spacing `a`: orders 1, 2 and 4 of the force cancel; the moment of order 1 is `sqrt(3) m r w^2 a`. **Order 6 of the force does not cancel**: it is `3 B_6`, small
  but not zero, so "the forces cancel" holds for the orders named and not for the whole force.
- A counterweight of half the reciprocating mass (`mr = -m/2`) turns the order-1 moment into one of constant size `sqrt(3)/2 m r w^2 a` that rotates backwards.
- With `p = c1 sin t + c2 sin 2t + c3 cos(t/2)`, the work per cycle is `2 pi A r (c1 + c2 B_2/2)`; the last term does no work.

## Checks

File `crates/rcfd-engine/tests/balance_f1528.rs`. `m` 0.45 kg, `r` 45 mm, `l` 144 mm, `a` 85 mm, bore 75 mm, 4000 rpm, 1440 samples per cycle, unless said. "Tolerances" is
[tolerances.md](../process/tolerances.md).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | three at 120 degrees, order 1-3-2: orders 1 and 2 of the force over `m r w^2` | `<= 1e-12` | the acceptance | 1e-15 | 1000 | code verification |
| A2 | the same: order 1 of the moment against `sqrt(3) m r w^2 a`, relative | `<= 1e-12` | the acceptance | 1e-15 | 1000 | code verification |
| A3 | mean gas torque against the work per cycle of the closed form over `4 pi`, relative, 1 to 6 cylinders with different pressures in each | `<= 1e-10` | the acceptance | 1e-14 | 10000 | code verification |
| A4 | planted faults: one piston 1 g heavier, one throw 1 degree off; each makes A1 fail by more than | `1e-4` | the acceptance; closed form 2e-3 and 2e-2 | 2e-3 | 20 | code verification |
| B1 | orders 1, 2, 4 and 6 of the force and the moment of eight engines (1 to 6 cylinders with their usual orders, one uneven, one with unequal spacing) against the closed form, over `m r w^2` and `m r w^2 a` | `<= 1e-12` | tolerances, closed form | 1e-15 | 1000 | code verification |
| B2 | the half counterweight: size of the order-1 moment vector at every angle against `sqrt(3)/2 m r w^2 a`, relative | `<= 1e-12` | closed form | 1e-15 | 1000 | code verification |
| B3 | inertia torque: Simpson's rule from 0 to 90 degrees against the loss of `m w^2 s'^2/2`, `s' = -r sin(t+b)/cos b`, `sin b = L sin t`; and its mean over the cycle; both over `m r^2 w^2` | `<= 1e-10` | tolerances, two routes | 1e-13 | 1000 | code verification |
| B4 | the gas torque of a pressure pulse after combustion: its peaks come in the given order at the given angles for 1-3-2, 1-3-4-2, 1-2-4-5-3, 1-5-3-6-2-4 | within one sample | D4 | exact | exact | code verification |
| C1 | refused by name: no or seven cylinders, rod not longer than the crank, a mass, angle or place that is not a number, a firing order that is not a permutation | each refused | brief, D1 | as stated | exact | code verification |

**Mutation,** committed: the last term of `s''` is left out. B1 and B3 must fail; the acceptance rows A1 and A2 alone would not see it, since they hold for any even series.
No scratch-copy mutations, since nothing runs on this machine.

**Decision rule.** Done if all rows hold and the mutation is caught; partial otherwise.

## Not covered

V and boxer engines, balancer shafts, offset pins, crank bending, speed that changes within a cycle, the exact inertia of the rod, friction. The gas pressure comes from other items.
No row is a validation: nothing here is compared with a measured engine.

## Addendum 1: state before the hosted run, 2026-12-27

Code, tests and the mutation patch stand; no test has run yet. An independent Python script gave the closed forms `B_2` 0.320500, `B_4` -0.008231 and `B_6` 0.000238 for the registered rod, and
found them in a Fourier sum of D1 to 3e-16; it also gave the work per cycle and the zero mean of the inertia torque. The results and the roadmap entry follow when the pull request has run.
