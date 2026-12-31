# ADR 1682: F-1597 registration: the person sees and follows what Claude reads

Status: **REGISTERED 2026-12-27, written before any code of F-1597 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1597-readings-in-windows.md` ([the brief](briefs/f1597-readings-in-windows.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 1; 450000

## The maintainer's words

"when I'm watching claude get specific numbers from specific points in the simulation i can't see it happening in the studio - I should be able to follow the probes it's placing".

## What was read

| Asked | Today |
|---|---|
| a reading is seen | `sample_field` (ADR 1543 D2) reads and leaves nothing behind; so does `rcfd project sample`. Only `place_probe` shows something |
| how a window hears of it | the Studio polls `read_feed`. The project's watcher leaves `.rcfd` out, and the journal has no upper size, so a reading belongs in neither |
| why it was read | `sample_field` has no `reason` |
| averages | the script of the case that was watched reads a result file and works out means over nine slabs of a cylinder: pressure, the square of the speed, the speed along the axis and its part against the flow. No answer of rcfd has these. The `mass_flow` and `mass_weighted_average` reports exist for patches, use the solver's own face flows and must be in the case before the run |
| code to reuse | `cut_plane` (`surfaces.rs`): the exact section in triangles, corners joined, each with its cell |
| a mesh window that has gone on to a run | refuses probes (ADR 1681 of F-1596, A7, on its own branch) |

## Design

The code goes on top of the branch of F-1596, `mesh-window-batch42`.

**D1, what is a reading.** A call of `sample_field` with `run`, of `rcfd project sample` with a run, and of `place_probe` when it places or moves a probe. Reading the probes of a window or a chart again (`window`) is none: they are on the screen already, and the Studio itself does so.

**D2, the record.** One file for each reading, `.rcfd/readings/<number>.json`: run, field, unit, snapshot, step, time, places with their values, reason, client, and the time of day. It is made new under the next free number, so two writers need no lock. The last 50 are kept, each of at most 64 KiB; outlines (D5) are thinned until they fit. They are no results: nothing else in rcfd reads them, and they may be deleted.

- It is written only in a project that has `.rcfd/windows`, after the values are known. Any failure is dropped: the answer is the same, and `kept: false` says so.
- A server started with `--read-only` and a folder that cannot be written make no record. `sample_field` stays a tool that reads, as `derive_picture`, which keeps a file too.
- When it is read it is untrusted: known keys only, finite numbers, the limits above, texts cut at 200 characters without control characters and shown as data. Anything else is no reading.

**D3, the answer** has one more key, `windows`: the open windows that show this run in a Studio that lives now. `[]` means that nobody sees it, and `open_window` helps. While the person follows (D7) it also has `followed: true`. No other key and no value changes.

**D4, the way to the window.** `read_feed` adds `readings`, the newest number, when it has changed since its last answer, as `grown` does. The Studio then calls `list_windows` with `readings: true`, which adds the readings of the runs its open windows show. That argument is for the Studio: it is described in `docs/mcp-tools.md` and not in the tool list. Without it the answer is that of today. A window of curves or of a run's progress does not change.

**D5, means over a section or a patch,** as values of the argument `line`:

- `{from, to, n, mean: "plane"}`, n from 2 to 50: at each place the section through it, square to the line. A plane can cut a port and a cylinder at once, so only the connected part nearest to the place counts; `parts` says how many there are. Given are its area, the area mean, the mass weighted mean, `rms`, the least and the greatest value, and the flow in the direction of the line and against it (`out`, `back`), in m³/s, and in kg/s when the density is known: the stored field `rho`, else a constant `fluid.density` of the run's case. The square of `rms` of `speed` gives the moving pressure. A place whose plane does not meet the mesh has none of them.
- `{patch}`: the whole patch: area, area mean, `rms`, least and greatest, from the cells behind its faces. Its flow and its mass weighted mean are given only when the run records such a report for the patch; the value is then the report's at that step, and its name stands with it. From the stored cells a wall would show a flow that is not there. A plane just inside gives an estimate for any opening.

Values are the stored ones of the cells, as in ADR 1543 D1, and so is the velocity: the flow through a section is an estimate and the answer says `from: "cells"`. The mass weighted mean is the sum of flow times value over the net flow, and is null when the net flow is below 1e-12 of the sum of its amounts, as `mass_weighted_average` in `stats.rs` has it. `history` with either is refused. No new formula for a patch report is written.

**D6, in the window.** Marks lie over the picture as those of probes do. The newest reading is stressed; the five before it fade in steps; all kept ones of the run stand in a list, newest first.

- A mark has the value with its unit; the reason is written once for the reading, or "no reason given". More than 8 places are dots, with labels at the least and the greatest. A line is drawn as a line, a section as its outline, lightly filled, a patch as that surface.
- Times are said as in ADR 1684: `at 2.13 ms`, `iteration 700`, in the run's one unit.
- **The clock.** A value belongs to the time it was read at and always says it. When the clock shows another time, the mark stays with "read at 2.13 ms". It is never given as the value of the time shown.
- **A mesh that moves**, by amendment 2 of ADR 1667: a point stays at its place in space, and the engine says when that place is outside the mesh at the time shown; the mark says it too. A patch is drawn where it is at the time shown. The outline of a section is drawn only at the time it was read; at others its label is left. A probe on a patch goes the way of that amendment.

**D7, following.** A switch in the window, "Follow readings", there as soon as there is a reading. It is the person's: it is kept in `.rcfd/stage.json`, set by the Studio through `rcfd project window-follow <dir> --on|--off`, off at first, and no tool has it. Claude sees `followed` missing and can propose it in words.

- With it on, every window of the run goes to a new reading in 400 ms (at once where the system asks for less motion). The direction of view stays unless a section would be seen within 30 degrees of its edge; then it turns by the least that is needed. A reading that is in the middle six tenths of the view and free is not moved to. Readings in quick succession: at most one move in 1.5 s, to the latest.
- Free means that nothing lies between eye and place. Objects that do are drawn at a quarter of their opacity until the next reading. This changes the page, not the scene.
- While the person holds the camera nothing moves, with the switch on too; marks and list go on. "Follow Claude" gives the camera back as today. A move of this kind is no touch and writes no file.
- Earlier and later buttons and the list step through the readings. Looking at an older one stops the moves until the person goes back to the newest.
- **Pin** makes a probe of a reading at a point: `rcfd project window-probe` with its place, field and run, as the person's act, with all its limits. Sections, patches and lines cannot be pinned; a line's places can, one by one.

**D8, a window of a mesh that has gone on to a run. Yes, a pinned probe can live there.** Readings show there as in any window of that run. A7 of ADR 1681 gives way to this:

- A probe is refused only while the window shows no run. Once it does, `place_probe` takes it, for a stored field of that run.
- It is kept without a `run`, so it follows the window to a newer run on the mesh. Nothing is written then, so its cell is found when it is read: by the place for a point, by the face as at the start for a patch, and never by a cell number of the other run. A probe without a place or field in the new run stays, has no value, and says so.
- If the scene goes back to showing the mesh, the probe has no value and says that no run is shown. Another scene of a mesh in the same window drops it, named in the answer, as ADR 1543 D4 does.

**D9, the command.** `rcfd project sample` leaves the same record and gives the same answer. New is `--reason <text>`, the option the other window commands have. `mean` and `patch` go through `--line`.

**D10, the tool list: 314 bytes more, one golden entry.** With the 98,705 spoken for it is 99,019 of 99,200. The exact text is under "Existing files that must change".

## Checks

"Hosted" is as in ADR 1533. R: `readings_f1597.rs`, through `rcfd-mcp` and `rcfd`. U: `readings-f1597.spec.ts`, unit. E: the same name, on the packaged Studio.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G1 (R) | points, a line, a section, a patch, a probe placed and moved: tool and command | one record each, whose values are those of the answer; tool and command equal but for client, number and time of day | acceptance 1; D1 | equal bits | none | code verification |
| G2 (R) | reading a window's probes or a chart; a probe placed unchanged | no record | D1 | 0 | none | code verification |
| G3 (R) | 120 readings, by two processes at once | none lost before the limit; at most 50 files, the newest; none over 64 KiB | D2 | as stated | none | code verification |
| G4 (R) | `--read-only`; a folder in the way of the record's; a project without windows | the values of a call that keeps it; no file made or changed | acceptance 4 | equal | none | code verification |
| G5 (R) | the time a record adds: 21 calls each way, 200 points, 50 records there | median at most 100 ms more | acceptance 4; my bound for hosted disks | 10 ms | 10 | code verification |
| G6 (R) | `windows`: none open, one of the run, one of another run, open without a Studio | `[]`, its name, `[]`, `[]` | acceptance 1 | equal | none | code verification |
| G7 (R) | sections of a box of hexahedra, u = (2, 0, 0), a field constant in each layer | area, means and flow by hand, 1e-12 relative | exact section; fewer than 1e3 operations | 1e-14 | 100 | code verification |
| G8 (R) | a section with flow both ways and a field, on 4 x 3 cells | `out`, `back`, both means and `rms` by hand, 1e-12 relative; the mean null when the net flow is 0 | D5 | 1e-14 | 100 | code verification |
| G9 (R) | a plane through two separate boxes; a place in the hole of a ring | the area of the nearer box alone, `parts` 2; the ring | D5 | 1e-12 relative | 100 | code verification |
| G10 (R) | a patch; with and without reports of its flow in a run | means by hand; flow equal to the report's line at that step, else null | D5 | equal | none | code verification |
| G11 (R) | wrong calls: `mean` of another word, n of 51, `patch` with `from`, `history`, an unknown patch | refused at the key with what is possible; no record | ADR 1533 | all | none | code verification |
| G12 (R) | written records: a foreign key, a number that is not finite, 65 KiB, a text of 201 characters with control characters, a cut file | none read but the text, cut; no failure of `list_windows` | D2 | all | none | code verification |
| G13 (R) | a mesh that moves: a point that is outside later, a patch, a section, at three times | as D6; the value and its time never change | acceptance 5 | all | none | code verification |
| G14 (R) | a mesh window: a probe before a run, on its run, then a newer run with another mesh of the same case, then one without the field | refused; the stored value; the value of the cell found by a search in the test; no value, in words. The file changes only by the first | D8 | equal | none | code verification |
| G15 (U) | which marks, labels and steps of fading for 0, 1, 8, 9, 200 places and 1, 6, 50 readings; the words with and without a reason, in time and steady | the table of D6 by hand | D6 | equal | none | code verification |
| G16 (U) | where the camera goes: in view, out of view, behind a body, a section on edge, two in 1 s, a held camera, an older reading looked at | as D7; the held one equal bit for bit | acceptance 2 | equal | none | code verification |
| G17 (E) | a window open, `sample_field` with a reason | marks, value, unit and reason in the page within 15 s, nobody having done anything; the camera has not moved | acceptance 1; the bound of the older window tests (ADR 1625 K5) | 1 s | 15 | code verification |
| G18 (E) | the switch on: a reading behind a body; then the person turns the camera and two more are made | the place in the middle six tenths and nothing opaque before it; after the touch the camera is the person's, bit for bit, and both readings are listed | acceptance 2 | as stated | none | code verification |
| G19 (E) | step back, pin | the older one stressed; a probe with that place and value; the journal says it was the person | acceptance 2 | equal | none | code verification |
| G20 (E) | a section and a patch; the clock moved away | their outline and surface; "read at" and the time in the run's unit | acceptance 3 and 5; ADR 1684 | as stated | none | code verification |
| G21 | the tool list | 314 bytes more, at most 99,200 | ADR 1599 S1 | 99,019 | 181 | unchanged default output |
| G22 | answers of `list_windows` without the new argument, window files, results | equal bytes to those before | rule 3 | equal | none | unchanged default output |
| G23 | existing tests but for the two lines below, clippy, fmt, type checks, `process_report.py --check` | pass | rules | pass | none | unchanged default output |

**Planted faults,** each a patch beside its test: the whole cut taken in place of the nearest part (G9); a record written by a read-only server (G4); a value given as that of the time shown (G15); a follow move while the camera is held (G16).

## Decision

`done` if G1 to G23 are met and every planted fault is caught; else `partial` with the misses named.

## Existing files that must change, with the maintainer's word

1. `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`, `sample_field`, and the same in the code. At the end of the description, 285 bytes with the space before it:

> line with mean: "plane" gives for each place the section square to the line, {patch: name} as line a whole patch: area, area and mass weighted mean, rms, least, greatest, flow out and back. windows names those that show the reading, with reason (a few plain words why); none open: [].

   and a property `"reason": {"type": "string"}`.

2. `crates/rcfd-mcp/tests/mesh_window_f1596.rs` of F-1596, lines 603 to 611, which expect the refusal of A7. They become:

```rust
    // ADR 1682 D8: the window shows a run, so it takes a probe
    let a = ok(&p.c.call(
        "place_probe",
        json!({"window": "flow", "probe": "a", "field": "p", "at": [0.05, 0.05, 0.05]}),
    ));
    assert!(a["value"].is_number(), "{a}");
