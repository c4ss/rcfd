# Brief: F-1394, the pressure rise of the small 120 mm fan with tvd_minmod (lead, 2026-12-24)

Branch: f1394-small-fan-pressure
Items: F-1394
ADR: 1501
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 4; 1; 134748

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's. ADR 1484 (F-1384) and ADR 1465 (F-1374) were read on their branches; they are not in this base.

## Goal

/goal Mesh K of ADR 1427 has run with tvd_minmod from two starts, the flow behind the blade is compared on A, B and K, and ADR 1501 says whether the pressure rise converges or what a fourth mesh would decide.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1427-f1351-registration-does-the-pressure-rise-of-the-small-fan-converge.md 18225
- docs/adr/1397-f1324-registration-convection-scheme-of-the-computer-fan.md 32890
- docs/adr/1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md 23368
- crates/rcfd-api/tests/small_fan_mesh_study_f1351.rs 33599
- docs/fan-flow.md 12325

## Task (the lead's message)

> F-1394, ADR 1501: "Does the pressure rise of the small 120 mm fan converge: tvd_minmod on the 460k mesh, then a fourth mesh". Order and reason: with upwind 28 % of the torque is still false on K, so an upwind number on 1.5 million cells would cost 30 hours and still not be a design number; tvd_minmod on K tells more for less. Stage 1: tvd_minmod on K, started from the settled upwind field of K if the artifact still exists (register that start and a check that the end does not depend on it), long enough to see a settled state or a cycle with its mean and range; and, from the stored fields of A, B and K without new runs, the comparison of the flow behind the blade over the span as a registered row this time (the outward shift on K). Stage 2, only if stage 1 leaves the question open and you can say beforehand what each outcome would decide: the fourth mesh, chained jobs with checkpoints, with an estimate of time first; send me a message before you start it. Read F-1324's notes (sharper convection for the 120 mm passage), F-1384 (SA destruction term) and F-1374 (free room) first, do not repeat them. Rules as before: brief and registration alone first, limits before runs, no edit of an existing test, golden or mutation patch, a miss stays on record, all patches checked, mutations where code or tests change, proposal JSON, hand-back with tip and what is not proven. Runs hosted on a gate branch of your own, at most 2 jobs at a time. No push to main.
