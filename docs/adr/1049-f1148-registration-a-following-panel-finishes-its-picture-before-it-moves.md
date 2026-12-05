# ADR 1049: F-1148 registration: a following field or picture panel finishes the picture it is drawing before it moves

Status: **REGISTERED 2026-12-05, written before any code of F-1148 was committed and before any run of its checks.**
What was done before this text: reading (below); the release build of set-up step S1 at the base, unchanged, into the
scratch target (not a check); `npm ci` in `apps/studio-web`; an exploration of the fast live run with `rcfd run` and
`rcfd post derive` in the scratch folder (finding 6; not a check); at the base, to test the commands' spelling,
`python scripts/fmt_check.py rcfd-mcp` (exit 0), `cargo clippy -p rcfd-mcp --all-targets -- -D warnings` (exit 0) and
`npm run typecheck` (exit 0); and a draft of the Studio change and of the e2e spec in the working tree, uncommitted,
type-checked with `npm run typecheck` (exit 0) and with each of the four mutations M1 to M4 applied (`npx tsc --noEmit`,
each exit 0). No check of this registration was run, and no Studio was started. Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1148-picture-finishes-before-moving.md` ([the brief](briefs/f1148-picture-finishes-before-moving.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1148-picture-finishes-before-moving`, at the brief's commit 57cceefd (`57cceefdb872f9f9cf1bafc674b495b5e6f685c4`), the
base of every comparison below. Scratch folder `E:/projects/cfd/w49i-work/f1148-picture-finishes-before-moving-scratch`.

## The item

The acceptance of F-1148 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. While a run writes snapshots faster than a picture can be made, a following field or picture panel shows a complete picture of some snapshot at every registered sample (no sample with no picture after the first), and its last picture is the run's last snapshot within ADR 0188's poll limit of the end; panels of finished runs and panels naming a snapshot unchanged.

Clauses: **c0** the condition, a run that writes snapshots faster than a picture can be made; **c1** a following field
or picture panel shows a complete picture of some snapshot at every registered sample after its first; **c2** its last
picture is the run's last snapshot within ADR 0188's poll limit of the end; **c3** panels of finished runs and panels
naming a snapshot unchanged. It comes from question 2, option (b), of
[ADR 1043](1043-f1146-registration-a-picture-panel-of-a-run-follows-its-new-snapshots.md), entered by the lead on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

"A following field or picture panel" is read here as the panels of F-1008 and F-1146: a `field` or `picture` panel that
names a run and no snapshot (`RunFieldPanel` of `Canvas.tsx`), the panels ADR 1043 question 2 is about. The `field
{case}` panel of F-986 also follows (a case's newest run); it is left as it is, and question 1 asks about it.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; ADR 1043 in full (its design,
checks, amendments 1 and 2, addenda 1 and 2); [ADR 1046](1046-f1146-registration-adr-1043-checks-run-again-unamended.md)
in full (its registered set-up S1 to S3 and its results); of
[ADR 0188](0188-adr-0173-amendment-4-f273-registration-project-journal-and-change-feed.md) C3-St (line 252). Of the
Studio at the base: `src/renderer/canvas/Canvas.tsx` (the header, `Panel`, `FieldPanel`, `useFollowedStore`,
`CaseFieldPanel`, `RunFieldPanel`, lines 1 to 140 and 255 to 360); of `src/renderer/field/FieldViewport.tsx` its props,
the derived pictures (lines 175 to 290), the store, reopen and field effects (lines 293 to 476) and the frame's hooks
(lines 783 to 830); of `src/renderer/field/DerivedControls.tsx` `pictureKey` and `useDerived` (lines 216 to 260); of
`src/renderer/field/FieldCanvas.tsx` the values and picture effects and the resize effect (lines 600 to 700, 740 to
760); `src/renderer/canvas/canvas.css` and of `src/renderer/field/field.css` the rules `.fv` and `.fv-frame`;
`LIVE_STORE_MS` (250 ms, `RunWorkspace.tsx` line 59) and `FEED_POLL_MS` (400 ms, `src/shared/project.ts` line 80); of
`src/renderer/commands/host.ts` `useCommandHandlers`.

