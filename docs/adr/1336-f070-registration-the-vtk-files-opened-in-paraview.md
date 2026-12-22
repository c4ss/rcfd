# ADR 1336: F-070 registration: the VTK files of rcfd opened in ParaView

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/audit-gaps-1222.md` ([the brief](briefs/audit-gaps-1222.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `audit-gaps-1222`, base 7e7b98342, scratch folder
`E:/projects/cfd/w49i-work/audit-gaps-scratch`.

Size (agent): done; 0; 0; 0; 40000

## What is missing

F-070 asks: "Files open in ParaView; values match solver". The files were read back with the VTK Python library; ParaView was never run.

## ParaView

The public image of its maker, `kitware/paraview-for-ci` (Docker Hub), tag v6.1.1, pinned as
`kitware/paraview-for-ci@sha256:f2105aece929e52984cff1b4d2d5ed869168368c4d0bb631f9178015c017a851`, holding ParaView in
`/opt/paraview/install/bin`. It runs in the Docker engine that was already installed and running here, with `--network none` and one folder mounted: the files
generated for this check, the check script and its output. Container and image are removed at the end. Nothing is installed on the machine.
Before this text only `which` and `find` for `pvpython` were run in the image.

## What is written and compared

A new example `crates/rcfd-api/examples/vtk_set_f070.rs` writes the set and, from the arrays in memory, not from the files, `expected.json`:

| File | Writer | Content |
|---|---|---|
| `flow.vtu` | `Simulation::export_vtu` | a SIMPLEC channel, 24 x 12 cells, 60 iterations: U, p and what the export adds |
| `wall_walls.vtp` | `postproc::write_wall_files` | the wall shear on the walls of the same run |
| `flow.vtk` | `legacy_vtk_string` | U and p of the same run |
| `series.pvd` with `series_0.vtu` to `series_2.vtu` | `PvdSeries`, `export_vtu` | the run after 5, 20 and 60 iterations, at times 0.5, 2 and 6 |
| `tet.vtu`, `prism.vtu`, `tet.vtk` | `write_vtu`, `legacy_vtk_string` | the Gmsh samples of `rcfd-io`, a scalar and a vector made of the cell centres |
| `parts.pvtu` | `pvtu_string` | `tet.vtu` and `prism.vtu` as its two pieces |

`scripts/check_paraview_f070.py`, run by ParaView's `pvpython`, opens each file with `OpenDataFile` (the reader is chosen by ParaView, as File > Open does), updates it, fetches the
data and compares. It then shows each file coloured by an array and saves a picture.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| O | files that ParaView opens: a reader is found and the pipeline updates without an error or a warning | 8 of 8: `flow.vtu`, `wall_walls.vtp`, `flow.vtk`, `series.pvd`, `tet.vtu`, `prism.vtu`, `tet.vtk`, `parts.pvtu` | acceptance, "Files open in ParaView" | 8 | exact | code verification |
| V | every array of the solver or of the example, value by value against `expected.json` | equal bit for bit | acceptance, "values match solver"; the writers print the shortest text that gives the same number back | equal | exact | code verification |
| N | number of cells and points; bounds | equal | the same | equal | exact | code verification |
| G | each cell volume (area for the `.vtp`) of ParaView's Cell Size filter against the mesh's own | <= 1e-9 relative | round-off of a polyhedron's volume, with room | 1e-13 | 1e4 | code verification |
| T | the time steps of `series.pvd` in ParaView, and the arrays V at each of them | 0.5, 2, 6; as V | acceptance | equal | exact | code verification |
| P | each picture: pixels that are not background | >= 2 % and at least 3 colours; the pictures are also looked at | that the file is drawn | 10 % or more | 5 | code verification |
| M1 | mutation: one value of `p` in `flow.vtu` changed in its last digit | V fails | the rules | caught | exact | code verification |
| M2 | mutation: `flow.vtk` cut after half of its bytes | O, V or N fails | the rules | caught | exact | code verification |
| M3 | mutation: a time in `series.pvd` changed | T fails | the rules | caught | exact | code verification |
| Q | `rustfmt --check` of the example, clippy of `rcfd-api` with `-D warnings`, `docs_site`, `process_report.py --check` | clean but for generated pages | the rules | clean | exact | code verification |

**Decision rule.** F-070 is done if O, V, N, G, T, P hold and M1 to M3 are caught. A file that does not open is a finding and stays one: a
writer is changed only by an amendment. A fault of the check script or of the example is corrected and listed.

**Not covered**: the graphical program with a mouse; other versions of ParaView; the finite-element files of F-377 (`fe_vtu_string`), whose own check stays open in ADR 0278;
the CGNS and EnSight files of F-103; binary data. The check is not part of CI: the example and the script are kept so that it can be repeated.

## Addendum 1: results (2026-12-22)

Registration: c1cce3858, with the count of files corrected in 12b0d6859. ParaView 6.1.1, the pinned image, `--network none`, one folder mounted. All eight files were written by the code of the base.

| Id | Limit | Measured | Met |
|---|---|---|---|
| O | 8 of 8 | 8 of 8, no error or warning when opened | yes |
| V | bit for bit | 24 comparisons of arrays, every value equal bit for bit | yes |
| N | equal | cells, point coordinates and bounds equal in all 10 data sets | yes |
| G | <= 1e-9 | worst 4.4e-15 (volumes), 2.2e-16 (areas) | yes |
| T | 0.5, 2, 6 | 0.5, 2, 6, with U, p and speed equal at each | yes |
| P | >= 2 %, >= 3 colours | 2.6 % (`wall_walls.vtp`) to 28.1 %; 157 colours or more. Four of the eight were looked at (`flow.vtu`, `wall_walls.vtp`, `tet.vtk`, `parts.pvtu`): the channel, its two walls, the box; the two pieces of `parts.pvtu` fill the same box, so their colours mix | yes |
| M1 | V fails | 1.598987166613101 made 1.598987166613102: V of `p` fails, nothing else | yes |
| M2 | O, V or N fails | O, N, V, G and P fail for `flow.vtk` | yes |
| M3 | T fails | time 2 made 2.5: T fails | yes |
| Q | clean | rustfmt and clippy of `rcfd-api` clean, `docs_site` passes, `process_report.py --check` names only `docs/adr/index.md` (generated) | yes |

No writer was changed.

**Corrections.** Example: `Case::parse_toml` for a function that does not exist; the tolerances 1e-14, the smallest a case accepts, for 1e-30. Script: `pvpython` sends `print` to the VTK output
window that the script replaces, so the first run on the files showed no result line (exit status 0); the lines now go straight to the standard output, and the run was repeated. No limit was touched.

ParaView also logs "bad X server connection" to the error output: the container has no display and it falls back to drawing off screen.

**Disclosed.** Before the lead's conditions arrived I had begun to build an image of my own with ParaView from a distribution; it was removed with its build cache and never used. The container and the
pinned image were removed after the runs. Four pictures were passed only by the numbers of P.

Size (agent), actual: done; 1; 0; 0; about 90000

**Decision by the rule: done.** O, V, N, G, T and P hold; M1 to M3 are caught.

## For the lead: roadmap entries

Status proposed: F-070 done, gap removed. The proposal is `docs/roadmap/proposals/1336-F-070.json`.

> ADR 1336, 2026-12-22, done: eight files written by rcfd (.vtu of a flow and of tetrahedra and prisms, .vtp of the walls, .pvd with three times, legacy .vtk, .pvtu) opened in ParaView 6.1.1 (the maker's public image, pinned by digest, no network): no error or warning, cells, points and bounds equal, every solver array equal bit for bit, cell sizes within 4.4e-15, the three times right, each file drawn. Three mutated files are caught. No writer changed. Example vtk_set_f070 and scripts/check_paraview_f070.py repeat it by hand; not in CI. Not covered: fe_vtu_string (ADR 0278), CGNS and EnSight (F-103), other ParaView versions.
