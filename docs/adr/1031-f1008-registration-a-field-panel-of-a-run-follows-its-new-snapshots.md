# ADR 1031: F-1008 registration: a field panel of a run with no snapshot follows that run's new snapshots

Status: **REGISTERED 2026-12-05, written before any code of F-1008 was committed and before any run of its checks.**
What was done before this text: reading (below); a release build of `rcfd-cli`, `rcfd-runner`, `rcfd-mcp` and
`rcfd-workspace` of the base, unchanged, into the scratch target (not a check); `npm ci` in `apps/studio-web`; and, as the
lead's note asks (each mutation compiled before it is registered), a draft of the Studio change and of the e2e spec in the
working tree, uncommitted, type-checked with `npm run typecheck` alone and with each of the three mutations M1 to M3
applied (each compiled). No test was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1008-field-panel-follows-run.md` ([the brief](briefs/f1008-field-panel-follows-run.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1008-field-panel-follows-run`,
at the brief's commit 076c902e (`076c902e10bd636c334d4981136b98d981c35831`), the base of every comparison below. Scratch
folder `E:/projects/cfd/w49i-work/f1008-field-panel-follows-run-scratch`.

## The item

The acceptance of F-1008 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A field panel naming a run and no snapshot shows that run's latest snapshot while it is live, within ADR 0188's poll limit, shown by an e2e test that drives the open Studio from the rcfd-mcp binary; a panel naming a snapshot keeps it; every default unchanged.

Clauses: **a1** a field panel naming a run and no snapshot shows that run's latest snapshot while it is live, within ADR
0188's poll limit; **a2** a panel naming a snapshot keeps it; **a3** every default unchanged; **a4** shown by an e2e test
that drives the open Studio from the `rcfd-mcp` binary. It comes from question 1, option (b), of
[ADR 0859](0859-f986-registration-plot-and-field-panels-that-follow-a-cases-newest-run.md), taken by the lead on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; ADR 0859 in full (with its
amendments, addenda and answers). Of [ADR 0188](0188-adr-0173-amendment-4-f273-registration-project-journal-and-change-feed.md)
C3-St (line 252); of [ADR 0805](0805-f976-registration-a-view-specification-and-show-view.md) D5. The Studio's
`src/renderer/canvas/Canvas.tsx` whole; of `src/renderer/field/FieldViewport.tsx` its props, the reopen effect (lines 342
to 371) and the field effect (lines 373 to 400); `src/shared/project.ts` `FEED_POLL_MS` and `RUN_POLL_MS`; of
`src/renderer/workspace/RunWorkspace.tsx` `LIVE_STORE_MS`; of `crates/rcfd-workspace/src/view.rs` `field_ref` (a field panel
of a run is refused while its store holds no snapshot). The existing e2e specs that draw a field panel or pin the canvas:
`canvas-f986-a2.spec.ts` and `canvas-f976.spec.ts` whole; of `canvas-f977.spec.ts`, `canvas-f978.spec.ts`,
`canvas-f984.spec.ts`, `export-view-f980.spec.ts`, `structural-run-f990.spec.ts` and `packaged-solid-run-f1003.spec.ts` the
parts that read a field panel (found by a search for `field`, `fv-`, `snapshot` and `cv-follow` in every canvas and export
spec; `canvas-f979*.spec.ts` and `export-view-f996.spec.ts` have none); the unit specs that read `Canvas.tsx` (none; the
canvas-f984 E3 reads it for colour literals). Of the support code `tests/support/project.ts` (`findMcp`),
`scripts/package-dir.mjs` and `scripts/installer-config.mjs` (`ENGINE_BINARIES`); of `scripts/push_main.py` the mutation
patch handling; of `scripts/process_report.py` sections c and r; the view specification paragraph of `docs/mcp-tools.md`.
Bytes read: about 155 000.

What the reading shows, before any code:

1. **Today.** `Panel` draws a `field` panel with `run` (and no `case`) by `FieldPanel`: it opens the run's store once, at
   mount, and draws the snapshot it names or, with none named, the last one the store held then. It does not move on as a
   live run writes more (ADR 0859, not covered, first point).
