# ADR 1043: F-1146 registration: a picture panel of a run with no snapshot follows that run's new snapshots

Status: **REGISTERED 2026-12-05, written before any code of F-1146 was committed and before any run of its checks.**
What was done before this text: reading (below); a release build of `rcfd-cli`, `rcfd-runner` and `rcfd-mcp` of the
base, unchanged, into the scratch target (not a check); `npm ci` in `apps/studio-web`; an exploratory run of the live
case with `rcfd run` and `rcfd post derive` in the scratch folder (finding 6; not a check); a run of the existing test file
`show_view_section_f1007` at the base (finding 7; not a check of this work); `python scripts/fmt_check.py rcfd-mcp` and
`cargo clippy -p rcfd-mcp --all-targets -- -D warnings` at the base (to test the commands' spelling); and, as the lead's
note asks (each mutation compiled before it is registered), a draft of the Studio change, of the e2e spec and of the
`docs/mcp-tools.md` paragraph in the working tree, uncommitted, type-checked with `npm run typecheck` and with each of the
four mutations M1 to M4 applied (`npx tsc --noEmit`, each exit 0). No check of this registration was run. Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1146-picture-panel-follows-run.md` ([the brief](briefs/f1146-picture-panel-follows-run.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1146-picture-panel-follows-run`,
at the brief's commit 59b93a20 (`59b93a20c1e485d586f07d65dc257cc0d1918966`), the base of every comparison below. Scratch
folder `E:/projects/cfd/w49i-work/f1146-picture-panel-follows-run-scratch`.

## The item

The acceptance of F-1146 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A picture panel naming a run and no snapshot shows the picture derived from that run's latest snapshot while it is live, the engine deriving the picture again for each new snapshot, within ADR 0188's poll limit, shown by an e2e test that drives the open Studio from the rcfd-mcp binary; a picture panel naming a snapshot keeps it; every default unchanged.

Clauses: **a1** a picture panel naming a run and no snapshot shows the picture derived from that run's latest snapshot
while it is live, within ADR 0188's poll limit; **a2** the engine derives the picture again for each new snapshot;
**a3** a picture panel naming a snapshot keeps it; **a4** every default unchanged; **a5** shown by an e2e test that drives
the open Studio from the `rcfd-mcp` binary. It comes from question 1, option (b), of
[ADR 1031](1031-f1008-registration-a-field-panel-of-a-run-follows-its-new-snapshots.md), taken by the lead on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; ADR 1031 in full. Of
[ADR 0188](0188-adr-0173-amendment-4-f273-registration-project-journal-and-change-feed.md) C3-St (line 252); of
[ADR 0805](0805-f976-registration-a-view-specification-and-show-view.md) D5; of
[ADR 0859](0859-f986-registration-plot-and-field-panels-that-follow-a-cases-newest-run.md) D3 and amendment 2; of
[ADR 0854](0854-f984-registration-derived-pictures-and-a-mesh-picture-as-canvas-panels.md) its acceptance, the checks
E1 to E4 and their results. The Studio's `src/renderer/canvas/Canvas.tsx` whole; of `src/renderer/field/FieldViewport.tsx`
its props, the derived pictures (lines 175 to 276: `useDerived` of the shown snapshot, `current`, `drawnNow`), the store
and reopen effects (lines 278 to 371) and the frame's hooks (lines 795 to 803); of `src/renderer/field/DerivedControls.tsx`
`pictureKey` and `useDerived`; `src/shared/project.ts` `FEED_POLL_MS`; of `src/renderer/workspace/RunWorkspace.tsx`
`LIVE_STORE_MS`; of `src/main/data/derive.ts` the `rcfd post derive` call. Of the engine: `crates/rcfd-workspace/src/view.rs`
`picture_ref` and `picture_keys_of`, the `derive_picture` descriptor of `crates/rcfd-mcp/src/project.rs` and the summary of
`crates/rcfd-workspace/src/derive.rs` (lines 255 to 280: `snapshot` {`index`, `step`, `time`} and `triangles`).
Rule 2, every existing spec and test that touches picture panels or the files this work changes: the e2e
`canvas-f984.spec.ts` and the unit `canvas-f984.spec.ts` whole; `canvas-f1008.spec.ts` and its mutation patch whole;
of `crates/rcfd-mcp/tests/canvas_picture_f984.rs` (B5 to B7) its head; `crates/rcfd-mcp/tests/show_view_section_f1007.rs`
whole and of `show_view_description_f1005.rs` d3, the two files that read the show_view section of `docs/mcp-tools.md`;
of `doc_counts_f1021.rs` and `crates/rcfd-api/tests/errors_catalogue_adr0730.rs` the lines that read that page. A search
for `picture` in `tests/` of the Studio found the field view's own specs (`field-derived`, `field`, `f837`, `cancel` and
others), which draw `FieldViewport` in the run workspace, not on the canvas: this work does not change `FieldViewport`.
The show_view section of `docs/mcp-tools.md` (lines 290 to 326). Bytes read: about 160 000.

