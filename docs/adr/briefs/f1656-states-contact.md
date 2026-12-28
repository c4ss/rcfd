# Brief: F-1656, fatigue states in a case with contacts, friction or preloads

From the lead, 2026-12-28, for a background agent. ADR 1737.

The second stage of F-1628 (D10 of [ADR 1709](../1709-f1628-registration-fatigue-of-a-solid-from-named-load-states.md)): `[fatigue.states]` and the strengths of `[temperature.materials]` in a case with contacts, friction or preloads. In real parts the worst places are often there: a pin in a bore, a joint with its bolts.

- Each state is a nonlinear solve of its own: the bolts are tightened first, then each state starts from the tightened state.
- With friction the order matters. Say what the user means by a state (each from the tightened state, or one after the other as a cycle until it repeats) and refuse what is not clear.
- Mean and alternating stress come from the solved states, never from single loads that are scaled.
- Cases without contact keep their bits.
- F-1643 condenses the contact solve; several states are where that pays most. Agree on how a second state uses the first.
- General closed forms or limit cases, planted faults, no existing test edited. No test on the machine of the project, no hosted run before the lead says so.
