# ADR 0859: F-986 registration: plot and field panels that follow a case's newest run and a live run's snapshot

Status: **REGISTERED 2026-11-29, written before any code of F-986 and before any run of its checks.** Before this text no
library, Studio or test code of F-986 was written and no file of the repository was changed. What was done: reading
(below), searches of the source tree, and, on the unchanged tree, a release build of `rcfd`, `rcfd-mcp`, `rcfd-runner`,
`rcfd-workspace` and the example `f447_bench` into the scratch target (not a check). Results go in addenda at the end;
nothing above them is changed afterwards. Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the
lead.

It answers the brief `docs/adr/briefs/f986-panels-follow-newest-run.md`
([the file](briefs/f986-panels-follow-newest-run.md)) and follows
[docs/process/agent-rules.md](../process/agent-rules.md), version 5. Branch `f986-panels-follow-newest-run` from main
44dfba15, scratch `w49i-work/f986-panels-follow-newest-run-scratch`. It builds on
[ADR 0805](0805-f976-registration-a-view-specification-and-show-view.md) (the view specification `rcfd-view` 1),
[ADR 0807](0807-f979-registration-live-meshes-settings-and-monitors-on-the-canvas.md) (the live forms, the `monitor
{case}` panel that follows the newest run of a case, and its question 2, from which F-986 comes) and
[ADR 0854](0854-f984-registration-derived-pictures-and-a-mesh-picture-as-canvas-panels.md) (F-984, the last change of the
specification).

## What is asked

Roadmap item F-986 (deps F-984), the binding acceptance, read with a script:

> Every limit not stated here is registered in the ADR before the run. A plot or field panel naming a case follows that case's newest run, and a live run's latest snapshot, within ADR 0188's poll limit, shown by an e2e test that drives the open Studio from the rcfd-mcp binary; every default unchanged.

Clauses: **a1** a plot panel naming a case follows the case's newest run within the limit; **a2** a field panel naming a
case follows the case's newest run within the limit; **a3** it follows a live run's latest snapshot within the limit;
**a4** shown by an e2e test that drives the open Studio from the `rcfd-mcp` binary; **a5** every default unchanged. The
brief adds: the panel's values equal the run's (**b1**), every existing panel's output unchanged (in a5), and every test
that starts a runner ends it (ADR 0828) (**b2**).

## What was read

`AGENTS.md`, `docs/process/agent-rules.md` (version 5) and the brief, whole; ADR 0807 and ADR 0854 whole (with their
addenda and answers); of [ADR 0188](0188-adr-0173-amendment-4-f273-registration-project-journal-and-change-feed.md) C3-St
(line 252 on); of `crates/rcfd-workspace/src/view.rs` lines 1 to 660 (the kinds, `panel_errors`, `run_ref`, `case_ref`,
`case_read`, `field_ref`, `monitor_ref`, `show_view`, `read_view`), `last_fields` and `layout_of_run`, `export_view`, the
`field`, `plot` and `monitor` arms of `panel_html`, `followed_run`, and the unit tests V1 and V2; of
`crates/rcfd-post/src/picture.rs` `store_surface`; of `crates/rcfd-mcp/src/project.rs` `snapshot_props`, `field_summary`
and `start_run`; `crates/rcfd-mcp/tests/canvas_picture_f984.rs` and its mutation patch; of the Studio
`src/renderer/canvas/Canvas.tsx` and `model.ts` whole, of `src/renderer/workspace/RunWorkspace.tsx` `useStore` and
`useSeries` and the follow of the field view (lines 395 to 412), of `src/renderer/field/FieldViewport.tsx` its props, the
reopen effect (lines 335 to 372) and its hooks (lines 785 to 805), of `field/surface.ts` `shownRange`, of
`field/colormap.ts` `colourRange`, of `src/main/run/series.ts` `plotName` and `readRunSeries`, of
`src/renderer/workspace/TimePanel.tsx` `useSeriesMap`, of `src/shared/project.ts` `CanvasPanel`, `FEED_POLL_MS`,
`RUN_POLL_MS`, of `src/shared/runner-lifetime.ts` `ACTIVE_RUN_STATES`; `tests/e2e/canvas-f979-a1.spec.ts` whole, of
`tests/e2e/workspace.spec.ts` lines 125 to 215 (the store reader and `field_summary`), of `tests/e2e/plots.spec.ts`
`checkFrame`, of `tests/e2e/export-view-f980.spec.ts` `studioValues`, of `tests/support/runner.ts` `endProjectRunner`
(ADR 0828); the case `example-projects/quick-start/cases/cavity-re100.toml` and the records (`run.json`, `status.json`)
of the four example runs. Bytes read: about 230 000.

## Findings of the reading (before any code)

