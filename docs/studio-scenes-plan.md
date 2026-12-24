# Plan: simple scenes that Claude navigates, and the end of the self-navigated Studio

Status: AGREED 2026-12-24 by the maintainer up to the proof (F-1421 to F-1423); the record is [ADR 1532](adr/1532-the-studio-as-windows-claude-opens-record.md).
It continues [ADR 0803](adr/0803-the-studio-as-claudes-canvas-record.md) (the Studio as Claude's canvas).

## The idea

The maintainer, 2026-12-24: plan the deprecation of the self-navigated Studio and use simple screens with specific rendering
capabilities instead, such as a probe and a wing, or two probes on a 3D view that the user can rotate, zoom and pan with the
established camera controls, switching between flow and stress renderings, while Claude navigates between them.

The maintainer, later the same day: Claude opens and closes windows with tools, each with a view chosen from what the person asked;
the person sees by themselves how probes are placed and results come in; either of them can seek to a place or a time, or replay the
whole result; Claude has full control of everything, and the person can override it and explore the results on their own.

In one sentence: **the person asks and looks, Claude opens the right windows and moves through them, the person can take over at any
moment, and the engine computes every number.**

## Where we are

| Already there | Missing |
|---|---|
| `show_view`, `read_view`, `export_view`; a view is a checked JSON file (`rcfd-view` 1) | A view is up to 8 separate panels. Two probes cannot stand **in** the picture of a wing |
| Fields on the surface, cut plane, arrows, iso-surfaces, streamlines, von Mises stress, mesh, plots, monitors | Claude cannot set the camera, the colour range or the opacity, and there is no deformed shape |
| Replay, speed, time line, "follow live" in the time panel | Only the mouse can use them; no tool seeks or plays |
| One Studio window | Claude cannot open a second one or close one |
| Camera: look, fly, orbit, pan, zoom, frame, reset (Unity's scheme) | The camera stays in the window: Claude cannot read where the person is looking |
| The engine samples points, lines and planes (`sample_line`, `sample_plane`) | No MCP tool for a point of a stored field, and no probe marker on the canvas |
| One-way: Claude shows | Nothing comes back: neither what the person clicked nor a picture of the 3D view (`render_field` draws 2D cases only) |
| ADR 0803 ended hand navigation on paper | The hand-operated pages are still there (F-981 partial, F-985 todo) |

## The design

### 1. Windows that Claude opens, one scene in each

There is no main screen with menus. Claude opens a **window** for a purpose, gives it a name, a size and a place, and closes it when
it has served. Each window shows one **scene**. A scene has four parts:

- **Objects**, each with a name Claude can address: a body or patch, a cut, streamlines, an iso-surface, a probe, a line of
  probes, the mesh, a label, a dimension.
- **Appearance** of each: field, colour range, opacity, edges, deformation scale.
- **Camera**, said by intent and worked out by the engine: "frame the leading edge from upstream", "look along the shaft",
  "both probes in view". Plain coordinates stay possible.
- **Reading strip**: the few numbers that belong to it (a probe's value, the lift), each with its provenance.

Example, "put two probes on the wing and show me the pressure":

```json
{"window": "wing", "place": "left", "run": "wing-12deg",
 "objects": {
  "wing": {"show": "surface", "patch": "wing", "field": "p"},
  "a": {"show": "probe", "at": {"on": "wing", "chord": 0.10, "span": 0.5}, "field": "p"},
  "b": {"show": "probe", "at": {"on": "wing", "chord": 0.70, "span": 0.5}, "field": "p"}},
 "camera": {"frame": ["wing", "a", "b"], "from": "upstream-above"},
 "clock": "main"}
```

"Now show me the stress" changes only `wing.field`. The probes, the camera and the person's place in the picture stay.

Rules that keep windows from becoming clutter: at most four at a time; a new question reuses a window that fits before it opens
another; Claude closes only windows that it opened and that the person has not pinned; a closed window can be brought back with its
scene. A window never takes the keyboard away from what the person is typing.

### 1a. The person sees it happen

Nothing appears finished out of nowhere. Each step is drawn the moment the engine has done it:

1. The window opens on the body, and the camera glides to the place.
2. The probes land one after the other, each with its name and its value.
3. While the run computes, the field, the curves and the probe values grow by themselves ("follow live").
4. At the end the window says so and offers the replay.

The engine's change feed (ADR 0188) drives this, so the window is right even if Claude is busy or gone.

### 1b. One clock, moved by either of them

Windows with the same `clock` share the time: the 3D picture, the curves and the probe values always show the same moment. Claude
and the person use the same few actions:

| Action | Example |
|---|---|
| Seek to a time or an event | "0.35 s", "the last step", "where the lift is largest", "when the residual jumped" |
| Seek to a place | "the hottest point", "the blade tip", "probe b", "the worst cell" |
| Play, pause, speed, loop, range | "replay the whole run in ten seconds", "only the last turn, in a loop" |
| Follow live | the newest result as it is written |

The engine finds events and extreme values; neither the model nor the picture guesses them. A replay shows the stored moments; if it
fills in between them, the window says so.

### 1c. Claude has full control, and the person can always take over

Camera, clock, selection and window are four separate **controls**. Claude may move all of them. When the person touches one:

- it is theirs **at once**, in the same frame; a glide or a replay of Claude's stops there;
- only that control changes hands: who turns the camera still sees Claude's replay run on;
- Claude is told ("the person holds the camera") and no longer moves it by itself; what it would have shown appears as one small
  "Follow Claude" button;
- it goes back to Claude when the person presses that button or asks for something that needs it ("show me the tip").

So "full control" and "can be overridden" do not fight: Claude leads, the hand on the mouse wins, and one press or one sentence gives
the lead back.

### 2. Six kinds of window, not an app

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
| `open_window` | opens a named window with a scene, a kind and a place; reuses it if it is there |
| `close_window`, `list_windows`, `arrange_windows` | closes, lists, puts side by side |
| `change_scene` | changes named parts only: a field, a probe, the camera; `show_view` keeps working |
| `place_probe` | puts a probe into a scene, **and** as a monitor into the case if it is to record during a run |
| `seek` | to a time, an event, a place or an object |
| `play` | replay with range, speed and loop; pause; follow live |
| `list_renderings` | what this run can show: fields, patches, times, windows |
| `sample_field` | a value at points or along a line, with units, cell and snapshot |
| `look` | gives Claude a picture of what the person sees, 3D included |
| `read_stage` | windows, scenes, clock, who holds which control, and what the person pointed at last |
| `go_back` | the scene before; scenes are kept as numbered files, so any of them can be shown again |

They live in the MCP server, so any MCP client can drive the stage, not only Claude Code. Each has the same command on the command
line (G16): scriptable, recorded, testable without a model.

### 5. What makes it AI-native: the loop is closed

1. **Claude sees what it shows.** After opening a window it calls `look` and checks: is the probe hidden, is the range washed out, is the
   wing cut off? A picture never replaces a number: values come from `sample_field`.
2. **Pointing is language.** A click on the wing puts a mark there, and "what is this?" is then a complete question: `read_stage`
   gives the place, the patch, the value and the time.
3. **The person's hands win**, by the rule of 1c.
4. **Every change is visible as a change.** The camera glides, and a field fades over. Nothing jumps without a word on why.
5. **Honest pictures.** Side-by-side scenes share one colour range unless the scene says otherwise and shows it. The deformation
   scale, clipped ranges, interpolated values and unconverged runs are always marked (G6).
6. **Memory.** Scenes are part of the project's journal: "show me yesterday's picture with today's run" is one call.

### 6. What a person can still do without Claude

Explore everything that is shown: camera, time, replay, speed, pointing, reading a value anywhere, moving a probe, changing the field
or the cut of a scene, going back and forward, pinning and closing windows. And the few things that must never depend on a model: open
a project (it shows its last windows), **stop a run**, choose light or dark, export the picture. What is *not* there by hand is setting
up a case. Keyboard and screen reader
reach all of these, and each scene has its description in words.

## Deprecation

| Part of the Studio today | Lines | What happens |
|---|---|---|
| Case editor (`case`) and settings (`settings`) | 4240 | go; Claude edits by `edit_case` and shows the difference. The guard for unsaved work stays until the editor is gone |
| Project home (`project`) | 2192 | shrinks to: open a folder, last windows, running jobs |
| Run list and control (`runs`) | 2186 | becomes the live window; Stop stays |
| Workspace and comparison (`workspace`) | 1828 | the time panel moves into the windows as their shared clock; the page goes |
| Command palette (`commands`) | 1396 | shrinks to the short list of section 6 |
| Undo and decisions (`history`), help (`help`) | 463 | decisions and undo stay as small cards; help goes, Claude explains |
| Field, plots, provenance, canvas, theme, primitives | about 10,000 | **stay**: this is what the scenes are made of |

Four steps, and nothing goes before its replacement is proven:

1. **Freeze.** No new features for the pages that go; only faults that lose data or crash.
2. **Beside each other.** Scenes arrive behind a setting; the pages stay.
3. **Windows first.** A project opens with its last windows; the old pages are reachable by one link and say that they will go.
4. **Remove.** Page by page, each in its own pull request. Every test that goes is listed by name with its reason **before**, and the
   maintainer approves the list. Undo, the unsaved-work guard, crash notices and process clean-up keep their tests.

A page may go when: everything it does is an MCP tool and a command, the ten tasks below work without it, and one release has shipped
with it marked as going.

## How we know that it works

Ten tasks, each scripted as MCP calls (repeatable, in every pull request) and also tried with Claude from a plain sentence:

1. Show the wing coloured by pressure, with a probe at the leading edge; the person sees the probe land.
2. Put a second probe behind it and open a window beside it with both over time, on one clock.
3. Switch the same view from flow to stress; the camera must not move.
4. Compare two angles of attack side by side, with one colour range and one camera.
5. The person points somewhere: "what is this value, and why is it high?"
6. Show the deformed blade, ten times exaggerated, with the scale visible.
7. Start a run, watch the results grow, and stop it by hand.
8. "Replay the whole thing, then go to where the lift is largest." During the replay the person turns the camera: the replay runs on,
   the camera stays theirs, and "Follow Claude" gives it back.
9. Go back three scenes, export that one as a page, and close every window but one.
10. Ask for something the run did not store; the answer names what is possible.

Limits to register before building, as proposals: a change of field on a stored scene visible within 200 ms for 1 million surface
triangles; camera at 60 frames a second there; a probe's value equal to `sample_field` in every digit shown; a
touched control obeys the person in the next frame, and Claude moves it 0 times while they hold it; all windows of one clock show the
same snapshot in every frame checked.

## The work, in order

| Step | Item | Gives |
|---|---|---|
| 1 | `open_window`, `close_window`, scene format, `change_scene`: named objects, camera and colour range by Claude | tasks 1 and 3 |
| 2 | `sample_field`, `place_probe`, probes landing live, a curve window beside it | task 2 |
| 3 | Shared clock, `seek`, `play`; the four controls and "Follow Claude" | tasks 7 and 8 |
| 4 | `look`, `read_stage`, pointing | task 5, the closed loop |
| 5 | `list_renderings` and refusals that name the alternative | task 10 |
| 6 | Side by side with shared camera and range; arranging windows | task 4 |
| 7 | Deformed shape, stress parts, modes, mesh object | task 6 |
| 8 | Scene history, story, export of a scene | task 9 |
| 9 | Windows first; old pages marked | step 3 of the deprecation |
| 10 | Removal, page by page (takes in F-981 and F-985) | step 4 |

Steps 1 to 3 are the proof of the idea. If they do not feel right in the hand, we stop there, and nothing has been removed.

## Open Studio items under this plan

- **Go on:** F-447 and F-817 (speed of the drawing), F-821 and F-823 (Linux, macOS, CI), F-1301 (every cancel reaches the engine).
- **Taken in:** F-981, F-985, F-995, F-996.
- **To look at again before anyone works on them:** F-828 and F-974 (provenance, now per number on the stage), F-1239.

## Risks

- **Claude is wrong or not reachable.** Values come only from the engine, `look` checks the picture, and section 6 works without it.
- **A slow round trip through the model.** Camera, time, replay and pointing are local; only a new window or scene waits for Claude.
- **Graphics memory.** Every window with a 3D picture needs its own share; hence four at most, and hidden ones stop drawing.
- **Too few stored moments.** A replay is only as smooth as what the run stored. Claude sets the storing interval when it starts a run
  that will be watched, and says what it costs on disk.
- **The scene format grows into a second Studio.** Six windows and one object list are the limit; more needs a record.
- **Pictures leave the machine.** `look` sends a picture to the client's model. It is off until the person allows it for the project,
  and the stage shows when it was used.

## Decisions for the maintainer

1. The freeze of the hand-operated pages from now on. Recommended: yes.
2. By hand a person explores everything that is shown and can stop runs; setting up a case goes through Claude (section 6). Follows
   from the direction above; to be confirmed.
3. `look` needs the person's permission once per project. Recommended: yes.
