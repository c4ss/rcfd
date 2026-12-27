# ADR 1579: F-1439 registration: the mean over a long time behind the free-standing fan

Status: **REGISTERED 2026-12-26, written before any code of F-1439 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1439-room-long-mean.md` ([the brief](briefs/f1439-room-long-mean.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1439-room-long-mean`, base 67bfd3144. Scratch folder `E:/projects/cfd/w49i-work/f1439-scratch`.

Size (agent): partial; 1; 8; 0; 150000

## The question

[ADR 1548](1548-f1427-registration-the-static-rise-of-a-fan-that-stands-free-in-time.md) gave the small 120 mm fan that stands free a static rise of about 21 Pa, but the pressure behind it wanders by 4 Pa within seconds, and the rooms got the profile of a passage with backflow (`exit/6`), which the passage at rest against them no longer has (`exit/quiet`). So: what is the **mean** pressure of the jet over a long time with the profile of `exit/quiet`, how sure is it, and what is the static rise against it?

[ADR 1570](1570-f1438-registration-why-the-steady-room-around-a-free-standing-fan-diverges.md) found that the steady room comes to rest with `solver.simplec_boundary_compensation = true`. If its pressure is the mean in time, a user saves nearly all of the cost. This is asked beside the mean and does not replace it.

## What is known, and what it costs

Read again for this registration, no new run: `t1`, `t05/on`, `t05/more` of ADR 1548 follow each other; 12 s without their first second. The mean pressure of the jet has a standard deviation of 1.75 Pa and a correlation time of 1.5 s (the integral of its autocorrelation up to the first zero). These rest on about four independent values. A standard error of 0.33 Pa would need about 80 s of air. `t025`, from still air, was calmer (0.52 Pa, 0.5 s).

`t05/more` took 0.48 job hours for a second of air at 0.5 ms. 80 s cost about 40 hours; the lead fixed **20 job hours in all** (2026-12-26). About 33 s fit, so I expect a standard error near 0.5 Pa and the answer "not enough", unless the new profile is calmer.

## The runs

All with the harness of ADR 1548 (`fan_free_standing_f1427.rs`, not edited): body, room, 88 260 cells, `pimple`, `bdf2`, `upwind`, three outer iterations, 0.5 ms.

| Order | Run | What | Hours |
|---|---|---|---|
| 1 | `steady/key` | the steady room with the key and the profile of `exit/quiet` (its third passage), from the state of `body/0`; ends as the rooms of ADR 1548 do, at most 6000 iterations | 0.5 |
| 2 | `plate/key` | the last room of the chain of ADR 1435 (18.72 Pa, made without the key), same profile, from its own state, with the key | 0.4 |
| 3 | `exit/key` | the last passage of that chain (`exit/6`), same held pressure, from its own state, with the key | 0.15 |
| 4 | `mean` | the room in time with the profile of `exit/quiet`, from the end of `t05/more` | at most 16 |
| 5 | `exit/long` | the passage brought to rest against the mean of 4, from `exit/6`, by the chain of ADR 1548 (relaxation 1/3, E1, E3 in its sense, at most eight rounds) | 0.4 to 1 |

Build, checks and mutations 1 hour. At 20 job hours in all everything stops.

**The start of `mean`** does not favour agreement with the steady room: `t05/more` ended at about +0.8 Pa, more than 3 Pa above the steady rooms so far (-2.5 to -2.7 Pa) and above every mean of a run in time but `t1`. What is left of the start after the discarded part pulls the mean away from the steady value.

## The rule of the mean

Fixed now, applied by code to the series of the mean pressure of the jet:

