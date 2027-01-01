# Brief: F-1821, a turbulent flow carried onto another mesh (lead, 2027-01-01)

Branch: f1821-carry-turbulence
Items: F-1821
ADR: 1877
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 117804

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

/goal F-1821: the settled turbulent flow of one mesh starts a run on another mesh of the same body, by the two ways that exist, without a new key.

## Reading list

- crates/rcfd-post/src/interpolate.rs 10484
- docs/adr/1383-f1314-registration-checkpoint-and-restart-of-the-two-equation-turbulence-state.md 21181
- docs/process/agent-rules.md 16513
- docs/run-control.md 69626

## Task

> Carry U, p and the fields of the two-equation models and of Spalart-Allmaras, and the temperature and scalars when both cases have them. nu_t and the mass fluxes are formed anew. Near walls the nearest cell in distance from the wall and not only in space; values stay positive; say what happens at points outside the old mesh. A report: how far each field was carried, how many cells lay outside, a warning above a limit. A restart on the same mesh stays bit for bit as it is, and so do both messages for models that are not covered. Acceptance: iterations to the same friction within 0.5 %, carried over against uniform, at most half. An honest miss is an answer as well.