2. **The follow of F-986.** `CaseFieldPanel` (ADR 0859 D2) opens the store of its run again on each change of the run's
   state or step and, while the run is active (`isActiveRunState`), `LIVE_STORE_MS` (250 ms) after the last open answered,
   and draws `FieldViewport` at the last snapshot with `reopen` the number of snapshots (F-810). Its wrapper
   `div.cv-follow` carries `data-follow-run`.
3. **What pins the elements of a field panel of a run.** `canvas-f986-a2.spec.ts` E9 requires the field panel of the
   fixed run (`field {run FIXED, field p}`, no snapshot) to have no `.cv-follow` element (`run: null`, line 327) and the
   same snapshot and range at the start and the end. The other specs read `section.fv`, `.fv-frame` and its `data-*`
   inside the panel. So the follow of a run's panel must add no wrapper, and a finished run's panel must draw what it drew.
4. **`FieldViewport` with `reopen`.** `reopened` starts at the first `reopen`, so a `reopen` that never changes opens
   nothing more: for a run that is not live, the view with `reopen` n draws what the view without it drew.
5. **The engine** refuses a field panel of a run whose store holds no snapshot (`field_ref`, 1003 at `panels[i].run`), so
   the test shows its view once the live run's store holds its first snapshot. No engine file changes; no tool, schema,
   golden, Studio inventory or exported page changes.

## Design

### D1. The Studio (`apps/studio-web/src/renderer/canvas/Canvas.tsx`, the only source file changed)

- The follow of `CaseFieldPanel` is moved, unchanged, into a hook `useFollowedStore(view, run)` that gives the run's row,
  its store and the store as last read; `CaseFieldPanel` uses it and draws what it drew (the same wrapper and hooks).
- A `field` panel with no `case` and no `snapshot` is drawn by a new `RunFieldPanel`: `useFollowedStore` of its `run`, and
  `FieldViewport` at the last snapshot with `reopen` the number of snapshots, with no wrapper (finding 3). While its store
  holds no snapshot nothing is drawn, as `FieldPanel` drew nothing then.
- A `field` panel with `snapshot` (and every `picture` panel) is drawn by `FieldPanel`, unchanged: it keeps the snapshot it
  names (a2). No other panel changes, nor `model.ts`, `src/shared/`, `src/main/`, CSS or any engine file. The canvas
  computes nothing (G16, G23): the snapshot drawn is the store's last, read by the field view itself.

For a run that is not live the store is read at mount and again only when the run's listed state or step changes (no new
snapshot, so nothing is drawn again, D1 keeps the same object); the last snapshot is drawn, as before (a3, finding 4).

### D2. The limit

