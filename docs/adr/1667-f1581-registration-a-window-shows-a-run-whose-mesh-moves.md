# ADR 1667: F-1581 registration: a window shows a run whose mesh moves

Status: **REGISTERED 2026-12-27, written before any code of F-1581 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1581-moving-mesh-windows.md` ([the brief](briefs/f1581-moving-mesh-windows.md)). Rules: `docs/process/agent-rules.md`, version 10. Stands on [ADR 1666](1666-f1580-registration-the-field-store-keeps-the-points-of-a-moving-mesh.md) (F-1580).

Size (agent): partial; 1; 0; 1; 400000

## The acceptance

> A scene opened on a run with a moving wall draws the surface, a cut and the mesh lines at the points of the time shown. At three registered times the drawn place of the moving wall equals the prescribed one to the rounding of the stored points, and the values at 100 registered points equal the solver's. A film over the saved times moves the wall. A mesh whose number of cells changes on the way is drawn too, or refused with the time at which it changes. Scenes of runs without motion keep their pictures. A planted fault, the points of the first time at every time, is caught.

## The gap, read from the code

A window has a clock. For each object it draws, the engine works out a `draw` at the snapshot shown (`bring_up_to_now`, `redrawn`), and the Studio reads shapes and values for that snapshot. So play, seek and film need no work of their own: they need the mesh of the snapshot wherever one mesh for the whole run is read today.

| Place | Today | Needed |
|---|---|---|
| `derive.rs`: cut, iso-surface, streamlines, also `rcfd post derive` | one mesh | the mesh of the snapshot |
| `windows/probes.rs` `stored_mesh`: boxes, cameras, patches, probes, picking, extremes | one mesh, kept by run | the mesh of the snapshot, kept by its hash |
| probes of a window | the cell found when it was placed | see D3 |
| `queries.rs`, `view.rs`, `view/pictures.rs`: summaries, field pictures, panels | one mesh | the mesh of the snapshot |
| Studio, `tsstore.ts`, `worker.ts`, `scene/load.ts` | reads only `MESH`; one surface for a store | the kinds `MOVE` and `NEXT`; a surface for each snapshot |
| the run page (`FieldViewport.tsx`) and the difference of two runs | one surface for a store | refused by name, not part of a scene |
| `data.surface` of the remote service | one mesh | refused by name |
| mesh lines | **a scene has no mesh lines at all**, moving or not | a new thing to draw, not a matter of motion |
| `plan.rs` | plans no store for `dynamic_mesh.enabled`; the test `store_plan_f834.rs` holds the words | the plan of any run in time; needs the maintainer |

## Design

**D1. The engine** reads `Reader::mesh_at` of the snapshot in every row above. For a store at rest that is the same call as today.

**D2. A value between two saved times** (`pick: "linear"`) of a moving run is refused: the cells stand elsewhere at the two times. The saved times are given.

**D3. Probes.** A probe placed at a point stays at that point: its cell is found again in the mesh of the time shown, and where the mesh has left the point it says so in place of a value. A probe placed on a patch stays with its cell and moves with the wall. If the mesh has another number of cells than when it was placed, it says that. The course over time of a probe that stays at a point needs the mesh of every saved time; it is refused by name here.

**D4. The Studio's reader** takes the two new frame kinds with the checks of the Rust reader. One new operation of the data port, `patchSurfaceAt`, gives the surface of a snapshot (an existing test holds that `patchSurface` takes none). A scene asks for it only when the store moves; it keeps the surface of the snapshot shown and no others. Stores at rest take the calls of today.

**D5. No new tool, page or argument.**

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W1 | the wall's place | a store of a box whose end wall is moved by a formula, five snapshots, the last two with another number of cells: at snapshots 0, 2 and 4 the drawn box of the wall's patch against the formula | 1e-15 of the length | the acceptance (rounding of the stored points) | equal | exact | code verification |
| W2 | a cut | the same times: the box of a cut along the box against the formula, in single precision | 1.2e-7 of the length | the rounding of `f32` | 6e-8 | 2 | code verification |
| W3 | the values | 100 fixed points at each of the three times: the value of the cell of that time's mesh that holds the point, against the field written there | equal bits | the acceptance | equal | exact | code verification |
| W4 | probes | one at a point, one on the moving wall: point, cell and value at the three times; a point the mesh has left has no value and a reason | exact | D3 | exact | exact | code verification |
| W5 | the Studio's reader | a moving store written byte by byte from the description in ADR 1666: the surface of each snapshot, the hashes, the values; a changed byte is refused | equal bits after `f32` | ADR 1666 D2 | equal | exact | code verification |
| W6 | nothing else moves | the unedited tests of windows, probes, clock and pictures, and the Studio's unit and Playwright tests | pass | the acceptance | pass | exact | unchanged default output |
| W7 | the picture on the screen | a Playwright test: a scene of the run plays and the wall moves; a film of it | the wall within one pixel | the acceptance | not made here | open | code verification |
| W8 | the solver's own run | W1 and W3 on a run of the piston started in a project | as W1, W3 | the acceptance | needs the edit of `plan.rs` and `case.rs` | open | code verification |

**Mutation,** committed: the engine reads the mesh of snapshot 0 at every time. W1 must fail.

**Tests:** `crates/rcfd-mcp/tests/moving_window_f1581.rs` (W1 to W4), `apps/studio-web/tests/unit/moving-store-f1581.spec.ts` (W5).

## Decision rule

**Done** needs every row and the mesh lines. **Partial** if W1 to W6 hold. **Todo** otherwise.

## Not covered

Mesh lines in a scene, W7 and W8, courses over time at a fixed point, the run page, the difference of two runs, the remote service.

## Amendment 1 (2026-12-27, before any run of the checks)

1. The maintainer approved the edits of `case.rs`, `plan.rs`, `docs/run-control.md` and of the tests `fieldstore_w47c.rs` (`h3`) and `store_plan_f834.rs` ("dynamic mesh"). They are applied as approved. A case with a dynamic mesh started in a project so has a field store, and its plan gives no size, because the estimate counts no points.
2. W7 is written: `apps/studio-web/tests/e2e/moving-window-f1581.spec.ts`. A piston runs in a project; at the first, the middle and the last saved time the wall in the picture is compared with the prescribed place (limit: one pixel, as registered) and the wall in the engine's words with the same place (limit: 1e-12 m). A replay must draw every saved time in order. The wall moves by far more than a pixel between them, so the planted fault would be seen here too.
3. The Studio makes no films: there is no code that writes a video. The film of the acceptance is therefore shown only by the replay, and stays open with the mesh lines.
4. W8 is met for the wall's place by the run of W7; its 100 values stay open.

## Amendment 2 (2026-12-27, before the code it describes and before any run of the checks)

A fault the lead found by reading. D3 compared only the number of cells, and the course over time read one cell number at every saved time. After remeshing (F-305) or a change of mesh (F-1509) the same number is another cell, also when the count is equal, and a wrong value would be shown. It takes the place of what D3 says of the number of cells:

1. A cell number means the same cell only where the connectivity is the same: number of points, faces, owners, neighbours, patches and zones, everything but the places of the points. `Reader::same_connectivity(i, j)` answers for two saved times. The same mesh frame is a yes; for two frames the connectivity is compared, because a continued run writes an unchanged mesh whole again.
2. A probe placed on a patch of a run whose mesh moves keeps a hash of the connectivity it was placed in, `connectivity`, in its window's file, in place of the number of cells. At a time with another connectivity it has no value and says so. A probe saved without it says that it has to be placed again. The file still opens.
3. **The course over time is refused** when the connectivity changes at any of its times; the refusal names the first such step. Placing the probe again at each time by its nearest face is not done: on a wall that moves, the nearest face to the old place is another part of the wall, so the course would join values of different places without saying so. The cost: a run with a sliding mesh joins its cells anew at every time, so a probe on a patch there has a value only at times with the connectivity it was placed in. A probe at a point has one at every time.
4. The course kept in memory is kept by run, field, cell and that connectivity, so a kept value was always read in the same connectivity. For a mesh at rest nothing changes.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W9 | equal count, other cells | a store that goes from 8 x 4 x 4 to 4 x 8 x 4 cells: the wall's probe has the stored value before the change, none after it, and its course is refused; the same with another number of cells | no wrong value | points 2 and 3 | exact | exact | code verification |
| W10 | a continued run | a store closed and opened again, whose connectivity stays: the course has the stored value at all five times | equal bits | point 1 | equal | exact | code verification |
| W11 | older window files | the probe's `connectivity` taken out of the file: the window opens, the probe has no value and says that it has to be placed again | exact | point 2 | exact | exact | code verification |

**Second mutation,** committed: both places compare the number of cells again. W9 must fail.
