# Brief: F-1643, a contact solve that factors the linear bodies once (lead, 2026-12-28)

Branch: f1643-contact-condense
Items: F-1643
ADR: 1724
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 210702

The lead gave this work as a message; the agent filed it here, without the numbers of a private case. The reading list is the agent's.

## Goal

> A contact solve factors the linear bodies once and iterates on the contact surfaces only. (1) The condensation behind a setting, default unchanged so that all bits stay, with a choice by an estimated cost and a fall-back that says why it was not used. (2) Works with small sliding contact, ties, preload, press fit and friction. (3) The same answers as today's way to a registered tolerance on general cases, the residual on the whole model at the end of each step. (4) Time and peak memory on general joints of about 5, 20 and 60 thousand nodes, against today's way and, for scale, cg without contact; the target is that the time of a contact solve is a few factors, not one per iteration. (5) The progress line says what is going on. A second load on the same mesh should be nearly free.

## Reading list

- crates/rcfd-fem/src/contact.rs 127189
- crates/rcfd-linalg/src/sparse_chol.rs 63637
- docs/adr/1720-f1639-registration-a-contact-solve-that-goes-round-in-a-circle.md 9940
- crates/rcfd-api/src/solid_case/bodies.rs 9936

## Task

As the goal says. The contact files belong to the work on F-1615 and F-1653: changes there are kept to a hook.
