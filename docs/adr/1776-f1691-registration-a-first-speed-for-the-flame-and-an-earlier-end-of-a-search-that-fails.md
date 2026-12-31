# ADR 1776: F-1691 registration: a first speed for the flame in the case file, and an earlier end of a search that fails

Status: **REGISTERED 2026-12-31, before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under version 10 of the [agent rules](../process/agent-rules.md).
Parent: [ADR 1689](1689-f1604-registration-flat-flame-against-speeds-others-computed-with-the-same-mechanism.md) (F-1604, addenda 3 to 5).

Size (agent): done; 1; 0; 0; 200000

## Question

The flame solver begins with a first speed of 0.4 m/s, which sets the width of the first grid. For hydrogen and air at ratio 1.0 and 1 atm the flame runs at 2.34 m/s.
The search from 0.4 finds no flame there and ends after 600 steps in time; only then does another first speed find it. That took 6 minutes. A user who knows that the flame is fast cannot say so in the case file.

## What is built

1. **A key.** `reactor.first_speed`, m/s, positive, only with `"type": "flame"`. Without it the first speed stays 0.4 m/s.
2. **A rough speed** from the mixture itself, `flame::rough_speed`. Between fresh gas and equilibrium the composition and the enthalpy are mixed linearly with the share `c` of burnt gas.
   With `w(c)` the heat release rate over the heat of the whole reaction (kg/m3/s, the positive part) the mass flux is `m = sqrt(2 (lambda/cp) * integral of w dc)`, the result of Zeldovich and Frank-Kamenetskii for a reaction zone that is thin against the preheat zone. It costs about a hundred evaluations of the rates.
   It is the first of the other speeds that are tried after a failure; 4, 16, 1/4 and 1/16 times the first speed follow as now.
3. **An earlier end** of a search that will fail. Its rule needs the cause, so the first run only looks. The rule is fixed in an addendum before the run that checks it.

**A case that solves today keeps every bit.** The first search therefore still begins at 0.4 m/s and takes the same steps. The rule of point 3 may end only a search that would have failed.
That cannot be proved for every mixture. What can be shown is how far the searches that succeed stay from the rule; the distance is reported.

## First run: only looking

Every step in time of the states below is printed: number of nodes, step, length of the step, speed, and whether Newton's method converged. The printing is on the branch of the run only.

Expectation: on the refined grid the length of the step runs into a ceiling and stays there while the speed no longer changes, or swings without coming nearer. If so, a search that fails shows itself long before 600 steps, and the searches that succeed need far fewer than 600.

States, all from the default first speed: the closed-form flame of ADR 1668 from the six starts of K16; GRI-Mech 3.0 at 300 K with methane at 1 atm (ratios 0.7, 0.8, 1.0, 1.2, 1.4) and at 5 and 10 atm (ratio 1.0), at 1 atm and 500 K (ratio 1.0), with hydrogen at 1 atm (0.6, 1.0, 1.4) and 5 atm (1.0), with propane at 1 atm (1.0).

## Checks

| Row | Check | Limit |
|---|---|---|
| L1 | case file with `first_speed`: the bits of the library with that `speed_guess`; without it: the bits of today | equal bits |
| L2 | `first_speed` of zero, below zero, text, or with another reactor type | refused, and the message names the key |
| L3 | rough speed of the closed-form flame: exact flux divided by the rough one is `sqrt(3)`, because the integral of `c^2 (1 - c)` is 1/12 | 1 percent |
| L4 | rough speed over computed speed for every state of the list with real chemistry | between 1/4 and 4 |
| L5 | every state of the list that solves before the change with the first search: speed, number of nodes and number of steps after it | equal bits |
| L6 | hydrogen and air at ratio 1.0, 1 atm, default start: whole time on the hosted runner; and the speed against the one from 2.5 m/s | 120 s; 0.1 percent |
| L7 | K15, K16 and K17 of ADR 1689 | met as before |

L1, L2, L3 and K16 need no data and run in every pull request. The others need GRI-Mech 3.0 and run where it is present.
Planted fault: the rough speed takes the heat release without the diffusivity. L3 must fail.
A missed limit is reported and not moved.
