# Brief: F-1784, the convection on periodic faces in the steady solvers (lead, 2027-01-01)

Branch: f1784-seam-scheme-steady
Items: F-1784
ADR: 1840
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 105254

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1840](../1840-f1784-registration-the-convection-on-periodic-faces-in-the-steady-solvers.md).

## Goal

simple and simplec can treat a periodic face as a face inside the mesh, with the key that piso and pimple have.

## Reading list

- crates/rcfd-fv/src/simple.rs 105254

## Task

Show the cause, answer how large it is where people place the side, then the key for simple and simplec, off by default, with the limiter at the side as a part of its own.
