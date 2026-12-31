# Brief: F-1632, a solid run says before the start how much memory and time it needs (lead, 2026-12-28)

Branch: f1632-solid-run-estimate
Items: F-1632
ADR: 1713
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 128447

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

A `[fatigue]` case with `alternating_loads` on a quadratic tetrahedral mesh did not end and was stopped when memory ran short. The static case on the same mesh is quick, and so is the fatigue case on a coarser mesh. (The mesh sizes and times of this case of a user were taken out on 2026-12-31.) Nothing said so before the start.

1. Read why: whether the alternating case is a complex harmonic solve with a factorisation of its own, how its memory and time compare with the static solve, and whether a frequency far below the first mode can be solved statically within a stated error.
2. From the mesh and the matrix (symbolic factorisation, or the count of unknowns where that is too dear) an estimate of the memory of the factor and of the time, for every solid study that factorises, shown where the flow cases show theirs. A warning when the free memory is less; no refusal. First check how much of this exists.

Registration first. Hand back with the reading of 1 and the design of 2 before the code.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/0448-f412-registration-direct-harmonic-complex-ldlt.md 32996
- docs/adr/1596-f1458-registration-the-engine-asks-the-person.md 22465
- crates/rcfd-linalg/src/skyline.rs 15772
- crates/rcfd-linalg/src/cskyline.rs 19975
- crates/rcfd-workspace/src/estimate.rs 20726
