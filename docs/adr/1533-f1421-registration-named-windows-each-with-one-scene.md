# ADR 1533: F-1421 registration: named windows, each with one scene

Status: **REGISTERED 2026-12-25, written before any code of F-1421 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (claude-opus-5-6), a background agent of the lead. It answers the item F-1421 of docs/roadmap.json and [the plan](../studio-scenes-plan.md), whose decisions are recorded in [ADR 1532](1532-the-studio-as-windows-claude-opens-record.md). It follows [the rules](../process/agent-rules.md), version 7, and the pull request rules (`docs/process/pull-request-rules.md`). Branch f1421-windows-and-scenes from main, 34ac1badb.

Size (agent): done; 2; 6; 0; 900000

## What was read

The plan, the guardrails (G2, G4, G5, G7, G9, G10, G12, G13, G16, G17, G22), ADR 0803, 0805, 0854, 0738, 0840, 1281 and 1495; `view.rs`, `derive.rs`, `journal.rs`, `feed.rs` of rcfd-workspace; `project.rs` of rcfd-mcp; `cmd_project.rs` of rcfd-cli; the Studio's main process, its project session, its field view and its camera.

## Design

**D1, who owns what.** The engine owns which windows are open, their place, their pin, their scene and their camera. Each window is one file, `.rcfd/windows/<name>.json`, written atomically under one edit lock for the folder (`rcfd_project::atomic::lock_edit`), so that two clients cannot both open the fourth window. The Studio reads this state and draws it. A window holds only what the person does to the picture by hand.

**D2, the file.** `{format: "rcfd-window", version: 1, name, open, pinned, place, scene, view, changed, actor?, reason?}`. `scene` is what was asked, with its own `version: 1`; `view` is the camera the engine worked out. A closed window keeps its file, so it comes back with its scene and its camera. A file that does not read, or has another version, is reported by its key and never overwritten.

**D3, the scene.** `{version: 1, run, objects: {<name>: {...}}, camera?}`, 1 to 16 objects, names of 1 to 32 letters, digits, `_` and `-`.

| Key of an object | Meaning |
|---|---|
| `show` | `surface`, `cut`, `iso` or `streamlines` |
| `run` | the object's own run; the scene's when absent |
| `patch` | `surface` only: one named patch; the whole outer surface when absent |
| `field` | what colours it. `surface`: a stored field, or absent for a plain body. `cut`: required. `iso`: the field of the level when absent. `streamlines`: `speed`, the only one |
| `range` | `[low, high]`; the values of the object when absent |
| `opacity` | above 0, up to 1; 1 when absent |
| `axis`, `at` | `cut`, both required |
| `of`, `level` | `iso`, both required: the field of the surface and its value |
| `seeds` | `streamlines`: 1 to 1000, on a line across the mesh as `picture` panels have it; 10 when absent |

An object may name its own run because no run stores both the flow and the stress: the picture goes from flow to stress by a change of that one object. The last stored snapshot is shown. The keys `clock` (F-1423) and the kind `probe` (F-1422) are not known yet and are refused as any other; the version stays 1 when they come, because they are additions.

**D4, the camera.** By intent: `{frame?: [names], from?: side}`; `frame` is every object when absent. Sides: `x`, `-x`, `y`, `-y`, `z`, `-z` (the side the eye is on), `above`, `below`, `upstream`, `downstream`, `upstream-above`, `downstream-above`, `three-quarter` (the default, the direction of the field view today). The flow direction is the volume mean of the stored velocity of the scene's run; without a velocity the four flow sides are refused. By coordinates: `{eye, target, up?}`. The engine gives `{eye, target, up, fov}`: with the box of the framed objects' own points, its centre is the target, and the eye is `margin * r / sin(fov / 2)` from it, r half the diagonal, fov 30 degrees and margin 1.08 as in the field view. The sphere around the box then fits a window that is at least as wide as high; the places of D6 are.

**D5, the tools.** Four, and new kinds of object add none.

