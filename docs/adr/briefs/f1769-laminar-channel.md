# Brief: F-1769, a laminar channel that does not converge on tetrahedra (lead, 2027-01-01)

Branch: f1769-laminar-channel
Items: F-1769
ADR: 1825
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 32295

The lead gave this work as a message; the agent filed it here in its own words.

Registration: [ADR 1825](../1825-f1769-registration-a-laminar-channel-that-does-not-converge-on-tetrahedra.md).

## Goal

The cause of an error of 6 to 9 percent in a laminar channel that does not shrink with the mesh, shown by changing one setting at a time.

## Reading list

- crates/rcfd-fv/src/convection.rs 32295

## Task

One more mesh with 32 cells. Limiter, gradient, convection scheme, Stokes flow and the part of the diffusion for slanted faces, one change at a time. Sum of the wall forces against the driving force, and the cross flow. The cause is told to the lead before any repair.
