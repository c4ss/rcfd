# Brief: F-1312 (lead, 2026-12-23)

Branch: f1312-first-fan-flow
Items: F-1312
ADR: 1381
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal The flow of the 120 mm fan on the seam-offset mesh, run from a case file, with an answer to whether it settles and what it says.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below. The base is ADR 1368 (F-1300).

## Task, in the lead's words

> Next: F-1312, new, ADR 1381, branch and worktree f1312-first-fan-flow off lead-batch17-1223: "The flow of the 120 mm fan on the seam-offset mesh". This is the maintainer's own goal (docs/fan-project-breakdown.md).
>
> Acceptance, for the brief and the proposal: ComputerFan::default() and rom_reference() on the meshes of ADR 1368, from a case file, steady in the relative frame at one operating point near the design flow and one towards stall: whether the iteration settles, by a registered criterion on residuals and on torque and pressure rise over a window; mass balance; torque and pressure rise at two mesh sizes with their difference; pressure-rise power against torque times speed, so that an efficiency above 1 or a sign error shows; the same case on the present default mesh as a comparison. The result is compared with the reduced-order model of the repository and said to be no validation, since no measured data of this fan exist.
>
> Read F-1310 first (ADR 1377, branch f1310-default-passage-runaway, agent a18afb13e835fd091): simplec's coupling grows on the default passage and velocity_correction = "face_flux" stops it; register runs with both settings, no change of a default. Read also why FAN-01 stalls or under-predicts (docs/milestone-fan.md), and say beforehand what you expect.
>
> Everything hosted, a matrix on a gate branch, at most 6 jobs at a time; here only the compile check. Order: brief, registration alone, runs, addendum, proposal. An unsettled run is a result; do not tune until it settles, but name the one change that you would try next. No push but the gate branch.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md`, section Task. Scratch folder: `E:/projects/cfd/w49i-work/f1312-first-fan-flow-scratch`.