| Tool | Command | Access | What |
|---|---|---|---|
| `open_window` {window, scene?, place?, reason?} | `rcfd project window-open` | write | a new window needs a scene; a closed one comes back as it was; an open one is reused; a scene given replaces the old one |
| `change_scene` {window, object with set or remove, or camera, or place; reason?} | `rcfd project window-change` | write | one named part. `set` merges keys; `null` takes a key away. A changed `field` without a `range` drops the old range, which belonged to the old field |
| `close_window` {window, reason?} | `rcfd project window-close` | write | refused for a pinned window |
| `list_windows` {} | `rcfd project window-list` | read | all windows, open and closed, with scene, camera, place, pin |

The pin is the person's: a button in the window, and `rcfd project window-pin <dir> <name> [--off]` for G16. There is no tool for it, and the refusal of `close_window` says who can take it off. The person may close any window, a pinned one too; the Studio then takes the pin off and closes it by the same commands.

`open_window` is refused when no Studio has the project open, as `show_view` is. The other tools work without a Studio and say how many are open. Every answer names the parts that changed. Every write adds a journal line (`window_opened`, `window_changed`, `window_closed`, `window_pinned`), which the change feed carries to the Studio.

**D6, places.** `left`, `right`, `top-left`, `top-right`, `bottom-left`, `bottom-right`. When absent the first corner that no open window has: top-right, bottom-right, top-left, bottom-left. The Studio turns it into a rectangle of the work area that is never higher than wide. It moves a window only when its `place` changes.

**D7, refusals.** Code 1003, message `scene.<key>: <reason>`, and `data.errors[]` with `key`, `reason` and `possible`: the runs' stored fields, the patches, the range of a level, the bounds of a cut, the sides, the keys. A fifth window is refused with code 1004 and the names of the four. On a refusal nothing is written.

**D8, the Studio.** Each open window is a further `BrowserWindow` with the same hardened settings, preload and ports, on the route `#/window/<name>`; no new IPC channel. The allow-list gets project port operations for the pin and nothing else. It is shown without taking the focus. It does not take part in the question about unsaved cases, and the main window's close or a change of project closes it without changing the project's file, so it is there again when the project is opened. At most four 3D windows means at most four more graphics devices, one per page; ADR 1495 found that devices of field views do not add up inside a page. A window draws on demand, so a hidden one with no change draws nothing.

**D9, the camera and the person.** The window takes the engine's camera when the engine's camera has changed, and only then. Any other change of the scene leaves the present camera, moved by hand or not. The controls are those of the field view.

## Which parts could go side by side

After the engine's file and answers stand (D2 to D7): (a) the CLI commands with their tests and help, (b) the main process's windows, (c) the page that draws a scene, (d) the project and the cases of the e2e test. (b) and (c) meet in the state the page gets. (d) needs all.

## Checks

