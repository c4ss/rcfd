# Brief: F-1680, --check tells the memory of a case with contact, preload and condense (lead, 2026-12-31)

Branch: f1679-heat-contact-check
Items: F-1680
ADR: 1764
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 127578

The lead gave this work as a message; the agent filed it here.

## Goal

- The peak of the whole run, with and without `condense`, cells of four and ten nodes, friction, heat before it, states. The limit of the estimate is set before measuring, in the form of F-1632; `--max-memory` uses it. Where it cannot be known, words and no silence.
- A run with a preload and a stiffness table over temperature condenses twice: whether that is expected; if so, it is said in the message and counted in time and memory.
- General cases only, planted faults, one short pair of hosted runs together with F-1679.

## Reading list

- crates/rcfd-api/src/solid_case/cost.rs 36812
- crates/rcfd-fem/src/contact/condense.rs 27748
- crates/rcfd-cli/src/cmd_solid.rs 17891
- crates/rcfd-fem/src/preload.rs 23904
- crates/rcfd-api/src/solid_case/states_contact.rs 21223