1. **How a plot or field panel names a case today.** Neither can: `panel_errors` allows `kind`, `title`, `run` for a
   `plot` and `kind`, `title`, `run`, `field`, `snapshot` for a `field`, so a `case` key is refused at `panels[i].case`
   as a key that is not allowed. The `monitor` panel of F-979 names a case (`monitor {case, monitor}`) and follows the
   newest run of it. In the Studio, the `SeriesPanel` that draws `plot` and `monitor` already takes its run from
   `panelRun` (its own `run`, else the newest run of its `case`) and reads the run's series again whenever the run's state
   or step changes; so a `plot {case}` panel would be drawn and followed by the existing code once the engine accepts it.
   The `field` panel (`FieldPanel`) opens its run's store once, at mount, and shows the snapshot it is given or the last
   one it found then; it does not follow a live run.
2. **The newest run.** `followedRun` of `src/renderer/canvas/model.ts` and `followed_run` of `view.rs` (the same rule):
   among the listed runs of the case (paths compared with `/` for `\`), the greatest `created`, then the greatest id.
   `created` is written when the run is submitted, in 100 ns steps (`2026-10-28T15:26:41.560064700Z` in the example), so
   the order is the order of the `run_submitted` lines of the journal; two runs of one case created in the same 100 ns
   are ordered by id. The Studio's run list gains a run from the feed's `run_submitted` entry: ADR 0807 E3a measured the
   monitor's switch 296 ms after `start_run`'s result.
3. **A live run's latest snapshot.** The runner writes the run's field store `runs/<id>/fields/store.rts`, adding a
   snapshot every `output.store_interval` steps (`rcfd-api` `fieldstore.rs`), which the Studio's reader opens while it
   grows. ADR 0807's monitor follows the run through the run list: `status.json` read every
   `RUN_POLL_MS` (1000 ms) while a run is active, the series read again on each change of state or step. The run
   workspace's field view follows a live store differently: `useStore` opens the store again on each state or step change
   and, while the run runs, `LIVE_STORE_MS` (250 ms) after the last open answered; `FieldViewport` then reads the
   store's snapshots again when its prop `reopen` changes (F-810). The latest snapshot of a run is the last of the
   store's snapshots at that open.
4. **What the panel's values are.** The field view's frame says what it drew: `data-ready` once drawn, `data-snapshot`
   (the index), `data-step` (the snapshot's step), `data-range` (`lo hi`, the min and max of the shown values,
   `shownRange` over the cells that own a boundary triangle, `colourRange` keeping them). On a store of one cell layer
   (the 2D quick-start cavity) every cell owns a boundary face (`store_surface` takes every boundary face), so the shown
   range is the min and max of the whole stored field, which `field_summary {run, field, step}` gives (`workspace.spec.ts`
   checks that equality for the example cavity run). The plot's frame says `data-drawn` (the samples drawn) and
   `data-skipped`; for the log scale of the residual plot a sample is drawn when finite and above 0 (`plots.spec.ts`
   `checkFrame` holds that against the engine's series). The Studio reads each series with at most 800 samples
   (`SERIES_POINTS`); a run of 400 steps or fewer is not decimated.
5. **The length of the live run.** ADR 0807 finding 7: 3.6 microseconds per cell and step for the cavity; at 4096 cells
   (64 by 64) a step takes about 14.7 ms. The example run of `cavity-re100.toml` converged at step 121 at 1024 cells;
   ADR 0807's run at 4096 cells reached its step limit 300 with the case's tolerances 1e-6.
6. **`export_view`** draws a `plot` and a `monitor` panel with `case` by `followed_run` already (the `plot | monitor`
   arm of `panel_html` takes `run`, else the newest run of `case`), and a `field` panel by its `run` only: a field panel
   with `case` and no `run` would reach `Reader::open` of `runs//fields` and fail with -32000.
7. **The show_view description** (`crates/rcfd-mcp/src/project.rs`) and `docs/mcp-tools.md` are F-1005's files, run at
   the same time; this work does not change them, and no tool, schema or golden changes.

## Design

### D1. Two forms, additive to `rcfd-view` version 1

`crates/rcfd-workspace/src/view.rs`. A specification `show_view` accepted before is accepted now with the same meaning;
two forms it refused before are accepted. The version stays 1, `KINDS` and every list of kinds are unchanged; the only
change of an existing text is the list of allowed keys of a `plot` and a `field` panel in the reason of a key that is not
allowed (it gains `case`), as F-979 did for `monitor`.

| form | keys | what is checked | error key |
|---|---|---|---|
| `plot` with `case` (new) | `kind`, `title`?, `case` | exactly one of `run` and `case`; the case as F-979's `monitor {case}` checks it (`case_read`: a `.toml` or `.json` file under `cases/` that exists and reads as a case) | `.case` ("a plot panel names its run or its case, not both"; the case's own reasons) |
| `field` with `case` (new) | `kind`, `title`?, `case`, `field` | exactly one of `run` and `case`; the case as above; no `snapshot` (the panel shows the latest snapshot of the newest run); `field` a non-empty string; where the case's `output.store_fields` (`Case::get`, its default included) is a list of names, `field` is one of them | `.case` (as above, "a field panel names its run or its case, not both"); `.snapshot` ("a field panel of a case shows the latest snapshot of the case's newest run; name a run to show a chosen snapshot"); `.field` ("is required: a field the case stores", "'<f>' is not a field the case stores (output.store_fields: ...)") |

