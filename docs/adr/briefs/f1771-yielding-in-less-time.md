# Brief: F-1771, a run with metal that yields in less time

Issued: 2027-01-01

Size (lead): not given; not given; not given; not given; 104319

The lead gave this work as messages; the agent filed it here.

## Task

`condense` together with `[yielding]` when a small part of the metal yields: examine it, register before code, measure first where the time goes and whether the estimate of the check is right. After the measurement the lead dropped the condensation and asked for two things. The estimate of time and memory for `[yielding]`, with friction and 10-node cells counted, and the number of factorisations in the detailed log. And a measurement of the last factor as a preconditioner, also with friction, and of what one ordering for the whole run would save.

## Reading list

- crates/rcfd-api/src/solid_case/cost.rs 48953
- crates/rcfd-fem/src/contact/yielding.rs 27602
- crates/rcfd-fem/src/contact/condense.rs 27764