1. **Thrown away**: the first 4 s, whatever they show; more than two correlation times. The profile changes at the start of the run.
2. **Blocks** of 3 s, two correlation times, one after the other from 4 s on.
3. **Looks** only after 8, 10 and 12 blocks (28, 34 and 40 s of air). Never before 8.
4. **The standard error** is `s/sqrt(n) * sqrt(1 + 2 max(rho, 0))`, `s` the standard deviation of the block means, `rho` the correlation of neighbouring blocks. The factor is there because blocks of two correlation times still know of each other. The half width of the 95 % interval is that times the t value for `n - 1`.
5. **Are the blocks long enough?** The correlation time is measured again from the kept series. If twice that is more than 3 s, the blocks are too short: the blocks are then joined in pairs, and fewer than 8 pairs count as "not enough".
6. **Enough** if at a look the standard error is at most 0.33 Pa. The run ends there.
7. **Not enough** if the hours are used up. Then the mean of all whole blocks is given with its error and the words "the fixed hours were not enough". The run is not extended; what 0.33 Pa would still cost is told to the lead. With fewer than 8 blocks at the end the same holds, and it is said that the error itself is weak.

The pressure over the radius that the passage gets is the mean over the same kept time, blocks and all.

## Steady state against mean in time

`D` is the distance of the mean pressure of the jet of `steady/key` from the mean in time, `h` the half width of the 95 % interval.

The band is **2.0 Pa**. It is a tenth of the static rise and half of what the pressure wanders, and wider than the interval I expect (0.5 Pa x 2.3 = 1.2 Pa). A band of 0.33 Pa could not be answered with these hours.

| Case | Said |
|---|---|
| `D + h <= 2.0` | they agree within 2 Pa; the steady room can stand for the mean to that accuracy at this fan and flow, and what it saves is given in hours |
| `D - h > 2.0` | they do not agree; the steady room must not stand for the mean |
| else, or `h > 2.0` | cannot be said |

If `steady/key` diverges or its pressure ranges over more than 0.326 Pa in its last 1000 iterations, there is no steady value and no comparison. `D + h` is given too: it is the smallest band for which agreement could be claimed.

## Is the 18.7 Pa of ADR 1435 touched?

Its rooms and passages ran without the key. They did not swing, but the key also changes where a steady `simplec` run ends (ADR 0102: 0.3 to 0.5 % of the speed on two ducts). With the pressure of the jet of `plate/key` less that of the old room, `a`, and the rise of `exit/key` into the held pressure less that of `exit/6`, `b`: **not touched** if `|a| <= 0.326 Pa` and `|b| <= 0.326 Pa` (E1 and E3 of ADR 1435), else touched, with the size. One step each, no new exchange.

## Checks

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| L1 the mean of the jet in time, by the rule | standard error `<= 0.33 Pa`, or the hours used up and "not enough" said | acceptance | 0.5 Pa, not enough | none | solution verification |
| L2 `exit/long` at rest | E1 `<= 0.326 Pa`, `<= 1 %`; E3 `<= 0.326 Pa` | acceptance, ADR 1548 | 3 to 6 rounds | | solution verification |
| L3 the static rise beside 21.1 Pa, with the part of the standard error in it | stated | acceptance | 19 to 21 Pa | none | solution verification |
| L4 the room's answer against the pressure that `exit/quiet` held | stated, mean and mean distance over the jet | acceptance | 1 Pa | none | solution verification |
| L5 the comparison by the table | one row | the lead | agree or cannot be said | none | solution verification |
| L6 `a` and `b` | stated, touched or not | the lead | below 0.1 Pa | 3 | solution verification |
| L7 mass balance of every run; the two factors of the profile | `<= 1e-3`; 0.98 to 1.02 | ADR 1548 | 1e-10; 1.003 | 5 | solution verification |
| K1 the rule on made-up series: noise with a known correlation time gives the known error within 25 % (mean of 200 series); a series whose first two blocks are equal by chance does not end before 8 blocks; no look at 9 or 11; a slow wave gives "blocks too short"; a start 3 Pa off that dies within 3 s moves the mean by less than 0.05 Pa | as said | negative controls of L1 | as said | | code verification |
| K2 the table of the comparison on made-up values, each row | as said | negative controls of L5 | as said | exact | code verification |
| K3 a run cut into pieces of 1 s and put together again keeps every step of the series, in order; the pressure over the radius has the mean of the series | exact; 1e-9 Pa | exact by construction | 0 | exact | code verification |
| K4 `rcfd-cli/docs_site` and the hosted checks of the pull request | pass | rule 7 | | | code verification |

