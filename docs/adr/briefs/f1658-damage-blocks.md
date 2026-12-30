# Brief: F-1658, damage summed over blocks of different loads (lead, 2026-12-30)

Branch: f1658-damage-blocks
Items: F-1658
ADR: 1740
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-30
Size (lead): not given; not given; not given; not given; 117753

The lead gave this work as a message; the agent filed it here.

## Goal

The item F-1658 of ADR 1738: a solid case names blocks of load states, each with factors on single loads and a number of cycles, and gets the damage of a pass, the share of each block, the life in passes and the factor on all loads that reaches the allowed sum.

- With the additions of the design loop: a slope of the strength line over temperature, and a temperature field for each block.
- Base: the branch of F-1656. Say in the registration whether blocks with contact are possible at once; if that is little work, take it in and drop the refusal, before the code.
- No change of the stored digests of the settings if a table of its own does it.
- Registration first, planted faults, no existing test edited, no test on the machine of the project.

## Reading list

- crates/rcfd-api/src/solid_case/fatigue_states.rs 14391
- crates/rcfd-api/src/solid_case/strength.rs 15889
- crates/rcfd-api/src/solid_case/states_contact.rs 19541
- crates/rcfd-api/src/solid_case/places.rs 9411
- crates/rcfd-fem/src/fatigue.rs 47891
- crates/rcfd-fem/src/mat_table.rs 10630
