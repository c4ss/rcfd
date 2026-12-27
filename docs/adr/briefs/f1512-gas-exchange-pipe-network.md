# Brief: F-1512, 1D gas-exchange pipe network (lead, 2026-12-27)

Branch: engine-pipe-network
Items: F-1512
ADR: 1629
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 104867

The lead gave this work as a message; the agent filed it here. The reading list is the agent's. F-1512 is candidate E19 of [ADR 1220](../1220-engine-milestone-scoping-record.md).

## Goal

> Unsteady 1D Euler equations with area change, wall friction and heat transfer, second order with a limiter, on a network of pipes with junctions, plenums, open ends, closed ends, restrictions and throttle. Sod's tube against the exact solution with the observed order; closed-open pipe resonance within 1 percent of c/(4L) and open-open within 1 percent of c/(2L), with the end correction treated as stated in a published source; mass and energy of the whole network conserved to 1e-12 relative per step with closed ends, also through junctions; steady flow through a restriction equals the isentropic orifice relation, choked and not; a junction of equal pipes gives the published reflection and transmission of a small pulse; species carried without mixing errors beyond a registered limit; a network like a three-cylinder intake and exhaust (about 1 000 to 3 000 cells) runs one 720 degree cycle at 3000 rpm in a few seconds on one thread; same input same bits; library first plus a small case form and command or existing tool so that Claude can run it and see pressure over time; nothing of today changes a bit; a planted fault is caught.

A network is described by pipes (length, diameter along the length) and nodes in a file, and by no mesh. An end takes the pressure, temperature and composition of a volume and an open area and returns mass and enthalpy flow, so that a cylinder can be attached later. No new tool of the MCP server; no edit of existing tests or goldens; hosted runs only through the draft pull request. If it grows beyond one reviewable pull request it is cut: a single pipe with its ends, then the network, then the case form.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1220-engine-milestone-scoping-record.md 41459
- docs/engine-project-breakdown.md 4273
- crates/rcfd-fv/src/riemann.rs 19763
- crates/rcfd-fv/tests/validation_sod.rs 22859