The run in time is made in pieces of 1 s, each from the state of the one before; K2 of ADR 1548 showed that a loaded state goes on bit for bit.

No solver file changes, so `baseline_hashes` is not touched.

**Planned mutations**, Windows and Linux: MU1 the error leaves out the factor for neighbouring blocks, K1 must fail (committed); MU2 a look after every block, K1 must fail; MU3 the table compares `D` alone, K2 must fail.

## Decision

- **Done**: L1 in either of its two forms, L2 and L7 met, L3 to L6 stated, K1 to K4 met, the page on fan flow has the result.
- **Partial** otherwise, with the miss named.

## What I expect, and the risks

The mean near -1.5 Pa, wander as before or a little calmer. The steady room at -2.5 Pa. The static rise near 20 Pa. The 18.7 Pa not touched.

1. The pressure may drift for longer than 28 s, or sit in two levels for many seconds each; then the blocks are too short and the error is not known well. Rule 5 is against that, but 28 s cannot show a movement of 20 s.
2. The mean of the pressure is not the pressure of the mean flow: the passage gets a steady pressure, while the real one would follow a wander over seconds. In the five chains of ADR 1548 the rise falls by about 1.2 Pa for each Pa more, and not evenly.
3. `steady/key` may settle at one of several steady states.
4. The hosted machine may be slower than the one of `t05/more`; then fewer blocks fit.

## Not covered

What ADR 1548 names: three dimensions, blade wakes, square frame, struts, grille, a finer room in time, second-order convection, other volume flows. The answer of the room to the profile of `exit/long`, if that differs from `exit/quiet`. **No validation: no measured data of this fan exist.**

## Open questions

None for the maintainer.

## Amendment 1 (2026-12-26, after the steady runs of hosted run 51904929673, before the runs named here)

Known when this was written: `steady/key` settled at -1.16 Pa after 4000 iterations; `plate/key` gives `a` = +0.10 Pa; `exit/key` gives `b` = **-0.82 Pa** (17.90 in place of 18.72 Pa, backflow 13.8 in place of 11.7 %), more than 0.326 Pa. `mean` had just started; nothing of it was known. No limit is changed.

By the rule the 18.7 Pa is touched, and through the passage, not the room. But `exit/key` ended at the first moment that the rule of a run's end allows, with its rise still ranging over 0.11 Pa in the last 1000 iterations, where `exit/6` ranged over 7e-7 Pa. So it may be a run that is still on its way. The passages of ADR 1548 and `exit/long` run without the key too, so the 21.1 Pa may be touched as well. Three passages are added, about 1.2 job hours, inside the 20:

| Run | What | What it decides |
|---|---|---|
| `exit/key/long` | `exit/key` again from `exit/6`, always 8000 iterations | whether the change stays: `b` is read from its last 1000 iterations; if its rise ranges over more than 0.326 Pa there, `b` cannot be said |
| `exit/quiet/key` | the third passage of `exit/quiet`, from its own state, same held pressure, with the key, always 8000 iterations | whether the passage without backflow, and so the 21.1 Pa, is touched: the change of its rise against 0.326 Pa |
| `exit/long/key` | the last passage of `exit/long` in the same way | the number of this record with the key beside the one without |

The number that the acceptance asks for stays that of `exit/long`, made as in ADR 1548; the one with the key stands beside it. ADR 0102 found that with the key the steady end of `simplec` is that of `simple`, and without it is not; so where the two differ, the one with the key is the better solution of the same equations.

## Amendment 2 (2026-12-26, after hosted run 51911755744, before the run named here)

Known when this was written: `exit/quiet/key` changes the rise by -0.04 Pa, so the 21.0 Pa of the passage without backflow is not touched by the key. `exit/key/long` came near rest with backflow (15.12 Pa at the exit plane, 13.8 %, residual 6e-7 at iteration 3500), **left that state** between 4000 and 5500 and settled at another one: 18.59 Pa at the exit plane, 21.37 Pa into the room, 1.4 % backflow, residual 4e-11. That is +2.65 Pa at the same held pressure. Nothing of `mean` was known. No limit is changed.

