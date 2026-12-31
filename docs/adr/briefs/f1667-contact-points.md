# Brief: F-1667, the contact pressure at single nodes where the faces do not match (lead, 2026-12-31)

Branch: f1667-contact-points
Items: F-1667
ADR: 1749
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 151481

The lead gave this work as a message; the agent filed it here. The scope is the text of F-1667 in ADR 1738. The reading list is the agent's.

## Goal

> F-1667 (ADR 1749, scope in ADR 1738): contact pressure at single nodes where the two faces do not match, up to 8 % off now.

## Reading list

- crates/rcfd-fem/src/contact.rs 137515
- crates/rcfd-fem/src/contact/fields.rs 10553
- crates/rcfd-fem/src/contact/place.rs 3413

## Task

As the goal says. First the cause is shown in a trial, then the way is decided and registered.