"Hosted" is the Studio's job on ubuntu-24.04, which has a software WebGPU adapter; windows-latest has none, so there W-checks without pixels run and those of drawn objects are skipped by name.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | the four tools and the four commands: open, reuse, close, list | each pair gives the same answer but for time, hash and actor | acceptance, G16 | equal | none | code verification |
| A2 | windows open at once | 4; the fifth refused with the four names and no file written; two processes at once do not pass it | acceptance | 4 | none | code verification |
| A3 | a closed window opened again without a scene | scene and camera equal, byte for byte in JSON | acceptance | equal | none | code verification |
| A4 | `close_window` on a pinned window, tool and command | refused with code 1004, file unchanged; after `window-pin --off` it closes | acceptance | refused | none | code verification |
| A5 | surface with patch, cut, streamlines and iso in one scene, each with field, range and opacity | accepted; each shown in one picture with the triangles or lines that `derive_picture` gives | acceptance | equal counts | none | code verification |
| A6 | camera by side: eye, target and up against the formula of D4 for a known box, every axis side, `above`, `below`, `three-quarter` | relative difference 1e-12 | D4; double precision with fewer than 100 operations, 1e-14 | 1e-15 | 1e3 | code verification |
| A7 | camera from upstream of a uniform flow along x | eye on the -x side, 1e-9 of the distance off the axis | D4 | 0 | large | code verification |
| A8 | a change of one object | all other objects, the camera asked and the camera worked out are equal in JSON | acceptance | equal | none | code verification |
| A9 | invalid scenes: version, run, show, patch, field, range, opacity, axis, at, level, seeds, camera.frame, camera.from, an unknown key, no object | each refused at its own key, with `possible` where there is a list or an interval; the file unchanged | acceptance | all | none | code verification |
| A10 | `show_view`, `read_view`, `export_view`: every existing test and golden | pass, none edited but for added rows | acceptance | pass | none | unchanged default output |
| A11 | task 1, packaged Studio driven from rcfd-mcp: a body coloured by pressure in a window of its own | the window exists within 1.6 s of the answer; its page holds the scene within 5 s | 4 periods of the feed poll (ADR 0805 D5); 5 s is my own, for the start of a page on a hosted machine | 0.6 s; 2 s | 1 s; 3 s | code verification |
| A12 | task 3: that object from flow to stress | shown within 1.6 s; the page's camera attributes equal as text before and after, also after a drag by hand | acceptance; ADR 0805 D5 | 0.6 s; equal | 1 s; none | code verification |
| A13 | the page's camera against the engine's | 1e-6 of the eye's distance | single precision of the picture, 6e-8, times 10 operations | 1e-7 | 10 | code verification |
| A14 | the person's drag, pan and wheel in a window | the camera moves as the field view's own class says; field view tests unchanged | acceptance | pass | none | code verification |
| A15 | the focus and the main window | the focused window is the same before and after an open; the main window stays the first; closing it quits the Studio as today | plan | same | none | code verification |
| A16 | window security: `webPreferences` of a scene window | equal to those of the main window | G10 | equal | none | code verification |
| A17 | after a restart of the Studio with the project | the open windows are there with their scenes, the closed ones are not | D8 | yes | none | code verification |
| A18 | `cargo clippy -D warnings`, fmt, type checks, `process_report.py --check`, the pull request's required check | pass | rules | pass | none | unchanged default output |

**Open rows, not run here:** 200 ms from a change of field to the picture for one million triangles, and four windows at once on a real graphics card under Windows (memory, frame time). Both need a quiet machine with a graphics card.

**Planted faults**, each committed as a patch beside its test: the limit of windows raised to five (A2); a pinned window closed (A4); the camera worked out again on a change of an object (A8); a field that is not stored accepted (A9); the page takes the engine's camera on every change (A12).

## The bodies of the e2e test

The repository has no pair of a flow and a stress run on one body, so the test makes one in its own project: a block mesh written by the test with a cell zone `wing`, a rectangular wing of 1.0 m by 0.4 m by 0.1 m; the flow case takes the zone out by `[mesh.exclude]`, which leaves the wall patch `wing`; the solid case is the `box` generator with the same lengths, held at one end and loaded. Both are run by `start_run`. The runs are short and coarse; nothing is claimed about their accuracy.

## Decision

`done` if A1 to A18 are met and every planted fault is caught; else `partial` with the misses named. The open rows do not decide: they are no clause of the acceptance.

## Not covered

Probes, curves and the live feed of values (F-1422); clocks and who holds the control (F-1423); pictures of a window for a client; moving meshes; more than the last snapshot.

## Amendment 1 (2026-12-25, after the first hosted runs, 51701303993 and 51703144118)

No limit is changed. Three defects of mine:

- **A10 missed in the first run.** `canvas_view_f976` on main fixes `empty_trash`, `show_view`, `read_view`, `export_view` as the end of the tool list, and I had put the four new tools after them. They now stand before `list_trash`, in the list and in the golden; no test is edited.
- **A9's test compared an interval bit for bit** with a number worked out by hand: 188.37500000000006 against 188.375, the roundoff of the solver that stored the field. It now compares to 1e-12.
- **A13 read the wrong number.** It measured 1.18e-6 against the limit of 1e-6, on the page's camera attributes. Those print six digits, so they alone are up to 5e-6 off for a coordinate between 1 and 10, more than the limit times the eye's distance. The page now also gives its eye and target with all digits (`data-view`), and A13 reads those. A12 still compares the attributes as text, as registered.

Also corrected: windows-latest does draw, by WebGL 2, so the checks of drawn objects run there too and none is skipped.

## Addendum 1: results (2026-12-25)

Hosted runs: 51703712641 (engine and tools, 14 test binaries, windows-latest), 51705736584 (Studio, windows-latest), 51707409699 (Studio, ubuntu-24.04), 51710318503 (windows-latest, with the windows shown). The Studio runs drive the packaged Studio with its own engine from the packaged `rcfd-mcp`.

| Check | Ubuntu (WebGPU, software) | Windows (WebGL 2) | Result |
|---|---|---|---|
| A1 to A4, A6 to A9 | | `windows_f1421`, 10 tests | met; A9 as corrected by amendment 1 |
| A5 | cut 1760, level 772, wing 112 triangles, 12 lines in one picture | the same | met |
| A10 | | 13 test binaries of the tool lists and views | met after amendment 1; no test edited, the golden gained four rows |
| A11 the window exists | 30, 305, 366 ms | 182, 251, 269 ms | met (1600 ms) |
| A11 the page holds the scene | 528, 894, 944 ms | 705, 763, 872 ms | met (5000 ms) |
| A12 flow to stress, and back after a move by hand | 161, 181, 265, 283 ms; the camera's attributes equal as text | 159 to 418 ms, 6 changes; equal | met (1600 ms) |
| A13 | 0 | 0 | met (1e-6), by the numbers of amendment 1 |
| A14 | pan and wheel in the packaged Studio equal the field view's class; drag in the unit test U5; the field view's specs pass unchanged | the same | met |
| A15 | the main window is the first and its close quits | the same; with shown windows the main window has the focus before and after | met |
| A16 | `webPreferences` equal | equal | met |
| A17 | met | met | met |
| A18 | | | clippy, fmt, type checks and `process_report.py --check` pass; the pull request's check is reported there |

The planted faults are verified by the pull request's own job, which must see each caught by its test.

**Found by the e2e test and mended.** A window that the person had pinned a moment before did not stay closed when the person closed it: the Studio took the pin off only when its last read of the project showed one. It now always takes the pin off first (run 51705736584, Ubuntu, failed; 51707409699 passed).

**What the design left open, as built.** The sides with `-above` raise the eye by 0.6 of the horizontal direction. Streamlines have 10 seeds unless told otherwise. `list_windows` also gives each object's box, unit, range and counts under `draw`, for the Studio. A scene's page that crashes is loaded again, at most once in 10 s. The parent of the Studio's dialogs is the main window. `window.studioScenes.pin` is the only new entry of the preload, over the project port.

**Not proven.** The look of the windows: nobody has seen them. macOS. The two open rows: 200 ms for a change of field on one million triangles, and four windows at once on a real graphics card under Windows. The wing of the test has 112 triangles.

Size (actual): done; 2 sessions; 7 hosted runs; none on this machine.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: done
> ADR 1533, 2026-12-25, done: open_window, change_scene, close_window and list_windows (and rcfd project window-open, window-change, window-close, window-list) open, reuse, close and list at most four named Studio windows, each with one scene of named objects (body or patch, cut, iso-surface, streamlines) that the engine checks and whose camera it works out; a pinned window is closed by no tool and a closed one comes back with its scene. In the packaged Studio, driven from rcfd-mcp, a wing coloured by pressure had its window 30 to 366 ms after the answer (limit 1.6 s) and went from flow to stress in 159 to 418 ms with the camera equal as text, also after a move by hand. Not measured: one million triangles, four windows on a real graphics card.