Rule 2, every existing canvas spec and test: in full `canvas-f1146.spec.ts`, `canvas-f1008.spec.ts`,
`canvas-f984.spec.ts` (e2e) and `tests/unit/canvas-f984.spec.ts`, `canvas-f986.spec.ts` with the differences of
`canvas-f986-a1.spec.ts` and `canvas-f986-a2.spec.ts` from it, `canvas-f976.spec.ts`; of `canvas-f977.spec.ts` its head
and lines 120 to 330 (every check); of `canvas-f978.spec.ts` its head and lines 170 to 262; of `export-view-f980.spec.ts`
its head and `studioValues`; of `structural-run-f990.spec.ts` lines 145 to 175; of `canvas-f979.spec.ts`,
`canvas-f979-a1.spec.ts`, `export-view-f996.spec.ts` and `tests/unit/canvas-f979.spec.ts` their heads and every panel
they show (no field or picture panel); `tests/unit/tokens.spec.ts` (the sheets it scans: not `canvas.css`). A search of
the specs for `fv-frame`, `section.fv`, `cv-follow` and the field and picture kinds found nothing else that reads a field
view on the canvas. Bytes read: about 250 000.

What the reading shows, before any code:

1. **Why one field view cannot meet c1.** A following panel today (ADR 1031 D1, ADR 1043 D1) draws one `FieldViewport`
   at the store's last snapshot with `reopen` the number of snapshots. When the snapshot changes, the field view reads the
   new field with its phase `loading` (FieldViewport line 408 at the base), so `data-ready` (line 795) is absent until the
   new field is drawn, and the picture's attribute (`data-slice`, line 802; `current`, line 263) is absent until the
   engine's picture of the new snapshot is made and drawn (`useDerived`, which cancels a picture whose snapshot is no
   longer shown, DerivedControls lines 228 to 258). A new `reopen` alone reloads the shown snapshot too: the field's key
   holds the number of snapshots (line 402). So every move leaves samples with no complete picture, and a run whose
   snapshots come faster than that cycle can leave none (ADR 1043 finding 6).
2. **Two field views.** A complete picture in every sample needs the picture of the next snapshot to be made while the
   last complete one stays shown. With `FieldViewport` unchanged in what it draws, that is a second field view of the
   same store, made out of sight, which takes the first one's place only once its picture is complete. The first view
   is then never moved while it is shown (its snapshot and `reopen` fixed), so its hooks stay set.
3. **What "complete" is.** The hooks the specs of F-1008 and F-1146 read: `data-ready` (the field of the shown snapshot
   drawn, finished on the GPU, one frame passed) and, for a picture panel, the picture's attribute (`data-slice` for a
   slice), which is set only while the engine's picture of the shown snapshot is drawn. The field view does not report
   these to its host; `onDrawn` reports the field only.
4. **What the existing specs read.** `canvas-f1008` and `canvas-f1146` read `[data-canvas-panel] .fv-frame` with
   `document.querySelector` (the first frame of the panel in document order) and require `:scope > section.fv` and no
   `.cv-follow` in each drawn panel; `canvas-f984` E2 uses a Playwright locator on `.fv-frame` (strict: one frame), on
   panels of a finished run; `canvas-f976` E3 requires `canvas.css` to name no colour; `canvas-f984` E3 requires
   `Canvas.tsx` to name no colour. Every other field panel of the specs is of a finished run.
5. **A resize keeps the hooks.** `FieldCanvas`'s resize effect (lines 747 to 752) frames an unmoved view again and
   draws; it does not report new values or a new picture, so `data-ready` and the picture's attribute stay as they were.
