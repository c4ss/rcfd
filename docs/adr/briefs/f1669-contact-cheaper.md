# Brief: F-1669, a further load and each iteration of a condensed contact solve cost less (lead, 2026-12-31)

Branch: f1669-contact-cheaper
Items: F-1669
ADR: 1751
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 143359

The lead gave this work as a message; the agent filed it here, without what belongs to a private case. The reading list is the agent's; of `crates/rcfd-linalg/src/sparse_chol.rs` only the dense kernels were read.

## Goal

> A further load and each iteration of a condensed contact solve cost less. Try the cheapest first: end the steps of conjugate gradients when they have cost as much as one new factor. Then look at the threads and block products of the dense part, and at starting the second state from the contact state of the first where friction does not forbid it. Register first, with the general J and B cases, on the branch of F-1643; the same answers as before within the limits of ADR 1724, off by default as `condense` is.

## Reading list

- crates/rcfd-fem/src/contact/condense.rs 13055
- crates/rcfd-fem/src/contact.rs 130304

## Task

As the goal says.
