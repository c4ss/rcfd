# Brief: F-1855, where the time of a condensed load cycle goes

Issued: 2027-01-02, by the lead, from a user's case

Size (lead): not given; not given; not given; not given; 67721

## Task

A load cycle with friction and `condense = "on"` passes through its states again and again. First count, without a change of any result: for each pass the steps in the dense matrix, the seconds in the dense part, in the sparse passes, in the contact search and in writing, and how many solves begin although the residual is below its limit. Say also what holds the memory at its peak, and what `condensed_factor = "file"` does to the peak and to the time of a cycle. Two ideas wait for the count: to end the dense steps early in the first iterations, and to leave out the solves that begin below the limit. Before the count, register that an idea is built only if it could save at least 15 % of a cycle, with results within 1e-6 and off by default. The case is a general ring of 50 000 to 100 000 unknowns with two states.

## Reading list

- crates/rcfd-fem/src/contact/condense.rs 32442
- crates/rcfd-api/src/solid_case/states_contact.rs 35279
