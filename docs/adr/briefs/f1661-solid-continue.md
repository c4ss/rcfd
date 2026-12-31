# Brief: F-1661, a solid run can be stopped and continued (lead, 2026-12-30)

Branch: f1661-solid-continue
Items: F-1661
ADR: 1743
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-30
Size (lead): not given; not given; not given; not given; 188701

The lead gave this work as a message; the agent filed it here, without what belongs to a private case. The reading list is the agent's.

## Goal

> A solid run can be stopped and continued: `--checkpoint`, `--continue-from`, a stop that saves; also as a start for other loads on the same mesh, not with friction. Register first, on the branch of F-1643 merged with that of F-1653, so that friction and preloads are there. Say what the condensed bodies mean for a continued run.

## Reading list

- crates/rcfd-fem/src/contact.rs 131356
- crates/rcfd-fem/src/contact/friction.rs 38517
- crates/rcfd-workspace/src/solid_run.rs 18828

## Task

As the goal says. The scope is F-1661 in ADR 1738, a page that is not in this branch.