6. **Exploration of the fast live run (not a check).** `cases/cavity-re100.toml` of the quick-start example with
   `nx = ny = 64`, both tolerances 1e-12 and its own `store_interval = 5`, run with `rcfd run --quiet` in the scratch
   folder alone on the machine: 2000 steps (the case's `max_iterations`) in 7.6 s, 400 snapshots, one every 19 ms; with
   `store_interval = 10`, 7.6 s and 200 snapshots. `rcfd post derive <store> --kind slice --field p --axis y --at 0.5
   --snapshot k` of that store (interval 10): 59, 64 and 48 ms at k = 0, 100 and 199, 256 triangles each. A picture in
   the Studio takes more than the engine's derive alone: the field's read, the derive through Electron, the GLB and one
   frame; ADR 1043 measured up to 335 ms and ADR 1046 up to 400 ms from a snapshot's appearance to its picture. So with
   a snapshot every 5 steps the run writes many snapshots for each picture the Studio can make, by a wide margin, also
   when the shared machine slows the run (the run and the picture slow together).

## Design

### D1. The Studio (`apps/studio-web/src/renderer/canvas/Canvas.tsx`)

`RunFieldPanel` (a `field` or `picture` panel naming a run and no snapshot) holds up to two field views of the run's
store, slots `a` and `b`, each a `FieldViewport` keyed by its slot with a fixed snapshot and `reopen`, and one of them,
the front, shown. The state is changed by one pure function, `nextPair`, after each render that changes the store's
snapshot count n, the run's activity, the slots or what each view has finished with:

- the first view (`a`, front) is made at the last snapshot with `reopen` n in the render that first knows the store's
  snapshots, as before F-1148;
- while the run is live and there is no second view, the second (back) is made at the front's snapshot, so that it is
  ready (store, surface and renderer opened) for the next;
- when the back has finished with its snapshot (D2) and that snapshot is newer than the front's, the back becomes the
  front;
- when the store holds a snapshot newer than the front's and the back is idle (none, or finished with its snapshot), the
  back is moved to the last snapshot with `reopen` n;
- when the run is not live, the back has finished and the front shows the last snapshot, the back goes.

The front is never moved. The back is never moved before it has finished with its snapshot: the picture being drawn is
finished before the panel moves. The front is rendered first, so it is the panel's first `section.fv` and the
`.fv-frame` that `document.querySelector` finds (finding 4). Both views are direct children of the panel, with no
wrapper. A panel of a finished run never has a second view (its count never grows past the shown snapshot), so it
holds the one field view F-1008 and F-1146 drew, at the same snapshot, with the same `reopen`. A panel naming a
snapshot (`FieldPanel`), `field {case}` (`CaseFieldPanel`) and every other panel are not changed.

### D2. The field view reports a finished snapshot (`src/renderer/field/FieldViewport.tsx`)

`FieldViewport` gains an optional prop `onSettled(snapshot)`, called when the view has finished with a snapshot: its
field drawn (the condition of `data-ready`) and the picture it was given (`picture`) drawn for that snapshot (the
condition of the picture's attribute: `data-iso`, `data-slice`, `data-cut` or `data-arrows`, `data-streamlines`), or
refused by the engine for that snapshot (the `useDerived` error of its key), or the field refused (phase `error`). A
view given no `picture` has finished once its field is drawn. Nothing else of the view changes; a view not given
`onSettled` (every view outside `RunFieldPanel`) draws and reports as before. The brief's list of owned files names "the
field view's picture request"; this report of the picture drawn sits beside it in the same file, and a host cannot learn
it otherwise (finding 3): taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

### D3. The second view out of sight (`src/renderer/canvas/canvas.css`)

A second `section.fv` in a panel (`.cv-panel > section.fv + section.fv`) is laid over the panel (`position: absolute;
inset: 0`, the panel `position: relative` only while it holds two, by `:has`), with `visibility: hidden` and
`pointer-events: none`: it is drawn and its picture made, but it is not seen, not in the accessibility tree and takes
no pointer or focus. No colour, size token or font is named. The file is the canvas's style sheet, outside the brief's
literal list: taken on the same standing instruction. When the back becomes the front it is resized to the panel's
field view (finding 5: its hooks stay set).

The canvas computes nothing (G16, G23): every picture is the engine's (ADR 0738), every snapshot the store's.

## Checks (rule 14)

The new spec `apps/studio-web/tests/e2e/canvas-f1148.spec.ts`, one test "S1, E1 to E6: ...", on a copy of
`example-projects/quick-start` open in the packaged Studio, the test the MCP client (it spawns `rcfd-mcp --project`).
FIXED is `r-20261028T152641-f8c2` (a finished run of `cases/cavity-re100.toml`, 25 snapshots). The live run L is
`start_run {case: cases/cavity-re100.toml, max_steps: 2000, set: ["mesh.nx=64", "mesh.ny=64", "output.store_interval=5",
"solver.tolerance_u=1e-12", "solver.tolerance_p=1e-12"], reason}`: 4096 cells, a snapshot every 5 steps (the case's own
interval), the tolerances out of reach so that it runs its 2000 steps, about 400 snapshots (finding 6). Once the test
sees L's first snapshot in the store (its own read of `store.rts` with the Studio's reader every 50 ms) it calls
`show_view` of G: `{version: 1, title, layout: {columns: 3}, panels: [0 picture {run L, field p, picture slice, axis y,
at 0.5}, 1 field {run L, field p}, 2 picture {run L, snapshot 0, the same slice}, 3 picture {run FIXED, the same
slice}, 4 field {run FIXED, field p}]}`. The slice, not the iso-surface, as ADR 1043 amendment 2 found (the engine
refuses an iso-surface on the 2D cavity). From the view's showing to 1.6 s after E4 the five panels are read every 50
ms, all five in one read of the page (a sample); the moment E4's wait answers is a sample too (ADR 0859 amendment 2).
In a sample a panel's frame is its first `.fv-frame`. A picture panel shows a complete picture when its frame has
`data-ready`, `data-snapshot` and `data-slice`; a field panel when its frame has `data-ready` and `data-snapshot`. "The
engine's picture of snapshot k" is the client's `derive_picture {run, kind: slice, field: p, axis: y, at: 0.5,
snapshot: k}` (its `snapshot.index`, `snapshot.step` and `triangles`), "the engine's field at step s" its
`field_summary {run, field: p, step: s}` (index and `min max`), called after L ended.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | c0 | e2e: the snapshots L wrote (the test first saw) from panel 0's first complete picture to the client reading L's end, over the distinct snapshots whose picture panel 0 drew in that time | at least 2 snapshots per picture; a miss means the run does not decide E2 and the item is partial | F-1148 acceptance ("faster than a picture can be made": more than one snapshot written per picture drawn; 2 is the least whole number above 1) | 8 | 0.25 | code verification |
| E1 | c1 | e2e: `show_view` of G from the `rcfd-mcp` client | the canvas root has G's id and 5 panels within 1.6 s of the tool's result; the time of panel 0's and panel 1's first complete picture recorded | ADR 0805 D5 (4 periods of `FEED_POLL_MS`, ADR 0188 C3-St) | 0.6 s | 2.7 | code verification |
| E2 | c1 | e2e: panels 0 and 1, every sample from the panel's first sample with a complete picture | 0 samples without a complete picture, in each panel | F-1148 acceptance ("no sample with no picture after the first") | 0 | exact | code verification |
| E3 | c1 | e2e: the distinct pictures drawn in panels 0 and 1 | every distinct picture of panel 0 has the index, step and triangles of the engine's picture of its snapshot; every distinct snapshot of panel 1 the index and range of the engine's field at its step; each panel drew at least 2 distinct snapshots above its first and below L's last before the client read L's end | F-1148 acceptance ("a complete picture of some snapshot"); F-1146 and F-1008 acceptance (the panel follows the live run), as ADR 1043 E3 and ADR 1031 E3 | 10 snapshots | 0.2 | code verification |
| E4 | c2 | e2e: from the client's reading of L's end (`wait_run` terminal) | panels 0 and 1 show L's last snapshot (index the store's count less 1) within 1.6 s: panel 0 with the step and triangles of the engine's picture of the last snapshot, panel 1 with the step and range of `field_summary` of the last | ADR 0188 C3-St (the acceptance's "ADR 0188's poll limit"), as ADR 1043 E4 | 0.9 s | 1.8 | code verification |
| E5 | c3 | e2e: panel 2's samples | every drawn sample at `data-snapshot` 0 with the step of the engine's picture of snapshot 0 (index 0) and every `data-slice` it shows its triangles; at least 1 drawn sample; at least 1 sample with panel 2's picture while panel 0's was past snapshot 0 | F-1148 acceptance ("panels naming a snapshot unchanged"); ADR 1043 E5 | as stated | exact | unchanged default output |
| E6 | c3 | e2e: panels 3 and 4 (FIXED, no snapshot) and the elements of every panel | every drawn sample of panel 3 at FIXED's last snapshot with the engine's step and triangles, at least 1 with its picture; every drawn sample of panel 4 at that snapshot with `field_summary`'s step and range, at least 1; in every sample panels 2, 3 and 4 hold exactly one `section.fv`, a direct child, when drawn; no drawn panel has a `.cv-follow` element, a field view that is not its direct child, or more than 2 field views | F-1148 acceptance ("panels of finished runs ... unchanged"); ADR 1043 E6 | as stated | exact | unchanged default output |
| L1 | c3 | unedited existing specs on the branch's packaged Studio: `canvas-f976`, `canvas-f977`, `canvas-f978`, `canvas-f984`, `canvas-f986-a2`, `canvas-f1008`, `canvas-f1146`, `export-view-f980`, `structural-run-f990`, in one `npx playwright test ... --project=electron`; and `tests/unit/canvas-f979.spec.ts`, `tests/unit/canvas-f984.spec.ts` with `--project=unit` | pass (the skips of their own `test.skip` lines as written) | rule 2; rule 3 | pass | exact | unchanged default output |
| L2 | c3 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| L3 | c3 | `git diff --name-only 57cceefdb872f9f9cf1bafc674b495b5e6f685c4 <head>` | only `Canvas.tsx`, `canvas.css`, `FieldViewport.tsx`, the new spec and its mutation patch, this ADR and `docs/roadmap/proposals/1049-F-1148.json`: no engine file, golden, `baseline_hashes.rs`, existing test, `docs/roadmap.json`, ledger or index | the brief's list of owned files (D2, D3); rule 3 | as stated | exact | unchanged default output |
| L4 | - | S2 and S3 (below); `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at 57cceefdb872f9f9cf1bafc674b495b5e6f685c4 --start 1149 docs/roadmap/proposals/1049-F-1148.json`; `git apply --check` of the committed patch | exit 0 each | rule 7; rule 9; rule 16 | pass | exact | code verification |

