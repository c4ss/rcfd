# Brief: F-1049 (lead, 2026-12-26)

Branch: f1049-rotating-disc
Items: F-1049
ADR: 1571
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 151749

The lead gave this work as two messages, not as a file; the agent filed them here, shortened. The reading list is the agent's.

## Reading list

- docs/process/agent-rules.md 15042
- docs/process/tolerances.md 2978
- docs/adr/0637-f303-registration-sliding-interface-in-the-case-tree.md 46541
- docs/adr/0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md 26422
- docs/adr/1231-f1092-registration-sector-sliding-on-a-named-interface-pair.md 31401
- docs/adr/1273-f1046-registration-sst-on-the-sliding-mesh.md 29365

In part: ADR 0762, 0931, 1111 and 1315; the sliding code of rcfd-api and rcfd-fv.

## Task

Goal: the moment coefficient of the disc on a sliding mesh with SST and BDF2 stands beside the measured value with its scatter, three meshes give its GCI, and the control with a moving wall on a mesh at rest differs by less than a registered multiple of it, in a draft pull request with green hosted checks; a miss is reported as a miss.

1. The measured value comes from the publication or an openly readable report of it, with page or figure and its scatter. Never a value from memory.
2. The control first. y+, meshes, limits and what each outcome means are registered before any run.
3. The mesh comes through the Gmsh import, written by an open script of ours.
4. No existing test, golden entry or planted fault is edited; one planted fault for what is added, caught on Windows and Linux. Defaults keep their bits.
5. At most 30 job hours, two hosted jobs at a time. A timing trial first.

Decided after a first report: the item adds the opt-in list `mesh.sliding.resting_walls`, default empty. A patch that is unknown, not in the rotor block or no no-slip wall is refused by name, and so is a contradiction with `rotor_walls`. Its velocity, wall distance and omega treatment are stated and tested on a small case with an exact answer. The planted fault makes the resting wall turn. The limit of the comparison is one standard deviation of the measured points, 5.8 percent; the result also says where the value falls in the whole range.