**1.6 s**: 4 periods of the Studio's feed poll (`FEED_POLL_MS` 400 ms), ADR 0188 C3-St ("within 4 Studio periods") at the
Electron Studio's period, as ADR 0805 D5 and ADR 0859 D3 take it. For a new snapshot: from the moment the test first sees
it in the store (its own read of `store.rts` with the Studio's reader `src/main/data/tsstore.ts`, every 50 ms) to the
moment the panel's field view has drawn it or a later one (`data-ready` with `data-snapshot` at least its index), as ADR
0859 D3. Only snapshots the test first sees after the panel's first drawing are timed: the first drawing of a 4096-cell
field (about 1 s after `show_view`'s result in ADR 0859's E5) is recorded, not limited, as it was there. For the run's
end: from the client's reading of `wait_run` terminal. The moment the end's wait answers is added to the panel's samples
as the drawing of the last snapshot (ADR 0859 amendment 2: never earlier than the drawing).

## Checks (rule 14)

The new spec `apps/studio-web/tests/e2e/canvas-f1008.spec.ts`, one test "E1 to E6: ...", serial, on a copy of
`example-projects/quick-start` open in the packaged Studio, the test the MCP client (it spawns `rcfd-mcp --project`).
FIXED is `r-20261028T152641-f8c2` (a finished run of `cases/cavity-re100.toml`). The live run L is `start_run {case:
cases/cavity-re100.toml, max_steps: 600, set: ["mesh.nx=64", "mesh.ny=64", "output.store_interval=40",
"solver.tolerance_u=1e-12", "solver.tolerance_p=1e-12"], reason}`: 4096 cells, a snapshot every 40 steps (15 in all), the
tolerances out of reach so that it runs its 600 steps (ADR 0859 measured 400 such steps in 4.45 s). Once the test sees L's
first snapshot in the store it calls `show_view` of G: `{version: 1, title, layout: {columns: 3}, panels: [0 field {run L,
field p}, 1 field {run L, field p, snapshot 0}, 2 field {run FIXED, field p}]}`. The panels are sampled every 50 ms from
the view's showing until 1.6 s after E4.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | a1, a4 | e2e: `show_view` of G from the `rcfd-mcp` client | the canvas root has G's id and 3 panels within 1.6 s of the tool's result; panel 0's first drawing recorded | ADR 0805 D5 (4 periods of `FEED_POLL_MS`, ADR 0188 C3-St) | 0.6 s | 2.7 | code verification |
| E2 | a1, a4 | e2e: every snapshot k of L's store (as it holds them at the end) that the test first saw after panel 0's first drawing | panel 0 draws k or a later snapshot within 1.6 s of the test first seeing k; the largest time recorded | F-1008 acceptance (ADR 0188's poll limit); D2 | 0.6 s | 2.7 | code verification |
| E3 | a1 | e2e: panel 0's samples | at least 2 distinct snapshots above panel 0's first and below L's last drawn before the client reads L's end; every distinct snapshot drawn has `data-step` and `data-range` equal to `snapshot.step` and `min max` of the client's `field_summary {run: L, field: p, step}`, whose `snapshot.index` is its `data-snapshot` | F-1008 acceptance ("that run's latest snapshot while it is live"); G3 | 5 snapshots | 2.5 | code verification |
| E4 | a1 | e2e: from the client's reading of L's end (`wait_run` terminal) | panel 0 shows L's last snapshot with the step and range of `field_summary {run: L, field: p}` within 1.6 s | ADR 0188 C3-St, as ADR 0859 E9 | 0.6 s | 2.7 | code verification |
| E5 | a2 | e2e: panel 1's samples, from its first drawing to 1.6 s after E4 | every sample at `data-snapshot` 0, with the step of its first drawing, whose `field_summary` index is 0 and range its `data-range`; at least 1 sample taken while panel 0 was past snapshot 0 | F-1008 acceptance ("a panel naming a snapshot keeps it") | as stated | exact | code verification |
| E6 | a3 | e2e: panel 2's samples (FIXED, no snapshot), and the elements of panels 0 to 2 | every drawn sample at FIXED's last snapshot with the step and range of `field_summary {run: FIXED, field: p}`, at least 1 sample; in no sample does a drawn panel have a `.cv-follow` element or lack `section.fv` as its direct child | F-1008 acceptance ("every default unchanged"); finding 3 | as stated | exact | unchanged default output |
| L1 | a3 | unedited existing e2e specs on the branch's packaged Studio: `canvas-f976`, `canvas-f977`, `canvas-f978`, `canvas-f984`, `canvas-f986-a2`, `export-view-f980`, `structural-run-f990`, in one `npx playwright test ... --project=electron` | pass (the skips of their own `test.skip` lines as written) | rule 2; rule 3 | pass | exact | unchanged default output |
| L2 | a3 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| L3 | a3 | `git diff --name-only 076c902e10bd636c334d4981136b98d981c35831 <head>` | only `Canvas.tsx`, the new spec and its mutation patch, `docs/mcp-tools.md`, this ADR and `docs/roadmap/proposals/1031-F-1008.json`: no engine file, golden, `baseline_hashes.rs`, existing test, `docs/roadmap.json`, ledger or index | the brief's list of owned files; rule 3 | as stated | exact | unchanged default output |
| L4 | - | `npm run build` (the three `tsc --noEmit` of `typecheck`, then vite and tsc) and `npm run package:dir` in `apps/studio-web`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at 076c902e10bd636c334d4981136b98d981c35831 --start 1146 docs/roadmap/proposals/1031-F-1008.json`; `git apply --check` of the committed patch | exit 0 each | rule 7; rule 9; rule 16 | pass | exact | code verification |

E1 to E6 are one run of `npx playwright test tests/e2e/canvas-f1008.spec.ts --project=electron` in `apps/studio-web`, after
`npm run build` and `npm run package:dir` (L4), with `CARGO_TARGET_DIR` the scratch target so that the packaged engine and
`findMcp` are the base's binaries built above. No crate is touched, so `cargo fmt` and `cargo clippy` of the crates touched
and their `--lib` tests are the empty set: L3 shows it. The Studio has no formatter; its typecheck is in L4.
`python scripts/process_report.py --check` is run last and its result reported (rule 7). Each registered run is made once.

### Negative controls and mutations (rule 16)

Controls inside the rows: E5 (a panel that names a snapshot does not move), E6 (a finished run's panel is drawn as before,
and no wrapper). Mutations, on a scratch copy of the final code commit (`git archive`, its own `npm ci`, build and
package, the engine of the scratch target), each run once with `canvas-f1008.spec.ts` alone and restored afterwards:

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| M1 | the route of a field panel of a run with no snapshot to `RunFieldPanel` taken only when it names no run (`panel.snapshot === undefined && panel.run === undefined`): it is drawn by `FieldPanel` as before F-1008 | panel 0 of G (a field panel of a run with no snapshot); not panels 1 and 2 | E4 (its wait for L's last snapshot times out at 30 s; E2 and E3 would miss too) |
| M2 | the route taken for every field panel of a run (`panel.snapshot !== null`): a panel naming a snapshot follows too | panel 1 of G | E5 (panel 1 leaves snapshot 0) |
| M3 | `RunFieldPanel` wraps its field view in `div.cv-follow` with `data-follow-run` | panels 0 and 2 of G (their elements) | E6 (samples with a panel not bare) |

M1 is committed as `apps/studio-web/tests/e2e/canvas-f1008.spec.mutation.patch`, made with `git diff`, first line
`# expect-fail: cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/canvas-f1008.spec.ts --project=electron`,
the form of the Studio's committed patches (for example `provenance-gap-f1000.spec.mutation.patch`). The brief's
`--target-dir target/mutation` is for a cargo command; this command builds no Rust, so it has none (a deviation from the
brief's words, recorded here before the run).

## Size

Size (agent): done; 0; 5; 1; 155000

(Expected outcome done; no further registration; five heavy runs on the shared machine: the build, package and spec of E1
to E6, the seven specs of L1, and the three packaged mutation runs counted as three; one question for the maintainer;
about 155 000 bytes read.)

## Decision rule

**done** for F-1008 if E1 to E6 hold in their registered run with no amendment, L1 to L4 pass (the defaults bit-identical:
L2, L3 and the unedited specs of L1) and each of M1 to M3 is caught by its registered check; **partial** otherwise, naming
the check that missed. A missed limit is recorded with its number and held as a `*_known_miss` record (rule 2).

## Not covered

- A `picture` panel of a run with no snapshot keeps F-984's meaning (the last snapshot when drawn); question 1.
- The exported page (`export_view`): a page is drawn once, at the time of the export; nothing of it changes.
- A run whose store holds no snapshot yet: the engine refuses its field panel (finding 5); unchanged.
- The whole `npm test` (the lead's push runs it; the brief says no `npm test`); Linux and macOS.

## Open questions for the maintainer

- **Q1. A picture panel of a run with no snapshot (scope).** (a) keep F-984's meaning, the last snapshot when drawn; (b) it
  follows the run's latest snapshot as a field panel does now, the engine deriving the picture again for each new snapshot.
  (b) asks the engine for a derived picture per snapshot of a live run and is not in F-1008's acceptance, so it is not
  taken here (rule 6). Recommendation: (b), as an item of its own.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: 219eaab8 (this registration, alone), f461c91d (the Studio
change, the spec and the `docs/mcp-tools.md` sentence), ddf6da27 (the committed mutation M1), then this addendum and the
proposal. Each registered run was made once, with no amendment. `CARGO_TARGET_DIR` the scratch target; the packaged
engine and `findMcp` were the base's binaries built before the registration.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| E1 | G shown within 1.6 s | 359 ms; panel 0 first drew snapshot 3 of L (`r-20261205T033006-b0f6`) 1302 ms after the result (recorded) | yes |
| E2 | each snapshot first seen after panel 0's first drawing drawn (it or a later one) within 1.6 s | 15 snapshots, 10 timed, the largest time 409 ms, none late | yes |
| E3 | at least 2 snapshots past the first and before the last drawn while L ran; each equal to `field_summary` | 10 (4 to 13); 12 distinct drawn, 0 not equal | yes |
| E4 | L's last snapshot within 1.6 s of the client reading the end | 76 ms; `finished`, snapshot 14 (step 600, range -1.3376917839050293 2.0902552604675293) | yes |
| E5 | panel 1 at snapshot 0 in every sample; at least 1 sample while panel 0 was past 0 | 81 samples, 0 not at snapshot 0 (step 40, engine index 0, range -1.3336269855499268 2.0707783699035645); 77 while panel 0 was past 0 | yes |
| E6 | panel 2 at FIXED's last snapshot in every sample, at least 1; no panel wrapped | 81 samples, 0 not at snapshot 24 (step 121, range -0.6143839359283447 1.179577350616455); 0 samples with a panel not bare | yes |
| L1 | the seven unedited specs pass | 28 passed, 0 failed, 1.5 min (`canvas-f976` 3, `canvas-f977` 8, `canvas-f978` 3, `canvas-f984` 4, `canvas-f986-a2` 3, `export-view-f980` 6, `structural-run-f990` 1) | yes |
| L2 | `baseline_hashes` passes | 3 passed, 0 failed, 1 ignored (the file's own ignored record) | yes |
| L3 | only the owned files changed from the base | see addendum 2 (run at the head that holds this addendum) | see addendum 2 |
| L4 | build, package, `docs_site`, proposal check, patch applies | `npm run build` exit 0, `npm run package:dir` exit 0; the rest in addendum 2 | see addendum 2 |

### Mutations

| Id | Caught by |
|---|---|
| M1 (committed as `canvas-f1008.spec.mutation.patch`) | E4: its wait for L's last snapshot timed out at 30 s (spec line 228); the spec exit 1 |
| M2 | E5: panel 1 followed the run (its first drawing snapshot 3, engine index 3, 80 of 80 samples not at snapshot 0; spec line 298) |
| M3 | E6: 77 of 77 samples with a panel not bare (spec line 305) |

Each was run once on a scratch copy of ddf6da27 (`git archive`, its own `npm ci`, build and package, then the spec
alone), the file restored after each. No Studio, `rcfd-mcp` or runner process of these runs was left.

Deviations: none from the registered runs; the committed patch's command has no `--target-dir`, as registered. Not run:
the whole `npm test` (the brief: no `npm test`; the lead's push runs it), `packaged-solid-run-f1003.spec.ts`, Linux and
macOS. No crate touched: no `cargo fmt`, `clippy` or `--lib` run (L3 shows it). No golden changed.

Actual size: done; 0; 5; 1; 160000.

Decision by the registered rule: **done** if addendum 2 finds L3 and L4 met; every other row is met with no amendment and
M1 to M3 are caught.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1031, 2026-12-05, done: a field panel naming a run and no snapshot follows that run's latest snapshot while it is live (the follow of F-986 moved into a hook, no wrapper); in the e2e from the rcfd-mcp binary every new snapshot of a 600-step live run is drawn within 409 ms of being written (limit 1.6 s) with field_summary's step and range, the end within 76 ms; a panel naming snapshot 0 kept it in 81 of 81 samples; the fixed run's panel unchanged; 28 existing canvas specs and baseline_hashes pass; M1 to M3 caught, M1 committed.

> Follow-ups: none.

The same entries are `docs/roadmap/proposals/1031-F-1008.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (914150de); nothing above is changed. L3: `git diff --name-only
076c902e10bd636c334d4981136b98d981c35831 914150de` lists `Canvas.tsx`, `canvas-f1008.spec.ts`, its mutation patch,
`docs/mcp-tools.md`, this ADR and `docs/roadmap/proposals/1031-F-1008.json`, and nothing else: met. L4: `git apply
--check` of the committed patch exit 0; `python scripts/roadmap_proposals.py check --at
076c902e10bd636c334d4981136b98d981c35831 --start 1146 docs/roadmap/proposals/1031-F-1008.json` exit 0 ("F-1008: todo ->
done; note + 537 characters"); `cargo test -p rcfd-cli --release --test docs_site` 2 passed, 0 failed: met.
`python scripts/process_report.py --check`: one failure, "generated file is not current: docs/adr/index.md", left to the
lead (rules 7 and 9). Decision by the registered rule: **done** (E1 to E6 met with no amendment, L1 to L4 met, M1 to M3
caught).