What the reading shows, before any code:

1. **Today.** `Panel` draws every `picture` panel by `FieldPanel` with the picture of `viewPicture`: the run's store is
   opened once, at mount, and the field view is drawn at the snapshot named or, with none, the last the store held then.
   It does not move on as a live run writes more (ADR 1031, question 1).
2. **The follow of F-1008.** `RunFieldPanel` (ADR 1031 D1) draws a `field` panel of a run with no snapshot by
   `useFollowedStore` (the store opened again on each change of the run's state or step and, while the run is active,
   `LIVE_STORE_MS` 250 ms after the last open answered) and `FieldViewport` at the last snapshot with `reopen` the number
   of snapshots, with no wrapper.
3. **The picture of each snapshot is already the engine's, per snapshot.** The field view asks for its derived pictures
   by `useDerived(store, shownSnapshot, args, ...)`, whose effect runs again whenever the shown snapshot changes and runs
   `rcfd post derive <store> --snapshot <k> ...` through the data door. The frame's `data-iso` (and `data-slice`,
   `data-cut`, `data-arrows`, `data-streamlines`) is set only while the picture drawn is the one made for the shown
   snapshot (`current`: the picture's key is `pictureKey(store, shownSnapshot, args)`; `drawnNow`: it is on the GPU).
   So a field view with a picture that moves to a new snapshot asks the engine for that snapshot's picture; no engine
   call needs to be added (the brief's "if one is needed": none is).
4. **What pins a picture panel.** The e2e `canvas-f984.spec.ts` shows four picture panels of the finished fan run with no
   snapshot and requires, within 1.6 s, a `.fv` in each panel (E1), each frame's `data-iso`, `data-slice`, `data-cut`,
   `data-arrows` and `data-streamlines` as `derive_picture` gives them (E2), the theme and no colour literal in
   `Canvas.tsx` (E3), and the refusal of an invalid view (E4). For a run that is not live, `RunFieldPanel` reads the store
   once and draws its last snapshot with `reopen` fixed, which draws what `FieldPanel` drew (ADR 1031 finding 4); it
   mounts the field view after one store open, as `FieldPanel` did. The engine tests of F-984 (B5 to B7, `view.rs` V9 and
   V10) test files this work does not change.
5. **The engine** refuses a picture panel of a run whose store holds no snapshot (`picture_ref` calls `field_ref`), and an
   iso level outside the field's range at the snapshot the panel names, or the last (`picture_ref`). The test therefore
   shows its view once the live run's store holds its first snapshot, and its level (p = 0) is inside the range of every
   snapshot (finding 6). No engine file changes; no tool, schema, golden, Studio inventory or exported page changes.
6. **Exploration of the live case (not a check).** `cases/cavity-re100.toml` with `nx = ny = 64`, `store_interval = 100`
   and both tolerances 1e-12, run with `rcfd run --max-steps 1200` in the scratch folder: 6.8 s wall time for 1200 steps
   (about 5.7 ms a step), 12 snapshots. `rcfd post derive <store> --kind iso --snapshot k --field p --level 0`: snapshot 0
   (step 100) 2976 triangles in 94 ms, field range -1.3361 to 2.0876; snapshot 5 (step 600) 2606 triangles in 81 ms,
   snapshot 11 (step 1200) 2606 triangles in 84 ms, each range -1.3377 to 2.0903. ADR 1031's live run wrote a snapshot
   every 40 steps, about every 0.25 to 0.45 s: a picture needs the field and then the engine's derive, and `useDerived`
   drops a derive whose snapshot is no longer shown, so a run whose snapshots come faster than a picture is made could
   pass over every picture while it runs. The registered live run writes a snapshot every 200 steps (about 1.1 s at the
   measured pace), above the estimated cycle of finding 8.
7. **An existing test fails at the base.** `cargo test -p rcfd-mcp --release --test show_view_section_f1007` at the base:
   6 passed, 1 failed, 4 ignored; the failure is `u1_section_otherwise_as_before`, which requires the show_view section of
   `docs/mcp-tools.md` (from "The view specification of" to "Which Studios have the project open") to be its text at
   343292c8 plus ADR 0862's insertion; ADR 1031 added its F-1008 sentence inside that section. The test is not edited
   (rule 2); D3 moves that sentence, with this work's, out of the section (the brief's own file), so u1 passes again.
8. **Estimate of the cycle.** From the store gaining snapshot k: up to one `LIVE_STORE_MS` (250 ms) to the next open, the
   open and the field view's reopen (two `data.open`), the field of k (4096 values), the render, then `rcfd post derive`
   of k (about 90 ms in finding 6, more under Electron's spawn), the GLB read and one frame: about 0.8 s.

## Design

### D1. The Studio (`apps/studio-web/src/renderer/canvas/Canvas.tsx`, the only source file changed)

- A `picture` panel with no `snapshot` is drawn by `RunFieldPanel` (ADR 1031 D1), which gains an optional `picture`
  passed to its `FieldViewport`: `useFollowedStore` of its `run`, and the field view at the last snapshot with `reopen`
  the number of snapshots and the panel's picture (`viewPicture`, unchanged). The field view asks the engine for the
  picture of each snapshot it shows (finding 3): a2. No wrapper (finding 4).
- A `picture` panel with `snapshot` is drawn by `FieldPanel`, unchanged: it keeps the snapshot it names and its picture
  (a3). A `field` panel is drawn as before (`RunFieldPanel` without `picture` is the same element as before).
- No other panel changes, nor `FieldViewport`, `DerivedControls`, `model.ts`, `src/shared/`, `src/main/`, CSS or any
  engine file. The canvas computes nothing (G16, G23): the picture is the engine's (ADR 0738), the snapshot the store's.

### D2. The limit

**1.6 s**: 4 periods of the Studio's feed poll (`FEED_POLL_MS` 400 ms), ADR 0188 C3-St ("within 4 Studio periods") at the
Electron Studio's period, as ADR 0805 D5, ADR 0859 D3 and ADR 1031 D2 take it. For a new snapshot: from the moment the
test first sees it in the store (its own read of `store.rts` with the Studio's reader `src/main/data/tsstore.ts`, every 50
ms) to the moment the panel's field view has drawn the picture of it or of a later snapshot (`data-ready`, `data-snapshot`
at least its index and `data-iso` set, finding 3). Only snapshots the test first sees after the panel's first picture are
timed: the first picture (the field view's first opening and the first derive) is recorded, not limited, as in ADR 1031.
For the run's end: from the client's reading of `wait_run` terminal. The moment the end's wait answers is added to the
samples (ADR 0859 amendment 2).

### D3. `docs/mcp-tools.md`

ADR 1031's sentence on field panels that follow a run is moved, unchanged, from the show_view section to a paragraph of
its own after the paragraph "Which Studios have the project open", and a sentence on picture panels is added to it,
linking this ADR. The show_view section is then the text `u1` requires (finding 7). Taken on the maintainer's standing
instruction of 2026-11-11 (take the recommendation): the page is in the brief's list of owned files, and no test is
edited.

## Checks (rule 14)

The new spec `apps/studio-web/tests/e2e/canvas-f1146.spec.ts`, one test "E1 to E6: ...", serial, on a copy of
`example-projects/quick-start` open in the packaged Studio, the test the MCP client (it spawns `rcfd-mcp --project`).
FIXED is `r-20261028T152641-f8c2` (a finished run of `cases/cavity-re100.toml`). The live run L is `start_run {case:
cases/cavity-re100.toml, max_steps: 2400, set: ["mesh.nx=64", "mesh.ny=64", "output.store_interval=200",
"solver.tolerance_u=1e-12", "solver.tolerance_p=1e-12"], reason}`: 4096 cells, a snapshot every 200 steps (12 in all), the
tolerances out of reach so that it runs its 2400 steps (about 14 s at finding 6's pace). Once the test sees L's first
snapshot in the store it calls `show_view` of G: `{version: 1, title, layout: {columns: 3}, panels: [0 picture {run L,
field p, picture iso, level 0}, 1 picture {run L, field p, snapshot 0, picture iso, level 0}, 2 picture {run FIXED, field
p, picture iso, level 0}]}`. The panels are sampled every 50 ms from the view's showing until 1.6 s after E4; a sample's
panel shows a picture when its frame has `data-ready`, `data-snapshot` and `data-iso`. "The engine's picture of snapshot
k" is the client's `derive_picture {run, kind: iso, field: p, level: 0, snapshot: k}` (its `snapshot.index`,
`snapshot.step` and `triangles`), called after L ended.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | a1, a5 | e2e: `show_view` of G from the `rcfd-mcp` client | the canvas root has G's id and 3 panels within 1.6 s of the tool's result; panel 0's first picture recorded | ADR 0805 D5 (4 periods of `FEED_POLL_MS`, ADR 0188 C3-St) | 0.6 s | 2.7 | code verification |
| E2 | a1, a2, a5 | e2e: every snapshot k of L's store (as it holds them at the end) that the test first saw after panel 0's first picture | panel 0 shows the picture of k or of a later snapshot within 1.6 s of the test first seeing k; the largest time recorded | F-1146 acceptance (ADR 0188's poll limit); D2 | 0.8 s | 2.0 | code verification |
| E3 | a1, a2 | e2e: panel 0's samples | the pictures of at least 2 distinct snapshots above panel 0's first and below L's last drawn before the client reads L's end; every distinct picture drawn (snapshot, step, `data-iso`) has the step and triangles of the engine's picture of its snapshot, whose `snapshot.index` is its `data-snapshot` | F-1146 acceptance ("the picture derived from that run's latest snapshot", "the engine deriving the picture again for each new snapshot"); G3 | 8 snapshots | 4 | code verification |
| E4 | a1 | e2e: from the client's reading of L's end (`wait_run` terminal) | panel 0 shows the picture of L's last snapshot (index the store's count less 1) within 1.6 s; its step and triangles those of the engine's picture of the last snapshot, whose index is that one | ADR 0188 C3-St, as ADR 1031 E4 | 0.5 s | 3.2 | code verification |
| E5 | a3 | e2e: panel 1's samples, from its first drawing to 1.6 s after E4 | every drawn sample at `data-snapshot` 0 with the step of the engine's picture of snapshot 0 (index 0), and every `data-iso` it shows equal to that picture's triangles; at least 1 sample with panel 1's picture while panel 0 showed a picture past snapshot 0 | F-1146 acceptance ("a picture panel naming a snapshot keeps it") | as stated | exact | code verification |
| E6 | a4 | e2e: panel 2's samples (FIXED, no snapshot), and the elements of panels 0 to 2 | every drawn sample at FIXED's last snapshot with the step of the engine's picture of FIXED (no snapshot, index the last), every `data-iso` equal to its triangles, at least 1 sample with the picture; in no sample does a drawn panel have a `.cv-follow` element or lack `section.fv` as its direct child | F-1146 acceptance ("every default unchanged"); finding 4 | as stated | exact | unchanged default output |
| L1 | a4 | unedited existing e2e specs on the branch's packaged Studio: `canvas-f976`, `canvas-f977`, `canvas-f978`, `canvas-f984`, `canvas-f986-a2`, `canvas-f1008`, `export-view-f980`, `structural-run-f990`, in one `npx playwright test ... --project=electron` | pass (the skips of their own `test.skip` lines as written) | rule 2; rule 3 | pass | exact | unchanged default output |
| L2 | a4 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| L3 | a4 | `git diff --name-only 59b93a20c1e485d586f07d65dc257cc0d1918966 <head>` | only `Canvas.tsx`, the new spec and its mutation patch, `docs/mcp-tools.md`, this ADR and `docs/roadmap/proposals/1043-F-1146.json`: no engine file, golden, `baseline_hashes.rs`, existing test, `docs/roadmap.json`, ledger or index | the brief's list of owned files; rule 3 | as stated | exact | unchanged default output |
| L4 | a4 | the existing test files that read `docs/mcp-tools.md`: `cargo test -p rcfd-mcp --release --test show_view_section_f1007 --test show_view_description_f1005 --test doc_counts_f1021` and `cargo test -p rcfd-api --release --test errors_catalogue_adr0730` | every test passes and the ignored records stay ignored: `show_view_section_f1007` 7 passed, 0 failed, 4 ignored (at the base 6, 1 and 4, finding 7) | rule 2; rule 7 | pass | exact | unchanged default output |
| L5 | - | `npm run build` (the three `tsc --noEmit` of `typecheck`, then vite and tsc) and `npm run package:dir` in `apps/studio-web`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at 59b93a20c1e485d586f07d65dc257cc0d1918966 --start 1148 docs/roadmap/proposals/1043-F-1146.json`; `git apply --check` of the committed patch | exit 0 each | rule 7; rule 9; rule 16 | pass | exact | code verification |

E1 to E6 are one run of `npx playwright test tests/e2e/canvas-f1146.spec.ts --project=electron` in `apps/studio-web`, after
`npm run build` and `npm run package:dir` (L5), with `CARGO_TARGET_DIR` the scratch target so that the packaged engine and
`findMcp` are the base's binaries built above. No crate is touched, so `cargo fmt` and `cargo clippy` of the crates touched
and their `--lib` tests are the empty set: L3 shows it (the step-0 runs of `scripts/fmt_check.py rcfd-mcp` and clippy of
`rcfd-mcp` were to test the commands). The Studio has no formatter; its typecheck is in L5 and is run before each commit.
`python scripts/process_report.py --check` is run last and its result reported (rule 7). Each registered run is made once.

### Negative controls and mutations (rule 16)

Controls inside the rows: E5 (a picture panel that names a snapshot does not move), E6 (a finished run's picture panel is
drawn as before, with no wrapper). Mutations, on a scratch copy of the final code commit (`git archive`, its own `npm ci`,
build and package for each, the engine of the scratch target), each run once with `canvas-f1146.spec.ts` alone:

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| M1 | the route of a picture panel with no snapshot to `RunFieldPanel` taken only when it names no run (`panel.snapshot === undefined && panel.run === undefined`): it is drawn by `FieldPanel` as before F-1146 | panels 0 and 2 of G (picture panels of a run with no snapshot); not panel 1 | E4 (its wait for the picture of L's last snapshot times out at 30 s; E2 and E3 would miss too) |
| M2 | the route taken for every picture panel (`panel.snapshot !== null`): a panel naming a snapshot follows too | panel 1 of G | E5 (panel 1 leaves snapshot 0) |
| M3 | in `DerivedControls.tsx` `useDerived`, the effect's dependency `snapshot` replaced by `snapshot === null`: the engine is asked for the picture of the first snapshot shown only, not again for a new one | every field view with a picture whose shown snapshot changes: panel 0 of G | E4 (the picture of L's last snapshot never current, `data-iso` absent; the wait times out at 30 s) |
| M4 | `RunFieldPanel` wraps its field view in `div.cv-follow` with `data-follow-run` | panels 0 and 2 of G (their elements) | E6 (samples with a panel not bare) |

M1 is committed as `apps/studio-web/tests/e2e/canvas-f1146.spec.mutation.patch`, made with `git diff`, first line
`# expect-fail: cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/canvas-f1146.spec.ts --project=electron`,
the form of ADR 1031's committed patch. The brief's `--target-dir target/mutation` is for a cargo command; this command
builds no Rust, so it has none (a deviation from the brief's words, recorded here before the run, as ADR 1031 did).

## Size

Size (agent): done; 0; 7; 2; 160000

(Expected outcome done; no further registration; seven heavy runs on the shared machine: the build, package and spec of E1
to E6, the eight specs of L1, the release tests of L2 and L4, and the four packaged mutation runs counted as four; two
questions for the maintainer; about 160 000 bytes read.)

## Decision rule

**done** for F-1146 if E1 to E6 hold in their registered run with no amendment, L1 to L5 pass (the defaults bit-identical:
L2, L3 and the unedited specs and tests of L1 and L4) and each of M1 to M4 is caught by its registered check; **partial**
otherwise, naming the check that missed. A missed limit is recorded with its number and held as a `*_known_miss` record
(rule 2).

## Not covered

- A live run whose snapshots come faster than the panel's cycle (finding 8): the panel may pass over pictures while it
  runs and show the last one once the run pauses or ends; question 2.
- The exported page (`export_view` refuses picture panels, ADR 0854); unchanged.
- A run whose store holds no snapshot yet: the engine refuses its picture panel (finding 5); unchanged. An iso level that
  leaves the field's range at a later snapshot: the field view shows the engine's refusal for that snapshot, as its own
  controls do; not tested.
- Picture kinds other than the iso-surface in the live test (slice, cut, streamlines go through the same `useDerived`
  path of finding 3; F-984's E2 draws each of a finished run, L1).
- The whole `npm test` (the lead's push runs it; the brief says no `npm test`); Linux and macOS.

## Open questions for the maintainer

- **Q1. ADR 1031's sentence and `u1` of `show_view_section_f1007` (for the lead).** At the base, u1 fails (finding 7)
  because F-1008 added a sentence inside the show_view section. (a) move the sentence out of the section (D3, a docs edit
  in this brief's file; no test edit); (b) an amendment that lets u1 accept later sentences (an existing test edit, the
  maintainer's word); (c) hold u1 as a known miss. (a) is taken here on the standing instruction of 2026-11-11 (take the
  recommendation), since it edits no test and changes no default. Recommendation: (a); and that the lead's per-merge
  checks include the test files that read a page a branch edits.
- **Q2. Pace of a live run's pictures (scope).** (a) as registered: the panel draws the picture of the latest snapshot it
  shows, and a new snapshot drops a picture not yet made; (b) the panel keeps a picture being made until it is drawn
  before it moves on, so a fast run still shows a picture every cycle. (b) changes the field view (`FieldViewport` or
  `useDerived`), not in this brief's files. Recommendation: (b), as an item of its own if a fast live run needs it.

## Amendment 1 (2026-12-05): the engine binary the package needs

Written after the registered run and before any further code or run; nothing above is changed.

**What the registered run gave.** At the code commit 11163c3c and the patch commit 1bfc8f26, in `apps/studio-web`:
`npm run build` exit 0; `npm run package:dir` **exit 1**, "engine: rcfd-solid-run.exe not in" the scratch target's
`release` folder (the package takes the four programs of `ENGINE_BINARIES` in `scripts/installer-config.mjs`, and
`rcfd-solid-run` is `rcfd-workspace`'s; the set-up built `rcfd-cli`, `rcfd-runner` and `rcfd-mcp` only). The spec was
then run, once, and failed in `beforeAll` before its test began (`launchStudio`: no `out/packaged.json`), 0 ms into the
test: no check of E1 to E6 was reached. The run does not decide E1 to E6; L5's `package:dir` missed in it (exit 1), its
cause the set-up's build, not the Studio or the spec.

**Corrected set-up.** `cargo build --release -p rcfd-workspace` into the same scratch target (the base's
`rcfd-solid-run`, unchanged code), then `npm run package:dir` and `npx playwright test tests/e2e/canvas-f1146.spec.ts
--project=electron` in `apps/studio-web`, each once, with no change to the code, the spec, a limit or a check. That run
is the run of E1 to E6 and of L5's `package:dir`; the miss above stays recorded. The mutation runs (M1 to M4) build the
same four programs' package. The decision rule is unchanged: E1 to E6 hold only in a run after this amendment.

## Amendment 2 (2026-12-05): the picture of the live test is a slice

Written after amendment 1's run and before any further code or run; nothing above is changed.

**What amendment 1's run gave.** `cargo build --release -p rcfd-workspace` exit 0; `npm run package:dir` **exit 0**
(L5's package step, met in this run); the spec, once: `derive_picture` of FIXED (iso, p = 0) answered, `start_run`
started L, and `show_view` of G was refused, error 1003 at `panels[0].picture`, `panels[1].picture` and
`panels[2].picture`: "a 2D store (one cell layer) has no volume for an iso-surface" (`picture_ref` in `view.rs`, lines
806 to 813, which finding 5 did not name; the exploration of finding 6 used `rcfd post derive`, which makes an iso-surface
of a 2D store, and the field view's own controls refuse it too, `availability` in `src/renderer/field/derived.ts` line
121). The test failed before E1: no check of E1 to E6 was reached; the run does not decide. Its runner was ended by the
spec's `afterAll`; no process of the run was left (checked by a search of the process list).

**Corrected test.** The picture of the three panels of G becomes the slice of p at y = 0.5 m: `{field: p, picture:
slice, axis: y, at: 0.5}`, inside the cavity of L and of FIXED (both 1 m square, `at_inside`), drawn by the field view
in its iso layer, its frame's `data-slice` the engine's triangles of the shown snapshot (the same `useDerived`,
`current` and `drawnNow` path as `data-iso`, finding 3; ADR 0854 E2 checks it). "The engine's picture of snapshot k" is
`derive_picture {run, kind: slice, field: p, axis: y, at: 0.5, snapshot: k}`. In E1 to E6, read `data-slice` for
`data-iso` and "slice" for "iso"; every limit, the live run L, the timings, the sampling and the mutations M1 to M4 are
unchanged (M3's reach is the slice's `useDerived`). Explored on the scratch store of finding 6 after that run (not a
check): `rcfd post derive --kind slice --field p --axis y --at 0.5` gives 256 triangles at snapshots 0 and 11, its range
-0.0280 to 0.0011 and -0.0353 to -0.0024. A slice's triangles are those of the cells it cuts, the same at every snapshot
of a mesh, so E3's equality of triangles checks the step and snapshot of each picture and not its values; that the
picture is the one made for the shown snapshot is held by `data-slice` itself (its key, finding 3) and by M3.

The spec keeps the registered test, renamed by nothing, as `test.skip` with this amendment's reason (the record of the
defective set-up, rule 2), and adds the test "E1 to E6 (amendment 2, the slice): ...", the same body with the slice. The
corrected run is `npx playwright test tests/e2e/canvas-f1146.spec.ts --project=electron` once, after `npm run build` and
`npm run package:dir` of the spec's commit (its build and package are not further checks of L5). The decision rule is
unchanged; E1 to E6 hold only in a run after two amendments.

**The lead's note of the same day (a set-up point, no check changed).** The lead moves ADR 1031's sentence out of the
show_view section on main too (after the paragraph "Which Studios have the project open"), as D3 does here; this
work's text is outside that section, and `show_view_section_f1007` is in L4. The two edits may meet at the merge; the
merged page has the sentence once, outside the section.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: 997fe3b9 (this registration, alone), 11163c3c (the Studio
change, the spec and the `docs/mcp-tools.md` paragraph), 1bfc8f26 (the committed mutation M1), c181f9a0 (amendment 1,
alone), 100b589d (amendment 2, alone), c9b66ccb (the spec's corrected test), then this addendum and the proposal. Each
run was made once: the registered run and amendment 1's run did not decide E1 to E6 (amendments 1 and 2); amendment 2's
run is the run of E1 to E6. `CARGO_TARGET_DIR` the scratch target; the packaged engine and `findMcp` were the base's
binaries (`rcfd-workspace` built at amendment 1).

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| E1 | G shown within 1.6 s | 460 ms; panel 0 first drew the picture of snapshot 0 of L (`r-20261205T050132-a209`) 1235 ms after the result (recorded) | yes (amendment 2's run) |
| E2 | each snapshot first seen after panel 0's first picture has its picture (or a later one's) drawn within 1.6 s | 10 snapshots, 9 timed, the largest time 335 ms, none late | yes (amendment 2's run) |
| E3 | pictures of at least 2 snapshots past the first and before the last drawn while L ran; each equal to `derive_picture` | 8 (1 to 8); 10 distinct pictures drawn (0 to 9, 256 triangles each), 0 not equal | yes (amendment 2's run) |
| E4 | the picture of L's last snapshot within 1.6 s of the client reading the end, as `derive_picture` gives it | 143 ms; `finished`, snapshot 9 (step 2000, 256 triangles; the engine's last index 9) | yes (amendment 2's run) |
| E5 | panel 1 at snapshot 0 with its picture in every sample; at least 1 sample while panel 0's picture was past 0 | 149 samples, 0 not at snapshot 0 (step 200, engine index 0, 256 triangles); 133 while panel 0 was past 0 | yes (amendment 2's run) |
| E6 | panel 2 at FIXED's last snapshot with its picture in every sample, at least 1; no panel wrapped | 149 samples, 149 with the picture, 0 not at snapshot 24 (step 121, 128 triangles, engine index 24); 0 samples with a panel not bare | yes (amendment 2's run) |
| L1 | the eight unedited specs pass | 29 passed, 0 failed, 1.4 min (`canvas-f976` 3, `canvas-f977` 8, `canvas-f978` 3, `canvas-f984` 4, `canvas-f986-a2` 3, `canvas-f1008` 1, `export-view-f980` 6, `structural-run-f990` 1) | yes |
| L2 | `baseline_hashes` passes | 3 passed, 0 failed, 1 ignored (the file's own record) | yes |
| L3 | only the owned files changed from the base | `git diff --name-only` of the base and the head that holds this addendum: see addendum 2 | see addendum 2 |
| L4 | the test files that read `docs/mcp-tools.md` pass, `show_view_section_f1007` 7, 0, 4 | `show_view_section_f1007` 7 passed, 0 failed, 4 ignored (u1 passes; it failed at the base); `show_view_description_f1005` 4 passed; `doc_counts_f1021` 4 passed; `errors_catalogue_adr0730` 5 passed | yes |
| L5 | build, package, `docs_site`, proposal check, patch applies, each exit 0 | registered run: `npm run build` exit 0, **`npm run package:dir` exit 1** (amendment 1); amendment 1's run: package exit 0; amendment 2's run: build and package exit 0; `docs_site` 2 passed (before this addendum, which adds no link); the proposal check and `git apply --check`: addendum 2 | **no** in the registered run (package), see addendum 2 |

The live run ended at step 2000, not 2400: `finished` with 10 snapshots (the case's `solver.max_iterations` is 2000,
below `max_steps`); E2 and E3 are as registered with the snapshots it wrote. The slice's triangles are the same at every
snapshot (amendment 2): E3's equality checks the step and index of each picture; that each is the picture made for its
snapshot is held by `data-slice` and M3.

### Mutations

Each run once on a scratch copy of c9b66ccb (`git archive`, its own `npm ci`, then for each mutation a fresh `npm run
build`, `npm run package:dir` and the spec alone), the files restored after each:

| Id | Caught by |
|---|---|
| M1 (committed as `canvas-f1146.spec.mutation.patch`) | E4: its wait for the picture of L's last snapshot timed out at 30 s (spec line 251); exit 1 |
| M2 | E5: panel 1 followed the run, 146 of 155 samples not at snapshot 0 (spec line 328) |
| M3 | E4: the wait timed out at 30 s (spec line 251): the picture of a later snapshot was never made |
| M4 | E6: 148 of 157 samples with a panel not bare (spec line 334) |

No Studio, `rcfd-mcp` or runner process of these runs was left (a search of the process list after them).

Deviations: amendments 1 and 2 (set-up: the package's engine binary; the iso-surface refused on a 2D store, a slice
used); the committed patch's command has no `--target-dir`, as registered; the lead's note on the docs section
(amendment 2). Not run: the whole `npm test` (the brief), Linux and macOS. No crate touched: no `cargo fmt`, `clippy` or
`--lib` run of a touched crate (L3); the step-0 `fmt_check.py rcfd-mcp` exit 0 and clippy of `rcfd-mcp` exit 0 were at
the base. No golden changed.

Actual size: partial; 0; 7; 2; 175000.

Decision by the registered rule: **partial**. E1 to E6 and every L row but L5's package step held, and M1 to M4 were
caught, but E1 to E6 held only in a run after two amendments and L5's `package:dir` missed in the registered run; the
rule asks for the registered run with no amendment. Nothing of the acceptance is missing in the code; what is missing is
a run of the acceptance in a registered run without amendment.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1043, 2026-12-05, partial: a picture panel naming a run and no snapshot follows that run's latest snapshot while it is live (RunFieldPanel with its picture; the field view asks the engine for each shown snapshot's picture); in the e2e from the rcfd-mcp binary every new snapshot's slice was drawn within 335 ms (limit 1.6 s) as derive_picture gives it, the end within 143 ms, a panel naming snapshot 0 kept it in 149 of 149 samples, the fixed run's panel unchanged; 29 existing canvas specs and baseline_hashes pass; M1 to M4 caught; partial only because the run held after two set-up amendments.

> Gap: Every clause held, but only in the run after amendments 1 (the package lacked rcfd-solid-run) and 2 (show_view refuses an iso-surface on the 2D cavity; the test uses a slice); the registered decision rule asks for the registered run without amendment. The lead may take the amended run, or have the spec's slice test run once as registered.

> Follow-ups: none.

The same entries are `docs/roadmap/proposals/1043-F-1146.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (cba82d79); nothing above is changed. L3: `git diff --name-only
59b93a20c1e485d586f07d65dc257cc0d1918966 cba82d79` lists `Canvas.tsx`, `canvas-f1146.spec.ts`, its mutation patch,
`docs/mcp-tools.md`, this ADR and `docs/roadmap/proposals/1043-F-1146.json`, and nothing else: met. L5: `git apply
--check` of the committed patch exit 0; `python scripts/roadmap_proposals.py check --at
59b93a20c1e485d586f07d65dc257cc0d1918966 --start 1148 docs/roadmap/proposals/1043-F-1146.json` exit 0 ("F-1146: todo ->
partial; gap set; note + 601 characters"); `docs_site` 2 passed (addendum 1); with the package step's miss in the
registered run, L5 is met in the amended runs only. `python scripts/process_report.py --check`: one failure, "generated
file is not current: docs/adr/index.md", left to the lead (rules 7 and 9). Decision by the registered rule: **partial**,
as addendum 1 says.