The margin is the limit divided by the estimate (rule 14): above 1 for an upper limit and below 1 for a lower limit
mean the estimate meets it. S1 is a check of the set-up: if it misses, E2 is recorded as not decided and the decision
is partial.

### Set-up (each step once, in this order, every shell with `CARGO_TARGET_DIR` the scratch target `E:\projects\cfd\w49i-work\f1148-picture-finishes-before-moving-scratch\target`, `CARGO_BUILD_JOBS=8`, `TMP` and `TEMP` the scratch folder's `tmp`)

S1 `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`: done before this text at the base
(exit 0, the four programs of the package and `findMcp`); no crate is changed by this work, so those are the binaries
of every run. S2 in `apps/studio-web` `npm run build` (the three `tsc --noEmit` of `typecheck`, then vite and tsc);
S3 `npm run package:dir`. Then, in `apps/studio-web`, E1 to E6 with S1 as one run of `npx playwright test
tests/e2e/canvas-f1148.spec.ts --project=electron`; then L1's two runs; then L2, L3 and the rest of L4. No crate is
touched, so `cargo fmt`, `cargo clippy` and `--lib` of the crates touched are the empty set (L3 shows it; the step-0
runs of `scripts/fmt_check.py rcfd-mcp` and clippy of `rcfd-mcp` were to test the commands). The Studio has no
formatter; its typecheck is in S2 and is run before each commit. `python scripts/process_report.py --check` is run last
and its result reported (rule 7). Each registered run is made once.

