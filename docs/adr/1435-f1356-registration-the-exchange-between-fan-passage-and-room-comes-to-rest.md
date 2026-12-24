# ADR 1435: F-1356 registration: the exchange between fan passage and room comes to rest

Status: **REGISTERED 2026-12-23, written before any code of F-1356 and before any of its runs.** Finished solutions of ADR 1413 were read, without an iteration; what that showed is disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1356-fan-room-exchange.md` ([the brief](briefs/f1356-fan-room-exchange.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1356-fan-room-exchange`, base e9c714e4d (B). Scratch folder `E:/projects/cfd/w49i-work/f1356-scratch`.

Size (agent): done; 0; 20; 0; 150000

**No validation.** No measured data of this fan exist. This item changes no solver code, no default, no shipped case and no recorded number.

## The question

[ADR 1413](1413-f1339-registration-the-outlet-for-a-fan-that-blows-into-a-free-room.md) coupled the passage of `ComputerFan::rom_reference()` on mesh C with a room at rest by profiles over the radius. After four rounds the static rise into the room was 9.63, 22.71, 16.66 and 18.71 Pa: not at rest. Does the exchange have a fixed point, and what are static rise and torque there?

## What the finished solutions show

Read from the files of the hosted run of ADR 1413; no iteration was made.

**1. The factors that restore volume flow and angular momentum.** The axial speed that went to the room was the area mean of the velocity on the outlet's faces. Where air flows back through a pressure outlet this is not the volume flux of the face. With the flux of the ring over its area as axial speed, and nothing else changed, the factors become:

| State | backflow | factors as in ADR 1413 | factors with the flux of the ring |
|---|---|---|---|
| exit 0 | 0.00 | 1.0014, 1.0080 | 1.0013, 1.0020 |
| exit 1 | 0.35 | 1.0564, 1.0258 | 1.0014, 1.0032 |
| exit 2 | 0.02 | 1.0113, 1.0181 | 1.0013, 1.0034 |
| exit 3 | 0.18 | 1.0252, 1.0202 | 1.0014, 1.0033 |
| exit 4 | 0.13 | 1.0176, 1.0173 | 1.0014, 1.0034 |

A swirl weighted with the flux as well changes it by at most 0.005 m/s; it is not needed.

**2. The step from round to round.** Let `g` be the pressure that the passage holds and `P` the pressure that the room answers. From rounds 2 to 4, ring by ring between 22 and 46 mm, the change of `P` is about -1.5 to -2 times the change of `g` (single rings -1.2 and -3.0; outside of 46 mm the changes are too small or of either sign). With a relaxation `t` the error is multiplied by `1 - t (1 + 1.8)` each round: 1.0 gives -1.8 (diverges, as X1 of ADR 1413 did), 0.5 gives -0.4 (what was seen), **1/3 gives 0.07**, and between -0.33 and +0.27 for slopes from -3.0 to -1.2.

**3. Who amplifies.** As root mean squares over the plane, axial speeds as `rho Um u_z` (`Um` 1.94 m/s): the passage answers a change of pressure by 0.93, 1.33 and 0.95 times that change, the room answers a change of the profile by 1.78, 1.86 and 1.43 times. So far the room amplifies, the passage does not.

**4. Start-up.** `exit/1` ended after 926 iterations and `exit/3` after 1045, so their means over 1000 iterations hold the start. The pressure of `room/3` and `room/4` moved by at most 0.02 Pa after iteration 2000.

**5. The mesh of a restart file** must be equal bit by bit. The files come from Linux; on Windows the generator gives a mesh that differs by up to 1e-7 m. So the runs are hosted, on the same image; a restart that is refused stops the job before any iteration.

## The method

Set-up, meshes, boundary conditions, solver and constants are those of ADR 1413. Different are:

- **Axial speed to the room**: volume flux of the ring over its area.
- **Relaxation**: `g(k) = g(k-1) + (P(k) - g(k-1)) / 3`, from the first round of this item on. `g(4)` is the profile that `exit/4` holds.
- **Start**: the profile to `room/5` is read from the restored state of `exit/4`; `room/5` starts from `room/4`, `exit/5` from `exit/4`, and so on.
- **A passage run** has at least 2000 and at most 4000 iterations and ends at a multiple of 500 when settled as in ADR 1381; the solver's own "converged" does not end it. Means are over the last 1000 iterations, so the first 1000 never enter.
- **A room run** has at least 3000 and at most 6000 iterations and ends at a multiple of 500 when mean pressure of the jet and pressure at its edge each range over at most 0.05 Pa in the last 1000. Its residuals are stated and not judged: in ADR 1413 they stayed near 8e-4 while the pressure stood still.

**Stop rule.** The rounds are 5 to 12: **at most eight rounds**. After round `k`:

