# Brief: F-1831, a gas on a short piece with joined ends (lead, 2027-01-01)

Branch: f1831-gas-joined-ends
Items: F-1831
ADR: 1887
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 63535

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

/goal F-1831: a developed flow of a gas runs on a short piece with joined ends, driven by a force and heated by a source, and can be compared with the same case at constant density.

## Reading list

- crates/rcfd-api/src/vd.rs 29071
- crates/rcfd-api/src/zone_sources.rs 14973
- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978

## Task

> A user's complaint. With fluid.density = "ideal_gas" rcfd refuses periodic ends, physics.body_force and zone_sources on the temperature. So a developed pipe with a gas needs an inlet and a long mesh, and cannot be compared line by line with the same case at constant density. Registration first, then the cost, then the code. The force per mass or per volume, one of them; the source in W/m3 with its balance; translational pairs; what fixes the mass. Not in this item: a mean speed controller, a scaled periodic temperature, sectors, moving meshes, species; refuse them with words. Tests: laminar channel with a force and with a source against the exact profiles; a tiny temperature difference against the constant-density solver; SST on joined ends against the same; mass and heat balances; default bits; planted faults for the force and the source. Steps may be separate requests.
