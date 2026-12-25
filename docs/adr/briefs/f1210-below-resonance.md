# Brief: F-1210 (lead, 2026-12-24)

Branch: f1210-below-resonance
Items: F-1210
ADR: 1510
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 129750

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's; of `harmonic.rs` only the mode sum and its options were read.

## Goal

/goal Show that the response of the demonstration blade below its first resonance is the static value times the modal amplification, against a reference that does not use the harmonic solver.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1118-f406-registration-fan-rotor-campbell-bladed-hub-blade-passing.md 38013
- crates/rcfd-api/tests/si_fan_rotor_f406.rs 26702
- crates/rcfd-fem/src/harmonic.rs 47716

## Task

> Next item, light: F-1210, ADR 1510, "Fan rotor demonstration: the response below resonance against the modal amplification"; acceptance in docs/roadmap.json (its note is empty; it depends on F-406, partial: read that item's whole note and ADR 1118 first, and say if anything there stands in the way). The formula in the acceptance is the limit's reference: derive it yourself in the registration, state where the static correction enters, and compute the reference without the harmonic solver's own functions as far as possible, so that the comparison is not the code against itself. If damping zeta = 0.01 makes the real formula differ from the amplitude by a noticeable part of 1e-3, say so in the registration before the run. Rules as before: brief and registration alone first, limits before runs, one decision rule without contradictions, defaults keep their bits, no edit of an existing test, golden or mutation patch that is on origin/main, a miss stays on record, all patches checked, at least two mutations in their own build folder, a short form for the fast gate, proposal JSON, hand-back with tip and what is not proven. New branch f1210-below-resonance from lead-batch20-1223 (2c3754158). F-972 (branch f972-cyclic-campbell) is at work beside you in rcfd-fem. The machine is at about 80 %: 1 build job, 2 test threads. No push.
