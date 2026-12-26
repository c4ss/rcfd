# ADR 1548: F-1427 registration: the static rise of a fan that stands free, brought to rest in time

Status: **REGISTERED 2026-12-25, written before any code of F-1427 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1427-fan-free-standing.md` ([the brief](briefs/f1427-fan-free-standing.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1427-fan-free-standing`, base 124aa46e5. Scratch folder `E:/projects/cfd/w49i-work/f1427-scratch`.

Size (agent): done; 0; 24; 0; 150000

**No validation.** No measured data of this fan exist. No solver code, default, shipped case or recorded number is changed.

## The question

[ADR 1465](1465-f1374-registration-which-jet-leaves-the-fan-free-or-along-the-wall.md) found that the small 120 mm fan makes a free jet when it stands free. Its static rise into the room is about 20.3 Pa after one round that was not brought to rest, against 18.7 Pa with a plate and a steady room ([ADR 1435](1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md)). And its check J2 was missed: with half the time step the pressure behind the fan was 2.3 Pa higher, with `linear_upwind` 2.9 Pa. Which one number should a designer use, and by how much can it be off?

## What the series of ADR 1465 already say

Read again for this registration; no new run. Mean pressure of the jet [Pa] in parts of 0.2 s:

| Run (step) | 0.6 to 0.8 s | 1.0 to 1.2 s | 1.4 to 1.6 s | 2.0 to 2.2 s | 2.8 to 3.0 s | end |
|---|---|---|---|---|---|---|
| `rest` (0.5 ms) | -0.17 | -2.70 | -2.66 | -2.44 | -2.37 | -2.37 |
| `rest/body` (0.5 ms) | -0.39 | -2.97 | -2.41 | -2.35 | -2.30 | -2.28 |
| `rest/disc` (0.5 ms) | 0.61 | -0.46 | -3.04 | -2.73 | -2.64 | -2.53 |
| `rest/body/disturbed` (0.5 ms), disturbed at 1.0 to 1.2 s | -0.39 | -2.03 | -0.03 | -2.45 | -2.41 | -2.27 |
| `rest/dt` (0.25 ms) | -0.38 | -0.49 | -0.25 | -0.09 | -0.03 | -0.03, cut off at 3 s |
| `rest/scheme` (0.5 ms, `linear_upwind`) | 1.00 | 1.03 | 0.99 | 1.40 | 0.62 | 0 to 1.1, irregular |

Every run starts near +0.6 Pa. With 0.5 ms and `upwind` the pressure then **falls within about 0.4 s** to -2.7 to -3.0 Pa and stays low. The time of the fall differs: 0.8 to 1.4 s after the start, and later after a disturbance. `rest/dt` is the only `upwind` run that did not fall. So there are an upper and a lower level, and the difference can have three causes:

- **C1, start-up**: with 0.25 ms the fall comes too, only after 3 s.
- **C2, two states**: both levels last at the same step, and the start decides, as it does between free jet and wall jet.
- **C3, the step itself**: the level belongs to the time step, through the error of the time scheme or through what the three outer iterations leave over.

A run from rest alone cannot tell C2 from C3. A run that goes on from the *other* step's state can. For the scheme the same holds: `linear_upwind` started from the low level says whether that level lasts with it.

## The method

**The room** is `rest/body` of ADR 1465 without a change: slice of 10 degrees, 88 260 cells, round body of 60 mm radius and 25 mm depth, 0.2 m of room behind the intake, profile of `exit/6` of ADR 1435, `pimple` with `bdf2`, three outer iterations and two correctors, k-omega SST.

**Going on.** The program writes no restart file for a run in time with these outlets. The harness saves the state itself, from what the program's own restart file holds: `PimpleSolver::snapshot`, the turbulence model's `restart_state` and the face viscosity. K2 asks that a run which goes on from such a file is bit for bit the run without a stop. Each run saves every 20 minutes and at its end, with its series, and goes on from there in the next job. The same file starts a run with another step or scheme; the step before it keeps its own length in the variable-step formula of `bdf2`.

