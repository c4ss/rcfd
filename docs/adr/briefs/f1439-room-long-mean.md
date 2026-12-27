# Brief: F-1439, the mean over a long time behind the free-standing fan (lead, 2026-12-26)

Branch: f1439-room-long-mean
Items: F-1439
ADR: 1579
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): done; 0; 20; 0; 175137

The lead gave this work in two messages; the agent filed it here, because no brief file was issued. The lead gave a ceiling of 20 job hours and no other size: the rest of the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md 18909
- docs/adr/1548-f1427-registration-the-static-rise-of-a-fan-that-stands-free-in-time.md 29369
- docs/adr/1570-f1438-registration-why-the-steady-room-around-a-free-standing-fan-diverges.md 24310
- crates/rcfd-api/tests/fan_free_standing_f1427.rs 62854
- docs/fan-flow.md 24653

## Task (the lead's messages)

> B. F-1439, ADR 1579, branch f1439-room-long-mean. The full acceptance is in docs/roadmap.json on main. Tell me the cost estimate first and wait for my word if it is over 20 job hours.
>
> Use what you have found: the steady room with the key now comes to rest. Register beforehand what it is allowed to show, namely that the steady state and the mean in time agree within a stated band, or not. Do not replace the mean in time, which the acceptance asks for. If they agree, say what a user saves by the steady room. If the steady rooms of ADR 1435 ran without the key, say whether their 18.7 Pa is touched.

After the estimate:

> Choice 1: 0.5 ms, ceiling of 20 job hours in all, steady room included. Register before the first run:
>
> 1. The stop rule. An error estimated from a few blocks can look small by chance, so stopping "as soon as 0.33 Pa is reached" needs a floor: at least 8 blocks, each longer than the slowest movement (your 1.5 s correlation time gives blocks of 3 s or more), and looks only at times fixed in advance. State how the first part is thrown away.
> 2. Run the steady room with the key first; it costs 0.5 hour. The mean in time starts from a state that does not favour agreement with it, or say plainly that it does.
> 3. If the hours run out, give the mean with its error and say "not enough"; the item is then judged by its acceptance, which allows that. No extension by yourself; tell me what 0.33 Pa would still cost and I decide.
> 4. The band for "steady state and mean in time agree" must be wider than the expected error, else the answer is "cannot be said".

The acceptance:

> Every limit not stated here is registered in the ADR before the run. The room in time of ADR 1548 gets the profile that the passage has at rest against it (exit/quiet, no backflow) and goes on from a saved state until the standard error of the mean pressure of the jet, from blocks longer than its slowest movement, is at most 0.33 Pa, or the machine hours fixed before the run are used up; then the mean is given with its error. The passage is brought to rest against that mean, and the static rise is given beside the 21.1 Pa of ADR 1548. It is said by how much the room's answer differs from the one that the passage held before. The page on fan flow gets the result. No validation: no measured data of this fan exist.

## Goal

/goal The mean pressure of the jet with a standard error of at most 0.33 Pa, or the statement that the fixed hours were not enough, and the static rise of the free-standing fan beside 21.1 Pa, in a draft pull request with green hosted checks.