So the passage has two steady flows at the pressure of ADR 1435, and the one that gave 18.72 Pa may be one that a longer run leaves by itself. `exit/6` ended after 2000 iterations, before any such departure could show. What is not known is whether the key or the length of the run makes the difference:

| Run | What | What it decides |
|---|---|---|
| `exit/plain/long` | `exit/6` goes on from its own state for 8000 iterations, same held pressure, **without** the key; 0.6 job hours with its build | its rise over the last 1000 iterations stays within 0.326 Pa of 18.72: the state with backflow lasts without the key, and it is the key that leaves it. It moves by more: the run was too short, and the 18.72 Pa is not a state at rest with or without the key |

The other outcome of `b` is stated from `exit/key/long` as registered.

## Amendment 3 (2026-12-26, asked for by the lead, before the runs named here): plain `simple` at the passage of ADR 1435

Known when this was written: `exit/plain/long` (run 51918380309, no key, 8000 iterations) does not move: 18.72 Pa, range 7e-12 Pa. So the state with backflow lasts without the key and it is the key that leaves it. Nothing of `mean` was known. No limit is changed.

Which of the two is the solution? With the key `simplec` should end where `simple` does **with the same `alpha_u`** (ADR 0102); `alpha_u` enters the flux at the faces, so another value would be another discrete solution. So `simple` runs with `alpha_u` 0.9 (that of all passages here) and `alpha_p` 0.1; if a run breaks, once more with `alpha_p` 0.03. All else, the held pressure too, is that of `exit/6`. The lead gave 2 job hours for this, beside the 20.

| Run | From | Iterations |
|---|---|---|
| `key/again` | `exit/6`, with the key: `exit/key/long` again, because its state was not kept | 7000 |
| `simple/old` | `exit/6` | 10000 |
| `simple/key` | the end of `key/again` | 6000 |
| `plain/key` | the end of `key/again`, `simplec` without the key | 5000 |

**At rest** means over the last 1000 iterations: the rise ranges over at most 0.01 Pa and the residuals are at most 1e-7. (With the key the old state looked quiet to 0.007 Pa with a residual of 6e-7, and then was left.) A run ends *at a value* if it is at rest within 0.326 Pa of it.

| `simple/old` | `simple/key` | Said |
|---|---|---|
| at 21.37 Pa | at 21.37 Pa | the 18.72 Pa was the fault of the program: only `simplec` without the key holds that flow |
| at 18.72 Pa | at 21.37 Pa | the passage has two steady flows at this pressure in the same equations; the start decides, as F-1394 found for the small fan, and the key only changes which one the iteration can hold |
| at 18.72 Pa | at 18.72 Pa | the state with the key is not that of `simple`; the key is in doubt, not the old number |
| else | | cannot be said; the values and the drift are given |

`plain/key` does not decide. It says whether `simplec` without the key can hold the flow with little backflow too: at 21.37 Pa, or back at 18.72 Pa, or a third value.

A run that is at rest at the old value could still be left after more iterations; that is said beside the second row.

## Addendum 1 (2026-12-26): the 18.7 Pa of ADR 1435 is touched, and it was the fault of the program

Hosted runs 51904929673 (`steady/key`, `plate/key`, `exit/key`), 51911755744, 51918380309 and 51921073471, all on Linux. The mean in time was still running and is not used here.

All passages below hold the pressure of `exit/6`. "Largest residual" is over the last 1000 iterations, or as named.

| Run | Solver, start | Iterations | Static rise into the room | Range, last 1000 | Backflow | Largest residual | At rest |
|---|---|---|---|---|---|---|---|
| `exit/6` (ADR 1435) | `simplec`, no key | 2000 | 18.72 Pa | 7e-7 Pa | 11.7 % | | |
| `exit/plain/long` | the same, from `exit/6` | 8000 | 18.72 Pa | 7e-12 Pa | 11.7 % | 1e-11 | yes |
| `exit/key/long` | with the key, from `exit/6` | 8000 | **21.37 Pa** | 2e-5 Pa | 1.4 % | 5e-9 | yes |
| `key/again` | the same | 7000 | 21.37 Pa | 3e-3 Pa | 1.4 % | 5.5e-7 | not by the residual |
| **`simple/old`** | `simple`, from `exit/6` | 10000 | **21.37 Pa** | 3e-9 Pa | 1.4 % | 5e-11 | **yes** |
| **`simple/key`** | `simple`, from `key/again` | 6000 | **21.37 Pa** | 1e-10 Pa | 1.4 % | 4e-11 | **yes** |
| `plain/key` | `simplec`, no key, from `key/again` | 5000 | 21.41 Pa | 7e-3 Pa | 1.6 % | 1.3e-4 | no |

