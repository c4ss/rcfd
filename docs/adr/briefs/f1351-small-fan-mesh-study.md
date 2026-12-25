# Brief: F-1351, the small 120 mm fan on meshes of `offset_seam_refinable` (lead, 2026-12-24)

Branch: f1351-small-fan-mesh-study
Items: F-1351
ADR: 1427
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 6; 1; 106165

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's. ADR 1423 (F-1344) was read on its branch, `f1344-fan-mesh-independence` at d27d448e9; it is not in this base.

## Goal

/goal At least three meshes of one family of offset_seam_refinable, the finest with at least 342 000 cells, carry the flow of the small fan at its design point, each run has its verdict, and ADR 1427 says whether the pressure rise converges.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md 23368
- docs/adr/1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md 21693
- docs/adr/1417-f1319-registration-counts-for-the-offset-seam-fan-passage.md 13640
- crates/rcfd-api/tests/fan_radial_outlet_f1338.rs 23199
- docs/fan-flow.md 9924

## Task

The follow-up `small-fan-refinable-mesh-study` of `docs/roadmap/proposals/1412-F-1338.json`, "The small 120 mm fan on meshes of offset_seam_refinable: does its pressure rise converge?":

> Every limit not stated here is registered in the ADR before the run. ComputerFan::rom_reference() at the design point of ADR 1412, with radial_equilibrium_outlet at one named place, is run on at least three meshes of one family built with the construction offset_seam_refinable of F-1347, the finest with at least 342 000 cells. For each run it is stated whether it settles by the criterion of ADR 1381, with torque, static and total rise, efficiency, backflow and the part of the torque that comes from no wall. If three runs settle, an error band by the rule of ADR 1412 is given; if not, it is said which run cycles and where in the passage the flow changes most. The jump of the static rise between the meshes M and F of ADR 1412 (15.9 to 21.2 Pa) is either found again or not. The page on fan flow gets the result. No validation: no measured data of this fan exist.

From the lead's message:

> ComputerFan::rom_reference() at the design point of ADR 1412 with radial_equilibrium_outlet, at least three meshes of one family built with offset_seam_refinable, the finest with at least 342 000 cells. Read first ADR 1412, 1417, 1422 and what F-1344 learned (ADR 1423 with addendum 1: an uneven family at the wall gives a series that turns back; layers, growth and y+ must follow one ratio, and all angles stay at or below 70 degrees). Check the meshes (cells, angle, skewness, y+ estimate) before any flow run, and say in the registration what counts if a run does not settle. Registration committed alone first; hosted runs on your own gate branch, at most 3 fan jobs at a time; delete the branch at the end. No edit of an existing test, golden or mutation patch; hand-back with tip, a table and what is not proven. Local building at most 2 jobs, 2 test threads.