The field is not checked against a store: the case may have no run yet. A `plot` or `field` panel with `run` is checked
as before, byte for byte the same reasons (except the allowed-key list above). `read_view` gives nothing new.
`export_view`: a `plot` panel with `case` is drawn as the `monitor {case}` panel is, for the newest run (finding 6, no
change of code); a `field` panel with `case` is refused with 1003 at `panels[i].case`, "is not a form the exported page
draws (F-986: shown in the Studio only)", before anything is written (question Q2).

### D2. The Studio (owned parts, named here)

- `src/renderer/canvas/Canvas.tsx`: a `field` panel with `case` is drawn by a new `CaseFieldPanel`: its run is
  `panelRun` (the newest run of the case, finding 2); it opens that run's store (`openStore` of `runs/<run>/fields`) when
  the run changes, on every change of the run's state or step, and, while the run is active (`isActiveRunState`: queued,
  running, paused), `LIVE_STORE_MS` (250 ms, the run workspace's) after the last open answered; a failed open keeps what
  was read before. The field view is `FieldViewport` with the latest snapshot (`snapshots.length - 1`) and `reopen` the
  number of snapshots, as the run workspace follows a run (finding 3), keyed by the run so that a new run draws anew.
  Its wrapper has the hooks `data-follow-run` (the run followed, absent while the case has none), `data-state` (the run's
  state) and `data-snapshots` (the number of snapshots last read). Nothing is drawn while the run has no snapshot. A
  `plot` panel with `case` is the existing `SeriesPanel` (finding 1), unchanged. A `field` panel with `run`
  (`FieldPanel`) and every other panel are unchanged.
- `src/renderer/workspace/RunWorkspace.tsx`: `LIVE_STORE_MS` exported (the word `export` only), so the canvas takes the
  same period.
- No change to `model.ts`, `src/shared/`, `src/main/` or CSS. The canvas computes nothing (G16, G23): the run is chosen
  among the listed runs, the snapshot is the store's last, and what is drawn is the field view's own reading of the store.

### D3. The limit

**1.6 s**: 4 periods of the Studio's feed poll (`FEED_POLL_MS` 400 ms), ADR 0188 C3-St ("within 4 Studio periods") at the
Electron Studio's period, as ADR 0807 D4 took it and as the brief names it. For a new run, from the moment the MCP client
has read `start_run`'s result to the moment the panel follows the new run. For a new snapshot, from the moment the test
first sees the store hold it (its own read of `store.rts` with the Studio's reader, `src/main/data/tsstore.ts`, every 50
ms) to the moment the panel's field view has drawn that snapshot or a later one (`data-ready` with `data-snapshot` at
least its index): "latest" means a panel may pass over a snapshot when a newer one is there. The test's read can see a
snapshot up to one period after it was written, so the measured time can be short of the true one by up to about 50 ms
plus the read; this is recorded with the result. For the run's end, from the client's reading of the end (`wait_run`
terminal).

## Checks (rule 14)