**The end of a run**, looked at every 0.5 s:

- *still* or *repeats* by the rule of ADR 1465 (last 1 s, and the 1 s before; 0.05 Pa), never before 2 s of the run;
- *repeats in the mean*, for an irregular flow: the means of both pressures over the last 2 s and the 2 s before differ by at most 0.326 Pa (1 % of the scale, the size that matters in ADR 1435), and the flow is the same. It ends a run with `linear_upwind`; an `upwind` run is judged by it only at its longest time.

The means are those of the last 1 s, for *repeats in the mean* of the last 2 s.

| Run | Starts from | Step, scheme | Longest | Job hours |
|---|---|---|---|---|
| `t1` | still air | 1 ms, `upwind` | 6 s | 2.5 |
| `t05/on` | end of `t1` | 0.5 ms, `upwind` | 3 s | 1.7 to 2.5 |
| `t025` | still air | 0.25 ms, `upwind` | 5 s | 8.2 |
| `t025/on` | end of `t05/on` | 0.25 ms, `upwind` | 2.5 s | 3.3 to 4 |
| `s1` | end of `t1` | 1 ms, `linear_upwind` | 6 s | 1.7 to 2.5 |
| `s05` | end of `s1` | 0.5 ms, `linear_upwind` | 5 s | 3.3 to 4 |
| `s025` | end of `s05` | 0.25 ms, `linear_upwind` | 4 s | 6.6 |

The run from still air with 0.5 ms is `rest/body` of ADR 1465 (*repeats* at 5.0 s, -2.281 and -0.545 Pa); it is used and not made again.

**Two more, only if needed** (1.7 and 2 hours):

- `t05/back`, 0.5 ms from the end of `t025`, 2 to 3 s: only if the pressures of the jet in `t025` and `t025/on` differ by more than 0.326 Pa. It says whether the upper level lasts at 0.5 ms.
- `t025/outer`, 0.25 ms from the end of `t05/on` with six outer iterations, 1 s: only if `t025/on` differs from `t05/on` by more than 0.326 Pa. It says whether the outer iterations are the cause.

**Which cause**, by the mean pressure of the jet, "same" being within 0.326 Pa:

| `t025/on` against `t05/on` | `t025` against `t025/on` | Said |
|---|---|---|
| same | same | C1: the difference was a start-up that had not ended |
| same | not the same | C2: two states that both last at 0.25 ms; the start decides |
| not the same | same | C3: the difference stays and belongs to the step |
| not the same | not the same | C2 and C3 cannot be told apart by these runs |

The scheme's shift is `s025` against `t025/on`, and the step's part in it comes from `s1`, `s05`, `s025`.

**The exchange**, by the rules of ADR 1435: relaxation 1/3, E1 to E4, at most eight rounds, the next room decides about rest.

1. *Steady*: `exit/6` and its held pressure; first answer a steady free-standing room from still air with that profile (`body/0`); then passage and room in turn (`exit/s1`, `body/s1`, ...). A steady room ends as in ADR 1435 (at most 6000 iterations). If the mean pressure of the jet ranges over more than 0.326 Pa in its last 1000 iterations, the chain ends there, with that as its result.
2. *In time*: from the last steady round. The same passage's profile goes into a room in time (`time/0`), which starts from the end of `t05/on`; its mean is the answer; then passage and room in turn (`exit/t1`, `time/1`, ...), each room from the end of the last one, at least 2 s and at most 3 s. `upwind`. The step is 1 ms if `t1` and `t05/on` are the same within 0.326 Pa, else 0.5 ms.

The steady chain comes first since it is cheap (0.6 hours a round) and gives the chain in time a start close to rest.

**The number for the designer** is the static rise R of the chain in time at rest. Beside it:

