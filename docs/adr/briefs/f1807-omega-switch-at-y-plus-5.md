# Brief: F-1807, the switch of omega at y+ 5 and steady runs that do not settle (lead, 2027-01-01)

Branch: f1807-omega-switch
Items: F-1807
ADR: 1863
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): partial; 0; 0; 1; 180223

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- docs/adr/1541-f1420-registration-sa-wall-mode-without-the-step-at-y-plus-5.md 26670
- docs/adr/1670-f1570-registration-why-steady-flow-on-tetrahedra-does-not-settle.md 44433
- crates/rcfd-turb/src/sst.rs 41689
- crates/rcfd-turb/src/sa.rs 47940

## Task (the lead's message, shortened)

> Cells that change sides in 45 of 50 iterations keep every steady run with wall functions from settling, whatever the rows are solved with. Take F-1807 / ADR 1863 for it (a switch that is continuous in y+, or held cells frozen once the run is nearly settled, behind a key; SA has `sa.wall_switch = "blend"` for the same reason) and write the registration, no code before I have seen it.

## Goal

The registration, ADR 1863. Code only after the lead has read it.