Release profile, `CARGO_TARGET_DIR` in the scratch folder. New tests: unit tests in `crates/rcfd-workspace/src/view.rs`
(V11, V12), `crates/rcfd-mcp/tests/canvas_follow_f986.rs` (B8 to B10), `apps/studio-web/tests/e2e/canvas-f986.spec.ts`
(E5 to E9). The test project: a copy of `example-projects/quick-start`. FIXED is `r-20261028T152641-f8c2`, the only run
of `cases/cavity-re100.toml` (RE100), so its newest. The follow view F has two columns and four panels: 0 `field`
{`case` RE100, `field` `p`}; 1 `plot` {`case` RE100}; 2 `field` {`run` FIXED, `field` `p`}; 3 `plot` {`run` FIXED}.
The live run L is `start_run {case: RE100, max_steps: 400, set: ["mesh.nx=64", "mesh.ny=64", "output.store_interval=40",
"solver.tolerance_u=1e-12", "solver.tolerance_p=1e-12"], reason}`: 4096 cells, a snapshot every 40 steps, about 0.59 s
apart and about 5.9 s in all (finding 5), the tolerances out of reach so that it is not cut short by convergence. The
plot count of a run is the number of samples with a finite value above 0 in the `residuals.*` series of the client's
`read_residuals {run, max_points: 800}`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V11 | a1, a2 | `view.rs` unit test: F, and F's panels 0 and 1 with F-976's seven kinds in one view of 8 panels or fewer, on the quick-start example | accepted, no error | F-986 acceptance; D1 | accepted | exact | code verification |
| V12 | a1, a2 | `view.rs` unit test, 9 invalid views of one panel: field with `case` and `run`; field with `case` and `snapshot` 0; field with `case` and no `field`; field with `case` and `field` `vorticity`; field with `case` and `field` 7; field with `case` `notes/README.md`; plot with `case` and `run`; plot with `case` `cases/nope.toml`; plot with `case` and a key `field` | each refused with one error at the registered key (`.case`, `.snapshot`, `.field`, `.field`, `.field`, `.case`, `.case`, `.case`, `.field`, each under `panels[0]`) and a reason with the registered word (`not both`, `latest snapshot`, `required`, `not a field the case stores`, `required`, `under cases/`, `not both`, `no such case`, `not a key`); 9 of 9 | F-976 acceptance ("validated with located errors"); D1 | 9 of 9 | exact | code verification |
| B8 | a1, a2, a5 | binary: an `rcfd-mcp --project --canvas` process and a client process; `show_view` of F | shown, `studios` 1, `panels` 4; the canvas's `read_view` `view` equal to F as JSON; its keys exactly `exists`, `path`, `id`, `hash`, `shown`, `actor`, `reason`, `view` | F-986 acceptance; ADR 0805 D2 | as stated | exact | code verification |
| B9 | a2 | binary: after B8, `show_view` of a field panel of RE100 with `field` `vorticity`, of one with `snapshot` 0, and of a plot panel with `case` and `run` | each 1003 with `data.errors[0].key` `panels[0].field`, `panels[0].snapshot`, `panels[0].case`; `.rcfd/views/current.json` and the journal byte-identical after them | F-976 acceptance ("the shown view is unchanged") | as stated | exact | code verification |
| B10 | a5 | binary: `export_view` of F; then `export_view` of the view {plot {case RE100}, plot {run FIXED}} | F: 1003 at `panels[0].case`, nothing under `exports/`, the journal unchanged; the second: exported, and its page holds the plot glance `<div class="xv-series" data-run="r-20261028T152641-f8c2"` twice | finding 6; rule 3 | as stated | exact | unchanged default output |
| E5 | a2, a4, b1 | e2e: the packaged Studio has the copy open; the test, as MCP client, spawns `rcfd-mcp --project` and calls `show_view` of F | within 1.6 s of the tool's result the canvas root has F's id and 4 panels; then (waiting at most 30 s, the time recorded) panels 0 and 2 each show FIXED's last snapshot: `data-snapshot` the store's last index, `data-step` and `data-range` equal to `snapshot.step` and `${min} ${max}` of the client's `field_summary {run: FIXED, field: p}`, panel 0's `data-follow-run` FIXED; panels 1 and 3 `data-run` FIXED and their frame's `data-drawn` the plot count of FIXED | ADR 0805 D5 (4 periods of `FEED_POLL_MS`, ADR 0188 C3-St) for the time; G3 (equal to the engine's values) | 0.6 s | 2.7 | code verification |
| E6 | a1, a2, a4 | e2e: the client's `start_run` of L | within 1.6 s of the tool's result panel 0's `data-follow-run` and panel 1's `data-run` are L's id | ADR 0188 C3-St, as ADR 0807 D4 (E3a there: 296 ms) | 0.4 s | 4 | code verification |
| E7 | a3, a4 | e2e: while L runs, until the client reads its end from `wait_run`: the test reads L's store every 50 ms and the panel every 50 ms | for every snapshot k of L's store (as it holds them at the end), the panel shows a drawn snapshot of index at least k (`data-ready`) within 1.6 s of the test first seeing k in the store; the largest of these times recorded | D3; ADR 0188 C3-St | 0.5 s (250 ms reopen and a read and draw of 4096 cells) | 3.2 | code verification |
| E8 | a3, b1 | e2e: of E7's samples | at least 2 distinct snapshots below L's last are drawn in panel 0 before the client reads L's end; for every distinct snapshot the panel drew, its `data-step` and `data-range` equal `snapshot.step` and `${min} ${max}` of the client's `field_summary {run: L, field: p, step: data-step}`, whose `snapshot.index` is its `data-snapshot` | F-986 acceptance ("a live run's latest snapshot"); G3 | 9 snapshots | 4.5 | code verification |
| E9 | a1, a2, a5, b1 | e2e: from the client's reading of L's end (`wait_run` terminal) | within 1.6 s: panel 0 shows L's last snapshot with `data-step` and `data-range` equal to `field_summary {run: L, field: p}`; panel 1's `data-state` the terminal state and its frame's `data-drawn` the plot count of L; controls: panels 2 and 3 as in E5 (FIXED, the same `data-snapshot`, `data-range` and `data-drawn`) | ADR 0188 C3-St, as ADR 0807 D4 (E3c there: 306 ms) | 0.6 s | 2.7 | code verification |
| E10 | a2, a4 | e2e: after E9, `show_view` of a field panel of RE100 with `snapshot` 0 | an error 1003 at `panels[0].snapshot`; 1.6 s later the canvas still shows F's id and its 4 panels | F-976 acceptance; ADR 0805 D5 for the wait | as stated | exact | code verification |
| L1 | a5 | unedited existing tests: `canvas_view_f976`, `canvas_live_f979`, `canvas_layout_f977`, `canvas_process_f978`, `canvas_picture_f984`, `export_view_f980`, `export_view_f996`, `project_list_f270`, `tool_list_f275`; `rcfd-workspace --lib`; `rcfd-mcp --lib` | pass | rule 3; rule 7 | pass | exact | unchanged default output |
| L2 | a4, a5, b2 | `npm ci`, `npm run typecheck` and `npm test` in `apps/studio-web` (every unit and e2e spec, unedited, against the branch's engine; main skips 7 registered tests); after it, no `rcfd-runner` or `rcfd-mcp` process of the spec's project is left (the spec's `afterAll` ends them by ADR 0828's `endProjectRunner`) | pass (the 7 skipped as on main); the CPU load recorded; none left | rule 7; G13; ADR 0828 | pass | exact | unchanged default output |
| L3 | - | `cargo fmt -p rcfd-workspace -p rcfd-mcp --check` (run on the code commit, after `cargo fmt`); `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check` on this item's file; every committed `*.mutation.patch` applies (`git apply --check`) | clean; pass | rule 7; rule 9; rule 16 | pass | exact | code verification |

No shared solver file is touched, so `baseline_hashes` is not run. No tool, description, schema or golden changes, so
the project golden has no diff. `python scripts/process_report.py --check` is run last and its result reported (rule 7).

### Negative controls and mutations (rule 16)

Controls inside the rows: B9 and E10 (a refused view leaves the shown view), V12's rows, B10's refusal, E9's panels 2 and
3 (a panel of a fixed run does not follow). Mutations, on a scratch copy of the final commit, each restored afterwards:

| Id | Mutation | Must fail |
|---|---|---|
| M1 | the `output.store_fields` check of a field panel of a case removed from `view.rs` | B9 (and V12 row 4) |
| M2 | `case` not among a `plot` panel's keys (as before F-986) | V11 (and B8) |
| M3 | `export_view`'s refusal of a field panel of a case removed | B10 |
| M4 | `CaseFieldPanel` keeps the run it followed at mount | E6 |
| M5 | `CaseFieldPanel` opens a run's store once (no reopen on state, step or time) | E7 |

M1 is committed as `crates/rcfd-mcp/tests/canvas_follow_f986.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --test canvas_follow_f986 --target-dir target/mutation`. M4 and M5 are
each run with a build and package of the scratch copy and `canvas-f986.spec.ts` alone.

## Size

Size (agent): done; 1; 3; 3; 230000

(Expected outcome done; one further registration, an amendment, expected; three heavy runs on the shared machine, the
whole `npm test` and the packaged builds of M4 and M5; three questions for the maintainer; about 230 000 bytes read.)

## Decision rule

**done** for F-986 if a panel naming a case follows its newest run and a live run's snapshot within the limit in the e2e
test (E5 to E7, E9), its values equal the run's (E5, E8, E9), the forms are read and refused as registered (V11, V12,
B8, B9, E10), every other panel and default is unchanged (B10, E9's controls, L1, L3), `npm test` passes (L2) and each of
M1 to M5 is caught; **partial** otherwise, naming the check that missed. A missed limit is recorded with its number and
held as a `*_known_miss` record (rule 2).

## Not covered

- A `field` panel with `run` and no `snapshot` keeps its meaning of F-976: the last snapshot when it is drawn, not
  followed as the run writes more (Q1).
- The change line of F-979 on a field panel of a case (the plot panel of a case has it, as `SeriesPanel` draws it); the
  field name checked against a `set` of `start_run` (only the case file's `output.store_fields`); a `picture` panel of a
  case.
- The exported page of a field panel of a case (Q2); the description of `show_view` and `docs/mcp-tools.md` (Q3).
- Two Studios, Linux and macOS, as in ADR 0805.

## Open questions for the maintainer

- **Q1. A field panel of a run that follows the run's new snapshots (scope).** (a) keep F-976's meaning (the last
  snapshot when drawn); (b) a field panel with `run` and no `snapshot` follows the run's latest snapshot as D2 does for a
  case. (b) changes what an existing view shows over time, so it is not taken here (rule 6). Recommendation: (b), as an
  item of its own.
- **Q2. The exported page of a field panel of a case (scope).** (a) refused (D1); (b) drawn for the newest run's last
  snapshot, as a plot panel of a case is. Recommendation: (b), with F-1006 (export_view draws picture and mesh_picture).
- **Q3. The description of `show_view` and `docs/mcp-tools.md`** do not name the two forms; they are F-1005's files now.
  (a) a follow-up of F-1005 names them (the golden's changed entry re-recorded by the lead); (b) left to the refusal's
  reason. Recommendation: (a).

## Amendment 1 (2026-11-29): the plot count of E9 corrected

Written after the registered run of `npm test` and before any corrected code or run; nothing above is changed.

**What the run gave.** In the registered `npm test` (925 passed, 2 failed, 3 did not run, 7 skipped, 14.4 min), E5 of
`tests/e2e/canvas-f986.spec.ts` passed and E6 passed (178 ms); the test of E6 to E9 then failed before E7, E8 or E9 was
measured, at the plot count of the live run (`plotCount`, "Cannot convert undefined or null to object"); E10 did not
run, as the file is serial. The defect is the test's set-up: for the live run, `read_residuals {run, max_points: 800}`
over all its series is over the engine's size budget, and the reply has `path` and `series_names` in place of `series`
(found after the run, on a copy of the project with the same `start_run`: 400 lines, four series, 44 753 bytes, the note
"the series are over the size budget and were written to path"; the run finished at step 400 in 4.45 s with 10
snapshots). The Studio reads each series on its own (`readRunSeries`), which is why its plot was drawn. No row of E7 to
E10 was measured; L2 stays as it was run, a miss, and is reported so in addendum 1.

**The corrected test.** A new spec `apps/studio-web/tests/e2e/canvas-f986-a1.spec.ts`, the same as the first but for
the plot count: the names of the run's series from `read_residuals {run, max_points: 2}`, then each `residuals.*` series
on its own, `read_residuals {run, names: [name], max_points: 800}`, as the Studio's `readRunSeries` reads them; the count
(the samples with a finite value above 0) is unchanged. Its rows are E5 to E10 with their limits, sources and estimates
unchanged. The first spec stays as the record of the defective set-up (rule 2): its tests are skipped with a line naming
this amendment, and nothing else of it changes.

**The corrected run.** Once: `npm run build`, `npm run package:dir` and `npx playwright test
tests/e2e/canvas-f986-a1.spec.ts` in `apps/studio-web`, against the branch's engine, with nothing else of the Studio's
suite run again. M4 and M5 are run against the corrected spec. The decision rule is unchanged.

## Amendment 2 (2026-11-29): E7's samples corrected

Written after the corrected run of amendment 1 and before any further code or run; nothing above is changed.

**What the corrected run gave.** `canvas-f986-a1.spec.ts` (build, package and the spec alone, once): E5 passed (shown
352 ms after the tool's result, drawn 919 ms after it, recorded); E6 275 ms; E8 9 snapshots before the last drawn
while L ran (0 to 8), each equal to `field_summary`; E9 56 ms, `finished`, snapshot 9 (step 400) and 1200 residual
samples equal; the controls unchanged. The test failed at E7 for one snapshot only, the last (9), which E7's samples do
not hold ("9: Infinity ms"), although E9's own wait saw snapshot 9 drawn 56 ms after the client read the run's end. The
defect is the test's set-up: E7's panel samples are taken every 50 ms and stop as soon as E9's wait answers (polling
every 10 ms), so a snapshot first drawn within the 50 ms before that answer has no sample. E7 did not decide for
snapshot 9; for snapshots 0 to 8 its samples hold. E10 did not run (the file is serial).

**The corrected test.** A new spec `apps/studio-web/tests/e2e/canvas-f986-a2.spec.ts`, the same as
`canvas-f986-a1.spec.ts` but that the moment E9's wait answers is added to E7's samples as the drawing of L's last
snapshot (what that wait checks: `data-ready`, the last index, its step and range), before the samplers stop. That
moment is no earlier than the drawing, so the time E7 measures for the last snapshot can only be longer than the true
one. Its rows are E5 to E10 with their limits, sources and estimates unchanged. `canvas-f986-a1.spec.ts` stays as the
record of this set-up: its tests are skipped with a line naming this amendment, and nothing else of it changes.

**The corrected run.** Once, as amendment 1 says, with `canvas-f986-a2.spec.ts`. M4 and M5 are run against it. The
decision rule is unchanged.

## Addendum 1: results (2026-11-29)

Written after the runs; nothing above is changed. Release profile, `CARGO_TARGET_DIR` in the scratch folder. Commits:
ed6cbc99 (this registration), 20029e6f (engine and its tests), 4c246337 (Studio and the e2e spec), 226623f7 (the
committed mutation), fa5ed4d0 (amendment 1), 65a86b42 (its spec), 12ce1552 (amendment 2), 5f0d4bcd (its spec), then this
addendum and the proposal. Each registered run was made once, except as amendments 1 and 2 say. Deviations: before the
code commits, `cargo fmt` (a write), `cargo test --no-run` of the touched crates and `tsc --noEmit` of the Studio were
run to compile the code (no test was run); after the registered `npm test`, one diagnostic run on a copy of the project
(a `start_run` of L, then `read_residuals` and `field_summary` of it; its runner shut down after it) found the cause of
amendment 1.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| V11 | F, and its forms with the seven kinds, accepted | no error (`rcfd-workspace --lib`: 26 passed, 0 failed) | yes |
| V12 | 9 of 9 refused at the registered key and word | 9 of 9 | yes |
| B8 | shown, `studios` 1, `panels` 4; `read_view` view F; F-976's eight keys | as registered (`canvas_follow_f986`: 1 passed) | yes |
| B9 | 1003 at `panels[0].field`, `.snapshot`, `.case`; file and journal unchanged | "'vorticity' is not a field the case stores (output.store_fields: ux, uy, p)"; "a field panel of a case shows the latest snapshot ..."; "a plot panel names its run or its case, not both"; both byte-identical | yes |
| B10 | F refused at `panels[0].case`, nothing written; the plots exported with FIXED's glance twice | 1003 "is not a form the exported page draws (F-986: shown in the Studio only)"; no `exports/` file, the journal unchanged; exported, 31 383 bytes, the glance twice | yes |
| E5 | shown within 1.6 s; the values of FIXED | registered run: 358 ms, snapshot 24 (step 121, range -0.6143839359283447 1.179577350616455) and 363 samples, drawn 1028 ms after the result; amendment 2's run: 449 ms, the same values, drawn 1005 ms after it | yes |
| E6 | both panels follow L within 1.6 s | registered run: 178 ms; amendment 1's run: 275 ms; amendment 2's run: 314 ms | yes |
| E7 | every snapshot drawn (it or a later one) within 1.6 s of the test seeing it | registered run: not measured (amendment 1); amendment 1's run: snapshots 0 to 8 within the limit, 9 without a sample (amendment 2); amendment 2's run: 10 snapshots, the largest time 230 ms, none late | yes (amendment 2's run) |
| E8 | at least 2 snapshots before the last drawn while L runs; each equal to `field_summary` | amendment 1's and 2's runs: 9 (0 to 8); 10 distinct drawn in amendment 2's run, 0 not equal | yes (corrected runs) |
| E9 | L's end within 1.6 s with its last snapshot and plot count; controls unchanged | amendment 1's run: 56 ms; amendment 2's run: 25 ms; `finished`, snapshot 9 (step 400, range -1.3376911878585815 2.090254306793213), 1200 samples; panel 2 snapshot 24 and its range, panel 3 363 samples, as in E5 | yes (corrected runs) |
| E10 | 1003 at `panels[0].snapshot`; F shown 1.6 s later | amendment 2's run: as registered (the registered and amendment 1's runs did not reach it) | yes (amendment 2's run) |
| L1 | the named files and `--lib` pass unedited | `rcfd-mcp --lib` 18 passed (1 ignored, a known miss); `canvas_view_f976` 4, `canvas_live_f979` 2, `canvas_layout_f977` 1, `canvas_process_f978` 1 (1 ignored record), `canvas_picture_f984` 1, `export_view_f980` 4 (2 ignored records), `export_view_f996` 2 (1 ignored record), `project_list_f270` 1, `tool_list_f275` 8 passed; `rcfd-workspace --lib` 26 passed | yes |
| L2 | `npm ci`, typecheck and `npm test` pass, 7 skipped as on main; CPU load; no process left | `npm ci` exit 0; typecheck exit 0; `npm test` 925 passed, **2 failed**, 3 did not run, 7 skipped, 14.4 min (13:55:50 to 14:10:27); CPU load of the machine, 28 samples at 30 s: mean 49 %, largest 100 %; no `rcfd` process left after it, nor after the corrected and mutation runs | **no** |
| L3 | fmt, clippy, `docs_site`, proposal check, patches apply | `cargo fmt -p rcfd-workspace -p rcfd-mcp --check` exit 0 at the code commit; clippy exit 0; the 110 committed patches and the new one apply; `docs_site` and the proposal check: addendum 2 | see addendum 2 |

L2's two failures: (1) E6 to E9 of `canvas-f986.spec.ts`, the set-up defect of amendment 1 (the plot count over the
size budget); (2) `a11y.spec.ts:427` "reduced motion", which waited 30 s for the heading "An empty project" after
opening a project from the keyboard and did not see it. (2) is in a spec and code this work does not touch (the open of
a project and the project home); it is reported as the run gave it and not run again (the brief: a failure under the
load of other agents is reported, not retried). The corrected specs passed alone; a whole `npm test` with them has not
been run on this branch. Held as the run gave it.

### Mutations

| Id | Caught by |
|---|---|
| M1 (no `output.store_fields` check; committed as `canvas_follow_f986.mutation.patch`) | B9 (`canvas_follow_f986.rs` line 72: the `vorticity` view was shown); its expect-fail command exit 101 |
| M2 (`case` not a key of `plot`) | V11 and V12 (`rcfd-workspace --lib`), and B8 (line 66) |
| M3 (no refusal of a field panel of a case in `export_view`) | B10 (-32000 "runs//fields: io error ... (os error 3)") |
| M4 (the run followed at mount kept) | E6 (the panel did not follow L in 30 s) |
| M5 (the store opened once per run) | the test of E6 to E9: E6 passed (82 ms), then the panel drew no snapshot of L and E9's wait ran out at 30 s, before E7's count, which is computed after it |

M1 to M3 were run on a scratch copy of the code at 226623f7 with `--target-dir target/mutation`; M4 and M5 with the
copy's own `npm ci`, build and package and `canvas-f986-a2.spec.ts` alone, each once. No process of these runs was left.

Not run: `baseline_hashes` (no shared solver file). No golden changed.

Actual size: partial; 2 further registrations (amendments 1 and 2); 5 heavy runs (`npm test` 14.4 min; the two
corrected specs with their builds and packages; the two packaged mutation builds); 3 questions; about 250 000 bytes
read.

Decision by the registered rule: **partial**, because L2 missed (the registered `npm test` had 2 failures: the set-up
defect of amendment 1 and `a11y.spec.ts` reduced motion). Every behaviour row (V11, V12, B8 to B10, E5 to E10) holds,
E7 to E10 in the corrected run of amendment 2, and every mutation was caught.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0859, 2026-11-29, partial: plot and field panels name a case (additive to rcfd-view 1, refused at their keys), the field panel drawn for the case's newest run at its latest snapshot; in the corrected e2e the panels follow a new run 314 ms after start_run, every live snapshot is drawn within 230 ms of being written with the engine's step and range, and the end within 25 ms (limit 1.6 s); 5 of 5 mutations caught, one committed; L2 missed: npm test had 2 failures, the first e2e set-up (amendments 1 and 2) and a11y reduced motion.

> Gap: Every behaviour row holds in the corrected e2e (canvas-f986-a2.spec.ts, amendments 1 and 2) and all five mutations are caught. Missing: a whole npm test that passes with it; the registered one had 2 failures, the first spec's plot count over read_residuals' size budget (now a skipped record) and a11y.spec.ts reduced motion (a 30 s wait for the project heading, in code this work does not touch). Also open: Q1 to Q3 of ADR 0859.

> Follow-ups: none.

The same entries are `docs/roadmap/proposals/0859-F-986.json`.

## Addendum 2: the last checks (2026-11-29)

Written after addendum 1 (8d584cfd); nothing above is changed. L3's remaining parts: `python scripts/roadmap_proposals.py
check docs/roadmap/proposals/0859-F-986.json` exit 0 ("F-986: todo -> partial; gap set; note + 537 characters");
`cargo test -p rcfd-cli --release --test docs_site` 2 passed, 0 failed; the 111 committed `*.mutation.patch` files
apply (`git apply --check`). L3 is met. `python scripts/process_report.py --check`: one failure, "generated file is not
current: docs/adr/index.md", left to the lead (rule 7, rule 9). The decision stays **partial** (L2).

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (b), F-1008 (a field panel of a run with no snapshot follows its new snapshots).
2. Q2: option (b), with F-1006: F-1006 is widened to a field panel that names a case.
3. Q3: option (a), F-1009 (show_view's description and `docs/mcp-tools.md` name plot {case} and field {case, field}).

F-986 is written done, not the proposed partial, as F-979 was. Merged at 9438f659. The first push stopped (run-control.spec.ts:268
in one whole `npm test`, KK3 of F-1004 in the other; F-986's corrected specs passed in both); the second push's first run failed
commands.spec.ts:156 and KK3, its rerun passed (930 passed, 0 failed), and it was pushed at c1dbb27a. The corrected spec's whole
run is the push's; every other row held.
