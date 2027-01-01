# Brief: F-1670, a contact solve that starts from a neighbouring load (lead, 2026-12-31)

Branch: f1670-neighbouring-load
Items: F-1670
ADR: 1752
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 48972

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> F-1670 (ADR 1752, a contact solve that starts from a neighbouring load). A start from the first load's displacement once ended in another state of equilibrium. So begin with a study: when is the answer proven independent of the start (no friction, bodies held without contact?), and offer it only there, with a check that notices a different state; otherwise a clear refusal. If nothing useful is left, say so and close the item with that answer.

## Reading list

- crates/rcfd-fem/src/contact/keep.rs 16991
- docs/adr/1751-f1669-registration-each-iteration-of-a-condensed-contact-solve-costs-less.md 16090
- docs/adr/1743-f1661-registration-a-solid-run-can-be-stopped-and-continued.md 15891

## Task

As the goal says: the study first, then what it leaves.
