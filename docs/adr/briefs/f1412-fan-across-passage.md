# Brief: F-1412, what the default 120 mm fan needs across the passage to be mesh independent (lead, 2026-12-24)

Branch: f1412-fan-cells-across
Items: F-1412
ADR: 1535
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 1; 104027

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's. The base is the branch of F-1344 (draft pull request 79), because its harness and ADR 1423 are not on the batch yet.

## Goal

/goal ADR 1535 says what makes the default 120 mm fan depend on the cells across its passage, how much of it is the convection scheme, and the smallest mesh that meets G1 and G2 of ADR 1423, or that none of the registered ones does, with its cost.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1423-f1344-registration-a-pressure-rise-of-the-computer-fan-independent-of-the-mesh.md 30672
- docs/adr/1397-f1324-registration-convection-scheme-of-the-computer-fan.md 32890
- docs/adr/1470-f1379-registration-the-settled-offset-seam-mesh-in-a-flow.md 10236
- docs/fan-flow.md 15888

## Task, in the lead's words

> Next item for you: F-1412, ADR 1524, "What the default 120 mm fan needs across the passage to be mesh independent". Write brief and registration now, start no run before I say so (batch 20 needs the runners first). It has to answer: (a) is it the number of cells across the passage, their grading towards the blade, or the wall distance (N3 had a finer wall); one change at a time on N2; (b) how much of the step belongs to the convection scheme on this mesh, since NY lowered the scheme's part of the false torque; (c) the smallest mesh for which total rise, static rise and torque meet G1 and G2 of F-1344 with their limits unchanged, or the statement that none within the cell count you register does; (d) what that costs in time on a hosted runner. Estimate the job hours of every run and order the runs so that an early one can end the item. A changed default mesh recipe is not part of it: if it follows, it is a question to the maintainer with the list of tests it moves. Before writing, check F-1374 (which jet the fan room has) and F-1394 (small fan pressure) for overlap and say in the brief what they already answer.

## What F-1374 and F-1394 already answer

Read on their branches on 2026-12-24, F-1374 at a8bc4c223 and F-1394 at 4068ef9f7. Neither has an addendum with results yet.

- **F-1374 (ADR 1465)**: which jet stands in the room behind the *small* fan, `rom_reference`. It changes the room and not the mesh of the passage. It answers none of (a) to (d). No overlap; the default fan keeps the short duct here.
- **F-1394 (ADR 1501)**: whether the pressure rise of the *small* fan converges with `tvd_minmod`, and whether the jump between its meshes is a choice between two flows. It has shown on stored fields that this fan has two: the air fills the duct behind the blade, or it runs as a jet at the hub. It refines every direction at once and changes no grading, wall distance or scheme one at a time, so it answers none of (a) to (d) for the default fan. **What is taken over**: a step between two meshes can be a change of flow. Every run here therefore states the mean radius of the flow behind the blade by the method of ADR 1501, amendment 2 (a cut with a plane). A step across which the flow changes is not read as a mesh error.
- Neither is repeated here.

## Terms

Tests run hosted only (the maintainer's word of 2026-12-24). At most two hosted jobs at a time. No edit of an existing test, golden or mutation patch. The follow-up of ADR 1423, `docs/roadmap/proposals/1423-F-1344.json`, key `fan-cells-across-passage`, asked for much the same; where the two differ, the lead's words above hold. Scratch folder: `E:/projects/cfd/w49i-work/f1412-fan-across-passage-scratch`.

**2026-12-25, the lead:** the item goes on from `origin/main` 34ac1badb on a new branch, with ADR number 1535 in place of 1524; F-1344 takes its status from the result.
