# Brief: F-1483, a fan passage and its room in one mesh (lead, 2026-12-27)

Branch: f1483-passage-and-room-one-mesh
Items: F-1483
ADR: 1611
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): partial; 0; 15; 0; 100000

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave a cap of 15 job hours for a first answer and no other size: the rest of the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/fan-flow.md 29520
- docs/adr/0008-mrf.md 17104
- docs/adr/0082-wave36c-rotating-frame-angular-momentum-source.md 38197
- docs/adr/0113-wave44c-mrf-cyclic-seams.md 32332
- docs/adr/1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md 18909
- docs/adr/1548-f1427-registration-the-static-rise-of-a-fan-that-stands-free-in-time.md 30523
- docs/adr/1563-f880-registration-fan01-with-the-hub-end-and-the-diffuser-of-the-rig.md 38973
- docs/adr/1579-f1439-registration-the-mean-over-a-long-time-behind-the-free-standing-fan.md 30977

## Task (the lead's message)

> Passage and room in one mesh: yes, as its own item F-1483 "A fan passage and its room in one mesh", ADR 1611. It serves the small fan and F-1453. First only registration and plan, no solver hours: which mesh (rotating passage, resting room of the same sector, which interface: mixing plane, frozen rotor or none by a room in the rotating frame with a resting outer boundary), which tools exist for it (mesh.fan.rear_z of ADR 1563, regions, interfaces), cells, cost per run from your measured rates, the check that a room twice as large changes the rise by less than a registered share, and two starts (no backflow, 33 % backflow). A cap of 15 job hours for a first answer; tell me if that is not realistic.

## Goal

/goal The plan for one mesh of fan passage and room is registered: the interface chosen with the reason, the tools that exist and that are missing, cells, cost, limits, two starts and the larger room.
