# ADR 1543: F-1422 registration: probes that live in the scene

Status: **REGISTERED 2026-12-25, written before any code of F-1422 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (claude-opus-5-6), a background agent of the lead. It answers the item F-1422 of docs/roadmap.json and task 2 of [the plan](../studio-scenes-plan.md); the windows it builds on are those of [ADR 1533](1533-f1421-registration-named-windows-each-with-one-scene.md). It follows [the rules](../process/agent-rules.md), version 8, and the pull request rules (`docs/process/pull-request-rules.md`). Branch f1422-live-probes from the branch of F-1421, 932d95cd8.

Size (agent): done; 1; 6; 0; 900000

## What was read

The item, the plan, [the consequences](../studio-consequences.md), ADR 1532 and 1533; `windows.rs`, `queries.rs`, `write.rs`, `derive.rs`, `feed.rs` of rcfd-workspace; `derived.rs` and `integrals.rs` of rcfd-post; the reader of rcfd-tsstore; the project watcher; `project.rs` of rcfd-mcp; the Studio's project session, its scene window, its plots and its provenance; the tests of F-1421.

## Design

**D1, one value.** A value is the stored value of the cell that holds the point, with no reconstruction: what `SampleSet::add_field` gives without a gradient and what a `probe` report of a case records. The cell is found by `rcfd_post::derived::locate_cell`. Every value comes with its unit, cell, snapshot, step, time and the state of its run, so that a value of an unfinished run says so.

