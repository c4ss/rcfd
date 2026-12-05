# ADR 1052: F-1150 registration: the two field views of a following panel share one camera and its controls

Status: **REGISTERED 2026-12-05, written before any code of F-1150 was committed and before any run of its checks.**
What was done before this text: reading (below); set-up S1, the release build of the four engine programs at the base,
unchanged, into the scratch target (exit 0), and `cargo build --release -p rcfd-api --example f447_bench` (exit 0, for
the field view's own specs of L1); `npm ci` in `apps/studio-web`; S2 `npm run build` and S3 `npm run package:dir` at the
base (each exit 0; they are run again on the code commit, below); a dry run of the live run's fixture (finding 5; not a
check); at the base, to test the commands' spelling, `python scripts/fmt_check.py rcfd-mcp` (exit 0), `cargo clippy -p
rcfd-mcp --all-targets -- -D warnings` (exit 0), `python scripts/roadmap_proposals.py check --help` and `python
scripts/process_report.py --help`; and a draft of the Studio change and of both specs in the working tree, uncommitted,
type-checked with `npm run typecheck` (exit 0) and with each of the four mutations M1 to M4 applied by the scratch script
`mutate.py` with its guard (`npx tsc --noEmit` and `npx tsc --noEmit -p tsconfig.test.json`, each exit 0, the files
restored after each). No check of this registration was run, and no Studio was started. Results go in addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1150-following-views-share-camera.md` ([the brief](briefs/f1150-following-views-share-camera.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1150-following-views-share-camera`, at the brief's commit d348386a (`d348386aee22693e39ca63a741e30242007ee7c5`), the
base of every comparison below. Scratch folder `E:/projects/cfd/w49i-work/f1150-following-views-share-camera-scratch`.

## The item

The acceptance of F-1150 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A following panel's shown and hidden field views (ADR 1049) share one camera: a user's orbit, pan or zoom of a live panel is kept across every swap to a newer snapshot, shown by an e2e test that moves the camera during a live run and reads it after a registered number of swaps; panels of finished runs and every default unchanged.

Clauses: **c1** a following panel's shown and hidden field views share one camera: a user's orbit, pan or zoom of a
live panel is kept across every swap to a newer snapshot; **c2** shown by an e2e test that moves the camera during a
live run and reads it after a registered number of swaps; **c3** panels of finished runs and every default unchanged.
It comes from question 2, option (b), of
[ADR 1049](1049-f1148-registration-a-following-panel-finishes-its-picture-before-it-moves.md), entered by the lead on
the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

"A following panel" is read as ADR 1049 reads it: a `field` or `picture` panel naming a run and no snapshot
(`RunFieldPanel` of `Canvas.tsx`), the panel that holds two field views while its run is live. "Its controls" (the
title) is read as the controls of the camera: the pointer and keys of the view, Reset view, face on and frame, which
all act through the camera and so act on the shared one. The derived-picture and range controls of each view are not
the camera's (question 1).

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; ADR 1049 in full (its design D1
to D3, checks, mutations, addenda 1 and 2). Of the Studio at the base: `src/renderer/canvas/Canvas.tsx` (the header,
`useFollowedStore`, `CaseFieldPanel`, `RunFieldPanel`, `nextPair`, lines 1 to 90 and 288 to 412); of
`src/renderer/field/FieldCanvas.tsx` the header, `FieldCanvasApi`, `FieldCanvasProps` and the `Scene` (lines 1 to 140,
226 to 610, 740 to 860, 895 to 938: the camera's controller, its `apply`, the input effect, the surface effect, the
resize effect and the keyboard and reset of the API); of `src/renderer/field/camera.ts` the header and `ViewCamera`
(lines 1 to 25, 150 to 370: its state, `setDomain`, `reset`, `frame`, `look`, `orbit`, `fly`, `pan`, `dollyTo`,
`wheel`, `zoom`, `setPivot`) and `cameraAttributes`; of `src/renderer/field/FieldViewport.tsx` its header, props and
signature (lines 1 to 175), the key and reset handlers (lines 625 to 700) and the frame and its `FieldCanvas` (lines 780
to 870); `src/renderer/canvas/canvas.css` lines 1 to 60 and of `src/renderer/field/field.css` lines 1 to 75; the
keydown handlers of `commands/PaletteHost.tsx`, `provenance/registry.ts` and `history/UndoControls.tsx`; the tsconfig
files; `tests/support/f447.ts` (how the field specs find `f447_bench`), of `tests/support/runner.ts` `endAll` and
`endProjectRunner`, and `playwright.config.ts`.

Rule 2, every existing canvas and field view spec and test: in full `canvas-f1148.spec.ts`, `canvas-f1146.spec.ts`,
`canvas-f1008.spec.ts`, `canvas-f976.spec.ts`, `canvas-f984.spec.ts`, `canvas-f977.spec.ts`, `canvas-f978.spec.ts`,
`canvas-f979.spec.ts`, `canvas-f986.spec.ts` (its client class as in the others), `export-view-f980.spec.ts`,
`tests/e2e/field.spec.ts` and `tests/unit/canvas-f984.spec.ts`; the differences of `canvas-f979-a1.spec.ts`,
`canvas-f986-a1.spec.ts`, `canvas-f986-a2.spec.ts` and `export-view-f996.spec.ts` from the file each copies; of
`structural-run-f990.spec.ts` every line but its client class; of `tests/e2e/field-derived.spec.ts` its head and the
line of every test and key it presses; of the unit specs `canvas-f979`, `field-camera`, `field-colormap`,
`field-derived`, `field-surface-values` and `field-surface` their imports and every source file they read
(`field-derived` requires `FieldCanvas.tsx` to contain its shader mask line; `field-colormap` scans `field.css` and
`field-dev.css`). A search of the specs for `camera`, `fv-frame` and `FieldViewport` found the files above and specs of
the workspace, comparison and shell whose field views are given no shared camera. Bytes read: about 420 000.

What the reading shows, before any code:

1. **Where the camera is.** `FieldCanvas`'s `Scene` makes its own controller (`new ViewCamera`, `camera.ts`) and holds
   whether the user moved it (`userMoved`). Every move goes through it: the pointer and the wheel (the input effect's
   `changed`), the double-click (`setPivot`), and the keys, frame, face on and reset of the API. `apply` puts its state
   on the three.js camera and writes it on the canvas as `data-camera`, `data-camera-eye`, `-forward`, `-up`, `-pivot`,
   `-zoom` and `-moved` (`cameraAttributes`, six significant digits). So the camera the brief puts in "FieldViewport.tsx's
   camera" lives in `FieldCanvas.tsx`, which `FieldViewport` draws; a shared camera has to reach it there.
2. **Why the camera resets at a swap.** A following panel's two views (ADR 1049 D1) each have their own controller;
   at a swap the other view is shown, framed to the domain unless it was itself moved (ADR 1049, not covered). The
   shown view is never moved (D1), so a move of it is kept until the swap and lost at it.
3. **What the user's pose is.** The state a move changes is the eye, the orientation, the pivot and, orthographic, the
   view's height; the aspect is the canvas's own (the resize effect sets it), and the field of view is fixed. A pose
   copied from one controller to another of the same domain gives the second the same picture at its own aspect, and
   the same `data-camera-*` text (the zoom attribute is the orthographic height, or the pivot's depth, which follows
   from the eye, pivot and orientation).
4. **The cavity is 2D.** The quick-start cavity is one cell thick: its view is orthographic and pans and zooms only
   (ADR 0801 Addendum 22, `camera.ts` header); an orbit does nothing there. An e2e test on the live cavity moves the
   camera by a pan and a zoom; the orbit's part of the pose (the orientation) is checked without a window (U1).
5. **Dry run of the live run (not a check).** `cases/cavity-re100.toml` of a scratch copy of quick-start through
   `rcfd-mcp --project` with `start_run {max_steps: 4000, set: [mesh.nx=64, mesh.ny=64, output.store_interval=5,
   solver.max_iterations=4000, solver.tolerance_u=1e-12, solver.tolerance_p=1e-12]}`: `finished` after 17.5 s with 800
   snapshots (the last index 799, step 4000), the slice of p at y = 0.5 of the last 256 triangles; its runner shut down
   after. ADR 1049 measured 11.6 snapshots written per picture drawn and 31 pictures over a 7.6 s run (about 4 a
   second), so a panel of this run swaps its views about 40 times in the 10 s or more left after a move made a few
   seconds into it.
6. **What the existing specs read.** No existing spec moves the camera of a canvas panel; `field.spec.ts` moves the
   camera of a field view at `#/dev/field`, which is given no shared camera. `canvas-f984` E3 requires `Canvas.tsx` to
   name no colour; `field-derived` (unit) requires `FieldCanvas.tsx` to keep its shader mask line.

## Design

### D1. The shared camera (`src/renderer/field/sharedCamera.ts`, new)

A `SharedCamera` holds a pose (finding 3: eye, orientation, pivot, height), or none when no view sharing it was moved
by the user since the last reset, and a set of followers. `publish(view, moved)` sets the pose from that view's
controller (none when not moved) and tells every follower which controller published; `adopt(view)` puts the pose on a
controller and says whether there was one; `follow(f)` adds a follower until the returned function is called. Pure, with
no three.js, DOM or React, as `camera.ts` is.

### D2. The field canvas shares it (`src/renderer/field/FieldCanvas.tsx`)

An optional prop `shared`. Given one, the `Scene`: publishes after every move or reset the user makes in it (the
pointer and wheel, the double-click, the keys, frame, face on, reset), once its surface has set its domain; follows the
others' publications (adopts the pose and is then moved, or with none resets and is not moved; then `apply`); and where
its surface sets its domain, adopts the pose there is (moved) or is framed as before (not moved). Not given one (every
field view outside `RunFieldPanel`), nothing of this runs and the view draws and moves as before. The camera's state
lives in this file (finding 1); it is outside the brief's literal list of owned files, which names the shared camera
prop of `FieldViewport.tsx`: taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

### D3. The field viewport passes it (`src/renderer/field/FieldViewport.tsx`)

An optional prop `camera`, given to its `FieldCanvas` as `shared`. Nothing else of the view changes.

### D4. The following panel's two views share one (`src/renderer/canvas/Canvas.tsx`)

`RunFieldPanel` makes one `SharedCamera` per run (`useMemo` on the run) and gives it to both its field views. A
finished run's panel holds one view (ADR 1049 D1): it has a shared camera with no other view, so a move of it is
published to nobody, and its surface sets its domain before any move of it, with no pose. `FieldPanel` (a snapshot
named), `CaseFieldPanel` (`field {case}`, the work of F-1149) and every other panel are not changed. The edit of
`Canvas.tsx` is the import, the one line that makes the camera, the prop on the two `FieldViewport`s and four lines of
the header comment.

The canvas computes nothing (G16, G23): the pose is the user's, every picture the engine's.

## Checks (rule 14)

The new spec `apps/studio-web/tests/e2e/canvas-f1150.spec.ts`, one test "S1, E1 to E3: ...", on a copy of
`example-projects/quick-start` open in the packaged Studio at 1440 by 900, the test the MCP client (it spawns
`rcfd-mcp --project`). FIXED is `r-20261028T152641-f8c2` (a finished run of `cases/cavity-re100.toml`, 25 snapshots).
The live run L is `start_run {case: cases/cavity-re100.toml, max_steps: 4000, set: ["mesh.nx=64", "mesh.ny=64",
"output.store_interval=5", "solver.max_iterations=4000", "solver.tolerance_u=1e-12", "solver.tolerance_p=1e-12"],
reason}` (finding 5). Once the test sees L's first snapshot in the store it calls `show_view` of `{version: 1, title,
layout: {columns: 3}, panels: [0 picture {run L, field p, picture slice, axis y, at 0.5}, 1 field {run L, field p}, 2
picture {run FIXED, the same slice}, 3 field {run FIXED, field p}, 4 field {run L, field p, snapshot 0}]}`, and the
client waits for L's end (`wait_run`) meanwhile. From the view's showing to the end the five panels are read every 50
ms, all five in one read of the page (a sample): of each panel its first `.fv-frame` (the shown view, ADR 1049 D1) with
`data-ready`, `data-snapshot` and `data-slice`, the `data-camera`, `-eye`, `-forward`, `-up`, `-pivot` and `-zoom` of
its canvas as one text (the camera) and its `data-camera-moved`, and the number of field views of the panel. A panel is
drawn in a sample when its frame has `data-ready`, `data-snapshot` and a camera, and for panels 0 and 2 `data-slice`.
Once panels 0 and 1 are drawn and each holds two field views as direct children, the test moves panel 0's camera with
the pointer at the centre of its shown frame (`mouse.wheel(0, -300)`, a zoom; then the middle button held and moved by
40 and 25 pixels in 4 steps, a pan) and then panel 1's from the keyboard in its focused shown frame (`+`, `+`,
`ArrowRight`, `ArrowUp`: two zooms and two pans); for each it reads the panel just before and just after the move.
After the client reads L's end, the test waits (60 s at most, not a limit) until panels 0 and 1 show L's last snapshot
drawn, and takes that as the last sample (the end).

The unit spec `apps/studio-web/tests/unit/canvas-f1150.spec.ts` (U1) has two controllers of the box of
`tests/unit/field-camera.spec.ts` (6 by 5 by 4) with aspects 1.6 and 1.0, the second following the first as D2 makes it
follow, and the same for the 2D case of that spec (1 by 1 by 0.01, thin z) with aspects 1.4 and 0.9.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | c2 | e2e: each move of panels 0 and 1 | made while L runs (before the client read its end, and with fewer snapshots in the store than at the end) and while its panel holds two field views (before and after); the camera after it moved (`data-camera-moved` true) and not the camera before it; a miss means E1 and E2 are not decided and the item is partial | F-1150 acceptance ("moves the camera during a live run"); ADR 1049 D1 (the second view exists while the run is live) | as stated | exact | code verification |
| E1 | c1 | e2e: panels 0 and 1, every drawn sample after its move | 0 samples whose shown view has a camera other than the one read just after the move, or not moved, in each panel; at least 1 drawn sample after the move | F-1150 acceptance ("kept across every swap to a newer snapshot") | 0 | exact | code verification |
| E2 | c2 | e2e: panels 0 and 1, the snapshots shown after the one shown at the move, before the client read L's end; and the end sample | at least 5 distinct snapshots each (each a swap of the two views: the shown view is never moved, ADR 1049 D1); at the end each at L's last snapshot with the camera of E1, moved | F-1150 acceptance ("after a registered number of swaps": the number is this registration's, 5, more than twice the 2 snapshots between first and last that ADR 1049 E3 and ADR 1043 E3 asked of a following panel) | 40 | 0.125 | code verification |
| E3 | c3 | e2e: panels 2 and 3 (FIXED, no snapshot) and 4 (L, snapshot 0), every sample in which the panel's frame has `data-ready` | 0 samples with the camera moved, with other than one field view as a direct child, or at another snapshot than FIXED's last (panels 2 and 3) or 0 (panel 4); at least 1 such sample each | F-1150 acceptance ("panels of finished runs ... unchanged"); ADR 1049 E6 (one field view, a direct child) | 0 | exact | unchanged default output |
| U1 | c1 | unit: `canvas-f1150.spec.ts`, three tests | 3D: after an orbit (120, -40 pixels), a pan (30, 20 of 600) and a wheel (-300 at 0.1, -0.2) of the first, published, the second's eye, orientation, pivot and height equal to the first's and its `cameraAttributes` equal, its aspect kept, not its framed start; a reset published: the second equal to a fresh framed controller of its aspect; 2D: after a pan, a zoom and a wheel, the same; a controller whose domain is set later adopts the pose, with none it is framed; an ended follower is not told | F-1150 acceptance ("a user's orbit, pan or zoom", the orbit's orientation, which the 2D cavity of E1 cannot move: finding 4) | exact equality | exact | code verification |
| L1 | c3 | unedited existing specs on the branch's packaged Studio: `canvas-f976`, `canvas-f977`, `canvas-f978`, `canvas-f984`, `canvas-f986-a2`, `canvas-f1008`, `canvas-f1146`, `canvas-f1148`, `export-view-f980`, `structural-run-f990`, `field`, `field-derived` in one `npx playwright test ... --project=electron`; and `tests/unit/canvas-f979.spec.ts`, `canvas-f984`, `field-camera`, `field-colormap`, `field-derived`, `field-surface-values`, `field-surface` in one `npx playwright test ... --project=unit` | pass (the skips of their own `test.skip` lines as written) | rule 2; rule 3 | pass | exact | unchanged default output |
| L2 | c3 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the brief (the defaults' bits) | pass | exact | unchanged default output |
| L3 | c3 | `git diff --name-only d348386aee22693e39ca63a741e30242007ee7c5 <head>` | only `Canvas.tsx`, `FieldViewport.tsx`, `FieldCanvas.tsx`, the new `sharedCamera.ts`, the new e2e spec and its mutation patch, the new unit spec, this ADR and `docs/roadmap/proposals/1052-F-1150.json`: no engine file, golden, `baseline_hashes.rs`, existing test, `docs/roadmap.json`, ledger or index | the brief's list of owned files (D2: `FieldCanvas.tsx`, `sharedCamera.ts` and the unit spec added on the standing instruction); rule 3 | as stated | exact | unchanged default output |
| L4 | - | S2 and S3 (below); `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at d348386aee22693e39ca63a741e30242007ee7c5 --start 1151 docs/roadmap/proposals/1052-F-1150.json`; `git apply --check` of the committed patch | exit 0 each | rule 7; rule 9; rule 16 | pass | exact | code verification |

The margin is the limit divided by the estimate (rule 14): below 1 for a lower limit means the estimate meets it. S1 is
a check of the set-up: if it misses, E1 and E2 are recorded as not decided and the decision is partial.

### Set-up (each step once, in this order, every shell with `CARGO_TARGET_DIR` the scratch target `E:\projects\cfd\w49i-work\f1150-following-views-share-camera-scratch\target`, `CARGO_BUILD_JOBS=8`, `TMP` and `TEMP` the scratch folder's `tmp`)

S1 `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace` and `cargo build --release -p
rcfd-api --example f447_bench`: done before this text at the base (exit 0); no crate is changed by this work, so those
are the binaries of every run. On the code commit, in `apps/studio-web`: S2 `npm run build` (the three `tsc --noEmit`
of `typecheck`, then vite and tsc); S3 `npm run package:dir`. Then, in `apps/studio-web`: S1 and E1 to E3 as one run of
`npx playwright test tests/e2e/canvas-f1150.spec.ts --project=electron`; U1 as one run of `npx playwright test
tests/unit/canvas-f1150.spec.ts --project=unit`; then L1's two runs; then L2, L3 and the rest of L4. No crate is touched,
so `cargo fmt`, `cargo clippy` and `--lib` of the crates touched are the empty set (L3 shows it; the step-0 runs of
`scripts/fmt_check.py rcfd-mcp` and clippy of `rcfd-mcp` were to test the commands). The Studio has no formatter; its
typecheck is in S2 and is run before each commit. `python scripts/process_report.py --check` is run last and its result
reported (rule 7). Each registered run is made once.

### Negative controls and mutations (rule 16)

Controls inside the rows: E3 (panels of a finished run and naming a snapshot are not moved by the moves of the others),
S1 (the move changed the camera). M1 is also the negative control of the base: the views of F-1148, each with its own
camera. Mutations, on a scratch copy of the code commit (`git archive`, its own `npm ci`; for each, the mutation applied
by the scratch script `mutate.py`, which requires the original text once and checks the mutated text is there after,
then a fresh `npm run build`, `npm run package:dir` and the spec alone, with the engine of the scratch target), each run
once, the files restored after each:

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| M1 | `RunFieldPanel` makes no shared camera (`useMemo(() => (run === '' ? new SharedCamera() : undefined), [run])`; no panel's run is empty): each view keeps its own, as at the base | the views of panels 0 to 3 | E1 (after the first swap of panel 0 or 1 the shown view is framed, not moved) |
| M2 | `publish` tells no follower (`[...this.followers].slice(0, 0)`) | the hidden views of panels 0 and 1, made before the moves | E1 (the view shown at a swap has its own camera) |
| M3 | one shared camera for every following panel (`(globalThis as unknown as { f1150?: SharedCamera }).f1150 ??= new SharedCamera()`) | panels 0 to 3 (panel 4 has none) | E3 (panels 2 and 3 take the moves of panels 0 and 1); E1 (panel 0 takes panel 1's move) |
| M4 | `adopt` keeps the view's own orientation (`view.rot = view.rot`) | the orientation of a following view, which the 2D cavity of the e2e never turns | U1 (the 3D orbit's orientation not shared); the e2e is not expected to fail |

M1 to M3 are run with the e2e spec alone; M4 with the unit spec alone (after the same fresh build). M1 is committed as
`apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch`, made with `git diff`, first line
`# expect-fail: cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/canvas-f1150.spec.ts --project=electron`,
the form of ADR 1049's committed patch. The brief's `--target-dir target/mutation` is for a cargo command; this command
builds no Rust, so it has none (a deviation from the brief's words, recorded here before the run, as ADR 1049 did).

## Size

Size (agent): done; 0; 8; 2; 420000

(Expected outcome done; no further registration; eight heavy runs on the shared machine: S2, S3 with the e2e spec, the
e2e specs of L1, the release test of L2, and the four mutation runs counted as four; two questions for the maintainer;
about 420 000 bytes read.)

## Decision rule

**done** for F-1150 if S1, E1 to E3 and U1 are met in their registered run with no amendment, L1 to L4 pass (the
defaults bit-identical: L2, L3 and the unedited specs of L1) and each of M1 to M4 is caught by its registered check;
**partial** otherwise, naming the check that missed or did not decide. A missed limit is recorded with its number and
held as a `*_known_miss` record (rule 2).

## Not covered

- An orbit of a live panel in the e2e test: no example run is 3D and fast enough to swap often (finding 4); the orbit's
  part of the pose is U1's, and an orbit reaches the shared camera through the same publication as a pan (D2).
  Question 2.
- The derived-picture, range and mesh-grid controls of each view: they stay each view's own, so a user's choice of
  them in a live panel is lost at the next swap, as before. Question 1.
- `field {case}` panels (F-986, `CaseFieldPanel`): one view, not changed (F-1149's subject).
- A move made while the view's surface has not yet set its domain is not published (D2); a move during the one frame of
  a swap is not measured beyond the samples.
- The whole `npm test` (the brief); Linux and macOS.

## Open questions for the maintainer

- **Q1. The other controls of a following panel (scope).** The title says "one camera and its controls"; read here as
  the camera's controls. (a) as registered: the derived-picture, range and mesh-grid choices stay each view's own; (b)
  a follow-up item in which the two views also share those choices (state lifted from `FieldViewport` to the panel).
  Recommendation: (b), as an item of its own if users are to change a live panel's picture while it moves; it needs its
  own e2e (a choice made, read after swaps).
- **Q2. An orbit in the e2e test (scope).** (a) as registered: the e2e moves the 2D cavity's camera by a pan and a zoom,
  U1 checks the orbit's orientation without a window; (b) a follow-up e2e on a live 3D run that orbits a following
  panel, with a fast 3D example case added. Recommendation: (a): the orbit and the pan go through the same publication
  and adoption, which U1 checks with the controller's own orbit.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: 761444f1 (this registration, alone), c0b1a2a1 (the Studio
change and both specs), 9ebf93c2 (the committed mutation M1), then this addendum with the proposal. Each check was run
once, with no amendment, in the registered order, every shell with the scratch `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=8`
and the scratch `TMP` and `TEMP`; S1 of the set-up was the base's build (no crate changed). S2 `npm run build` exit 0;
S3 `npm run package:dir` exit 0; the e2e spec once, 1 passed (17.3 s); U1 once, 3 passed.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | each move while L runs, with two views, moving the camera | L `r-20261205T071327-8a87`; panel 0 moved at snapshot 36 (store 42 of 800), two views before and after, zoom 1.08 to 0.688871 and eye 0.5 0.5 to 0.408151 0.555572, moved; panel 1 at snapshot 36 (store 44), two views, zoom 1.08 to 0.892562, eye to 0.544628 0.544628, moved | yes |
| E1 | 0 drawn samples after the move off the moved camera, each panel | panel 0: 0 of 244; panel 1: 0 of 243 | yes |
| E2 | at least 5 snapshots shown after the move before the end; the camera kept at the end | panel 0: 60, panel 1: 60; `finished`, 800 snapshots; both at snapshot 799 with their moved camera at the end | yes |
| E3 | 0 drawn samples moved, not one view or off its snapshot, panels 2 to 4 | 0 of 246 each | yes |
| U1 | the three unit tests pass | 3 passed | yes |
| L1 | the unedited specs pass | e2e: 58 passed, 1 skipped (the iso record of `canvas-f1146`, its own `test.skip`), 0 failed, 3.2 min; unit: 47 passed | yes |
| L2 | `baseline_hashes` passes | 3 passed, 0 failed, 1 ignored (the file's own record) | yes |
| L3 | only the owned files changed from the base | `git diff --name-only` of the base and 9ebf93c2: `Canvas.tsx`, `FieldCanvas.tsx`, `FieldViewport.tsx`, `sharedCamera.ts`, the e2e spec, its mutation patch, the unit spec, this ADR; the proposal is added with this addendum (addendum 2) | yes, with addendum 2 |
| L4 | S2, S3, `docs_site`, proposal check, patch check, each exit 0 | S2 exit 0; S3 exit 0; `git apply --check` exit 0 (at 9ebf93c2); `docs_site` and the proposal check in addendum 2 | see addendum 2 |

### Mutations

Each run once on a scratch copy of c0b1a2a1 (`git archive`, its own `npm ci`, then for each mutation `mutate.py` with
its guard, a fresh `npm run build` and `npm run package:dir`, each exit 0, and the spec alone), restored after each:

| Id | Caught by |
|---|---|
| M1 (committed as `canvas-f1150.spec.mutation.patch`) | E1: panel 0 142 of 276 and panel 1 135 of 274 samples after the move at the framed camera, not moved (spec line 305); S1 held |
| M2 | E1: panel 0 135 of 276, panel 1 139 of 274 (spec line 305); S1 held |
| M3 | E1: panel 0 218 of 218 (it took panel 1's move; spec line 305); E3 would also miss: panels 2 and 3 moved in 220 of 221 samples |
| M4 | U1: the 3D test and the later-domain test fail (the orientation not shared); the 2D test passes, as registered |

No Studio, `rcfd-mcp`, runner or Electron process of these runs was left (a search of the process list after them).

Deviations: none from the registration (the committed patch's command has no `--target-dir`, as registered). Not run:
the whole `npm test`, Linux and macOS, an orbit in the e2e (as registered). No crate touched: no `cargo fmt`, `clippy`
or `--lib` run of a touched crate (L3); the step-0 `fmt_check.py rcfd-mcp` and clippy of `rcfd-mcp` exit 0 were at the
base. No golden changed.

Actual size: done; 0; 8; 2; 420000.

Decision by the registered rule: **done**, if addendum 2 finds L4's remaining checks met: S1, E1 to E3 and U1 met in
the registered run with no amendment, L1 to L3 met, M1 to M4 each caught by its registered check.

Open questions for the maintainer: Q1 and Q2 above, unchanged.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1052, 2026-12-05, done: the two field views of a following field or picture panel share one camera (a SharedCamera given to both, each view publishing the user's moves and resets and adopting the others'); on a live 800-snapshot run, a zoom and pan by pointer of panel 0 and by keys of panel 1 were kept in 244 and 243 of 244 and 243 samples over 60 swaps each and at the last snapshot; finished-run and snapshot panels never moved; unit U1 shares an orbit's orientation; 58 existing e2e and 47 unit specs and baseline_hashes pass; M1 to M4 caught.

> Follow-ups: none proposed here; questions 1 (the views' derived-picture and range choices shared) and 2 (an orbit in a live 3D e2e) may each become an item at the maintainer's word.

The same entries are `docs/roadmap/proposals/1052-F-1150.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (4045b31c); nothing above is changed. L3: `git diff --name-only
d348386aee22693e39ca63a741e30242007ee7c5 4045b31c` lists `Canvas.tsx`, `FieldCanvas.tsx`, `FieldViewport.tsx`,
`sharedCamera.ts`, `canvas-f1150.spec.ts` (e2e), its mutation patch, `canvas-f1150.spec.ts` (unit), this ADR and
`docs/roadmap/proposals/1052-F-1150.json`, and nothing else: met. L4: `cargo test -p rcfd-cli --release --test
docs_site` 2 passed (at 4045b31c; this addendum adds no link); `python scripts/roadmap_proposals.py check --at
d348386aee22693e39ca63a741e30242007ee7c5 --start 1151 docs/roadmap/proposals/1052-F-1150.json` exit 0 ("F-1150: todo
-> done; note + 553 characters"): met. `python scripts/process_report.py --check`: one failure, "generated file is not
current: docs/adr/index.md", left to the lead (rules 7 and 9). Decision by the registered rule: **done** (S1, E1 to E3,
U1 and L1 to L4 met in their runs with no amendment; M1 to M4 caught).
