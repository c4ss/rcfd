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
