# Brief: F-880, FAN-01 with the outlet of the rig (lead, 2026-12-25)

Branch: f880-fan01-rig-outlet
Items: F-880
ADR: 1563
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): done; 5; 8; 0; 172177

Written down by the agent from the lead's message. The size line and the reading list are the agent's.

## Goal

/goal The FAN-01 passage is built with the hub ending at its published place and the published duct and diffuser contour, the design point is run on it and set against the band of F-870 with the change against the rotor-only passage as a number, in a draft pull request with green hosted checks; a miss is reported as a miss.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/0762-f870-registration-fan01-design-point-state-band-and-ranked-gap.md 67632
- docs/adr/0769-f883-registration-fan01-wall-pressure-behind-the-rotor.md 33942
- docs/adr/0831-f870-registration-time-march-to-a-settled-state-on-b1.md 29557
- crates/rcfd-api/src/fan_case.rs 26004

## Task, in the lead's words

> 1. Read F-870, F-877 and F-882/F-883 with their ADRs and docs/validation-data.md (1. FAN-01) first. Every dimension of the rig comes from the open publication with its page or figure; one that is not published is named as an assumption with its effect estimated, never invented. Clean room: no vendor material.
> 2. Use what you learned: cells across the passage first, and one step of mesh change at the design point so that the comparison is not mesh error. Register limits, meshes and the station definitions before any run.
> 3. The defaults and every existing mesh keep their bits; no existing test, golden entry or planted fault edited; check the tests that pin counts (registry, settings, keys, feature lists) before you report. If the acceptance needs a schema key, only additive.
> 4. Budget 40 job hours of your own runs, at most 2 at a time; stop and tell me if your estimate is higher.
