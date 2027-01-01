# Brief: F-1810, the factor of condensed bodies in a file

Issued: 2027-01-01, by the lead, from a user's case

Size (lead): not given; not given; not given; not given; 126689

## Task

A large contact solve with friction and `condense` ends for lack of memory when the bodies are condensed. Say from the code what is held at once in that step, then take the cheapest further step. That is the factor in a file, behind a key that is off by default, with the same bits. The file is gone after every end of the run, a full disk is a plain error, the report says its size and the time spent reading, and the estimate says both ways. No unsafe code. The limit on memory is one of counted bytes in a general case, not of the system's figure.

## Reading list

- crates/rcfd-linalg/src/sparse_chol.rs 98925
- crates/rcfd-fem/src/contact/condense.rs 27764
