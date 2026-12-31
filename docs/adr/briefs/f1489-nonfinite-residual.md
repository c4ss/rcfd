# Brief: F-1489, a linear solve with an infinite or undefined residual is not converged (lead, 2026-12-27)

Branch: f1489-nonfinite-residual
Items: F-1489
ADR: 1618
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 30000

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> A linear solve with an infinite or undefined residual is not converged: gmres, and look at the other Krylov solvers for the same overflow; the run then ends as diverged by the existing guard, not as standing still. Finite runs keep every bit. Its own small pull request. Existing tests that would change: list them, do not edit.

The correction of C3 (ADR 1608, addendum 2, and the paragraph of docs/case-schema.md) goes into the same pull request.

## Reading list

- crates/rcfd-linalg/src/solvers.rs 18000
- crates/rcfd-dist/src/krylov.rs 6000
- crates/rcfd-gpu/src/cuda/system.rs 6000
