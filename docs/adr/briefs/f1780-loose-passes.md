# Brief: F-1780, friction with passes that end early

Issued: 2027-01-01

Size (lead): not given; not given; not given; not given; 64000

The lead gave this work as a message; the agent filed it here.

## Task

With friction every pass but the last of a load step ends at a share of its first residual, and the last one is as tight as today. A setting, off by default. Answers (forces, slip, peak stress) within 1e-6 of today. The count of factorisations and of passes on three cases (nothing slides, a part slides, all slides) and on one with metal that yields. One case in which the looser passes disturb the mix: it has to go back to tight passes by itself and not fail. 2.3 times fewer factorisations is the prediction; below 1.5 it is not kept.

## Reading list

- crates/rcfd-fem/src/contact.rs 190000
- crates/rcfd-fem/src/contact/friction.rs 48000
- crates/rcfd-fem/tests/sa_contact_friction_iterations_f1673.rs 9400

## Done when

The rows of ADR 1836 are judged and written there.