- the part from **runs in time**: R less the rise of the steady chain at rest; the rest of the difference from 18.72 Pa is the part of the **missing plate**. If the steady chain does not come to rest, the part is what the passage's rise changes by when it gets the answer of `body/n` in place of that of `time/0`, one full step, and it is said that it is that.
- how far it **can be off**: the sum of the sizes of (a) the last change of R in the chain; (b) the change by the step: one passage (`exit/step`) with the held pressure plus the difference of `t025` (from still air) and the run of the chain's step; (c) the change by the scheme: `exit/scheme`, plus the difference of `s025` and `t025/on`; (d) 0.19 Pa for a finer room (ADR 1435, V3). A plain sum, not a root of squares, because nothing says that the causes are independent. (b) and (c) are one step of the passage without the room's answer to it.

**Machine hours**: time steps 15.7 to 17.2; scheme 11.6 to 13.1; steady chain 3 to 5; chain in time with 0.5 ms and four rounds 9, with 1 ms 5; last passages 0.5; building and trying 1. **Expected 42, without the two extra runs; at most 50.** At 50 hours I stop and ask the lead. Order: `t1`, `t05/on`, `t025/on` and the steady chain first, because they already answer whether the step shifts the low level.

At most two jobs at a time, three if the queue is empty.

## Checks

`crates/rcfd-api/tests/fan_free_standing_f1427.rs`, new; it holds a copy of what it needs from the harness of F-1374, since that file may not be edited.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| L1 `t1`, `t05/on`, `t025`, `t025/on`: end, flow, pressures | each ends still, repeating, or repeating in the mean, within its longest time | acceptance | repeats | none | solution verification |
| L2 whether the difference of 2.3 Pa stays | stated by the table above | acceptance | C1 or C2 | none | solution verification |
| L3 `s1`, `s05`, `s025`: the same as L1 | each repeats in the mean at least | acceptance | repeats in the mean | none | solution verification |
| L4 the scheme's shift, and its change with the step | stated | acceptance | +2.5 Pa | none | solution verification |
| L5 the exchange in time: E1 change of rise and torque; E3 | `<= 0.326 Pa`, `<= 1 %`; `<= 0.326 Pa` | acceptance, ADR 1435 | 0.15 Pa, 0.01 %; 0.25 Pa | 1.3 | solution verification |
| L6 the two factors of every room, E2 | 0.98 to 1.02 | ADR 1435 | 1.0014, 1.005 | 4 | solution verification |
| L7 mass balance of every run | `<= 1e-3` | ADR 1381, A2 | 1e-6 | 1e3 | solution verification |
| L8 rise beside 18.72 and 20.32 Pa, with the parts of time and plate, and how far it can be off | stated | acceptance | 21.5 Pa; 2 Pa | none | solution verification |
| K1 the end of a run on made-up series: still, repeats, irregular with the same mean, drift, a jump between two levels, too short | as said | negative controls of L1, L3 | as said | exact | code verification |
| K2 six steps in one go, and three, saved, loaded in a new simulation, three more; the same with another step after the load | bit for bit; second: runs, and its first step has the new length | exact by construction | 0 | exact | code verification |
| K3 the table of causes, and the step of the chain, on made-up pressures | as said | negative controls of L2 | as said | exact | code verification |
| K4 every case is accepted; the steady free-standing room puts the fan's flow out of the exit and into the intake | 1e-9 of the flow | exact by construction | 1e-14 | 1e5 | code verification |

**Mutations**, on hosted machines: MU1 the turbulence state is not restored, K2 must fail (committed); MU2 *repeats in the mean* compares nothing, K1 must fail; MU3 the table of causes takes the runs the wrong way round, K3 must fail; MU4 the intake draws nothing, K4 must fail.

## Decision

**Done** if L1, L3, L5, L6, L7 and K1 to K4 are met, L2, L4 and L8 are stated, and the page on fan flow has the one number and how far it can be off. **Partial** if a run ends neither way, the chain in time is not at rest after eight rounds or within the budget, or a limit is missed. C2 or C3 is a result, not a miss. Nothing is tuned.