```

Until then the code is written and these are left out.

## Not covered

Numbers that a script takes from result files without rcfd: nothing can show them. Arithmetic on fields beyond `rms`, and means over a volume. A section by curved surfaces. A reading as a report of the case (`monitor` of a probe does that). Readings in a window of curves. How it looks to a person, and the speed of 50 sections on a mesh of a million cells.

## Open question for the maintainer

May the two changes above be made? (a) Yes, exactly as written (recommended). (b) Only the second: people see readings, but Claude is not told of `reason` and of the means. (c) No: F-1597 cannot land with D8 and D10, and is cut down to the rest.

## Amendment 1 (2026-12-27, before any code): following is on at first

By the lead, who accepted this registration with this change, from the maintainer's words of 2026-12-24: "the user is automatically seeing the probes being placed the results being generated and can seek or claude can seek to a certain location ... but can be overwritten by the user". It takes the place of what D7 says of the switch; its rules for the moves stay.

- **On at first.** A new reading moves the view unless the person has done something against it.
- **Paused** in a window as soon as the person moves its camera or looks at an older reading there. A window the person has touched since it was opened is paused. One plain button, "Resume following", ends the pause and gives the camera back.
- **Switched off** by the person it stays off for the project, in `.rcfd/stage.json`, until they switch it on. Only that is written: no entry means on.
- **D3:** `followed` is always there when `windows` is not empty: `true` when at least one of these windows goes to the reading, `false` when all of them are paused or following is off. The engine knows of a pause by the held camera; looking at an older reading is known to the page only and does not count here.
- **G16** also: on without an entry; paused by a touch and by an older reading; resumed; off stays off in a new window.
- **G17** becomes: a window nobody has touched, then `sample_field` with a reason for a place out of view: marks, value, unit and reason in the page within 15 s, and the place in the middle six tenths. The same in a window the person has touched, and with following switched off: the marks are there and the camera is equal bit for bit.
- **G18** becomes: nothing is switched on; a reading behind a body, seen free. The person turns the camera and two more are made: the camera is the person's, bit for bit, and both are listed. After "Resume following" the view goes to the newest.
- **G6** also: `followed` in each of its cases, with the camera held and with following off.

The code comes in two parts. The first does not touch the windows: D2, D5, D9 and their checks. What needs `windows.rs`, `stage.rs` or the Studio follows on the branch of F-1596.

## Amendment 2 (2026-12-27, while the first part was written, before any run of the checks)

- **The density of D5** is `physics.rho`: in a case `fluid.density` names the kind of fluid, not a number. It is used where `fluid.density` is `constant`, without a second phase and not with the compressible solver, as the `mass_flow` report does; a case that sets none has 1.0 there.
- **D3, `kept`:** `kept: false` is said only in a project that has `.rcfd/windows`. In any other nothing was to be kept.
- **G9** uses one ring in place of two boxes: across its axis the plane cuts it in two separate rectangles, along it in rings.
- **`reason` of the tool** is read by the engine. The tool list refuses it until the text of D10 is approved, so G1 checks it through the command.
- **A third existing file must change,** found while writing: `apps/studio-web/capabilities/inventory.json`, line 209, the usage of `rcfd project sample` as its help gives it. At its end, after `[--max-points <n>]`, comes ` [--reason <text>]`. It changes a row and adds none, so it waits for the maintainer's word like the other two; until then the inventory check fails.

## Amendment 3 (2026-12-27, while the second part was written, before any run of the checks)

The maintainer approved the three changes of existing files on 2026-12-27 (points 54, 55 and 56), and they are made exactly as written above. What the code does otherwise than the design says, or more exactly:

- **D4.** `list_windows` gives the readings with each open window of a scene, for the runs that this window shows. The argument `readings` is not in the tool list, which has no room for it; the server takes it before it checks the others. The Studio asks for it only after `read_feed` has told of a reading, so an older engine is never asked. The first answer after a start also tells of those that are kept already, so they are listed again.
- **D8.** The run on which a probe of a mesh window was placed is kept beside it as `on`; answers leave that key out. On another run its cell is found in the mesh of the first snapshot. A window that shows no run yet has no time, so its probes have no value and no time, and `place_probe` is refused with that reason.
- **D3 in a read-only server** says `kept: false`, as ADR 1681 amendment 3 has it for pictures: the values are the same, and nobody is told that they were shown.
- **D7.** An old reading is not gone to when a window first sees any: only one of the last 30 s is. "Reset view" goes back to the camera of the scene and does not end the following. A place counts as free when no object is met on the way to it but in its last thousandth. While the view is still on its way, a new reading is always gone to.
- **A probe with a mark of its own** gets the reason of its reading beside it, and its value is not written twice. A probe made by "pin" is a placed probe, so it is a reading as well, with the reason "pinned by the person in the window".
- **G14 and D4** are one test in `readings_f1597.rs`; the switch of D7 has a second one through the command, `g16_the_switch_of_the_project`. That objects before a place are found and drawn faint needs a picture, so it is checked in G18 and not in G16.
- **Planted faults:** the one of G4 now takes the check for a read-only server out of `readings.rs`, since the server no longer has a switch of its own for it.
- **One more command** in the inventory: `rcfd project window-follow` with its options, and the option `--reason` of `rcfd project sample`. These rows are additions.

## Amendment 4 (2026-12-27, from the lead's reading of the code, before any run of the checks)

- **D2, a folder that is a link.** In a project that came from someone else `.rcfd` or `.rcfd/readings` can be a link or a junction to a folder outside it. Such a folder is not written, not emptied and not read: the rule for every path of a project (`resolve_in`) is asked first. The answer has its values and `kept: false`. **G12** has a row for both, `g12_a_folder_that_is_a_link_is_left_alone`, on both systems.
