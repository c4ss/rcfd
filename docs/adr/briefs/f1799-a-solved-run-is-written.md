# Brief: F-1799, a solved run is written, whatever the fatigue check says

Issued: 2027-01-01, by the lead, from a user's case

Size (lead): not given; not given; not given; not given; 149324

## Task

`[fatigue.states]` with friction and `state_path = "cycle"` solves all states. Then the check ends the run with an error, because at one point the mean stress is at or above the strength, and nothing is written. Wanted: the results of the states are written in every case; such a point has life 0 and a safety factor below 1, with a warning that names it; the same for every other verdict after the solve; what can be known before the solve is refused before it.

## Reading list

- crates/rcfd-fem/src/fatigue.rs 54844
- crates/rcfd-api/src/solid_case/damage.rs 30255
- crates/rcfd-api/src/solid_case/by_material.rs 31784
- crates/rcfd-api/src/solid_case/fatigue_states.rs 16594
- crates/rcfd-api/src/solid_case/random_fatigue.rs 15847
