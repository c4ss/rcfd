# Brief: F-1793, a step in time of the gas solver depends on alpha_u (lead, 2027-01-01)

Branch: f1778-two-answers
Items: F-1793
ADR: 1849
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 192889

The lead gave this work as a message; the agent filed it here. The reading list and its sizes are the agent's.

## Goal

/goal F-1793 has measured how much a settled step in time of the gas solver depends on `solver.alpha_u` in ordinary flows, or a registered reason why not is reported.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-fv/src/varden.rs 100471
- docs/adr/0810-f885-registration-the-fixed-points-of-the-relaxed-and-unrelaxed-outer-iterations.md 35580
- docs/adr/0811-f885-registration-a-face-flux-independent-of-alpha-u-then-check-h.md 37347

## Task

> New item F-1793, ADR 1849: "a settled step in time of the gas solver depends on solver.alpha_u". Measure first, build nothing. Driven cavity (fluctuating lid, so that it stays unsteady) and a channel with a flow varying in time; alpha_u 1.0, 0.9, 0.7; three meshes, three steps; absolute sizes, and relative to a scale of the flow itself. Add: does alpha_u = 1 stay stable in each, and how many passes does it take? And one row with a moving mesh (the poppet of F-1585, coarse), because that is where users need it. Say also whether the constant-density solver has it in case files today (ADR 0810: the term is in the library only). Write the limits and what follows from each outcome before the run.
