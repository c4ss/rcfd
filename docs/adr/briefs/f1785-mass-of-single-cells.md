# Brief: F-1785, mass of single cells left open by `predicted` (lead, 2027-01-01)

Branch: f1778-two-answers
Items: F-1785
ADR: 1841
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 153442

The lead gave this work as a message; the agent filed it here. The reading list and its sizes are the agent's.

## Goal

/goal F-1785 has measured what `fluid.pressure_upwind = "flux"` costs and changes against `predicted`, or a registered reason why not is reported.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-fv/src/varden.rs 100471
- docs/adr/1704-f1623-registration-the-variable-density-solver-behind-a-sudden-widening.md 33480

## Task

> If `flux` closes the mass, register it as F-1785, ADR 1841 (registration): mass of single cells left open by `pressure_upwind = "predicted"`. In it: what it costs (stability near and above the speed of sound, number of passes), which limits hold today with each value, and whether `predicted` can be made to close the mass instead of changing the default. No default changes; that would be the maintainer's question with numbers.
>
> Put a number on it that a user knows: flow rate, pressure loss and wall heat of one simple case at two meshes, `predicted` against `flux`.
