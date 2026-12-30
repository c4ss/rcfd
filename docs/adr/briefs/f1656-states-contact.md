# Brief: F-1656, fatigue states in a case with contacts, friction or preloads (lead, 2026-12-28)

Branch: f1656-states-contact
Items: F-1656
ADR: 1737
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; not given

The lead gave this work as a message; the agent filed it here.

## Goal

The second stage of F-1628 (D10 of [ADR 1709](../1709-f1628-registration-fatigue-of-a-solid-from-named-load-states.md)): `[fatigue.states]` and the strengths of `[temperature.materials]` in a case with contacts, friction or preloads. In real parts the worst places are often there: a pin in a bore, a joint with its bolts.

- Each state is a nonlinear solve of its own: the bolts are tightened first, then each state starts from the tightened state.
- With friction the order matters. Say what the user means by a state (each from the tightened state, or one after the other as a cycle until it repeats) and refuse what is not clear.
- Mean and alternating stress come from the solved states, never from single loads that are scaled.
- Cases without contact keep their bits.
- F-1643 condenses the contact solve; several states are where that pays most. Agree on how a second state uses the first.
- General closed forms or limit cases, planted faults, no existing test edited. No test on the machine of the project, no hosted run before the lead says so.

Added by the lead on 2026-12-30: what ADR 1738 says of this item, on top of the branch of F-1665.

## Reading list

- crates/rcfd-api/src/solid_case/fatigue_states.rs 12370
- crates/rcfd-api/src/solid_case/bodies.rs 36174
- crates/rcfd-api/src/solid_case/stages.rs 14716
- crates/rcfd-api/src/solid_case/preloads.rs 6424
- crates/rcfd-fem/src/preload.rs 22356