## What I expect, and the risks

C1 or C2: `t025/on` stays at the low level, for the steady `upwind` room has -2.5 Pa too, and a steady room has no time step. The static rise between 20 and 23 Pa.

1. **1 ms** is a Courant number above 3 at the exit; `t1` may diverge or damp the jet. Then the 1 ms runs end with that result, `t05/on` starts from still air, and the item is partial.
2. **`linear_upwind`** was irregular at 0.5 ms. Four seconds may be too few for its mean.
3. **The upper level** may also be reached inside the chain; then a round jumps by 2 Pa and the chain does not come to rest.
4. The steady free-standing room may not settle.

## Not covered

What ADR 1435 and 1465 name; three dimensions, the wakes of the blades, square frame, struts and grille; a finer room in time; the exchange with `linear_upwind` or 0.25 ms brought to rest; the fan at another volume flow; the mesh of the passage (ADR 1412).

## Open questions

None.

## Amendment 1 (2026-12-25), written before any code and before any run

*Repeats in the mean* asks for 4 s, and four kinds of run are registered with less (`t05/on` 3 s, `t025/on` 2.5 s, `t05/back` and the rooms of the chain 3 s), so at their longest time they could not be judged by it. For a run shorter than 4 s the two windows are the last half of the run and the half before. The limits stay. Nothing else changes.

## Amendment 2 (2026-12-25): the steady chain ended by divergence

Known when this was written: the steady chain, hosted run 51766858131, and nothing of any run in time. `body/0` ended after 6000 iterations with a pressure of the jet of -2.74 Pa that ranges over 0.26 Pa. `exit/s1` settled. `body/s1`, which goes on from `body/0` with a profile that is hardly different, **diverged** at iteration 4531. So the steady free-standing room did not hold (risk 4). The registration says what follows when the steady chain is not at rest, but not from which round when a room diverged. Decided now, with no limit changed and no steady run repeated or tuned:

- The steady chain ends there, with "a room diverged" as its result. The rise of a steady exchange at rest is not known.
- The chain in time starts from `exit/s1` and the pressure it holds, the last passage that settled.
- The part from runs in time is measured as registered for this case, by one full step of the passage (`exit/steady`), with the last steady room that ended, `body/0`, and the room in time **at the same profile**, that of `exit/6`: this is `t05/on`, not `time/0`.
- With the rise of a steady exchange at rest unknown, the rest of the difference from 18.72 Pa is called plate and exchange together.

## Amendment 3 (2026-12-25): fewer runs, each with the explanation it can exclude

Asked for by the lead: one job at a time where the order allows it, first what separates the explanations, nothing long that excludes none, 50 machine hours as a ceiling and not a target. Written when these were known: `t1` was **not still** at 6 s (last second +0.98 Pa, range 1.78 Pa, going up and down by 2 Pa over seconds). `t05/on`, started from its end, was **not still** at 3 s (last second -3.01 Pa; it fell by about 3 Pa in the last 1.4 s and was near -3.45 Pa at its end). Both miss L1. No trend with the step is drawn from them. `t025/on` was cut after 1.4 s and `t025` was running; the level that they end at was not known. 7 machine hours were used. No limit is changed.

| Run | What its result can exclude | Decision |
|---|---|---|
| `t025` from still air, `t025/on` from the low level | the same level (0.326 Pa): the start as a cause. Apart, both ended by the rule: that the step alone sets the level | first; both are under way |
| `t05/back` | nothing more: if the two above are apart, two states are shown; if not, there is no upper level to start from | left out |
| `t025/outer` | the outer iterations as the cause, but only if the step is one, that is if the two above end at one level that is not that of `rest/body` (-2.28 Pa) | only in that case |
| `s1`, `s05`, `s025` as registered | little: they start from the end of `t1`, at the upper level, where `rest/scheme` was too. If they stay there, start and scheme cannot be told apart | left out; **L3 and L4 count as not met** |
| `s05/low`, new: `linear_upwind`, 0.5 ms, from the end of `t05/on`, at most 5 s | stays low (within 0.326 Pa of the `upwind` run that goes on from the same state): that the scheme makes the 2.9 Pa. Leaves it and ends above: that the start alone makes it | once, after the exchange |
| the exchange in time | no explanation; it is the number that the acceptance asks for | as registered, from the end of `t05/on`; in a chain with 0.5 ms |

