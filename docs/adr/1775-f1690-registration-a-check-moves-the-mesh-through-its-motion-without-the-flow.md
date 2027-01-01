# ADR 1775: F-1690 registration: a check moves the mesh through its whole motion without the flow

Status: **ACCEPTED 2026-12-31: all checks met, see the results.** Registered on the same day, before any run of its checks. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1690-check-motion.md` ([the brief](briefs/f1690-check-motion.md)). Rules: `docs/process/agent-rules.md`, version 10. Branch `f1690-check-motion` on top of `f1688-displacement-solve` ([ADR 1772](1772-f1688-registration-the-displacement-of-a-stretched-mesh-is-solved-until-its-cells-stand-still.md)).

Size (agent): done; 0; 0; 1; 40000

## Why

Which smoothing keeps the cells of a stretched mesh sound depends on the mesh; ADR 1772 found no method that is safe in general. A run with the flow answers it after hours, the mesh motion alone in seconds. `rcfd check` builds the case and looks at the first mesh, but it does not move it. Only a case that changes its mesh on the way (F-1509) is rehearsed, and that gives a refusal, no numbers.

## What it does

`rcfd check <case> --motion [--poses <n>] [--json]`

- **D1.** The mesh goes to `n` evenly spaced times (20) up to `solver.end_time`, and to the times at which the run changes its mesh, as in the run: the same walls, laws, sliding walls and meshes. No flow is solved.
- **D2.** At each time it gives the share of its first size that the worst cell has left, by the measure of [ADR 1662](1662-f1554-registration-several-walls-each-with-its-own-motion.md): 1 is untouched, below 0 is turned over. A run ends at 0.01. After a change of mesh the first size is that of the new mesh.
- **D3.** It tries the smoothing of the case, then `inverse_volume` 1, `inverse_distance` 1 and `laplacian`, and names the one that leaves the most.
- **D4.** Each method is solved once for each direction of the motion (ADR 1685), so many times cost little. For `inverse_distance` this needs the repair of ADR 1772.
- **D5.** A cell turned over does not end the check. The exit code is 0, or 4 (a bad mesh) when the case's own smoothing leaves 0.01 or less.
- **D6.** Refused with a reason: no moving mesh, `rigid`, `layering`, `remeshing`, bodies and solved motions (their way needs the flow), `[mesh.sliding]`.

**Amendment 1 (2026-12-31, before any run of the checks): over MCP.** Design work is done through the tools, so the tool `check_case_mesh` gives the same as a field `motion` of its answer whenever the case has such a motion: the lists of `--json`, and a sentence that says what they mean. It needs no argument, so the tool list and its golden stay as they are. A mesh of more than 300,000 cells is not moved there; the field says so and names the command. A case without such a motion has no field. That the description of the tool does not name it is question 1.

The times are samples: a motion that goes back and forth between two of them needs more `--poses`.

Not here: a smoothing that measures the distance from the still walls with sharp edges too. In the trials of ADR 1772 it was sound on all five meshes, with 0.13 to 0.49 left, and not better than `inverse_volume` 1. If this check shows meshes on which both methods fail, it is the next one to try.

## Checks

A duct of 8 x 2 x 2 even cells whose end wall comes in.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M1 | the measure | wall at 0.6 and at 1.2 of the length: `laplacian` and `inverse_volume` leave `1 - s` at every time, also below 0; methods, times and JSON | 1e-9 | closed form | 1e-12 | 1000 | code verification |
| M2 | as the run | a wall that shifts and turns: the last worst cell against that of a compressible run | 1e-9 | C1 of ADR 1685 | 1e-11 | 100 | code verification |
| M3 | a change of mesh | another mesh at 0.55 s: the share is that of the mesh in use, the time of the change is among the times | 1e-9 | closed form | 1e-12 | 1000 | code verification |
| M4 | refused | a mesh at rest, a rigid motion: one error at the table; no times | exact | D6 | exact | exact | code verification |
| M5 | the command | table, JSON, exit codes 0, 2, 3 and 4, 20 times without `--poses` | exact | D1, D5 | exact | exact | code verification |
| M6 | over MCP | `check_case_mesh` for the piston and for the same case with `enabled = false`: `motion` with 20 times, three methods and the best; no field | exact | amendment 1 | exact | exact | code verification |
| R1 | unchanged | unedited: the tests of the pull request's check; `rcfd check` without the switch | pass | rule 3 | pass | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, links, all mutation patches apply | clean | rules 7, 9 | clean | exact | code verification |

Planted fault: after a change of mesh the check goes on from the first one (caught by M3).

## Amendment 2 (2026-12-31), after the first Linux run

Run 52996185333 (Ubuntu 24.04), cancelled by the agent after the test steps. M1 (4.7e-15), M2 (0.382392 both ways), M4, M5 and M6 are met. **M3 did not test anything**: a compressible run cannot change its mesh, so its case was refused. M3 now takes the same duct with `pimple` and an ideal gas; check and limit stay. The program gave the closed form for this case on the agent's machine (0.597 at the end).

## Results (2026-12-31)

Runs 53000115079 (Ubuntu 24.04) and 53000147245 (Windows); the numbers are the same on both.

| Id | Result | Limit | Verdict |
|---|---|---|---|
| M1 | 4.7e-15 | 1e-9 | met |
| M2 | 0.382392 in the run and in the check | 1e-9 | met |
| M3 | 4.7e-15 | 1e-9 | met, with the set-up of amendment 2; the first was refused |
| M4, M5, M6 | as asked | exact | met |

The planted fault is caught by M3 (Linux). The tests of `rcfd check` and of the MCP tools in these runs pass unedited (34 passed, 0 failed on each system). The rest of R1 is left to the pull request's check. The inventory of the Studio has two new rows, `--motion` and `--poses`.

## Questions for the maintainer

1. **The description of `check_case_mesh`** should end with: "For a case with a prescribed stretched mesh, motion says how far its cells are squeezed on the way with each smoothing method." It changes one entry of the golden `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` and adds about 130 bytes to the tool list, whose limit is that of [ADR 1599](1599-f1463-registration-the-tool-list-stays-small.md). Recommended: yes.

## For the lead: roadmap entries

Proposed status of F-1690: done. The same entries are in `docs/roadmap/proposals/1775-F-1690.json`.

> ADR 1775, 2026-12-31, done: rcfd check --motion moves the mesh through its whole prescribed motion without the flow and says what the worst cell has left at each time, with the method of the case and with the others; over MCP check_case_mesh gives the same in the field motion, up to 300,000 cells. The worst cell is that of a run (0.382392 both ways) and that of the closed form within 4.7e-15, also through a change of mesh. Solved motions, bodies and [mesh.sliding] are refused. Runs 53000115079 and 53000147245.