**D2, `sample_field` (read).** `{run, field, points: [[x, y, z], ...] | line: {from, to, n}, snapshot | step | time, history?}`; command `rcfd project sample`. At most 200 points. A point outside the mesh has no cell and no value and, when given by `points`, the nearest place inside. With `history: true` each point has its value at every snapshot up to the one asked for, at most 2000 of them (then every bucket's minimum and maximum); the answer says whether time or the step is the abscissa. The field may be `speed`, as in a scene.

**D3, `place_probe` (write).** `{window, probe, at: [x, y, z] | patch with side or near, field, run?, monitor?, curve?, remove?, reason?}`; command `rcfd project window-probe`. A call with the name of a probe that is there changes only the keys given.

- `patch` with `side`: the face of the patch furthest to that side, the sides being those of the camera (`upstream` is the leading edge, `downstream` the trailing edge); among equals within 1e-9 of the patch's size the one nearest the middle of the patch. `patch` with `near`: the face whose centre is nearest to a point. The probe's place is the face's centre and its cell the cell behind the face.
- A place outside the mesh is refused (1003) and the refusal has the nearest place inside (`possible: {nearest: [x, y, z], distance}`), which the same call takes. A field, run, patch or side that is not there is refused with what is.
- `monitor: true` also writes a report of type `probe` with the probe's name and field into the run's case, by `edit_case` with its checks, its revision and its journal line. Its point is the centre of the probe's cell, so that the solver's nearest centre is that cell. The next run of the case records it; the answer says so. A report of that name with another type is refused. Taking the probe away leaves the case as it is.
- `curve: "<window>"` opens that window beside the scene's with the values over time of all probes of the scene, one plot for each field. It is a window like any other: it counts towards the four, is listed, moved, pinned, closed and opened again by the tools of F-1421. A probe placed later appears in it by itself.

**D4, where a probe is kept.** In the window's file, beside `scene` and not in it: `probes: {<name>: {at | patch + side | patch + near, field, run?, point, cell, monitor?}}`, and `curve: {of: "<window>"}` for a window of curves. A scene therefore keeps the keys and the kinds of object that ADR 1533 A9 fixes; `clock` is still refused. This departs from the sentence in ADR 1533 D3 that expected a kind `probe`: a probe is no body with a field and a range, and its tool has other arguments. At most 16 probes for a window. When a window is given another scene, a probe without a `run` of its own follows the scene's run and is placed again there; one that has no place there is dropped and named in the answer with the reason.

**D5, live.** Nothing is written while a run computes.

- `read_feed` adds `grown`, the runs whose field store has changed since the last answer, only when there are any. The feed's entries stay as they are.
- `list_windows` works out what is drawn from the newest snapshot of each run: `draw` (box, range, counts) and each probe's value. One function decides which snapshot that is; F-1423 puts its clock there. A result is kept in memory for the snapshot it belongs to, so an answer without a new snapshot reads no field. An object that cannot be made from the newest snapshot (an iso-surface whose level is no longer in the field) stays at the last one it could be made from and says why under `behind`.
- The Studio reads the windows again when `grown` names a run, and the curves by `sample_field` with `history` up to the same snapshot; both arrive in the page in one state. No client takes part.

**D6, the window.** Each probe is a mark at its place in the picture with its name, value and unit, set as HTML over the canvas, so that it is there without a graphics device. The text is the engine's number rounded by the Studio's one formatter; the full number is in `data-value` and in the provenance, as for every number. Labels that would lie on one another are moved down. Marks are drawn over bodies, also when their place is behind one. The curve window uses the plots the Studio has.

**D7, left for F-1423.** The clock, playing, going back in time, the hold of a window. Here everything shows the newest snapshot.

## Checks

"Hosted" is as in ADR 1533: ubuntu-24.04 with software WebGPU, windows-latest with WebGL 2.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P1 | `sample_field` at points and along a line against the numbers written into a store, tool and command | value, cell, unit, snapshot, step and time equal, bit for bit | acceptance; the value is read, not computed | equal | none | code verification |
| P2 | `history` against one call for each snapshot | equal, bit for bit; also up to a snapshot asked for | acceptance | equal | none | code verification |
| P3 | `place_probe` and `rcfd project window-probe` | the same answer but for time, hash and actor | acceptance, G16 | equal | none | code verification |
| P4 | a place on a patch of a box with a uniform flow along x: `upstream`, `downstream`, `above`, `near` | the face known by hand; the cell is the face's owner; the point within 1e-12 of the box's length | acceptance; double precision with fewer than 100 operations | 1e-16 | 1e4 | code verification |
| P5 | a probe outside the mesh: beside a face, beyond an edge, beyond a corner | refused with 1003; no file changed; the place given is inside, within 1e-5 of the box's length of the point worked out by hand, and is taken by the same call | acceptance; the place is moved off the surface by 1e-6 of the way to the cell's centre | 1e-6 | 10 | code verification |
| P6 | wrong field, run, patch, side, window, name, two places at once, no place, a 17th probe, a fifth window by `curve` | each refused at its key with what is possible where there is a list; no file changed, the case neither | acceptance | all | none | code verification |
| P7 | `monitor: true`, then a run of the case | the case has the report, one journal line of `edit_case`; the run's series at the step of its last snapshot against `sample_field`: 1e-6 relative | acceptance; the store has single precision, 6e-8 | 6e-8 | 16 | code verification |
| P8 | a store that grows by one snapshot | `read_feed` names the run in `grown` once; `list_windows` of a read-only server gives the new snapshot for the object and the probe; the window's file is the same bytes | acceptance | yes | none | code verification |
| P9 | the packaged Studio driven from rcfd-mcp: a probe placed at the leading edge | its mark with name and value in the page within 1.6 s of the answer, nobody having done anything | 4 periods of the feed poll, as ADR 1533 A11 | 0.6 s | 1 s | code verification |
| P10 | every value shown, in the scene and in the curve window | `data-value` equal to the tool's number as text; each digit shown equal to the tool's number rounded to as many digits by the test's own code | acceptance | equal | none | code verification |
| P11 | task 2: a second probe behind the wing, `curve`, a run that computes | a second window with one line for each probe and as many points as the run has snapshots | acceptance | yes | none | code verification |
| P12 | the same with the client ended, over at least 3 further snapshots | picture, values and curves each go on by themselves; in the page at most 3 s after the snapshot is in the store; the mark's snapshot and the end of its curve are one | acceptance; my own bound: poll 0.4 s, one read of the windows, one of the curves, one of the picture, on a hosted machine | 1 s | 3 | code verification |
| P13 | marks whose places fall on one another | no two labels overlap, for 16 probes at one point | acceptance: the person sees each | none | none | code verification |
| P14 | existing tests, goldens and planted faults | pass, none edited but for added rows | rules | pass | none | unchanged default output |
| P15 | clippy with `-D warnings`, fmt, type checks, `process_report.py --check`, the pull request's required check | pass | rules | pass | none | unchanged default output |

P1 to P6 and P8 are Rust tests through the `rcfd-mcp` and `rcfd` binaries; P7 and P9 to P12 one e2e test; P10 and P13 also unit tests.

**Planted faults**, each committed as a patch beside its test: the value of the first snapshot given for the newest (P8); a probe outside the mesh taken at the nearest place without a word (P5); the monitor's point at the probe's place and not at its cell's centre (P7, the case's text); the history one snapshot short (P2); the Studio not reading the windows when `grown` names a run (P12, in a unit test).

**Open rows, not run here:** the time from a snapshot to the picture for one million cells while a run computes, on a quiet machine with a graphics card; how the marks look, which a person must judge.

## Decision

`done` if P1 to P15 are met and every planted fault is caught; else `partial` with the misses named. The open rows do not decide.

## Not covered

One clock, playing and holding (F-1423); probes on moving meshes, where the cell of a place changes; values between cell centres; a tool that shows a line sample in a window; taking a monitor out of a case, which `edit_case` does.

## Amendment 1 (2026-12-25, while writing the code, before any run)

No limit is changed.

- D2: `sample_field` also takes `{window, history?}` in place of run, field and place, and gives the probes of that window by name. The Studio reads its curves so, all of one snapshot in one call, and the cell of a place on a patch need not be found a second time from its point.
- D2: `max_points` (4 to 2000) thins a history. Without it the values of all places together are about 600, so that an answer to a client stays small; the Studio asks for 2000. A history is given for at most 16 places.
- D3: a window of curves has a place, a pin and a name, but no object and no camera: `change_scene` with those is refused (1004).