`exit/scheme` then takes `s05/low` less `t05/on` in place of `s025` less `t025/on`. `exit/step` stays: `t025` less `t05/on`. A run that did not end by the rule is given only with "not still" and its drift, also in these differences.

If the forecast goes above 50 hours, the item stops with what there is.

## Amendment 4 (2026-12-25): the pressure wanders over seconds; the chain needs a calm start

Known when this was written: all runs with 0.25 ms. 15.8 machine hours were used. No limit is changed.

- `t025`, from still air: **repeats in the mean** at 5.0 s, -2.52 Pa over the last 2 s. On its way it was at -3.2 Pa (1.0 s), -1.4 Pa (3.0 s) and -2.9 Pa (4.2 s).
- `t025/on`, from the end of `t05/on`: **not still** at 2.5 s, L1 is missed. It stood at -3.57 Pa for 1.4 s and then rose to -1.75 Pa within 1 s. Its last second (-2.87 Pa, range 2.25 Pa) is no level.

So a pressure that stands for more than a second can still leave its level. The table of causes cannot be read as registered, since `t05/on` and `t025/on` did not end by the rule.

At 0.5 ms the only quiet end so far is that of `rest/body` and `rest/body/disturbed` (-2.28 Pa, ADR 1465), whose states were not kept. `t05/on` ended in the middle of a movement. The chain in time would start from there, with rooms of 2 to 3 s, and movements of 1 to 2 Pa within seconds are larger than the 0.326 Pa of E3. As registered it would spend about ten hours on a miss that can be foreseen. In its place:

| Run | What its result can exclude | Longest |
|---|---|---|
| `t05/more`: 0.5 ms, `upwind`, goes on from the end of `t05/on` | ends at -2.28 Pa within 0.326 Pa: that at 0.5 ms the start sets the level, for it comes from the 1 ms run and not from still air. Ends elsewhere by the rule: that there is one level. Does not end: that this flow is quiet at 0.5 ms from every start | 4 s, 3.3 hours |

Then:

- (a) If `t05/more` ends *still* or *repeats*, the chain in time is made as registered from its end, with 0.5 ms. A room of the chain that ends neither way ends the chain, and (b) follows.
- (b) Otherwise the chain is left out and L5 is missed. The passage is brought to rest against **one** answer, the mean of `t05/more`, by the same relaxation and E1 (`exit/f1`, ..., a few minutes each, from `exit/6`). E3 then only says that the passage holds that mean; it is no exchange at rest, and it is said so.

`s05/low`, `exit/scheme`, `exit/step` and `exit/steady` take `t05/more` where amendments 2 and 3 have `t05/on`. Expected in all: 15.8 + 3.3 + 0 to 13 + 4 + 1, that is 24 to 37 hours.

## Amendment 5 (2026-12-25): no more rooms in time; passages against the pressures that were found

Known when this was written: `t05/more`, and with it every room in time of this record. 18 machine hours were used. No limit is changed, and no passage was run.

`t05/more` is **not still** at 4 s. It stood at -3.58 Pa for 1.4 s, then rose to +0.8 Pa (last second +0.64 Pa, range 1.0 Pa). So by amendment 4 the chain in time is left out and **L5 is missed**.

It and `t025/on` started from one state, one with 0.5 and one with 0.25 ms. Both left the low level at the same moment on the same path: over 2.0 s the pressure of the jet differs by at most 0.06 Pa between them (from 0.05 s on), over 2.2 s by 0.11 Pa, and only then do they part.