### Negative controls and mutations (rule 16)

Controls inside the rows: E5 (a panel naming a snapshot does not move), E6 (a finished run's panels hold one field view
as before). M1 is also the negative control of the base: the following of F-1146 under the fast run of S1. Mutations,
on a scratch copy of the final code commit (`git archive`, its own `npm ci`; for each, the mutation applied by the
scratch script `mutate.py`, then a fresh `npm run build`, `npm run package:dir` and the spec alone, with the engine of
the scratch target), each run once, the files restored after each:

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| M1 | `RunFieldPanel` draws one field view at the last snapshot with `reopen` n once its first view exists: the following of F-1146, moved on each new snapshot | panels 0 and 1 (panels 3 and 4 draw as before) | E2 (samples of panels 0 and 1 without a complete picture while the view moves) |
| M2 | `FieldViewport` reports a snapshot finished once its field is drawn, its picture not waited for (`pictureSettled` or true) | the views of picture panels that follow: panel 0 | E2 (panel 0 shown with its field and without its slice after each swap) |
| M3 | `nextPair` makes the second view for every followed panel, a finished run's too, and never drops it (its `active` conditions made true and false) | panels 3 and 4 (FIXED), and panels 0 and 1 after L's end | E6 (panels 3 and 4 holding two field views) |
| M4 | a picture panel naming a snapshot routed to `RunFieldPanel` (`panel.snapshot !== null`) | panel 2 | E5 (panel 2 leaves snapshot 0) |

