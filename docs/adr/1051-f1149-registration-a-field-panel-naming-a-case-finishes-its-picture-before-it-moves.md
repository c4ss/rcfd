# ADR 1051: F-1149 registration: a field panel naming a case follows its newest run, finishing each picture before it moves

Status: **REGISTERED 2026-12-05, written before any code of F-1149 was committed and before any run of its checks.**
What was done before this text: reading (below); the release build of set-up step S1 at the base, unchanged, into the
scratch target (exit 0, 3 min 11 s; not a check); `npm ci` in `apps/studio-web`; a dry run of the spec's fixtures
(finding 5; not a check); at the base, to test the commands' spelling, `python scripts/fmt_check.py rcfd-mcp` (exit 0)
and `cargo clippy -p rcfd-mcp --all-targets -- -D warnings` (exit 0); and a draft of the Studio change and of the e2e
spec in the working tree, uncommitted, type-checked with `npm run typecheck` (exit 0) and with each of the four mutations
M1 to M4 applied by the scratch script `mutate.py` (`npx tsc --noEmit`, each exit 0). The draft's set-up edits, by `git
diff --numstat` at the base: `Canvas.tsx` 7 lines added and 3 removed, `canvas.css` 10 added and 0 removed, and the new
spec. No check of this registration was run, and no Studio was started. Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1149-case-panel-follows-run.md` ([the brief](briefs/f1149-case-panel-follows-run.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1149-case-panel-follows-run`, at the brief's commit d348386a (`d348386aee22693e39ca63a741e30242007ee7c5`), the base of
every comparison below. Scratch folder `E:/projects/cfd/w49i-work/f1149-case-panel-follows-run-scratch`.

## The item

The acceptance of F-1149 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A field panel naming a case (F-986) shows its newest run's latest snapshot and, while that run is live, follows its new snapshots with the second view of ADR 1049 (a complete picture at every registered sample), within ADR 0188's poll limit; panels naming a run or a snapshot and every default unchanged.

Clauses: **c1** a field panel naming a case shows its newest run's latest snapshot; **c2** while that run is live it
follows its new snapshots with the second view of ADR 1049, a complete picture at every registered sample; **c3** within
ADR 0188's poll limit; **c4** panels naming a run or a snapshot and every default unchanged. It comes from question 1,
option (c), of [ADR 1049](1049-f1148-registration-a-following-panel-finishes-its-picture-before-it-moves.md), entered by
the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; ADR 1049 in full (its design D1 to
D3, checks, mutations, addenda 1 and 2); of [ADR 0859](0859-f986-registration-plot-and-field-panels-that-follow-a-cases-newest-run.md)
D2 and D3 (lines 114 to 140); of [ADR 1031](1031-f1008-registration-a-field-panel-of-a-run-follows-its-new-snapshots.md)
D2 (lines 81 to 88) and its E1 and E2 rows; of [ADR 1043](1043-f1146-registration-a-picture-panel-of-a-run-follows-its-new-snapshots.md)
its head; of [ADR 0188](0188-adr-0173-amendment-4-f273-registration-project-journal-and-change-feed.md) C3-St (line 252,
"within 4 Studio periods"). Of the Studio at the base: `src/renderer/canvas/Canvas.tsx` (lines 1 to 160 and 270 to 414:
the header, `Panel`, `FieldPanel`, `useFollowedStore`, `CaseFieldPanel`, `RunFieldPanel`, `nextPair`);
`src/renderer/canvas/canvas.css` in full; of `src/renderer/field/field.css` the rules `.fv` and `.fv-frame`;
`LIVE_STORE_MS` (250 ms, `RunWorkspace.tsx` line 59) and `FEED_POLL_MS` (400 ms, `src/shared/project.ts` line 80); of
`tests/support/project.ts` `findMcp`, of `tests/support/runner.ts` `endProjectRunner`.

Rule 2, every existing canvas spec and test: in full `canvas-f986.spec.ts` and the differences of
`canvas-f986-a1.spec.ts` and `canvas-f986-a2.spec.ts` from it, `canvas-f1148.spec.ts`; of `canvas-f1008.spec.ts` lines
1 to 40 and 110 to 330 (its sampler and every check); of `canvas-f1146.spec.ts` its head and `pictureOf`; of
`canvas-f976.spec.ts` `shownInPage` and E3 (the colour scan of `canvas.css`); of `canvas-f984.spec.ts` its head, E2 and
E3 (the colour scan of `Canvas.tsx`); of `canvas-f977.spec.ts` `shownInPage` and `drawnInPage`; of
`structural-run-f990.spec.ts` lines 140 to 178; of `canvas-f978.spec.ts` its view and the check of an opened field panel
(`section.fv` present); a search of every e2e and unit spec for `cv-follow`, `fv-frame`, `section.fv`, field panels and
reads of `Canvas.tsx` or `canvas.css`; of the Rust tests `crates/rcfd-mcp/tests/canvas_follow_f986.rs` and
`canvas_picture_f984.rs` their heads and test list (they drive `rcfd-mcp` alone, no Studio code). Bytes read: about
230 000.

What the reading shows, before any code:

1. **The case panel today.** `CaseFieldPanel` (ADR 0859 D2) reads the newest run of the case (`panelRun`) with
   `useFollowedStore` and draws one `FieldViewport` keyed by the run at the last snapshot with `reopen` the number of
   snapshots, inside the wrapper `div.cv-follow` with the hooks `data-follow-run`, `data-state` and `data-snapshots`. So
   while the run is live it moves its one view on each new snapshot, the following ADR 1049 finding 1 shows cannot keep a
   complete picture in every sample.
2. **The panel of ADR 1049.** `RunFieldPanel` holds the two field views (`nextPair`) and reads its store with its own
   `useFollowedStore(view, run)`. Its views are the panel's direct children; the second is hidden by the `canvas.css`
   rule `.cv-panel > section.fv + section.fv`, which does not reach views inside `.cv-follow`.
3. **The store read once.** `useFollowedStore` tags its loads `canvas-follow-<run>-<state/step>-<tick>` and cancels them
   by that tag; two instances following the same run can hold the same tag, and one's clean-up would cancel the other's
   load. So the case panel should hand the store it reads to the two views rather than read it twice.
4. **What the existing specs read of the case panel.** `canvas-f986-a2` (the one of the three F-986 specs not skipped by
   its own line) reads `[data-canvas-panel="0"] .fv-frame` with `document.querySelector` (the first frame in document
   order) and `.cv-follow`'s `data-follow-run`; it times each snapshot drawn (E7) and the end (E9). The specs of F-1008,
   F-1146 and F-1148 read panels naming a run, and require them without a wrapper. `canvas-f976` E3 and `canvas-f984` E3
   require `canvas.css` and `Canvas.tsx` to name no colour. Nothing else reads a case field panel's elements.
5. **Dry run of the fixtures (not a check).** On a copy of `example-projects/quick-start` in the scratch folder, a node
   script as MCP client of the scratch `rcfd-mcp`: `field_summary {run: r-20261028T152641-f8c2, field: p}` gave index 24,
   step 121; `list_runs` lists that run as the only run of `cases/cavity-re100.toml` (so it is the case's newest);
   `start_run` of the live run L below ran to `finished` in 12.0 s with 400 snapshots (the last index 399, step 2000);
   `field_summary` at step 5 of the fixed run answered. `show_view` answered 1002 (no Studio open), as expected without a
   Studio. Its runner was ended after it.

## Design

### D1. The Studio (`apps/studio-web/src/renderer/canvas/Canvas.tsx`)

`CaseFieldPanel` keeps its wrapper and hooks, its run (`panelRun`) and its `useFollowedStore`, and draws, in place of the
one `FieldViewport`, `RunFieldPanel` keyed by the run (so a new run is drawn anew, as before), given the store it read:
a new optional prop `followed` of `RunFieldPanel` (the row, store and store information of `useFollowedStore`). Given
it, `RunFieldPanel` calls its own `useFollowedStore` with no run (which reads nothing) and uses the one given (finding 3);
not given it (every panel naming a run), it reads its run's store as before. Nothing else of `RunFieldPanel` or
`nextPair` changes: a case panel of a live run holds the two views of ADR 1049 D1, the one shown never moved, the other
not moved before it has finished with its snapshot; a case panel of a finished run holds one view at the last snapshot
with `reopen` the number of snapshots, as F-986 drew it. The views are the direct children of the wrapper, the shown one
first, so `document.querySelector` finds its frame (finding 4).

### D2. The second view out of sight (`apps/studio-web/src/renderer/canvas/canvas.css`)

The two rules of ADR 1049 D3 for views inside the wrapper: `.cv-follow:has(> section.fv + section.fv)` is
`position: relative`; `.cv-follow > section.fv + section.fv` is `position: absolute; inset: 0; visibility: hidden;
pointer-events: none`. No colour, size token or font is named. The brief's list of owned files names "Canvas.tsx's case
field panel routing"; the style sheet is the one file outside it, without which the second view would be seen (finding
2): taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

The canvas computes nothing (G16, G23): every snapshot is the store's, every field the field view's own reading.

## Checks (rule 14)

The new spec `apps/studio-web/tests/e2e/canvas-f1149.spec.ts`, one test "E1 to E6, S1: ...", on a copy of
`example-projects/quick-start` open in the packaged Studio, the test the MCP client (it spawns `rcfd-mcp --project`).
FIXED is `r-20261028T152641-f8c2` (the finished run of `cases/cavity-re100.toml`, 25 snapshots, the case's newest run in
the copy). The test calls `show_view` of G: `{version: 1, title, layout: {columns: 3}, panels: [0 field {case:
cases/cavity-re100.toml, field p}, 1 field {run FIXED, field p}, 2 field {run FIXED, field p, snapshot 0}]}`; once panel
0 shows FIXED (E1) it reads the three panels every 50 ms, all three in one read of the page (a sample), and calls
`start_run {case: cases/cavity-re100.toml, max_steps: 2000, set: ["mesh.nx=64", "mesh.ny=64", "output.store_interval=5",
"solver.tolerance_u=1e-12", "solver.tolerance_p=1e-12"], reason}`: the live run L of ADR 1049, 4096 cells, a snapshot
every 5 steps, 400 snapshots (finding 5); it reads L's store with the Studio's reader every 50 ms (the moment it first
sees each snapshot). The samples end 1.6 s after E5's wait answers; that moment is a sample too (ADR 0859 amendment 2).
In a sample panel 0's run is its wrapper's `data-follow-run`, a panel's frame its first `.fv-frame`; panel 0 shows a
complete picture of L when its run is L and its frame has `data-ready` and `data-snapshot`. "The engine's field at step
s" is the client's `field_summary {run, field: p, step: s}` (its `snapshot.index`, `snapshot.step` and `min max`).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | c1, c4 | e2e: `show_view` of G from the `rcfd-mcp` client; then panel 0 | the canvas root has G's id and 3 panels within 1.6 s of the tool's result; panel 0's wrapper names FIXED and its frame shows FIXED's last snapshot (index the store's count less 1) with the step and range of `field_summary {run: FIXED}`, waited for at most 30 s and its time recorded; then panel 0 holds 1 field view, in its wrapper | ADR 0805 D5 and ADR 0859 D3 (4 periods of `FEED_POLL_MS`, ADR 0188 C3-St) for the time; F-1149 acceptance ("shows its newest run's latest snapshot"); ADR 0859 E5 | 0.6 s | 2.7 | code verification |
| E2 | c1 | e2e: from the client's reading of `start_run`'s result | panel 0's wrapper names L within 1.6 s | ADR 0859 D3 (ADR 0188 C3-St), as ADR 0859 E6 | 0.6 s | 2.7 | code verification |
| S1 | c2 | e2e: the snapshots of L the test first saw from panel 0's first complete picture of L to the client reading L's end, over the distinct snapshots panel 0 drew in that time | at least 2 snapshots per snapshot drawn; a miss means the run does not decide E3 and the item is partial | ADR 1049 S1 (the condition in which a second view matters: more than one snapshot written per picture; 2 the least whole number above 1) | 8 | 0.25 | code verification |
| E3 | c2 | e2e: panel 0, every sample from its first complete picture of L to the last sample; and every sample | 0 samples without a complete picture of L; at least 1 sample while L ran with 2 field views in panel 0; 0 samples in which panel 0 holds more than 2 field views, a field view that is not a direct child of its wrapper, a first view whose computed visibility is not `visible` or a second whose is not `hidden` | F-1149 acceptance ("follows ... with the second view of ADR 1049 (a complete picture at every registered sample)"); ADR 1049 E2 and D3 | 0; 100; 0 | exact; 0.01; exact | code verification |
| E4 | c2, c3 | e2e: every snapshot k of L's store (as it holds them at the end) that the test first saw after panel 0's first complete picture of L; every distinct snapshot panel 0 drew of L | panel 0 shows k or a later snapshot of L, at a sample no earlier than the test first seeing k, within 1.6 s of it (the largest time recorded); each distinct snapshot drawn has the index and range of the engine's field at its step; at least 2 distinct snapshots above the first and below L's last drawn before the client read L's end | F-1149 acceptance ("within ADR 0188's poll limit"); ADR 1031 D2 and E2, E3 (the same measure for a panel naming a run) | 0.9 s; as stated; 10 | 1.8; exact; 0.2 | code verification |
| E5 | c1, c3 | e2e: from the client's reading of L's end (`wait_run` terminal); then 1.6 s later | panel 0's wrapper names L and its frame shows L's last snapshot (index the store's count less 1) with the step and range of `field_summary {run: L}` within 1.6 s; in the sample 1.6 s later panel 0 holds 1 field view (a finished run's case panel as F-986 drew it) | ADR 0188 C3-St (the acceptance's poll limit), as ADR 0859 E9 and ADR 1049 E4; F-1149 acceptance ("every default unchanged") | 0.3 s; 1 | 5.3; exact | code verification |
| E6 | c4 | e2e: panels 1 (FIXED, no snapshot) and 2 (FIXED, snapshot 0), every sample | every drawn sample of panel 1 at FIXED's last snapshot with `field_summary`'s step and range, at least 1; every drawn sample of panel 2 at snapshot 0 with the step of its first drawn sample, whose `field_summary` has index 0 and the same range, at least 1; 0 samples in which panel 1 or 2, drawn, holds other than exactly 1 field view as its direct child or has a wrapper | F-1149 acceptance ("panels naming a run or a snapshot ... unchanged"); ADR 1049 E5 and E6 | as stated | exact | unchanged default output |
| L1 | c4 | unedited existing specs on the branch's packaged Studio: `canvas-f976`, `canvas-f977`, `canvas-f978`, `canvas-f984`, `canvas-f986`, `canvas-f986-a1`, `canvas-f986-a2`, `canvas-f1008`, `canvas-f1146`, `canvas-f1148`, `export-view-f980`, `structural-run-f990`, in one `npx playwright test ... --project=electron`; and `tests/unit/canvas-f979.spec.ts`, `tests/unit/canvas-f984.spec.ts` with `--project=unit` | pass (the skips of their own `test.skip` lines as written) | rule 2; rule 3 | pass | exact | unchanged default output |
| L2 | c4 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| L3 | c4 | `git diff --name-only d348386aee22693e39ca63a741e30242007ee7c5 <head>` | only `Canvas.tsx`, `canvas.css`, the new spec and its mutation patch, this ADR and `docs/roadmap/proposals/1051-F-1149.json`: no engine file, golden, `baseline_hashes.rs`, existing test, `docs/roadmap.json`, ledger or index | the brief's list of owned files (D2); rule 3 | as stated | exact | unchanged default output |
| L4 | - | S2 and S3 (below); `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at d348386aee22693e39ca63a741e30242007ee7c5 --start 1151 docs/roadmap/proposals/1051-F-1149.json`; `git apply --check` of the committed patch | exit 0 each | rule 7; rule 9; rule 16 | pass | exact | code verification |

The margin is the limit divided by the estimate (rule 14): above 1 for an upper limit and below 1 for a lower limit
mean the estimate meets it. S1 is a check of the set-up: if it misses, E3 is recorded as not decided and the decision is
partial. E4's estimate: one picture in flight when k is first seen (about 0.25 s, ADR 1049 addendum 1: 31 snapshots
drawn by its field panel in about 7.6 s), the store read again (`LIVE_STORE_MS` 250 ms) and one picture of the newest
snapshot (0.25 s), with the store's open: about 0.9 s.

### Set-up (each step once, in this order, every shell with `CARGO_TARGET_DIR` the scratch target `E:\projects\cfd\w49i-work\f1149-case-panel-follows-run-scratch\target`, `CARGO_BUILD_JOBS=8`, `TMP` and `TEMP` the scratch folder's `tmp`)

S1 `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`: done before this text at the base
(exit 0); no crate is changed by this work, so those are the binaries of every run. S2 in `apps/studio-web` `npm run
build` (the three `tsc --noEmit` of `typecheck`, then vite and tsc); S3 `npm run package:dir`. Then, in
`apps/studio-web`, E1 to E6 with S1 as one run of `npx playwright test tests/e2e/canvas-f1149.spec.ts
--project=electron`; then L1's two runs; then L2, L3 and the rest of L4. No crate is touched, so `cargo fmt`, `cargo
clippy` and `--lib` of the crates touched are the empty set (L3 shows it; the step-0 runs of `scripts/fmt_check.py
rcfd-mcp` and clippy of `rcfd-mcp` were to test the commands). The Studio has no formatter; its typecheck is in S2 and
is run before each commit. `python scripts/process_report.py --check` is run last and its result reported (rule 7). Each
registered run is made once.

### Negative controls and mutations (rule 16)

Controls inside the rows: E1 and E5's second part (a case panel of a finished run holds one view, as F-986 drew it), E6
(panels naming a run or a snapshot as before). M1 is also the negative control of the base: the following of F-986
under the fast run. Mutations, on a scratch copy of the final code commit (`git archive`, its own `npm ci`; for each,
the mutation applied by the scratch script `mutate.py`, which refuses to run unless the text it replaces is in the file
exactly once and checks the mutated text is there after, then a fresh `npm run build`, `npm run package:dir` and the
spec alone, with the engine of the scratch target), each run once, the files restored after each:

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| M1 | `CaseFieldPanel` draws the one `FieldViewport` keyed by the run at the last snapshot with `reopen` n, as at the base | panel 0 (panels 1 and 2 draw as before) | E3 (no sample with 2 field views in panel 0) |
| M2 | the rule `.cv-follow > section.fv + section.fv` removed from `canvas.css` | panel 0's second view | E3 (a second view whose computed visibility is not `hidden`) |
| M3 | a field panel naming a run and no snapshot drawn inside a `div.cv-follow` | panel 1 | E6 (panel 1 with a wrapper) |
| M4 | a field panel naming a snapshot routed to `RunFieldPanel` | panel 2 | E6 (panel 2 leaves snapshot 0) |

M1 is committed as `apps/studio-web/tests/e2e/canvas-f1149.spec.mutation.patch`, made with `git diff`, first line
`# expect-fail: cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/canvas-f1149.spec.ts --project=electron`,
the form of ADR 1049's committed patch. The brief's `--target-dir target/mutation` is for a cargo command; this command
builds no Rust, so it has none (a deviation from the brief's words, recorded here before the run, as ADR 1049 did).

## Size

Size (agent): done; 0; 7; 1; 230000

(Expected outcome done; no further registration; seven heavy runs on the shared machine: S2, S3 with the spec of E1 to
E6, the e2e specs of L1, the release test of L2, and the four packaged mutation runs counted as four; one question for
the maintainer; about 230 000 bytes read.)

## Decision rule

**done** for F-1149 if E1 to E6 and S1 are met in their registered run with no amendment, L1 to L4 pass (the defaults
bit-identical: L2, L3 and the unedited specs of L1) and each of M1 to M4 is caught by its registered check; **partial**
otherwise, naming the check that missed or did not decide. A missed limit is recorded with its number and held as a
`*_known_miss` record (rule 2).

## Not covered

- The switch of run: when the case's newest run changes, the panel draws the new run anew (keyed by the run, as F-986
  did), and shows no picture while the new run has no snapshot and until its first picture is drawn; E3 starts at the
  first complete picture of L, as ADR 1049 c1 starts "after the first". Question 1.
- The camera and the derived controls of the two views (ADR 1049 question 2, F-1150); `plot {case}` and every other
  panel; picture panels naming a case (the engine has no such form); the exported page (`export_view` refuses a field
  panel of a case, ADR 0859 B10); the field view's own e2e specs; the whole `npm test` (the brief); Linux and macOS.
- One frame at a swap, as ADR 1049 records it: the hooks are set throughout, the pixels of that frame are not read.

## Open questions for the maintainer

- **Q1. The switch to a new run of the case (scope).** (a) as registered: the panel draws the new run anew and is empty
  from the switch to the new run's first picture, as F-986 drew it; (b) a follow-up item in which the panel keeps the
  previous run's last picture until the new run's first picture is complete (the second view made for the new run).
  Recommendation: (a) for this item, and (b) as an item of its own only if a seamless switch is wanted, since it changes
  what F-986's specs see at the switch.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: ff898b7c (this registration, alone), f3e80b41 (the Studio
change and the spec), a581ed6f (the committed mutation M1), then this addendum with the proposal. Each check was run
once, with no amendment, in the registered order, every shell with the scratch `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=8`
and the scratch `TMP` and `TEMP`; S1 of the set-up was the base's build (no crate changed). S2 `npm run build` exit 0;
S3 `npm run package:dir` exit 0; the spec once, 1 passed (22.7 s).

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| E1 | G shown within 1.6 s; panel 0 at FIXED's last snapshot as `field_summary` gives it; 1 field view in its wrapper | 845 ms; snapshot 24 (index 24, step 121, range -0.6143839359283447 1.179577350616455) drawn 1796 ms after the result (recorded); 1 field view, 1 in the wrapper | yes |
| E2 | the wrapper names L within 1.6 s of `start_run`'s result | 7 ms (L `r-20261205T070755-1d1a`) | yes |
| S1 | at least 2 snapshots written per snapshot drawn | 395 written and 61 distinct drawn by panel 0 from its first picture of L to the end, 6.48 per picture | yes |
| E3 | 0 samples without a complete picture of L; at least 1 with 2 field views; 0 with field views not as registered | 0 of 218 (from snapshot 1); 191 samples with two field views; 0 | yes |
| E4 | each snapshot first seen after the first picture drawn (it or later) within 1.6 s; each equal to `field_summary`; at least 2 between | 395 snapshots timed, the largest 363 ms, 0 late; 61 distinct (1 to 399), 0 not equal; 59 between | yes |
| E5 | L's last snapshot within 1.6 s of the client reading the end; 1 field view 1.6 s later | `finished`, snapshot 399 (step 2000, range -1.3376917839050293 2.0902552604675293) 11 ms after; 1 field view | yes |
| E6 | panels 1 and 2 at FIXED's last snapshot and snapshot 0, each one bare field view | panel 1: 240 drawn, 0 not at snapshot 24; panel 2: 239 drawn, 0 not at snapshot 0 (step 5, `field_summary` index 0, range -0.6219225525856018 1.090902328491211); 0 samples not one bare view; 240 samples | yes |
| L1 | the unedited specs pass | e2e: 31 passed, 7 skipped (the 6 tests of `canvas-f986` and `canvas-f986-a1` and the iso record of `canvas-f1146`, each by its own `test.skip`), 0 failed, 1.4 min; `canvas-f986-a2` E5, E6 to E9 and E10 passed; unit: 4 passed | yes |
| L2 | `baseline_hashes` passes | 3 passed, 0 failed, 1 ignored (the file's own record) | yes |
| L3 | only the owned files changed from the base | in addendum 2 | see addendum 2 |
| L4 | S2, S3, `docs_site`, proposal check, patch check, each exit 0 | S2 exit 0; S3 exit 0; `git apply --check` of the patch exit 0 (before its commit); `docs_site` and the proposal check in addendum 2 | see addendum 2 |

### Mutations

Each run once on a scratch copy of f3e80b41 (`git archive`, its own `npm ci`, then for each mutation the scratch script
`mutate.py` with its guard, a fresh `npm run build` and `npm run package:dir` of the mutated copy, each exit 0, and the
spec alone, exit 1 each), the files restored after each:

| Id | Caught by |
|---|---|
| M1 (committed as `canvas-f1149.spec.mutation.patch`) | E3: panel 0 9 of 173 samples without a complete picture (spec line 337) and 0 samples with two field views; S1 held (10.39 per picture), so the run decided |
| M2 | E3: 151 samples with field views not as registered (the second view not hidden; spec line 339) |
| M3 | E6: 185 samples with panel 1 or 2 not one bare field view (spec line 354) |
| M4 | E6: panel 2's first drawn step is that of snapshot 24, not 0 (`field_summary` index 24; spec line 351) |

No Studio, `rcfd-mcp`, runner or Electron process of these runs was left (a search of the process list after them).
The runner of the fixtures' dry run was ended after it.

Deviations: none from the registration (the committed patch's command has no `--target-dir`, as registered). Not run:
the field view's own e2e specs, the whole `npm test`, Linux and macOS (as registered). No crate touched: no `cargo
fmt`, `clippy` or `--lib` run of a touched crate (L3); the step-0 `fmt_check.py rcfd-mcp` exit 0 and clippy of
`rcfd-mcp` exit 0 were at the base. No golden changed.

Actual size: done; 0; 7; 1; 230000.

Decision by the registered rule: **done**, if addendum 2 finds L3 and L4 met: E1 to E6 and S1 met in the registered run
with no amendment, L1 and L2 met, M1 to M4 each caught by its registered check.

Open questions for the maintainer: Q1 above, unchanged.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1051, 2026-12-05, done: a field panel naming a case draws its newest run with the two field views of ADR 1049 (the store it reads handed to them), so while the run is live it finishes each picture before it moves; with a run writing 6.5 snapshots per picture, the panel had a complete picture in 218 of 218 samples, two views in 191, every snapshot drawn within 363 ms (limit 1.6 s) and equal to field_summary, the last 11 ms after the end, one view after it; panels naming a run or a snapshot unchanged; 31 existing canvas specs and baseline_hashes pass; M1 to M4 caught.

> Follow-ups: none proposed here; question 1 (keeping the previous run's picture at a switch of run) may become an item at the maintainer's word.

The same entries are `docs/roadmap/proposals/1051-F-1149.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (9b3ccf6c); nothing above is changed. L3: `git diff --name-only
d348386aee22693e39ca63a741e30242007ee7c5 9b3ccf6c` lists `Canvas.tsx`, `canvas.css`, `canvas-f1149.spec.ts`, its
mutation patch, this ADR and `docs/roadmap/proposals/1051-F-1149.json`, and nothing else: met. L4: `python
scripts/roadmap_proposals.py check --at d348386aee22693e39ca63a741e30242007ee7c5 --start 1151
docs/roadmap/proposals/1051-F-1149.json` exit 0 ("F-1149: todo -> done; note + 577 characters"); `git apply --check` of
the committed patch at 9b3ccf6c exit 0; `cargo test -p rcfd-cli --release --test docs_site` 2 passed (at 9b3ccf6c; this
addendum adds no link): met. `python scripts/process_report.py --check`: one failure, "generated file is not current:
docs/adr/index.md", left to the lead (rules 7 and 9). Decision by the registered rule: **done** (E1 to E6, S1 and L1 to
L4 met in their runs with no amendment; M1 to M4 caught).
