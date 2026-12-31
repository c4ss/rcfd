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

## Addendum 1 (2026-12-31): first run, and what follows from it

Hosted run 52987007336, commit 0d17ba07b for the code, three jobs: the code of 7d439b921, the new code, and the new code with every step printed.

| Row | Result | |
|---|---|---|
| L1, L2 | equal bits, wrong values refused | met |
| L3 | 1.732008 against 1.732051 | met |
| L4 | rough over computed speed 0.24 to 1.12; hydrogen at ratio 0.6 (0.239) and 1.4 (0.143) lie outside | **missed** at two of thirteen |
| L5 | equal bits for the twelve states that the first search solves | met |
| L6 | 625 s; speed 0.002 percent from the one from 2.5 m/s | **missed** (time), met (speed) |
| K16 of L7 | met | met |

**My expectation about the cause was wrong.** The search does not stand still. Newton's method converges only for steps in time up to about 1e-6 s, because on a grid that is much too coarse for the flame the mass fractions swing below zero (to -0.008).
600 such steps are only about 0.3 ms, and the profile still moves when they are used up. The flame is slower to find, not absent.

**So no rule can end only the searches that fail.** Hydrogen at 1.4 needs 429 steps on one grid, with the same short steps and the same swings, and then finds its flame; hydrogen at 1.0 has none after 600. Nothing that was printed tells them apart in time. Point 3 of the ADR is therefore **not built**.

| State | Steps on one grid, at most | Time of the search from 0.4 m/s |
|---|---|---|
| ten states: methane, propane, hydrogen at 0.6 | 79 | 3 to 25 s |
| hydrogen 1.0, 5 atm | 207 | 196 s |
| hydrogen 1.4, 1 atm | 429 | 395 s |
| hydrogen 1.0, 1 atm | 600, fails | 390 s with the start that follows |

**A first grid that is too narrow costs little, one that is too wide costs minutes.** From 2.5 m/s every hydrogen flame of the list took 2 to 6 s.

### Decision

1. The rough speed tried first after a failure made hydrogen at 1.0 slower (625 s instead of 390) and changed its last digits. It now comes **last**, after 4, 16, 1/4 and 1/16. Then every state that solves today keeps its bits, also those found by the second search.
2. `reactor.first_speed` also takes the word `"estimate"`: the search begins from `flame::estimated_speed`, six times the rough speed. Six puts the start between 0.86 and 6.7 times the computed speed on the thirteen states, so on the narrow side. The factor is fitted to these states; five others are added to check it.
3. Without the key nothing changes, so hydrogen near ratio 1 still takes minutes. L6 stays missed. To make `"estimate"` the default would end that, and would change the last digits of every flame; this ADR does not decide it.

### Second run, registered before it

| Row | Check | Limit |
|---|---|---|
| L5 | as above, now for all thirteen states against 7d439b921 | equal bits |
| L8 | case file with `"first_speed": "estimate"`: the bits of the library with `estimated_speed` as guess | equal bits |
| L9 | the thirteen states from `estimated_speed` | found, within 0.1 percent of the speed of L5, each within 60 s |
| L10 | five states not used for the factor: hydrogen 1.0 at 500 K, hydrogen 2.0, hydrogen 1.0 at 10 atm, methane 0.7 at 5 atm, propane 1.4 (else 300 K, 1 atm) | found, within 0.1 percent of the speed when started again from the result, each within 60 s |

The planted fault stays the one of L3.

## Addendum 2 (2026-12-31): second run

Hosted run 52999076591.

| Row | Result | |
|---|---|---|
| L8 | equal bits | met |
| L9 | all thirteen found after 1 to 9 s, at most 0.04 percent from the known speed; hydrogen at 1.0 after 3.7 s and at 1.4 after 6.6 s | met |
| L10 | four of five found after 3 to 4 s, at most 0.03 percent from the second start | met |
| L10, hydrogen at 2.0 | the right speed, but after 82 s; the estimate was 1.31 m/s, the flame runs at 3.02 | **missed** (time) |

**What the miss says.** The rough speed falls short in rich hydrogen, by more the richer the gas. There the factor of six leaves the first grid too wide, and the search takes a minute or two instead of seconds. The factor is not fitted again to this state.
For rich hydrogen a number for `first_speed` is the better choice. The miss stays as an ignored test.

The run ended before the planted fault and before the bits of L5; both are in the third run, whose code differs only in the tests.

## Addendum 3 (2026-12-31): third run and decision

Hosted run 53000624215, both jobs green.

| Row | Result | |
|---|---|---|
| L5 | speed, nodes and steps of all thirteen states equal those of 7d439b921 | met |
| L9 and the four states of L10 | as in the second run, after 2 to 13 s | met |
| K16 | met | met |
| Planted fault | L3 fails | caught |

K15 and K17 of L7 were not run as tests of their own. Hydrogen at 1.0 in L5 is the flame of K15, with the same bits; the two flames of K17 are at 1.0 bar and take the unchanged first search.

**Decision:** F-1691 is `partial`. The key and the estimate are there and change no result of today. Three limits are missed: L4 for hydrogen at 0.6 and 1.4, L6, and L10 for hydrogen at 2.0.
The earlier end of a failing search is not built, because no rule was found that spares the searches that succeed late.
Open: whether `"estimate"` becomes the default. Hydrogen near ratio 1 would then take seconds instead of minutes, and every speed would move, on the list by at most 0.04 percent.

## Addendum 4 (2026-12-31): the planted fault of F-1604 needs a second change

In the check of pull request 1738 the planted fault of K16 (ADR 1689) was no longer caught: with the other first speeds switched off, the estimate that this ADR adds as the last start finds the flame. That is the purpose of the last start, but it hides the fault.
The patch `f1604_start.mutation.patch`, which is not on main yet, now switches off both. K16 itself and its limit are unchanged. The hosted runs above planted only the fault of L3, so they could not show this.
