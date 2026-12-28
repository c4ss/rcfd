# Brief: F-1633, undamped alternating loads are solved with a real matrix (lead, 2026-12-28)

Branch: f1633-real-alternating
Items: F-1633
ADR: 1714
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 85256

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

"Undamped alternating loads are solved with a real matrix, and `[fatigue]` reads `[solver]` or refuses it." For `mean_loads` and `alternating_loads`. By ADR 0448 D1 the numbers stay bit for bit; the check for that comes first. To read `[solver]` changes a case that has the key today without effect: honour it only if stored results do not move, else refuse it with a message, and say which. Tests are written, not run; no push. Based on f1628-fatigue-states.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/0448-f412-registration-direct-harmonic-complex-ldlt.md 32996
- crates/rcfd-linalg/src/skyline.rs 15772
- crates/rcfd-linalg/src/cskyline.rs 19975