1. if static rise into the room changed by at most 1 % of the scale (0.326 Pa) and torque by at most 1 % against round `k-1`, `room/(k+1)` is made;
2. if the area mean over the jet's part of `|P(k+1) - g(k)|` is at most 0.326 Pa too, the exchange is at rest and ends; the state of round `k` is the result;
3. else round `k+1` goes on with that room.

Point 2 is there because a small relaxation alone makes small steps.

After rest, or after round 12, two runs more:

- `room/fine`: 2 x 240 x 300 cells with the profile that the last room has. Starts from rest (the state of a turbulence model is not carried to another mesh), 6000 iterations at most.
- `exit/fine`: the passage with `g + (P_fine - g)/3`, one relaxed round with the finer room, from the last `exit`. With the slope above one such round is close to where the exchange with the finer room would come to rest.

Largest number: 8 passages and 9 rooms in the chain, 2 after it, 19 runs, and one trial.

**Cost**, from ADR 1413: a room of 4000 iterations 1000 s, a passage of 2000 iterations 1000 s, so a round 35 minutes and eight rounds 5 hours; `room/fine` 50 minutes, `exit/fine` 17. Hosted, `ubuntu-24.04`, four threads, a temporary workflow on `gate/f1356-fan-room-exchange`, at most two fan jobs at a time. A chain that the time cuts goes on from its restart files; that is not a second run.

## If it does not come to rest

- The run that does not settle by itself, with its input held, is the cause: a room whose pressure ranges over more than 0.326 Pa in the last 1000 iterations, or a passage that is not settled and whose static rise ranges over more than 0.326 Pa.
- If both stand still by themselves, the answer factors of point 3 above, taken over the last three rounds, say it: the one with the larger mean is named as the amplifier, and both if the two are within 1.25 of each other.

## Checks

`crates/rcfd-api/tests/fan_room_exchange_f1356.rs`; no existing file is edited.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| E1 change of static rise into the room and of torque between the last two rounds | `<= 0.326 Pa`; `<= 1 %` | acceptance | 0.1 Pa; 0.1 % | 3 | solution verification |
| E2 the two factors of every room run | within 0.98 to 1.02 | acceptance | 1.0014, 1.0034 | 6 | solution verification |
| E3 what the last room answers against what the last passage holds | `<= 0.326 Pa` | 1 % of the scale, as E1 | 0.2 Pa | 1.5 | solution verification |
| E4 mass balance of every run | `<= 1e-3` | ADR 1381, A2 | 1e-7 | 1e4 | solution verification |
| E5 every mean leaves out the first 1000 iterations of its run | as said | acceptance | exact | exact | solution verification |
| V1 `room/fine` against the last room at the same profile: mean pressure of the jet | stated; "matters" (0.98 Pa) or not | acceptance | +0.8 Pa; no | none | solution verification |
| V2 `exit/fine` against the last `exit`: static rise into the room, torque | stated; "matters" or not | acceptance | -1 Pa; near the limit | none | solution verification |
| X1 the free vortex of ADR 1413 crosses the plane, three rounds, the first pressure taken in full | 2 % on speeds and pressure | ADR 1413, X1 | 0.5 %; 1 % | 2 | code verification |
| N1 a plane whose axial speed on the faces is not the flux, with air flowing back in part of it: flow of the profile; factors; and with the area mean of the speed in its place | 1e-12; within 0.98 to 1.02; outside of it | derived by hand | 1e-15; 1.00; 1.1 | 1e3 | code verification |
| N2 the rule of a run's end on made-up series: early "converged", start-up, swing, drift | as said | negative controls of E5 | as said | exact | code verification |
| N3 the relaxation on a made-up linear answer with slope -1.8: at rest within eight rounds; without relaxation not; a slow drift with small steps and a large difference is not at rest | as said | negative controls of E1, E3 | 3 rounds | exact | code verification |
| N4 every case is accepted, and the outlet of the passage holds the given profile face by face after one iteration | equal | exact by construction | equal | exact | code verification |

**Mutations** (on a copy): MU1 the area mean of the speed in place of the flux, N1 must fail (committed); MU2 the relaxation is 1, N3 must fail; MU3 the end of a run follows the solver's "converged", N2 must fail; MU4 the rule of rest leaves out the difference E3, N3 must fail.

## Decision

**Done** if E1 to E5, X1 and N1 to N4 are met, V1 and V2 are stated, and the page on fan flow carries the result. **Partial** if the exchange is not at rest after round 12 or a limit is missed; then the cause is named by the rule above. A diverged run ends the item with its result. Nothing is tuned: relaxation, windows and rounds stay as they are here.

## What I expect, and the risks