- **`s05/low` is left out.** The pressure wanders by 4 Pa within seconds with `upwind` alone. One run of 5 s with `linear_upwind` can then exclude neither the scheme nor the start. L3 and L4 stay not met.
- **`t025/outer`** is not asked for by the rule of amendment 3.
- **`exit/step`, `exit/scheme`, `exit/steady`** are left out: a difference of two moments of a wandering pressure is not an effect of step or scheme.

In place of (b) of amendment 4, the passage is brought to rest against each of five answers of the room, all at the profile of `exit/6`, each from `exit/6` with relaxation 1/3, E1, and E3 in the sense of (b), at most eight rounds:

| Chain | The answer it holds | Why |
|---|---|---|
| `exit/quiet` | `rest/body` of ADR 1465, -2.28 Pa | ended by the rule |
| `exit/mean` | `t025`, -2.52 Pa | ended by the rule |
| `exit/low` | last second of `t05/on`, -3.01 Pa | the lowest second that was kept; not still |
| `exit/high` | last second of `t05/more`, +0.64 Pa | the highest at 0.5 ms or less; not still |
| `exit/steady` | the steady room `body/0`, -2.74 Pa | the part from runs in time |

**The number for the designer** is the mean of the rises of `quiet` and `mean`, the only rooms in time without a disturbance that ended by the rule. **How far it can be off** is its largest distance from the rises of the four rooms in time, plus the largest last change of a chain, plus 0.19 Pa for a finer room. **The part from runs in time** is that number less the rise of `steady`; what is left to 18.72 Pa is the part of the missing plate. All this is without the room's answer to the changed passage, and it is said so. About 3 machine hours, 21 in all.

## Addendum 1 (2026-12-26): results

**For the designer: a small 120 mm fan that stands free has a static rise of about 21 Pa into the room at this volume flow and speed. It can be about 4 Pa lower, and hardly higher: the four pressures of the room that were tried give 17.4 to 21.8 Pa. The reason is that the pressure behind the fan does not stand still but wanders by up to 4 Pa within seconds. Half the time step does not make that movement. The exchange between fan and room was not brought to rest with a room in time, so the item is partial.**

Hosted runs 51764387358 and 51765292476 (building only), 51766858131, 51831143750, 51847096512; `ubuntu-24.04`, four threads; 20.3 machine hours of 50.

### The rooms in time

All at the profile of `exit/6`, all free jets. "Drift" is what the mean pressure of the jet does in the last seconds, from means over 0.2 s.

| Run | Start, step | End by the rule | Pressure of the jet, last window | Range in it | Drift |
|---|---|---|---|---|---|
| `t1` | still air, 1 ms | **not still**, 6 s | +0.98 Pa | 1.78 Pa | from +2.0 at 5.0 s down to +0.5 Pa |
| `t05/on` | end of `t1`, 0.5 ms | **not still**, 3 s | -3.01 Pa | 1.76 Pa | from +0.4 at 1.2 s down to -3.5 Pa |
| `t05/more` | end of `t05/on`, 0.5 ms | **not still**, 4 s | +0.64 Pa | 1.00 Pa | at -3.6 until 1.4 s, then up to +0.8 Pa |
| `t025/on` | end of `t05/on`, 0.25 ms | **not still**, 2.5 s | -2.87 Pa | 2.25 Pa | at -3.6 until 1.4 s, then up to -1.7 Pa |
| `t025` | still air, 0.25 ms | repeats in the mean, 5 s | -2.52 Pa (2 s) | 1.59 Pa | between -1.4 and -2.9 Pa in the last 2 s |
| `rest/body` (ADR 1465) | still air, 0.5 ms | repeats, 5 s | -2.28 Pa | 0.07 Pa | none in the last 2 s |

No trend with the step is read from these values.

