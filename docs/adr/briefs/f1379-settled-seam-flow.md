# Brief: F-1379, the settled offset-seam mesh in a flow (lead, 2026-12-24)

Branch: f1379-settled-seam-flow
Items: F-1379
ADR: 1470
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 4; 0; 137265

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's. ADR 1427 (F-1351) and ADR 1423 (F-1344) were read on their branches; they are not in this base.

## Goal

/goal One small fan case has run on offset_seam_refinable and offset_seam_settled, on Windows and on Linux, and the page that names the constructions says what follows.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md 23368
- docs/adr/1466-f1375-registration-an-offset-seam-mesh-and-the-last-digit.md 15426
- crates/rcfd-api/tests/fan_radial_outlet_f1338.rs 23199
- docs/fan-flow.md 10418
- docs/meshing.md 50513

## Task (the lead's message)

> F-1379, ADR 1470: "The settled offset-seam mesh in a flow". Acceptance, every other limit registered before the run: the small fan case that you use for F-1351 (or the shipped fan sector with the offset seam, whichever is cheaper) is run to its residual or monitor limit on offset_seam_refinable and offset_seam_settled at the same counts; static rise and torque of the two agree within a limit that you register from the discretisation error known today; iterations and time are reported; the settled mesh gives the same rise and torque on Windows and Linux within a registered limit, and offset_seam_refinable is the control. If met, docs/fan-meshing.md (or the page that names the constructions) recommends offset_seam_settled for new studies, with the two older values kept for repeating recorded results; if missed, the page says what was found and recommends nothing. Run the flows hosted, on a gate branch of your own; F-1374 has two hosted jobs at a time and F-1351 two, so at most two more. The local machine is at 88 percent CPU: at most 1 build job and 2 test threads. New branch f1379-settled-seam-flow in a new worktree from your tip merged with lead-batch20-1223. F-1351 comes first whenever its runs end. Rules as before.