**By the table of amendment 3, first row: the 18.72 Pa was the fault of the program.** `simple` leaves the old state and ends at 21.3709 Pa, the same value to the last digit given as from the other start and as `simplec` with the key. The torque is 2.973e-3 in place of 2.909e-3 N m, +2.2 %. Two different steady flows, as F-1394 found, were not found here.

What the course of `simple/old` adds: it first goes to a state with 13.8 % backflow (15.12 Pa at the exit plane), its residuals fall to 2.5e-7 near iteration 2800, then grow evenly and it leaves by iteration 5600. `exit/key/long` did the same. So the equations seem to have a steady flow with much backflow too, which these iterations cannot hold; `simplec` without the key moves it a little and holds it. **A residual of 1e-6 was no sign of rest here.** An iteration is not a time step: this does not show that air would leave that flow.

`plain/key` shows that without the key `simplec` stays near the right value from a good start, but does not come to rest: its residual stands at 1e-4. So without the key the start decides, between 18.72 and about 21.4 Pa.

The other two answers of this part:

- **The room of ADR 1435 is not touched**: `a` = +0.10 Pa. `b` = +2.65 Pa from `exit/key/long`.
- **The 21.0 Pa of the passage without backflow is not touched**: `exit/quiet/key` 21.008 against 21.043 Pa.

What this does not say: 21.37 Pa is the rise at the pressure that ADR 1435 held, not a new end of its exchange. The room was given a jet with 11.7 % backflow; with 1.4 % it will answer with another pressure. The exchange has to be made again with the key.

It also changes a reason in ADR 1548. That record laid the 2.4 Pa between 18.72 and 21.1 Pa on the room computed in time. At the pressure of the steady room the passage gives 21.37 Pa with the key, so the step came from the missing flux at the outlet and the seams; it is not a result of the room in time.

### Which numbers rest on steady `simplec` without the key

Every steady number of a fan passage with a pressure outlet in the documents and ADRs, by reading and by the runs above. **Touched** and **not touched** are said only where a run with the key exists at that passage; the rest is **not known**. "Backflow" is that of the run: the one touched state has much, the one untouched state none, so I sort by it, but one pair is no rule.

