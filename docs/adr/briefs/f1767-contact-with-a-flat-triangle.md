# Brief: F-1767, a contact with a very flat triangle

Issued: 2027-01-01, by the lead, from a finding beside F-1759

Size (lead): not given; not given; not given; not given; 183842

## Task

One very flat triangle in a contact surface keeps the whole contact from settling. First show why. Then let the passes go on past 20 while the gap falls, to at most 100, with a line in the report when more than 20 were used. A solve that settles today keeps its bits. A case that fails today may settle: give that a row, and look for tests that expect the failure.

## Reading list

- crates/rcfd-fem/src/contact.rs 171818
- crates/rcfd-api/src/solid_case/bodies.rs 12024

Of `bodies.rs` the parts `contact_pairs`, `solve_contacts` and `contact_fields`. Corrected 2027-01-02: the list had the whole file, 62297 bytes, which is over the reading limit.