**Does the 2.3 Pa of ADR 1465 stay?** Not between the two runs from still air that ended by the rule: `t025` and `rest/body` differ by 0.24 Pa, inside the band of 0.326 Pa. But that is no proof that the start-up alone made it. The table of causes cannot be used, for `t05/on` and `t025/on` did not end by the rule (the program prints C2 from their values; that is not a finding). What can be said:

- `t05/more` and `t025/on` have the same start and steps of 0.5 and 0.25 ms. Over 2.0 s their pressures differ by at most 0.06 Pa (from 0.05 s on), and both leave the low level at the same moment; from about 2.3 s on they part. So this movement of 0.8 Pa and more is not made by the step. This comparison was not registered.
- A pressure that stands for 1.4 s can still leave its level, so *repeats* over 2 s (`rest/body`) is no proof of rest either.
- One run with 0.5 ms from still air became quiet, the one that came from `t1` did not within 7 s. Whether it would in the end is not known.

### The steady room

`body/0` ended after 6000 iterations at -2.74 Pa. `body/s1` diverged at iteration 4531. Its pressure starts to grow at about iteration 2700 to 2900. It grows alike in the middle of the jet and at its edge, and in the last iterations it changes its sign with every iteration, near 1.7 kPa. So the level of the whole region behind the fan swings, not one spot of the jet. **The cell where it starts was not recorded.** Whether the program or the set-up is at fault is not known; a pressure level that swings from iteration to iteration, with three openings whose pressure follows the speed of the iteration before, makes the openings the first thing to look at. That is a follow-up.

### The passage against five pressures of the room

| Chain | Rounds | Static rise | Last change | Torque | Backflow |
|---|---|---|---|---|---|
| `exit/quiet` (`rest/body`) | 3 | 21.04 Pa | -0.17 Pa | 2.990e-3 N m | 0 |
| `exit/mean` (`t025`) | 3 | 21.21 Pa | -0.13 Pa | 2.990e-3 N m | 0 |
| `exit/low` (`t05/on`, not still) | 3 | 21.75 Pa | -0.02 Pa | 2.990e-3 N m | 0 |
| `exit/high` (`t05/more`, not still) | 6 | 17.36 Pa | -0.26 Pa | 3.002e-3 N m | 4.1 % |
| `exit/steady` (`body/0`) | 1 | 18.62 Pa | -0.10 Pa | 2.909e-3 N m | 12.0 % |

| What | Value |
|---|---|
| The number: mean of `quiet` and `mean` | **21.13 Pa** |
| How far it can be off: 3.77 (`high`) + 0.26 (last change) + 0.19 (finer room) | **4.2 Pa**; upwards only `low` is higher, by 0.63 Pa |
| Beside ADR 1435, plate and steady room | 18.72 Pa: +2.4 Pa |
| Beside ADR 1465, one round | 20.32 Pa: +0.8 Pa; the first round of `quiet` gives that number again |
| Part from runs in time in place of a steady room | +2.5 Pa |
| Part of the missing plate | -0.1 Pa |

**The weak point of the number**: with the pressures of three of the four rooms in time the backflow at the hub goes from 11.7 % to nothing and the torque rises by 2.8 %. So the air leaves the fan with another profile than the one that all these rooms were given. What the room answers to that profile was not computed. An exchange at rest may lie elsewhere, and the 4.2 Pa do not cover it.

### Checks

| Limit | Measured | Met |
|---|---|---|
| L1 `t1`, `t05/on`, `t025`, `t025/on` end by the rule | only `t025` | **no** |
| L2 whether the 2.3 Pa stays | 0.24 Pa between the two runs from still air that ended; the cause cannot be read from the table | stated |
| L3 three steps with second-order convection | not run (amendments 3 and 5) | **no** |
| L4 the scheme's shift | not run | **no** |
| L5 exchange in time at rest, E1 and E3 | not made: no quiet start for it (amendment 4) | **no** |
| L6 factors 0.98 to 1.02 | 1.0014 and 1.0031 in every room | yes |
| L7 mass balance `<= 1e-3` | rooms in time at most 3.3e-11, passages 1.6e-12, `body/0` 8.4e-5; the diverged `body/s1` 2.2e-2 | **no**, by the diverged run |
| L8 rise, parts, how far off | 21.1 Pa, table above | stated, without an exchange at rest |
| K1 to K4 | pass; K2: 1 546 682 values, 0 differ | yes |