| Number | Where | Backflow | Answer |
|---|---|---|---|
| small fan into the room, 18.7 Pa (18.71, 18.72) | ADR 1413, 1435; `fan-flow.md`, two places and a table | 12 to 13 % | **touched**: 21.37 Pa with the key |
| the same against the steady room, 18.62 Pa, and "2.5 Pa from runs in time in place of a steady room" | ADR 1548; `fan-flow.md`, "the 2.4 Pa above the 18.7 Pa" | 12.0 % | 18.62 Pa not known, same kind of flow; the **reason given for the 2.4 Pa is touched** |
| small fan that stands free, 21.04 Pa | ADR 1548 `exit/quiet`; `fan-flow.md` "21 Pa" | 0 | **not touched**: -0.04 Pa |
| the same, 21.21 and 21.75 Pa | ADR 1548 `exit/mean`, `exit/low` | 0 | not known; same flow, pressures 0.2 to 0.7 Pa away |
| the same, 17.36 Pa, and so "up to 4 Pa lower" | ADR 1548 `exit/high`; `fan-flow.md` | 4.1 % | not known, at risk |
| first round, 20.32 Pa | ADR 1465 `exit/body` | 3.3 % | not known, at risk |
| wall jet in a large plate, 15.26 Pa, and "3.5 Pa lower" | ADR 1465; `fan-flow.md` | 13.9 % | not known, at risk; the 3.5 Pa is a difference to the touched 18.7 Pa |
| short duct, coarse mesh, 15.60 Pa | ADR 1402, 1412, 1413; `fan-flow.md` | 1.3 % | not known, at risk |
| short duct, middle mesh, 15.88 Pa; `tvd_minmod` 15.28 Pa | ADR 1412; `fan-flow.md` (15.9) | 5.5 %; 12.2 % | not known, at risk |
| short duct, finest mesh, 21.20 Pa; outlet 80 mm behind, 18.16 Pa; stall point, 24.0 and 27.6 Pa | ADR 1412; `fan-flow.md` | 0 | not known |
| one outlet pressure, the cycle of 17 Pa, "about 7 Pa" | ADR 1381, 1402, 1426; `fan-flow.md` | 9 to 61 % | not known, at risk; ends nowhere |
| mesh type `h_slit`, 2.1 Pa | ADR 1381, 1412; `fan-flow.md` | 0.02 % | not known |
| F-1351, F-1394: 16.92 Pa (jet at the hub, `upwind`) | ADR 1427, 1501; `fan-flow.md` | 3.0 % | not known, at risk |
| F-1394: jet at the hub with `tvd_minmod`, 16.3 and 15.2 Pa, swinging | ADR 1427, 1501; `fan-flow.md` | 11 %; 11 % | not known, at risk |
| F-1351, F-1394: air fills the duct, 15.80, 22.22, 25.61 Pa and the swinging 22.6 and 23.0 Pa | ADR 1427, 1470, 1501; `fan-flow.md`, `meshing.md` | 0 | not known |
| F-1394: "the start decides, by 6.7 and 7.4 Pa"; that a steady run cycles at all | ADR 1501; `fan-flow.md` | both | not known, at risk: one of the two flows of each pair has backflow |
| default fan, one outlet pressure, 4.1, 8.6 and 7.3 Pa | ADR 1381, 1397, 1419; `fan-flow.md` | 0 to 0.7 % | not known |
| default fan, the points nearer to stall, 16.6 Pa and the cycle | ADR 1397; `fan-flow.md` | 2.1 %; 8.9 % | not known, at risk |
| default fan in radial equilibrium, 7.73 Pa and the mesh families | ADR 1412, 1423, 1535 | 0 | not known |
| F-1429: default fan, 54.2 Pa total, 13.6 Pa static, 0.01357 N m, and its uncertainty | ADR 1546; `fan-flow.md` | 0 | not known |
| FAN-01, rotor-only passage, all torques and pressure rises | ADR 0075, 0078, 0082, 0085, 0086, 0110, 0170, 0177 to 0181, 0762, 0765, 0768; `milestone-fan.md`, `reference-data.md`, `validation-data.md` | some; not listed run by run | not known. ADR 0102 ran one laminar FAN-01 passage with the key: it did not cure the stall; no torque or rise was compared |
| shipped cases `axial_fan_cgrid`, `axial_fan_sector`, project `axial-fan` (`fan01-passage-upwind`) | `cases/`, `example-projects/` | not read | not known; the sets that they are held to in tests are made without the key |

Not in the list, because they do not rest on it: the rooms in time (`pimple`); the coupled runs; the steady room with the key (`steady/key`). The room of ADR 1435 (`plate`) was run with the key: **not touched**, +0.10 Pa. The torque moves less than the rise in the touched passage: +2.2 against +14 %.

## Amendment 4 (2026-12-27, after `mean` and `exit/long`, before the runs named here)

Known when this was written: `mean` ended with its hours used up after 22 s, -1.50 Pa with a standard error of 0.53 Pa. `exit/long`, without the key and by the chain of ADR 1548, came to 12.18 Pa with 28.5 % backflow, 9 Pa below `exit/quiet`, at a pressure of the jet 1 Pa higher. No limit is changed.

Amendment 1 lets `exit/long/key` start from the last state of `exit/long`. That state was not kept (the job deleted it), and one start would not say enough, since without the key the start decides. In its place two passages with the key, always 8000 iterations, both at the pressure that the last round of `exit/long` held:

| Run | Start |
|---|---|
| `exit/long/key/free` | the third passage of `exit/quiet` (no backflow) |
| `exit/long/key/back` | `exit/6` (11.7 % backflow, without the key) |

If both are at rest (amendment 3) within 0.05 Pa of each other, that rise is the number of this record with the key, and the change from 12.18 Pa says whether `exit/long` is touched (0.326 Pa). If not, both are given and no number is called the result.

**What I expect**: both end between 19 and 21 Pa, with little backflow. The 12.18 Pa is then the same fault as the 18.72 Pa.

## Addendum 2 (2026-12-27): the mean, the passage against it, and no static rise to quote

Hosted runs 51904929673 (`first`, `mean`, `exit/long`) and 52025446261 (`exit/long/key`, checks), Linux; 51921073471 stands in addendum 1.

### The mean in time

| | Measured |
|---|---|
| Length | 22 s of air, 15.4 job hours; hours used up |
| Kept | 18 s, 6 blocks of 3 s; the floor is 8 |
| Correlation time of the kept series | 2.23 s; twice that is more than 3 s, so by rule 5 the blocks were joined to 3 |
| Mean pressure of the jet | **-1.50 Pa, standard error 0.53 Pa** (95 %: +/-2.29 Pa); weak, from three values |
| Answer | **not enough**: the fixed hours were not enough for 0.33 Pa |
| Against the pressure that `exit/quiet` held (L4) | +0.93 Pa in the mean, 1.03 Pa mean distance over the jet |
| Against `steady/key`, -1.16 Pa (L5) | `D` 0.34 Pa, `h` 2.29 Pa, above the band of 2.0: **cannot be said**; smallest band 2.63 Pa |

By the measured correlation time and deviation 0.33 Pa needs 37 to 47 s of kept air, 13 to 20 job hours more. The lead decided against more hours (2026-12-27).

**Seen afterwards, not by the rule**: block means +0.42, -1.30, -2.01, -2.06, -2.05, -2.03 Pa. The pressure stood near +0.6 Pa for 6 s, fell between 7 and 10 s and stood still for the last 12 s, at -2.04 Pa. So the 4 s thrown away were too few and -1.50 Pa holds a part of the start. Whether the room stays at that level is not known: ADR 1548 saw such a level left after more than a second.

### The passage against the mean

| Run | Start | Static rise into the room | Torque | Backflow | Range, last 1000 | Largest residual |
|---|---|---|---|---|---|---|
| `exit/long`, round 6, no key | chain from `exit/6` | 12.18 Pa | 2.878e-3 N m | 28.5 % | 1e-3 Pa | 1.3e-4 |
| `exit/long/key/free` | `exit/quiet`, no backflow | 9.8124 Pa | 2.850e-3 N m | 33.4 % | 9.6e-3 Pa | 7.0e-4 |
| `exit/long/key/back` | `exit/6`, 11.7 % backflow | 9.8124 Pa | 2.850e-3 N m | 33.4 % | 9.6e-3 Pa | 7.0e-4 |

`exit/long` came to rest by E1 (0.320 Pa, 0.05 %) and E3 (0.11 Pa) and is what the acceptance asks to stand beside the 21.1 Pa. It is **not a result to quote**: with the key it moves by -2.37 Pa, so it is touched. The two starts with the key agree within 1e-4 Pa, but their residuals are not at most 1e-7, so by amendment 4 no number is called the result.

**I was wrong**: I expected 19 to 21 Pa with the key and took the 12.18 Pa for the fault of the 18.72 Pa. The key makes the rise lower, not higher.

**Why 9 to 11 Pa less for 1 Pa more pressure.** It is the shape, not the mean. Held pressure over the radius:

| Radius | 21.6 mm | 23 mm | 25 mm | 28 mm | 36 mm | 48 mm | Mean over the jet |
|---|---|---|---|---|---|---|---|
| `exit/quiet` (21.04 Pa) | -11.8 | -10.6 | -6.6 | -4.6 | -2.4 | -1.8 | -2.43 Pa |
| `exit/long` | -4.3 | -5.1 | -5.4 | -4.2 | -2.3 | -0.7 | -1.62 Pa |