At rest after round 7 or 8 (three or four rounds of this item), static rise into the room **18.0 Pa** (17 to 19), torque 2.90e-3 N m, backflow 13 to 15 %.

1. **The answer is not one number.** Near the tip (56 mm) the slope between rounds 3 and 4 was +2.1; if that is real and not the size of the noise, a relaxation of any size cannot bring that part to rest.
2. **The new axial speed moves the fixed point** a little against round 4: up to 2.5 % less axial flux was in rings with backflow.
3. **More than one state** of the jet in the room, with a jump between them, would show as rounds that swing by the same amount.

## Not covered

Everything named in ADR 1413 as not covered; mesh M of the passage at rest with the room; the larger room and the other turbulence at the new profile; whether a transient, three-dimensional room gives the same mean.

## Open questions

None.

## Amendment 1 (2026-12-24): three more runs, written after the registered runs and before these

All registered runs are made; their results come in addendum 1. The chain came to rest after round 6. No limit is changed. Three runs are added, because `room/fine` answered a question other than the one that was asked:

| | last room of the chain | `room/fine` | `room/fine` of ADR 1413 | `room/1` of ADR 1413 |
|---|---|---|---|---|
| Started from | the room before it | rest | rest | rest |
| Pressure at the edge of the jet | -1.39 Pa | -5.77 Pa | -1.49 Pa | -5.94 Pa |
| Largest axial speed 0.1 m behind the fan | 2.84 m/s | none forwards | 2.87 m/s | none forwards |

Read from the saved fields. In the first and third the air leaves as a **free jet**. In the second and fourth it turns outwards within about 50 mm and leaves along the wall that the fan sits in, a **wall jet**. So the difference between `room/fine` and the last room is that of two flows, not that of two meshes.

| Run | What | Asks |
|---|---|---|
| `room/fine/free` | the finer room, the same profile, started from the saved free jet of `room/fine` of ADR 1413 | the change by the mesh within one flow |
| `exit/fine/free` | the passage, one relaxed round with that room, from `exit/6` | the same in the static rise |
| `room/rest` | the last room, same mesh and same profile, started from rest | does the start alone decide which flow comes |

Each is made once, with the ends of runs registered above.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| V3 `room/fine/free` against the last room: mean pressure of the jet; `exit/fine/free` against `exit/6`: static rise, torque | stated; "matters" (0.98 Pa) or not | V1, V2 | +-0.2 Pa; +-0.3 Pa; no | none | solution verification |
| V4 the flow in `room/rest` and `room/fine/free`: free jet if the largest axial speed at 0.1 m is above 1 m/s, wall jet if it is below 0.5 m/s | stated | this amendment | wall jet; free jet | none | solution verification |

If `room/rest` is a wall jet, the room has two steady flows at one profile on one mesh, and every number at rest is that of the free jet only. If it is a free jet, the finer mesh (or the start on it) makes the other flow, and that is said. In both cases the page names it.

## Addendum 1 (2026-12-24): results of the registered runs and of the three added ones

**The exchange is at rest after round 6, two rounds after the state of ADR 1413. Static rise into the room 18.72 Pa, torque 2.909e-3 N m, backflow 11.7 %. This holds for the flow in which the air leaves as a free jet. The room has a second steady flow at the same profile on the same mesh, a jet that turns out along the wall, and a steady run that starts from still air falls into that one.**

Hosted runs 51462050070 (chain, `fine`) and 51489959552 (the added three), `ubuntu-24.04`, four threads.

| Round | rise into the room | at the exit plane | torque | backflow | change of rise; torque | the room's answer to it differs by |
|---|---|---|---|---|---|---|
| 4 (ADR 1413) | 18.71 Pa | 15.67 Pa | 2.9062e-3 N m | 12.8 % | | 0.342 Pa |
| 5 | 18.90 Pa | 15.97 Pa | 2.9092e-3 N m | 11.6 % | +0.193 Pa; +0.103 % | 0.414 Pa |
| 6 | 18.72 Pa | 15.93 Pa | 2.9093e-3 N m | 11.7 % | -0.178 Pa; +0.005 % | 0.262 Pa |

Round 5 met E1 and not E3, so by the stop rule round 6 followed. With the short duct (`design/C`, ADR 1412) the rise is 15.60 Pa and the torque 2.903e-3 N m: into the room 3.1 Pa more, torque 0.2 % more.

