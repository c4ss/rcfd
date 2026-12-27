# ADR 1643: F-1538 registration: a surface in several files

Status: **REGISTERED 2026-12-27, written before any code of F-1538 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1538-several-files.md` ([the brief](briefs/f1538-several-files.md)). Rules: `docs/process/agent-rules.md`, version 10. The branch starts from that of [ADR 1648](1648-f1542-registration-a-symmetry-plane-through-a-closed-volume.md) (F-1542), whose results are not in yet. The item is not on the roadmap on main yet.

Size (agent): done; 0; 0; 0; 40000

## The acceptance

My reading of the message, for the lead to correct:

> 1. One call of `build_mesh` takes a surface that lies in several files, each with its unit: one file for each patch, as CAD programs write binary STL, or a body and its tunnel.
> 2. A file without region names gives a region with a name that tells it from the others.
> 3. The recipe holds every file with its hash, and `verify` sees a change in each.
> 4. Without the parameter nothing changes.

## Design

**D1. The parameter `add`:** a list of `{"file": ..., "unit": ..., "name": ...}` beside `file` and `unit`. `unit` is asked for each file, since a wrong one is not seen otherwise; `name` may be left out. In the recipe it is recorded only when given.

**D2. Names.** With `add`, a region without a name in its file (`surface`, ADR 1623 D2) is called after the file, without folder and ending; `name` replaces that, or the one name the file has. For a file with several regions `name` is refused. One name in two files is refused, so that no two parts become one patch unseen.

**D3. One surface.** The triangles are put together in the order of the call, and vertices with equal coordinates become one, as within a file (ADR 1623 D2). Files from one program in one unit share their rims bit by bit. Where they do not, `join` (ADR 1631 D5) closes them, and the refusal of an open surface names it. After that everything is as for one file: the faults, `box`, `symmetry`, the sizes.

**D4. Not done:** parts that cross each other are not cut. That is the item on the cut of two curved surfaces. A body inside a tunnel does not touch it and needs no cut.

**D5. Refusals** of a file in `add` stand at `/params/add/<i>/file`, `/unit` or `/name`. The faults of the whole surface stand at `/params/file`, as today, and name the regions beside them.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | 1, 2 | the duct of ADR 1623 in three files without region names: patches `inlet`, `outlet`, `walls`, their areas, the volume | names equal; 1e-10 | exact geometry | round-off | 1000 | code verification |
| A2 | 1 | a sphere in a tunnel of its own file, the sphere in millimetres, `name` given: volume against tunnel less remeshed sphere | names equal; 1e-10 | ADR 1623 O1 | round-off | 1000 | code verification |
| A3 | 1 | the inlet of A1 in inches, so that its rim is off in the last digits: with `join` closed, the areas | 1e-6 | D3 | 1e-9 | 1000 | code verification |
| A4 | 3 | A1: three sources with their hashes in the recipe; verify gives equal bytes; with the third file changed it is refused at `/steps/0/sources/2` | as stated | ADR 1623 D8 | as stated | exact | code verification |
| A5 | 2 | refused: a file that is not there, a missing unit, an unknown key, an empty list, `name` for a file with two regions, one name in two files, the inlet left out | 1003 at the place of D5, folder unchanged | D1, D2, D5 | as stated | exact | code verification |
| A6 | 4 | the tests of ADR 1623, 1631, 1644 and 1648 unedited | pass | rule 3 | pass | exact | unchanged default output |
| G1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

**Mutation,** committed: vertices of different files are not made one. A1 must fail.

**Tests:** `crates/rcfd-workspace/tests/several_files_f1538.rs`. **Pages:** `docs/meshing.md`, `docs/mcp-tools.md`.

## Decision rule

**Done** if every row holds and the fault is caught. Else **not done**.

## Cost

Within the checks of the pull request, about 2 minutes of tests; my own bound, the lead gave none.

## Amendment 1 (2026-12-27, while the code is written, before any run)

D2 holds for OBJ too, whose reader calls faces without a group `default`: with `add` such a region is called after the file.

## Amendment 2 (2026-12-27, at the merge with F-1534, before any run)

ADR 1639 lets `file` be a STEP or IGES file. A recipe records one converter and one unit from it, so such a file cannot be in `add`: it is refused at `/params/add/<i>/file`, before it is read. A5 has a row for it. A STEP file as `file` with STL files in `add` is allowed; no check covers it.
