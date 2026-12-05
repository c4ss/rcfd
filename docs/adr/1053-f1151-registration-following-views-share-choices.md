# ADR 1053: F-1151 registration: the two field views of a following panel share the derived picture, range and mesh-grid choices

Status: **REGISTERED 2026-12-05, written before any code of F-1151 was committed and before any run of its checks.**
What was done before this text: reading (below); set-up S1, the release build of the four engine programs and of
`f447_bench` at the base, unchanged, into the scratch target (exit 0); `npm ci` in `apps/studio-web`; S2 `npm run build`
and S3 `npm run package:dir` at the base (each exit 0; they are run again on the code commit, below); a dry run of the
live run's fixture and of the derived pictures the test turns on (finding 5; not a check), its runner ended after it; at
the base, to test the commands' spelling, `python scripts/fmt_check.py rcfd-mcp` (exit 0), `cargo clippy -p rcfd-mcp
--all-targets -- -D warnings` (exit 0), `python scripts/roadmap_proposals.py check --help` and `python
scripts/process_report.py --help`; a draft of the Studio change and of both specs in the working tree, uncommitted,
type-checked with `npm run typecheck` (exit 0) and with each of the four mutations M1 to M4 applied by the scratch script
`mutate.py` with its guard (`npx tsc --noEmit` and `npx tsc --noEmit -p tsconfig.test.json`, each exit 0, the files
restored after each); and `npx playwright test ... --list` of every spec file named below (61 existing e2e tests in 14
files, 194 existing unit tests in 22 files, the new e2e test and the 3 new unit tests), which lists the tests and runs
none. No check of this registration was run, and no Studio was started. Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1151-following-views-share-choices.md` ([the brief](briefs/f1151-following-views-share-choices.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1151-following-views-share-choices`, at the brief's commit 64944c72 (`64944c7298446812820eb6fba8cf5e1a28fb7393`), the
base of every comparison below. Scratch folder `E:/projects/cfd/w49i-work/f1151-following-views-share-choices-scratch`.

## The item

The acceptance of F-1151 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A user's choice of derived picture, colour range and mesh grid on a following panel (ADR 1049's two views) is kept across every swap to a newer snapshot, shown by an e2e test that changes each choice during a live run and reads it after a registered number of swaps; panels of finished runs and every default unchanged.

Clauses: **c1** a user's choice of derived picture, colour range and mesh grid on a following panel is kept across every
swap to a newer snapshot; **c2** shown by an e2e test that changes each choice during a live run and reads it after a
registered number of swaps; **c3** panels of finished runs and every default unchanged. It comes from question 1, option
(b), of [ADR 1052](1052-f1150-registration-following-views-share-one-camera.md), entered by the lead on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always).

"A following panel" is read as ADR 1049 and ADR 1052 read it: a `field` or `picture` panel naming a run and no snapshot
(`RunFieldPanel` of `Canvas.tsx`; since F-1149 also the run a `field {case}` panel follows), the panel that holds two
field views while its run is live ([ADR 1049](1049-f1148-registration-a-following-panel-finishes-its-picture-before-it-moves.md)
D1). The choices are the controls of `FieldViewport` that are not the camera's: the Mesh grid toggle; the derived
pictures of `DerivedControls` (cut plane, arrows, iso-surface and its level, streamlines and their rake); the colour
range (of the shown snapshot, of the whole run, or fixed, with the fixed range's two ends).

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; ADR 1052 in full (design D1 to D4,
checks, mutations, addenda 1 and 2). Of the Studio at the base: `src/renderer/canvas/Canvas.tsx` and
`src/renderer/field/sharedCamera.ts` in full; `src/renderer/field/FieldViewport.tsx` in full; of
`src/renderer/field/FieldCanvas.tsx` the props, the engine-picture effect (`onPictureDrawn`, lines 650 to 710), the mesh
grid effect (712 to 763) and the shared camera's follower (765 on); of `src/renderer/field/derived.ts` `availability`,
`velocity`, `rakeEnds` and `startRake`; of `DerivedControls.tsx` the toggles (lines 60 to 95); `ui/Button.tsx`'s
`Toggle` and `ui/IconToggle.tsx` (how each control is labelled and pressed); the hiding rule of the second view in
`canvas/canvas.css` (lines 40 to 60, `visibility: hidden`); `package.json`'s scripts; `example-projects/quick-start`'s
`cases/cavity-re100.toml` (`store_fields = ["ux", "uy", "p"]`); the `derive_picture` row of `docs/mcp-tools.md`.

Rule 2, the existing canvas and field view specs and tests: in full `tests/e2e/canvas-f1150.spec.ts` and the head of
`tests/unit/canvas-f1150.spec.ts`; of `tests/e2e/canvas-f984.spec.ts` its head, view and the tests E1 to E3; a search of
every e2e spec of the canvas, export view, structural run and field view (330 000 bytes in 24 files) for every hook this
work changes or a user's choice reaches (`Mesh grid`, `data-derived`, `Colour range`, `data-range-mode`, `data-range`,
`data-iso`, `data-arrows`, `data-streamlines`, `data-cut`, `onSettled`, buttons pressed): no existing spec presses a
choice of a canvas panel's field view; `canvas-f1008`, `-f1148`, `-f1149`, `-f986`, `-f986-a1`, `-f986-a2` and
`export-view-f980` read `data-range` of panels in which no choice is made; `canvas-f984` and `canvas-f1146` read the
pictures their panels name. A search of every unit spec for the sources it reads: 31 read files of the renderer; those
that read `FieldViewport.tsx`, `FieldCanvas.tsx` or `Canvas.tsx` by name are `provenance` and `provenance-f828` (they
count `<Provenance` (4) and `<Traced` (2) in `FieldViewport.tsx`, which this work does not add), `commands-shortcuts` and
`theme` (`FieldCanvas.tsx`, not changed), `field-derived` (the shader mask line of `FieldCanvas.tsx`, not changed) and
`canvas-f984` E3 (`Canvas.tsx` names no colour, which this work keeps). Bytes read: about 200 000.

What the reading shows, before any code:

1. **Where the choices are.** Each `FieldViewport` holds them in its own state: `grid`, `cutAsked`, `vectorsAsked`,
   `isoLevel`, `rakeAsked`, `rangeMode`, `fixedLo` and `fixedHi`. The cut, the arrows and the iso level start from the
   `picture` a panel names (F-984), a panel's streamlines are seeded once the surface's layers are read; everything
   else starts off (the range at `snapshot`).
2. **Why they reset at a swap.** A following panel's two views (ADR 1049 D1) each hold their own; at a swap the other
   view is shown, with its own choices, which no user changed. So a choice of the shown view is lost at the next swap.
   ADR 1052 shared the camera, not these (its question 1).
3. **What a shared choice must also change.** ADR 1049's `onSettled` says a view has finished with a snapshot once its
   field is drawn and the picture the panel names (`picture`) is drawn or refused. A view that takes a user's derived
   picture would be shown before that picture is drawn for its snapshot, and, worse, a slice panel given a user's
   iso-surface (which stands in the slice's place, `slice = sliceArgs && !iso`) would never finish: the panel would stop
   following. So with shared choices the view finishes once every engine picture it draws is drawn or refused.
4. **What the cavity offers.** The quick-start cavity is 2D: `availability` refuses the cut plane and the iso-surface
   there; the arrows and the streamlines are offered (`ux`, `uy` are stored). The e2e test chooses the arrows in one
   panel and the streamlines in the other; the iso level and the cut are reached by the same code (U1 covers the iso).
5. **Dry run of the live run (not a check).** A scratch copy of quick-start through `rcfd-mcp --project` with
   `start_run {case: cases/cavity-re100.toml, max_steps: 4000, set: [mesh.nx=64, mesh.ny=64, output.store_interval=5,
   solver.max_iterations=4000, solver.tolerance_u=1e-12, solver.tolerance_p=1e-12]}`: `finished` after 14.1 s, the last
   snapshot index 799 at step 4000; `derive_picture` of that snapshot: `cut_surface {vectors: true}` 576 arrows (0.01 s),
   `streamlines` from the rake of `startRake` (15 seeds along y) 30 lines (0.08 s), the slice of p at y = 0.5 256
   triangles (0.02 s). ADR 1052 saw 60 swaps of each panel after a move made in the first 2 s of a run of this fixture.

## Design

### D1. The shared choices (`src/renderer/field/sharedChoices.ts`, new, beside `sharedCamera.ts`)

A `SharedChoices` holds the choices a user made in any view of a panel (none at first) and a set of followers:
`choose(key, value)` keeps a choice and tells every follower its key; `has` and `get` read one; `follow(f)` adds a
follower until the returned function is called. Pure, with no three.js, DOM or React, as `sharedCamera.ts` is.

### D2. The field view shares them (`src/renderer/field/FieldViewport.tsx`)

An optional prop `choices`. Each of the eight choices of finding 1 is held by a hook `useChoice(choices, key, start)`:
without `choices` it is the view's own state, as before (the same start, the same values); with them it starts from the
choice made there (else `start`), takes every later choice of its key, and a user's change of it is chosen there. The
streamlines a picture panel names are seeded in the view alone, and only while no rake was chosen. With `choices`, the
view finishes with a snapshot (`onSettled`) once its field is drawn and each engine picture it asks for (the cut and
arrows, the iso-surface, the streamlines, and the slice unless an iso-surface of the snapshot stands in its place) is
made for the shown snapshot or refused, and, when one is made, the canvas has drawn it (finding 3); with no user choice
this is the rule of ADR 1049 for each kind of picture. Without `choices` the rule of ADR 1049 is kept as it is.

### D3. The following panel's two views share them (`src/renderer/canvas/Canvas.tsx`)

`RunFieldPanel` makes one `SharedChoices` per run (`useMemo` on the run), as it makes its `SharedCamera`, and gives it to
both field views. A finished run's panel holds one view: its choices are its own, as before. `FieldPanel` (a snapshot
named) and every other panel are not changed. The edit of `Canvas.tsx` is the import, the two lines that make the
choices, the prop on the two `FieldViewport`s and four lines of the header comment.

The canvas computes nothing (G16, G23): the choices are the user's, every picture the engine's.

## Checks (rule 14)

The new spec `apps/studio-web/tests/e2e/canvas-f1151.spec.ts`, one test "S1, E1 to E3: ...", on a copy of
`example-projects/quick-start` open in the packaged Studio at 1440 by 900, the test the MCP client (it spawns
`rcfd-mcp --project`). FIXED is `r-20261028T152641-f8c2` (a finished run of `cases/cavity-re100.toml`). The live run L is
the fixture of finding 5. Once the test sees L's first snapshot in the store it calls `show_view` of `{version: 1, title,
layout: {columns: 3}, panels: [0 picture {run L, field p, picture slice, axis y, at 0.5}, 1 field {run L, field p}, 2
picture {run FIXED, the same slice}, 3 field {run FIXED, field p}, 4 field {run L, field p, snapshot 0}]}`, and the
client waits for L's end (`wait_run`) meanwhile. From the view's showing to the end the five panels are read every 50
ms, all five in one read of the page (a sample): of each panel its first `section.fv` (the shown view, ADR 1049 D1), its
frame's `data-ready`, `data-snapshot`, `data-slice`, `data-arrows`, `data-streamlines` and `data-range`, the view's
`data-range-mode`, the `aria-pressed` of its Mesh grid button, and the number of field views. A panel is drawn in a
sample when its frame has `data-ready` and `data-snapshot`, and for panels 0 and 2 `data-slice`. Once panels 0 and 1 are
drawn and each holds two field views as direct children, the test makes, in panel 0's shown view and then in panel 1's,
three choices: Mesh grid pressed, the Fixed colour range pressed (it starts as the range drawn then), and the derived
picture: the arrows (`data-derived="vectors"`) in panel 0, the streamlines in panel 1. It reads the panel just before
and, once its shown view is ready with the grid pressed, the range fixed and the picture's attribute set (60 s at most,
not a limit), just after. A panel shows its choices in a sample when its grid is pressed, its mode is `fixed`, its
`data-range` is the one read just after, and its picture's attribute (`data-arrows` in panel 0, `data-streamlines` in
panel 1) is set. After the client reads L's end, the test waits (60 s at most, not a limit) until panels 0 and 1 show L's
last snapshot drawn, and takes that as the last sample (the end).

The unit spec `apps/studio-web/tests/unit/canvas-f1151.spec.ts` (U1) has views that follow one `SharedChoices` as
`useChoice` makes them follow.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | c2 | e2e: the choices of panels 0 and 1 | made while L runs (before the client read its end, and with fewer snapshots in the store than at the end) and while the panel holds two field views (before and after); before them grid not pressed, mode `snapshot` and no such picture, after them the panel shows them; a miss means E1 and E2 are not decided and the item is partial | F-1151 acceptance ("changes each choice during a live run"); ADR 1049 D1 (the second view exists while the run is live) | as stated | exact | code verification |
| E1 | c1 | e2e: panels 0 and 1, every drawn sample after the choices were read | 0 samples that do not show the choices, in each panel; at least 1 drawn sample after them | F-1151 acceptance ("kept across every swap to a newer snapshot") | 0 | exact | code verification |
| E2 | c2 | e2e: panels 0 and 1, the snapshots shown after the one shown just after the choices, before the client read L's end; and the end sample | at least 5 distinct snapshots each (each a swap of the two views: the shown view is never moved, ADR 1049 D1); at the end each at L's last snapshot showing the choices | F-1151 acceptance ("after a registered number of swaps": the number is this registration's, 5, as ADR 1052 E2 registered for the camera) | 30 | 0.17 | code verification |
| E3 | c3 | e2e: panels 2 and 3 (FIXED, no snapshot) and 4 (L, snapshot 0), every sample in which the panel's frame has `data-ready` | 0 samples with the grid pressed (other than `false`), a mode other than `snapshot`, arrows or streamlines, other than one field view as a direct child, or at another snapshot than FIXED's last (panels 2 and 3) or 0 (panel 4); at least 1 such sample each | F-1151 acceptance ("panels of finished runs ... unchanged"); ADR 1049 E6 (one field view, a direct child) | 0 | exact | unchanged default output |
| U1 | c1 | unit: `canvas-f1151.spec.ts`, three tests | nothing chosen: no choice held, each view keeps its default; the grid, the arrows, a rake and a fixed range with its ends chosen are every following view's and the start of a view made after them, and a choice undone is undone in each; a choice of one key is not taken as another's, an ended follower is not told | F-1151 acceptance ("a user's choice of derived picture, colour range and mesh grid") | exact equality | exact | code verification |
| L1 | c3 | unedited existing specs on the branch's packaged Studio: `canvas-f976`, `canvas-f977`, `canvas-f978`, `canvas-f984`, `canvas-f986-a2`, `canvas-f1008`, `canvas-f1146`, `canvas-f1148`, `canvas-f1149`, `canvas-f1150`, `export-view-f980`, `structural-run-f990`, `field`, `field-derived` in one `npx playwright test ... --project=electron`; and `tests/unit/canvas-f979.spec.ts`, `canvas-f984`, `canvas-f1150`, `field-camera`, `field-colormap`, `field-derived`, `field-surface-values`, `field-surface`, `provenance`, `provenance-f828`, `actions-static`, `data-door-static`, `security`, `theme`, `tokens`, `commands-shortcuts`, `case-editor`, `hand-only-retired`, `work`, `f837`, `history`, `settings-static` in one `npx playwright test ... --project=unit` | pass (the skips of their own `test.skip` lines as written) | rule 2; rule 3 | pass | exact | unchanged default output |
| L2 | c3 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the brief (the defaults' bits) | pass | exact | unchanged default output |
| L3 | c3 | `git diff --name-only 64944c7298446812820eb6fba8cf5e1a28fb7393 <head>` | only `Canvas.tsx`, `FieldViewport.tsx`, the new `sharedChoices.ts`, the new e2e spec and its mutation patch, the new unit spec, this ADR and `docs/roadmap/proposals/1053-F-1151.json`: no engine file, golden, `baseline_hashes.rs`, existing test, `FieldCanvas.tsx`, `view.rs`, `docs/roadmap.json`, ledger or index | the brief's list of owned files; rule 3 | as stated | exact | unchanged default output |
| L4 | c3 | S2 and S3 (below); `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at 64944c7298446812820eb6fba8cf5e1a28fb7393 --start 1152 docs/roadmap/proposals/1053-F-1151.json`; `git apply --check` of the committed patch | exit 0 each | rule 7; rule 9; rule 16 | pass | exact | code verification |

The margin is the limit divided by the estimate (rule 14): below 1 for a lower limit means the estimate meets it. The
estimate of E2 is half of ADR 1052's 60 swaps, since each swap now waits for one more engine picture (finding 5: each
under 0.1 s in the engine). S1 is a check of the set-up: if it misses, E1 and E2 are recorded as not decided and the
decision is partial.

### Set-up (each step once, in this order, every shell with `CARGO_TARGET_DIR` the scratch target `E:\projects\cfd\w49i-work\f1151-following-views-share-choices-scratch\target`, `CARGO_BUILD_JOBS=8`, `TMP` and `TEMP` the scratch folder's `tmp`)

S1 `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace` and `cargo build --release -p
rcfd-api --example f447_bench`: done before this text at the base (exit 0); no crate is changed by this work, so those
are the binaries of every run. On the code commit, in `apps/studio-web`: S2 `npm run build` (the three `tsc --noEmit`
of `typecheck`, then vite and tsc); S3 `npm run package:dir`. Then, in `apps/studio-web`: S1 and E1 to E3 as one run of
`npx playwright test tests/e2e/canvas-f1151.spec.ts --project=electron`; U1 as one run of `npx playwright test
tests/unit/canvas-f1151.spec.ts --project=unit`; then L1's two runs; then L2, L3 and the rest of L4. No crate is touched,
so `cargo fmt`, `cargo clippy` and `--lib` of the crates touched are the empty set (L3 shows it; the step-0 runs of
`scripts/fmt_check.py rcfd-mcp` and clippy of `rcfd-mcp` were to test the commands). The Studio has no formatter; its
typecheck is in S2 and is run before each commit. `python scripts/process_report.py --check` is run last and its result
reported (rule 7). Each registered run is made once.

### Negative controls and mutations (rule 16)

Controls inside the rows: E3 (panels of a finished run and naming a snapshot take none of the choices made in the
others), S1 (the choices changed the shown view). M1 is also the negative control of the base: the views of F-1150,
each with its own choices. Mutations, on a scratch copy of the code commit (`git archive`, its own `npm ci`; for each,
the mutation applied by the scratch script `mutate.py`, which requires the original text once and checks the mutated
text is there after, then a fresh `npm run build`, `npm run package:dir` and the spec alone, with the engine of the
scratch target), each run once, the files restored after each:

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| M1 | `RunFieldPanel` makes no shared choices (`useMemo(() => (run === '' ? new SharedChoices() : undefined), [run])`; no panel's run is empty): each view keeps its own, as at the base | the views of panels 0 to 3 | E1 (after the first swap of panel 0 or 1 the shown view has no choice) |
| M2 | `choose` tells no follower (`[...this.followers].slice(0, 0)`) | the hidden views of panels 0 and 1, made before the choices | E1 (the view shown at a swap has not taken them); U1 |
| M3 | one set of choices for every following panel (`(globalThis as unknown as { f1151?: SharedChoices }).f1151 ??= new SharedChoices()`) | panels 0 to 3 (panel 4 has none) | E3 (panels 2 and 3 take the choices of panels 0 and 1) |
| M4 | the view finishes by the rule of ADR 1049 even with shared choices (`choices && false ? choicesSettled : pictureSettled`) | the swaps of panels 0 and 1 once a derived picture is chosen | E1 (a view shown before the chosen arrows or streamlines are drawn for its snapshot) |

M1 to M4 are run with the e2e spec alone, M2 also with the unit spec alone (after the same fresh build). M1 is committed
as `apps/studio-web/tests/e2e/canvas-f1151.spec.mutation.patch`, made with `git diff`, first line
`# expect-fail: cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/canvas-f1151.spec.ts --project=electron`,
the form of ADR 1052's committed patch. The brief's `--target-dir target/mutation` is for a cargo command; this command
builds no Rust, so it has none (a deviation from the brief's words, recorded here before the run, as ADR 1052 did).

## Size

Size (agent): done; 0; 8; 1; 200000

(Expected outcome done; no further registration; eight heavy runs on the shared machine: S2, S3 with the e2e spec, the
e2e specs of L1, the release test of L2, and the four mutation runs counted as four; one question for the maintainer;
about 200 000 bytes read.)

## Decision rule

**done** for F-1151 if S1, E1 to E3 and U1 are met in their registered run with no amendment, L1 to L4 pass (the
defaults bit-identical: L2, L3 and the unedited specs of L1) and each of M1 to M4 is caught by its registered check;
**partial** otherwise, naming the check that missed or did not decide. A missed limit is recorded with its number and
held as a `*_known_miss` record (rule 2).

## Not covered

- The cut plane and the iso-surface in the e2e test: the cavity is 2D and has neither (finding 4); they are chosen
  through the same hook, and U1 shares an iso level. The whole run's range in the e2e test: each view finds it itself
  (from the shared mode), and while the run writes snapshots it is found again for each; the fixed range is checked.
- A `field {case}` panel's choices when the case gets a newer run: `RunFieldPanel` is keyed by the run, so a new run
  starts with no choices. Question 1.
- With several engine pictures at once, `drawnNow` compares the canvas's last drawn picture with the first of them, so a
  view may be shown up to one frame before a second picture's last change is on screen (D2).
- The whole `npm test` (the brief); Linux and macOS.

## Open questions for the maintainer

- **Q1. A field {case} panel's choices across runs (scope).** (a) as registered: the choices are kept for one run; a
  newer run of the case starts with none, as the panel's views are made anew for it; (b) the choices of a `field {case}`
  panel kept from one run of the case to the next. Recommendation: (a): a new run may store other fields or another
  mesh, and the derived pictures and ranges chosen for one run need not apply to it; (b) could be an item of its own.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: 4f58e806 (this registration, alone), fa476b05 (the Studio
change and both specs), b6197f43 (the committed mutation M1), then this addendum with the proposal. Each check was run
once, with no amendment, in the registered order, every shell with the scratch `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=8`
and the scratch `TMP` and `TEMP`; S1 of the set-up was the base's build (no crate changed). On b6197f43: S2 `npm run
build` exit 0; S3 `npm run package:dir` exit 0; the e2e spec once, 1 passed (17.2 s); U1 once, 3 passed.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | the choices of each panel made while L runs, with two views, changing the shown view | L `r-20261205T080923-3489`; panel 0 at snapshot 49 (store 58 of 800), two views before and after, grid false, mode snapshot, no arrows before; grid true, mode fixed, range -1.3375669717788696 2.0900795459747314, 576 arrows after; panel 1 at snapshot 65 (store 77), two views, grid true, mode fixed, range -1.3376877307891846 2.090249538421631, 30 streamlines after | yes |
| E1 | 0 drawn samples after the choices not showing them, each panel | panel 0: 0 of 232; panel 1: 0 of 221 | yes |
| E2 | at least 5 snapshots shown after the choices before the end; the choices shown at the end | panel 0: 57, panel 1: 54; `finished`, 800 snapshots; both at snapshot 799 with grid, fixed range and their picture at the end | yes |
| E3 | 0 drawn samples with a choice, not one view or off its snapshot, panels 2 to 4 | 0 of 245 each | yes |
| U1 | the three unit tests pass | 3 passed | yes |
| L1 | the unedited specs pass | e2e: 60 passed, 1 skipped (the record of `canvas-f1146`, its own `test.skip`), 0 failed, 3.5 min; unit: 194 passed | yes |
| L2 | `baseline_hashes` passes | 3 passed, 0 failed, 1 ignored (the file's own record) | yes |
| L3 | only the owned files changed from the base | addendum 2 | see addendum 2 |
| L4 | S2, S3, `docs_site`, proposal check, patch check, each exit 0 | S2 exit 0; S3 exit 0; `git apply --check` exit 0 (at b6197f43); the proposal check exit 0 ("F-1151: todo -> done"); `docs_site` in addendum 2 | see addendum 2 |

### Mutations

Each run once on a scratch copy of fa476b05 (`git archive`, its own `npm ci`, then for each mutation `mutate.py` with
its guard, a fresh `npm run build` and `npm run package:dir`, each exit 0, and the spec alone), restored after each:

| Id | Caught by |
|---|---|
| M1 (committed as `canvas-f1151.spec.mutation.patch`) | E1: panel 0 120 of 217 and panel 1 159 of 202 samples after the choices without them (spec line 345); S1 held |
| M2 | U1: two of its three tests fail; the e2e test failed earlier, at its reading just after the choices (spec line 266, the 60 s wait): the shown view never showed all three, so S1 was not met and E1 was not reached |
| M3 | the e2e test at its reading just after panel 1's choices (spec line 266): with one set of choices for every panel, panel 1 already had panel 0's grid, and its press turned it off; S1 was not met and E3, the check its row named, was not reached |
| M4 | E1: panel 1 113 of 194 samples after the choices without their streamlines (spec line 346); panel 0 0 of 207; S1 held |

Deviation: M3's row named E3; the run failed at S1's reading before E3 was measured, so M3 was caught by a registered
check (S1), not by the one its row named. The brief's decision rule asks that each mutation be caught by a registered
check; this registration's rule says "its registered check". It is recorded here for the lead's reading of the rule.

No Studio, `rcfd-mcp`, runner or Electron process of these runs was left (a search of the process list after them);
the dry run's runner was ended before the registration.

Not run: the whole `npm test`, Linux and macOS, the cut plane and iso-surface in the e2e (as registered). No crate
touched: no `cargo fmt`, `clippy` or `--lib` run of a touched crate (L3); the step-0 `fmt_check.py rcfd-mcp` and
clippy of `rcfd-mcp` (exit 0) were at the base. No golden changed.

Actual size: done; 0; 8; 1; 200000.

Decision by the registered rule: **done** if addendum 2 finds L3 and L4 met, with the deviation of M3 above for the
lead: S1, E1 to E3 and U1 met in the registered run with no amendment, L1 and L2 met, M1, M2 and M4 caught by the checks
their rows named and M3 by S1.

Open questions for the maintainer: Q1 above, unchanged.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1053, 2026-12-05, done: the two field views of a following field or picture panel share the user's mesh-grid, derived-picture and colour-range choices (a SharedChoices given to both; a view with shared choices is shown only once every engine picture it draws is drawn for its snapshot); on a live 800-snapshot run, the mesh grid, a fixed range and the arrows (panel 0) or streamlines (panel 1) chosen in the shown view were shown in 232 and 221 of 232 and 221 samples over 57 and 54 swaps and at the last snapshot; finished-run and snapshot panels took none; 60 existing e2e and 194 unit tests and baseline_hashes pass; M1 to M4 caught.

> Follow-ups: none proposed here; question 1 (a field {case} panel's choices kept from one run of the case to the next) may become an item at the maintainer's word.

The same entries are `docs/roadmap/proposals/1053-F-1151.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (d82749c9); nothing above is changed. L3: `git diff --name-only
64944c7298446812820eb6fba8cf5e1a28fb7393 d82749c9` lists `Canvas.tsx`, `FieldViewport.tsx`, `sharedChoices.ts`,
`canvas-f1151.spec.ts` (e2e), its mutation patch, `canvas-f1151.spec.ts` (unit), this ADR and
`docs/roadmap/proposals/1053-F-1151.json`, and nothing else: met. L4: `cargo test -p rcfd-cli --release --test
docs_site` 2 passed (at d82749c9; this addendum adds no link); the proposal check exit 0 (addendum 1): met. `python
scripts/process_report.py --check`: one failure, "generated file is not current: docs/adr/index.md", left to the lead
(rules 7 and 9). Decision by the registered rule: **done** (S1, E1 to E3, U1 and L1 to L4 met in their runs with no
amendment; M1, M2 and M4 caught by the checks their rows named, M3 by S1: the deviation of addendum 1, for the lead).
