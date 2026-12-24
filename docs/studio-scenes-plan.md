# Plan: simple scenes that Claude navigates, and the end of the self-navigated Studio

Status: PROPOSED 2026-12-24 by the lead, from the maintainer's idea of that day. Nothing here is built, retired or registered yet.
It continues [ADR 0803](adr/0803-the-studio-as-claudes-canvas-record.md) (the Studio as Claude's canvas).

## The idea

The maintainer, 2026-12-24: plan the deprecation of the self-navigated Studio and use simple screens with specific rendering
capabilities instead, such as a probe and a wing, or two probes on a 3D view that the user can rotate, zoom and pan with the
established camera controls, switching between flow and stress renderings, while Claude navigates between them.

In one sentence: **the person talks and looks, Claude chooses what is on the screen, and the engine computes every number.**

## Where we are

| Already there | Missing |
|---|---|
| `show_view`, `read_view`, `export_view`; a view is a checked JSON file (`rcfd-view` 1) | A view is up to 8 separate panels. Two probes cannot stand **in** the picture of a wing |
| Fields on the surface, cut plane, arrows, iso-surfaces, streamlines, von Mises stress, mesh, plots, monitors | Claude cannot set the camera, the colour range or the opacity, and there is no deformed shape |
| Camera: look, fly, orbit, pan, zoom, frame, reset (Unity's scheme) | The camera stays in the window: Claude cannot read where the person is looking |
| The engine samples points, lines and planes (`sample_line`, `sample_plane`) | No MCP tool for a point of a stored field, and no probe marker on the canvas |
| One-way: Claude shows | Nothing comes back: neither what the person clicked nor a picture of the 3D view (`render_field` draws 2D cases only) |
| ADR 0803 ended hand navigation on paper | The hand-operated pages are still there (F-981 partial, F-985 todo) |

## The design

### 1. One stage, one scene

The window shows one **scene** at a time. No menu, no tabs, no pages. A scene has four parts:

- **Objects**, each with a name Claude can address: a body or patch, a cut, streamlines, an iso-surface, a probe, a line of
  probes, the mesh, a label, a dimension.
- **Appearance** of each: field, colour range, opacity, edges, deformation scale.
- **Camera**, said by intent and worked out by the engine: "frame the leading edge from upstream", "look along the shaft",
  "both probes in view". Plain coordinates stay possible.
- **Reading strip**: the few numbers that belong to it (a probe's value, the lift), each with its provenance.

Example, "two probes on the wing, coloured by pressure":

```json
{"scene": 1, "run": "wing-12deg",
 "objects": {
  "wing": {"show": "surface", "patch": "wing", "field": "p"},
  "a": {"show": "probe", "at": {"on": "wing", "chord": 0.10, "span": 0.5}, "field": "p"},
  "b": {"show": "probe", "at": {"on": "wing", "chord": 0.70, "span": 0.5}, "field": "p"}},
 "camera": {"frame": ["wing", "a", "b"], "from": "upstream-above"},
 "beside": [{"plot": "p over time", "of": ["a", "b"]}]}
```

"Now show me the stress" changes only `wing.field`. The probes, the camera and the person's place in the picture stay.

### 2. Six kinds of screen, not an app

| Screen | For | Example |
|---|---|---|
| **Stage** | one 3D or 2D scene | a probe and a wing |
| **Stage and trace** | a scene with one plot beside it, sharing time and colours | two probes and their pressure over time |
| **Side by side** | two scenes, one shared camera, one shared colour range | 8 against 12 degrees; flow against stress |
| **Trace** | plots only | residuals, a fan curve |
| **Live** | a run or a mesh as it grows | "watch the run" |
| **Story** | an ordered list of scenes with a sentence each | "explain why the wing stalls"; exports as a page |

A new need becomes a new object or rendering in the same scene, not a new page.

### 3. The renderings

- **Flow:** surface field, cut, arrows, streamlines, iso-surface (all there). Later: wall-flow lines, animated particles.
- **Structure:** von Mises stress (there), other stress parts, displacement, **deformed shape with its scale always written in
  the picture**, vibration modes in motion.
- **Both at once:** pressure on the wetted side with stress in the solid, for coupled runs.
- **Mesh and quality:** there; becomes an object of the scene.

The engine publishes which renderings a run can give. Claude reads this list instead of guessing. A request that cannot be met is
refused with the reason and what is possible, for example "this run stored no velocity; pressure and shear are available".

### 4. The tools

| Tool | Does |
|---|---|
| `show_scene` | puts a scene on the stage (the successor of `show_view`, which keeps working) |
| `change_scene` | changes named parts only: a field, a probe, the camera |
| `list_renderings` | what this run can show: fields, patches, times, screens |
| `sample_field` | a value at points or along a line, with units, cell and snapshot |
| `look` | gives Claude a picture of what the person sees, 3D included |
| `read_stage` | the scene, the camera as the person left it, and what they pointed at last |
| `go_back` | the scene before; scenes are kept as numbered files, so any of them can be shown again |

They live in the MCP server, so any MCP client can drive the stage, not only Claude Code. Each has the same command on the command
line (G16): scriptable, recorded, testable without a model.

### 5. What makes it AI-native: the loop is closed

1. **Claude sees what it shows.** After a scene it calls `look` and checks: is the probe hidden, is the range washed out, is the
   wing cut off? A picture never replaces a number: values come from `sample_field`.
2. **Pointing is language.** A click on the wing puts a mark there, and "what is this?" is then a complete question: `read_stage`
   gives the place, the patch, the value and the time.
3. **The person's hands win.** Rotating, zooming and panning are always local and immediate. While the person moves the camera, and
   until they ask for something new, Claude does not move it. A wish of Claude's then appears as one small button, "Show me".
4. **Every change is visible as a change.** The camera glides, and a field fades over. Nothing jumps without a word on why.
5. **Honest pictures.** Side-by-side scenes share one colour range unless the scene says otherwise and shows it. The deformation
   scale, clipped ranges, interpolated values and unconverged runs are always marked (G6).
6. **Memory.** Scenes are part of the project's journal: "show me yesterday's picture with today's run" is one call.

### 6. What a person can still do without Claude

Few things, on purpose: open a project (it shows its last scene), move the camera, scrub time, point, go back and forward, **stop a
run**, choose light or dark, export the picture. Stopping a run must never depend on a model or a network. Keyboard and screen reader
reach all of these, and each scene has its description in words.

## Deprecation

| Part of the Studio today | Lines | What happens |
|---|---|---|
| Case editor (`case`) and settings (`settings`) | 4240 | go; Claude edits by `edit_case` and shows the difference. The guard for unsaved work stays until the editor is gone |
| Project home (`project`) | 2192 | shrinks to: open a folder, last scenes, running jobs |
| Run list and control (`runs`) | 2186 | becomes the live screen; Stop stays |
| Workspace and comparison (`workspace`) | 1828 | becomes stage, stage and trace, side by side |
| Command palette (`commands`) | 1396 | shrinks to the short list of section 6 |
| Undo and decisions (`history`), help (`help`) | 463 | decisions and undo stay as small cards; help goes, Claude explains |
| Field, plots, provenance, canvas, theme, primitives | about 10,000 | **stay**: this is what the scenes are made of |

Four steps, and nothing goes before its replacement is proven:

1. **Freeze.** No new features for the pages that go; only faults that lose data or crash.
2. **Beside each other.** Scenes arrive behind a setting; the pages stay.
3. **Scenes first.** A project opens on the stage; the old pages are reachable by one link and say that they will go.
4. **Remove.** Page by page, each in its own pull request. Every test that goes is listed by name with its reason **before**, and the
   maintainer approves the list. Undo, the unsaved-work guard, crash notices and process clean-up keep their tests.

A page may go when: everything it does is an MCP tool and a command, the ten tasks below work without it, and one release has shipped
with it marked as going.

## How we know that it works

Ten tasks, each scripted as MCP calls (repeatable, in every pull request) and also tried with Claude from a plain sentence:

1. Show the wing coloured by pressure, with a probe at the leading edge.
2. Put a second probe behind it and plot both over time.
3. Switch the same view from flow to stress; the camera must not move.
4. Compare two angles of attack side by side, with one colour range.
5. The person points somewhere: "what is this value, and why is it high?"
6. Show the deformed blade, ten times exaggerated, with the scale visible.
7. Watch a run live and stop it by hand.
8. Show the mesh at the blade tip and its worst cell.
9. Go back three scenes and export that one as a page.
10. Ask for something the run did not store; the answer names what is possible.

Limits to register before building, as proposals: a change of field on a stored scene visible within 200 ms for 1 million surface
triangles; camera at 60 frames a second there; a probe's value equal to `sample_field` in every digit shown; no camera movement by
Claude while the person holds it (0 in the test).

## The work, in order

| Step | Item | Gives |
|---|---|---|
| 1 | Scene format and `show_scene`, `change_scene`: named objects in one 3D view, camera and colour range by Claude | tasks 1 and 3 |
| 2 | `sample_field`, probe markers, stage and trace | task 2 |
| 3 | `look`, `read_stage`, pointing, "the person's hands win" | task 5, the closed loop |
| 4 | `list_renderings` and refusals that name the alternative | task 10 |
| 5 | Side by side with shared camera and range | task 4 |
| 6 | Deformed shape, stress parts, modes | task 6 |
| 7 | Live screen with Stop, mesh object | tasks 7 and 8 |
| 8 | Scene history, story, export of a scene | task 9 |
| 9 | Stage first; old pages marked | step 3 of the deprecation |
| 10 | Removal, page by page (takes in F-981 and F-985) | step 4 |

Steps 1 to 3 are the proof of the idea. If they do not feel right in the hand, we stop there, and nothing has been removed.

## Open Studio items under this plan

- **Go on:** F-447 and F-817 (speed of the drawing), F-821 and F-823 (Linux, macOS, CI), F-1301 (every cancel reaches the engine).
- **Taken in:** F-981, F-985, F-995, F-996.
- **To look at again before anyone works on them:** F-828 and F-974 (provenance, now per number on the stage), F-1239.

## Risks

- **Claude is wrong or not reachable.** Values come only from the engine, `look` checks the picture, and section 6 works without it.
- **A slow round trip through the model.** Camera, time and pointing are local; only a new scene waits for Claude.
- **The scene format grows into a second Studio.** Six screens and one object list are the limit; more needs a record.
- **Pictures leave the machine.** `look` sends a picture to the client's model. It is off until the person allows it for the project,
  and the stage shows when it was used.

## Decisions for the maintainer

1. The freeze of the hand-operated pages from now on. Recommended: yes.
2. What stays usable by hand: the list of section 6. Recommended: exactly that.
3. `look` needs the person's permission once per project. Recommended: yes.
