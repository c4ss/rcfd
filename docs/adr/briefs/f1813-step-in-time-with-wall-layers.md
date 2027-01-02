# Brief: F-1813, a step in time on a mesh with fine wall layers is not affordable (lead, 2027-01-01)

Branch: f1813-step-cost
Items: F-1813
ADR: 1869
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): partial; 0; 0; 1; 132853

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-fv/src/pressure.rs 59260
- crates/rcfd-fv/src/fvmatrix.rs 2940
- crates/rcfd-linalg/src/solvers.rs 15271
- crates/rcfd-linalg/src/amg.rs 35891

## Task (the lead's message, shortened)

> First look: tiny mesh with and without layers, per pass: outer passes, linear iterations of pressure, momentum, k, omega, seconds of each, the initial and final residual, which solver and preconditioner. I would first look for solves that run into their cap of iterations without converging, and for how many cells the mesh has per second compared with the steady run on the same mesh.

## Goal

ADR 1869, part A. What follows from it is registered before it is built.
