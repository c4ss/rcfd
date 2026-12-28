# Brief: F-1628, fatigue of a solid from named load states (lead, 2026-12-28)

Branch: f1628-fatigue-states
Items: F-1628
ADR: 1709
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; not given

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

A part sees two or more load states in turn, such as push and pull. Today `[fatigue]` wants `mean_loads` and `alternating_loads`, so the user writes every load twice, as half the sum and half the difference.

Wanted: `[fatigue]` takes the states directly, for example `[fatigue.states]` with a list of load names per state (at least two), in the place of `mean_loads` and `alternating_loads`, never both. rcfd solves each state and forms mean and amplitude at every point.

To settle:

1. Two states: the mean is half the sum and the amplitude half the difference of the stress tensors, then the equivalent as today, so the result is that of the way by hand within a stated rounding. More than two: the worst pair at every point, with the pair in the report. Say plainly what this does not cover (stress axes that turn between states).
2. The first stage is linear. A state must later be able to be the result of its own nonlinear solve (contact, bolt preload, friction), since those can not be added up from single loads. That is a follow-up.
3. Report and `.vtu` fields as with the present keys; the project tools and the runner take it without more.

The schema of the solid case changes: list every existing test, digest and golden that would move, change none. Based on f1619-surface-force (7bb910426).

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/0872-f435-registration-solid-case-viscoelastic-creep-fatigue-random.md 38335
- crates/rcfd-fem/src/fatigue.rs 40075
- crates/rcfd-api/src/solid_case/random_fatigue.rs 15833
- crates/rcfd-api/tests/solid_case_fatigue_fields_f533.rs 17311