The room of `exit/quiet` had got a jet with 11.7 % backflow and answers with a strong suction at the hub, against which the passage has no backflow. The room of this record got that jet without backflow, its suction at the hub is gone (the steady room with the key says the same, -2.8 Pa at the hub), and the passage falls into 33 % backflow. Each answer calls for the other flow. This is the weak point that ADR 1548 named; it is now shown to be larger than the 4.2 Pa given there. A state in which passage and room agree lies between, or the two swing.

**So the static rise of the free-standing fan is not known, between about 10 and 21 Pa, and "about 21 Pa, up to about 4 Pa lower" is taken back.** The part of the standard error in the rise cannot be given: a slope in Pa per Pa has no meaning where the shape decides.

### Checks

| Limit | Measured | Met |
|---|---|---|
| L1 standard error `<= 0.33 Pa`, or the hours used up and "not enough" said | 0.53 Pa, not enough | yes, in the second form |
| L2 E1 `<= 0.326 Pa`, `<= 1 %`; E3 `<= 0.326 Pa` | 0.320 Pa, 0.05 %; 0.11 Pa | yes |
| L3 the static rise beside 21.1 Pa, with the part of the standard error | 12.18 Pa, touched by the key; the part not given | **in part** |
| L4 against the pressure `exit/quiet` held | above | stated |
| L5 one row of the table | cannot be said | stated |
| L6 `a`, `b` | +0.10 and +2.65 Pa, touched (addendum 1) | stated |
| L7 mass balance `<= 1e-3`; factors 0.98 to 1.02 | at most 1.7e-7; 1.0013 to 1.0031 | yes |
| K1 to K3 | pass on Linux; Windows still queued | on Linux |
| K4 `docs_site`; hosted checks of the pull request | `docs_site` passes on Linux; the pull request opens with this text | on Linux |

Mutations MU1 to MU3 are caught by the named tests on Linux; Windows still queued.

### Deviations

- Amendments 1 to 4. `exit/long/key` did not start from the last state of `exit/long`, which the job had deleted.
- The hours came in three jobs of 5.0, 5.5 and 4.8; with builds and passages 19.7 job hours of the 20, and 1.7 of the 2 for `simple`.

**Not run:** the check job on Windows, still queued when this was written. An exchange between passage and room with the key.

**Decision by the rule: partial.** L3 is met in part: there is no static rise that can stand beside the 21.1 Pa, and that number itself does not hold.

Actual size: partial; 1; 21; 0; 260000

### For the lead: roadmap entries

Status: partial.

> ADR 1579, 2026-12-27, partial: the static rise of the small 120 mm fan that stands free is not known, between about 10 and 21 Pa; "about 21 Pa, up to 4 Pa lower" is taken back. Given the jet of the 21 Pa flow (no backflow), the room loses its suction at the hub, and against that pressure the passage has 33 percent backflow and about 10 Pa (with the key, two starts, residuals 7e-4). Mean pressure of the jet in 22 s: -1.50 Pa, standard error 0.53 against 0.33, not enough. The 18.7 Pa of ADR 1435 was the fault of simplec without solver.simplec_boundary_compensation: 21.4 Pa at the same pressure with simple from two starts. No validation, no default changed.

Gap: No static rise of the free-standing fan can be quoted. Passage and room do not agree on one flow: without backflow the room gives a pressure that causes 33 percent backflow (about 10 Pa), with 12 percent backflow one that causes none (21 Pa). The exchange with solver.simplec_boundary_compensation = true was not made. The mean in time has a standard error of 0.53 Pa against 0.33.

Follow-up with its acceptance in `docs/roadmap/proposals/1579-F-1439.json`: the exchange of the free-standing fan with the steady room and the key.

## Note (2026-12-27): the check job on Windows

Hosted run 52025446261 ended after this record was written: K1 to K3 and `docs_site` pass on Windows too, and MU1 to MU3 are caught there. The exchange with the key was made under ADR 1590, addendum 3: no common flow was found, and the static rise stays not known.
