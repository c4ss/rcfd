# Brief: F-1671, a solid case with cg needs less memory (lead, 2026-12-31)

Branch: f1671-cg-less-memory
Items: F-1671
ADR: 1753
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 130613

The lead gave this work as a message; the agent filed it here.

## Goal

A solid case with `cg` needs less memory, with the same bits, by the four savings that amendment 6 of ADR 1713 names: the list of levels, indices of 4 bytes where they fit, the values before and after the factorisation not held together, K not kept only for the reactions.

- Peak and plateau before and after on the two cases of that amendment.
- Time not worse than a registered share, results bit for bit equal.
- The estimate of F-1632 follows. Registration first.

## Reading list

- crates/rcfd-linalg/src/precond.rs 39761
- crates/rcfd-linalg/src/reorder.rs 6432
- crates/rcfd-fem/src/solve.rs 36226
- crates/rcfd-fem/src/constraint.rs 15593
- crates/rcfd-api/src/solid_case/cost.rs 32601