| Check | Limit | Measured | Met |
|---|---|---|---|
| E1 | `<= 0.326 Pa`; `<= 1 %` | 0.178 Pa; 0.005 % | yes |
| E2 | 0.98 to 1.02 | 1.0013 to 1.0014 and 1.0014 to 1.0034 in all six rooms, with 11.6 to 12.8 % backflow | yes |
| E3 | `<= 0.326 Pa` | 0.262 Pa | yes |
| E4 | `<= 1e-3` | at most 1.0e-6 | yes |
| E5 | first 1000 iterations left out | every passage run 2000 iterations, every room 3000 or 6000, means over the last 1000 | yes |
| V1 `room/fine`, from rest | stated | jet +2.00 Pa, edge -4.38 Pa; matters, but it is the other flow | stated |
| V2 `exit/fine` | stated | rise -1.22 Pa, torque -0.03 %; matters, the same | stated |
| V3 `room/fine/free`, `exit/fine/free` | stated | jet -0.02 Pa, edge -0.14 Pa; rise +0.19 Pa, torque +0.06 %; does not matter | stated |
| V4 | stated | `room/fine/free` free jet (2.91 m/s at 0.1 m); `room/rest` wall jet (nothing forwards) | stated |
| X1 | 2 % | speeds 0.14 %, pressure 1.07 % | yes |
| N1 to N4 | as said | pass on the hosted machine; N1: flow factor 0.889 with the area mean, 1.001 with the flux | yes |

Mutations MU1 to MU4 are each caught by the named test, on the hosted machine.

### What a finer room changes

At the same profile **and in the same flow** 2.25 times as many cells move the pressure behind the fan by -0.02 Pa and, after one relaxed round, the static rise by +0.19 Pa. That is about the size of the last round's own change.

### Two flows of the room

`room/rest` differs from the last room of the chain in nothing but its start. It is a wall jet: pressure of the jet -0.89 in place of -2.53 Pa, at its edge -6.80 in place of -1.39 Pa. So the start decides, not the mesh.

- The chain is in the free jet because the last state of ADR 1413 is. Its three rooms from rest were free jets too (`room/fine` by its field, the other two by their pressures), at a profile only a little different. Which flow comes from rest is therefore sensitive.
- The wall jet is less steady: `room/fine` and `room/rest` did not settle within 6000 iterations (edge pressure within 0.10 and 0.13 Pa, limit 0.05), with residuals six and eleven times those of the free jet.
- The exchange was not brought to rest in the wall jet. One relaxed round towards it lowers the static rise by 1.2 Pa; how far it goes is not known. Round 1 of ADR 1413 followed a wall jet (`room/1`) and gave 9.6 Pa.
- Nothing here says which flow a real fan makes. The slice is steady and the same all round, and has an eddy viscosity.

### Expectation

Expected were 18.0 Pa (17 to 19), 2.90e-3 N m, 13 to 15 % backflow and rest after round 7 or 8. Rise and torque are inside, backflow is lower, and rest came one round earlier. Risk 3, more than one state, came true, but not as a swing between rounds.

The passage amplified by 1.27 and 0.39, the room by 1.57 and 0.95 in the two rounds; the naming rule is not needed.

### Deviations and weak points

- Amendment 1 and its three runs.
- The base is 37378eac1, not e9c714e4d as the head of this file says; between them only documents changed.
- E3 has little margin (0.262 of 0.326 Pa), and the difference did not fall in every round (0.342, 0.414, 0.262). The exchange stands within the limit; it is not converged far below it.
- `last.json` of the chain, not a new run, gave the added runs their profile.
- After the chain the harness lost a function newer than the minimum Rust version and gained the added runs; no rule changed.
- On mesh C the static rise of the passage is not converged with the mesh (ADR 1412: 15.6, 15.9 and 21.2 Pa with the duct on C, M and F). The difference of 3.1 Pa is that of two set-ups on one mesh.

**Not run:** nothing that was registered.

**Decision by the rule: done.** E1 to E5, X1 and N1 to N4 are met, V1 to V4 are stated, and [the page on fan flow](../fan-flow.md) carries the result. The checker of proposals does not accept done with an amendment, so the proposal file says partial and leaves the decision to the lead.

Actual size: done; 0; 10; 0; 200000

### For the lead: roadmap entries

Status: partial in the file (amendment); done by the rule of this ADR.

> ADR 1435, 2026-12-24, partial: the exchange between the passage of the small 120 mm fan (mesh C) and a room at rest stands still after two more rounds with a relaxation of 1/3. Static rise into the room 18.7 Pa (last round -0.18 Pa; a finer room +0.19 Pa), 3.1 Pa more than with the short duct; torque the same within 0.2 percent; backflow 12 percent. Volume flow and swirl are kept within 0.4 percent also with backflow, since the volume flux of a ring goes to the room. The number holds for the free jet: at the same profile the steady room has a second flow, a jet along the wall, which comes from a start at rest. No validation, no measured data, no default changed.

Gap: none in the acceptance; the ADR has an amendment (three more runs). Which of the two flows of the room a fan makes is open; that is the follow-up, with its acceptance in `docs/roadmap/proposals/1435-F-1356.json`.
