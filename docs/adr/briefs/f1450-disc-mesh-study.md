# Brief: F-1450 (lead, 2026-12-26)

Branch: f1450-disc-mesh-study
Items: F-1450
ADR: 1589
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 111052

The lead gave this work as messages, not as a file; the agent filed it here. The reading list is the agent's.

## Reading list

- docs/process/agent-rules.md 15042
- docs/process/tolerances.md 2978
- docs/adr/1571-f1049-registration-an-enclosed-rotating-disc-on-a-sliding-mesh.md 34286
- docs/run-control.md 41789
- scripts/f1049_rotating_disc.py 12840
- docs/investigations/f1049-rotating-disc/results.json 4117

## Task

> The mesh study on L1, L2 and L3: F-1450, ADR 1589, at most 20 job hours. Register, then start the trial. If the trial leads to 5 outer iterations on L3, the three meshes no longer differ by the mesh alone; then run L1 with 5 as well and register that its moment moves by less than a third of the GCI, else the result says the GCI mixes two effects. Write the fields and the moment history of the long run out as you go, so that a job killed at 6 hours still leaves the turns it did. Name ubuntu-24.04 in the workflows.