Mutations MU1 to MU4 are each caught by the named test, on the hosted machine, in the last three builds. In its first hosted run K2 failed and found a fault in the harness: the state lacked the speed at the opening, from which the next step takes its pressure. That was corrected before any flow run.

### Expectation

Expected were C1 or C2 and a rise of 20 to 23 Pa. The rise is inside. Neither C1 nor C2 describes what was found: the pressure wanders. That `t025/on` would stay at the low level was wrong. Risks 1 (1 ms), 3 and 4 came true.

### Deviations

- Amendments 1 to 5. Left out: `s1`, `s05`, `s025`, `s05/low`, `t05/back`, `t025/outer`, the chain in time, `exit/step`, `exit/scheme`.
- `steady-1`, `time-1` and `rest-1`, and later `time-2` and `rest-2`, ran two at a time.
- The runs were made with the code of base 124aa46e5; `origin/main` was taken in afterwards.

**Not run:** the runs named under Deviations. Checks that rest on them count as not met.

**Decision by the rule: partial.** L1, L3, L4, L5 and L7 are missed.

Actual size: partial; 0; 25; 0; 180000

### For the lead: roadmap entries

Status: partial.

> ADR 1548, 2026-12-26, partial: static rise of the small 120 mm fan that stands free: about 21 Pa, up to about 4 Pa lower and hardly higher; four pressures of the room in time give 17.4 to 21.8 Pa. The pressure behind the fan wanders by up to 4 Pa within seconds. Two runs from one state with 0.5 and 0.25 ms go the same way for 2 s within 0.06 Pa, so the step does not make that movement. Of the 2.4 Pa above the 18.7 Pa of ADR 1435, 2.5 come from runs in time and -0.1 from the missing plate. Missed: three of four runs did not end by the rule, second-order convection was not run, the exchange with a room in time was not made, the steady free-standing room diverged. No validation, no measured data, no default changed.

Gap: The pressure behind the free-standing fan wanders over seconds, so three of four runs in time did not end by the registered rule and no exchange was brought to rest. Second-order convection was not run. The passage's profile at rest (no backflow) is not the one that the rooms were given (11.7 percent), and the room's answer to it is not known.

Follow-ups with their acceptance in `docs/roadmap/proposals/1548-F-1427.json`: the exchange with a mean over a long time, and the steady room that diverges.

## Addendum (2026-12-26): the reason given for the 2.4 Pa is wrong

By [ADR 1579](1579-f1439-registration-the-mean-over-a-long-time-behind-the-free-standing-fan.md), addendum 1. This record laid the step from 18.7 to 21.1 Pa on the rooms computed in time ("+2.5 Pa"). At the pressure of the steady room of ADR 1435 the passage gives 21.37 Pa with `simple`, from two starts, and with `simplec` and `solver.simplec_boundary_compensation = true`. The passages here ran without that key. So the step is the solver's missing flux at the outlet and the seams, and nothing shows a part of the room in time.

| Number of this record | With the key |
|---|---|
| `exit/quiet`, 21.04 Pa | 21.01 Pa, not touched |
| `exit/mean` 21.21 Pa, `exit/low` 21.75 Pa, no backflow | not known |
| `exit/high`, 17.36 Pa, 4.1 % backflow, and with it "up to about 4 Pa lower" | not known, at risk |
| `exit/steady`, 18.62 Pa, 12.0 % backflow | not known, the same kind of flow as the touched 18.72 Pa |

The passages ended with small residuals and stood still; that does not show the error. The number of this record, about 21 Pa, stays for now; how far it can be off is open.