M1 is committed as `apps/studio-web/tests/e2e/canvas-f1148.spec.mutation.patch`, made with `git diff`, first line
`# expect-fail: cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/canvas-f1148.spec.ts --project=electron`,
the form of ADR 1043's committed patch. The brief's `--target-dir target/mutation` is for a cargo command; this command
builds no Rust, so it has none (a deviation from the brief's words, recorded here before the run, as ADR 1043 did).

## Size

Size (agent): done; 0; 7; 2; 250000

(Expected outcome done; no further registration; seven heavy runs on the shared machine: S2, S3 with the spec of S1 and
E1 to E6, the e2e specs of L1, the release test of L2, and the four packaged mutation runs counted as four; two
questions for the maintainer; about 250 000 bytes read.)

## Decision rule

**done** for F-1148 if S1 and E1 to E6 are met in their registered run with no amendment, L1 to L4 pass (the defaults
bit-identical: L2, L3 and the unedited specs of L1) and each of M1 to M4 is caught by its registered check;
**partial** otherwise, naming the check that missed or did not decide. A missed limit is recorded with its number and
held as a `*_known_miss` record (rule 2).

## Not covered

- `field {case}` panels (F-986, `CaseFieldPanel`): they keep one field view and move it as before; question 1.
- The camera and the derived controls of a following panel's field view belong to each of its two views: after a
  swap the panel shows the other view's (framed to the domain unless moved); question 2. A command of the field view
  (Save PNG, range, face on) is registered by both views, as by any two field views on screen.
- A view whose field or picture is never settled (neither drawn nor refused, a read that never answers) keeps the back
  from moving: the panel keeps showing its last finished picture.
- One frame at a swap, while the back is resized to the panel's view (finding 5), is not measured: the hooks are set
  throughout, the pixels of that frame are not read.
- The exported page (`export_view` refuses picture panels, ADR 0854); picture kinds other than the slice in the live
  test (the iso-surface, cut and streamlines report through the same `onSettled` condition); the field view's own e2e
  specs (`field`, `field-derived`; they need the `f447_bench` program, not built here, and draw no view given
  `onSettled`); the whole `npm test` (the brief); Linux and macOS.

## Open questions for the maintainer

- **Q1. `field {case}` panels (scope).** The acceptance says "a following field or picture panel"; F-986's `field
  {case}` panel follows a case's newest run in a `.cv-follow` wrapper and is left as before. (a) as registered, the
  panels of F-1008 and F-1146 only; (b) the same two views in `CaseFieldPanel` within this item; (c) a follow-up item
  with its own e2e (a case's run switching while live). Recommendation: (c), since its test differs (the wrapper and the
  switch of run) and F-986's specs pin its elements.
- **Q2. The camera of a following panel (scope).** (a) as registered: each of the two views keeps its own camera and
  controls, so a user's orbit of a live panel is lost at the next swap; (b) a follow-up item in which the two views
  share the camera and the derived controls (a change of `FieldViewport` or `FieldCanvas` beyond this brief's files).
  Recommendation: (b), as an item of its own if panels of live runs are to be orbited while they move.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: a29fdb55 (this registration, alone), 4ef09be0 (the Studio
change and the spec), d20efdc3 (the committed mutation M1), then this addendum with the proposal. Each check was run
once, with no amendment, in the registered order, every shell with the scratch `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=8`
and the scratch `TMP` and `TEMP`; S1 of the set-up was the base's build (no crate changed). S2 `npm run build` exit 0;
S3 `npm run package:dir` exit 0; the spec once, 1 passed (12.2 s).

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | at least 2 snapshots written per picture drawn | L `r-20261205T063043-f0d1`: 360 snapshots written and 31 distinct pictures drawn by panel 0 from its first picture to the end, 11.61 per picture | yes |
| E1 | G shown within 1.6 s | 665 ms; first complete picture of panel 0 (snapshot 25) 1294 ms, of panel 1 (snapshot 39) 1354 ms after the result (recorded) | yes |
| E2 | 0 samples without a complete picture after the first, panels 0 and 1 | panel 0: 0 of 142; panel 1: 0 of 141; samples with two field views: 114 and 113 | yes |
| E3 | each distinct picture equal to the engine's; at least 2 middle snapshots drawn while L ran, each panel | panel 0: 32 distinct pictures (25 to 399), 30 between; panel 1: 31 distinct (39 to 399), 29 between; 0 not equal to `derive_picture` or `field_summary` | yes |
| E4 | panels 0 and 1 at L's last snapshot within 1.6 s of the client reading the end, as the engine gives it | 169 ms; `finished`, 400 snapshots, snapshot 399 (step 2000, 256 triangles; range -1.3376917839050293 2.0902552604675293), both panels | yes |
| E5 | panel 2 at snapshot 0 with its picture; at least 1 sample while panel 0 was past 0 | 141 drawn samples, 0 not at snapshot 0 (step 5, engine index 0, 256 triangles); 141 while panel 0 was past 0 | yes |
| E6 | panels 3 and 4 at FIXED's last snapshot; panels 2 to 4 one field view each; none wrapped | panel 3: 141 drawn, 141 with the picture, 0 not at snapshot 24 (step 121, 128 triangles); panel 4: 141 drawn, 0 not at it (range -0.6143839359283447 1.179577350616455); 0 samples with panel 2, 3 or 4 not holding one view; 0 wrapped; 152 samples | yes |
| L1 | the unedited specs pass | e2e: 30 passed, 1 skipped (the iso record of `canvas-f1146`, its own `test.skip`), 0 failed, 1.5 min; unit: 4 passed | yes |
| L2 | `baseline_hashes` passes | 3 passed, 0 failed, 1 ignored (the file's own record) | yes |
| L3 | only the owned files changed from the base | `git diff --name-only` of the base and d20efdc3: `Canvas.tsx`, `canvas.css`, `FieldViewport.tsx`, `canvas-f1148.spec.ts`, its mutation patch, this ADR; the proposal is added with this addendum (addendum 2) | yes, with addendum 2 |
| L4 | S2, S3, `docs_site`, proposal check, patch check, each exit 0 | S2 exit 0; S3 exit 0; `docs_site` 2 passed (before this addendum, which adds no link); `git apply --check` exit 0 (at its commit); the proposal check in addendum 2 | see addendum 2 |

### Mutations

Each run once on a scratch copy of d20efdc3 (`git archive`, its own `npm ci`, then for each mutation the scratch script
`mutate.py`, a fresh `npm run build` and `npm run package:dir` of the mutated copy, each exit 0, and the spec alone),
the files restored after each:

| Id | Caught by |
|---|---|
| M1 (committed as `canvas-f1148.spec.mutation.patch`) | E2: panel 0 52 of 165 samples and panel 1 16 of 166 without a complete picture (spec line 357); S1 held (9.58 snapshots per picture), so the run decided |
| M2 | E2: panel 0 36 of 163 samples without a complete picture, panel 1 0 of 163 (spec line 357) |
| M3 | E6: 141 samples with panel 2, 3 or 4 not holding one field view (spec line 378) |
| M4 | E5: 145 of 145 drawn samples of panel 2 not at snapshot 0 (spec line 369) |

No Studio, `rcfd-mcp`, runner or Electron process of these runs was left (a search of the process list after them).

Deviations: none from the registration (the committed patch's command has no `--target-dir`, as registered). Not run:
the field view's own e2e specs, the whole `npm test`, Linux and macOS (as registered). No crate touched: no `cargo
fmt`, `clippy` or `--lib` run of a touched crate (L3); the step-0 `fmt_check.py rcfd-mcp` exit 0 and clippy of
`rcfd-mcp` exit 0 were at the base. No golden changed.

Actual size: done; 0; 7; 2; 250000.

Decision by the registered rule: **done**, if addendum 2 finds L4's proposal check met: S1 and E1 to E6 met in the
registered run with no amendment, L1 to L3 met, M1 to M4 each caught by its registered check.

Open questions for the maintainer: Q1 and Q2 above, unchanged.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1049, 2026-12-05, done: a field or picture panel naming a run and no snapshot holds a second field view while the run is live, which makes the newest snapshot's picture out of sight and replaces the shown one only once that picture is finished; with a run writing 11.6 snapshots per picture drawn, panels 0 and 1 had a complete picture in 142 and 141 of 142 and 141 samples, each picture equal to derive_picture or field_summary, the last snapshot shown 169 ms after the end (limit 1.6 s); panels naming a snapshot and of a finished run unchanged; 30 existing canvas specs and baseline_hashes pass; M1 to M4 caught.

> Follow-ups: none proposed here; questions 1 (field {case} panels) and 2 (a camera shared by the two views) may each become an item at the maintainer's word.

The same entries are `docs/roadmap/proposals/1049-F-1148.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (8d65bfcf); nothing above is changed. L3: `git diff --name-only
57cceefdb872f9f9cf1bafc674b495b5e6f685c4 8d65bfcf` lists `Canvas.tsx`, `canvas.css`, `FieldViewport.tsx`,
`canvas-f1148.spec.ts`, its mutation patch, this ADR and `docs/roadmap/proposals/1049-F-1148.json`, and nothing else:
met. L4: `python scripts/roadmap_proposals.py check --at 57cceefdb872f9f9cf1bafc674b495b5e6f685c4 --start 1149
docs/roadmap/proposals/1049-F-1148.json` exit 0 ("F-1148: todo -> done; note + 620 characters"); `git apply --check`
of the committed patch at 8d65bfcf exit 0: met. `python scripts/process_report.py --check`: one failure, "generated
file is not current: docs/adr/index.md", left to the lead (rules 7 and 9). Decision by the registered rule: **done**
(S1, E1 to E6 and L1 to L4 met in their runs with no amendment; M1 to M4 caught).
