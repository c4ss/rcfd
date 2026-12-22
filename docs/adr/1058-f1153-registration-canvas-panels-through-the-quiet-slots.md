# ADR 1058: F-1153 registration: the Canvas's panel kinds through the quiet slots and the one number formatter

Status: **REGISTERED 2026-12-05, written before any code of F-1153 and before any run of its checks.**
What was done before this text: reading (below); the set-up, at the base, unchanged, into the scratch target: S1
`cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace` and S1b `cargo build --release -p
rcfd-api --example f447_bench` (the field view specs need it), then `npm ci`, S2 `npm run build` (which runs `npm run
typecheck`: step 0) and S3 `npm run package:dir` in `apps/studio-web`, each exit 0 (scratch `logs/setup.log`); and, to
test their spelling, `python scripts/roadmap_proposals.py check --help`, `python
scripts/process_report.py --help` and, on this text, `cargo test -p rcfd-cli --release --test docs_site`. No check of
this registration was run, and no code of it is written: the design changes text that existing specs read, so it stops
here for the maintainer's word on the edits listed under "Existing-spec edits" (rule 2; the brief's task). Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1153-canvas-panels-quiet-slots.md` ([the brief](briefs/f1153-canvas-panels-quiet-slots.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6, and G3, G17, G22 and G23 of
`docs/studio-guardrails.md` ([the guardrails](../studio-guardrails.md)). Branch `f1153-canvas-panels-quiet-slots`, at the
brief's commit ed53264a (`ed53264a332ce7316303bc904ddfef514af252f1`), the base of every comparison below. Scratch folder `E:/projects/cfd/w49i-work/f1153-canvas-panels-quiet-slots-scratch`.

## The item

The acceptance of F-1153 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The Canvas's panel kinds and layouts (ADR 1056's E2 set) pass ADR 1056's universal quiet invariant with 0 findings and its long-float rule widened to any number of more than four significant digits, with ADR 1056's negative controls; every number they show goes through glance.ts and their chrome through the typed slots; each existing spec this changes is listed with its edit in the registration, and the edits wait for the maintainer's word (rule 2). Defaults and engine outputs keep their bits. The data-ink ceiling of ADR 1056 holds on every data panel.

Clauses: **c1** ADR 1056's E2 set (the seven Canvas views of `quiet-f995.spec.ts`: `v1-seven-kinds`, `v2-live-forms`,
`v3-pictures` and the layouts general, heat transfer, external aerodynamics, internal flow) passes the universal
invariant with 0 findings; **c1w** with the long-float rule widened to any number of more than four significant digits;
**c1n** with ADR 1056's negative controls; **c2** every number those panels show goes through `glance.ts`; **c3** their
chrome goes through the typed slots; **c4** each existing spec this changes is listed with its edit here, and the edits
wait for the maintainer; **c5** defaults and engine outputs keep their bits; **c6** the data-ink ceiling (0.15, ADR 1056
D3) holds on every data panel.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, whole; ADR 1056, whole, with its amendment and addenda; G22 and G23 of
the guardrails; F-1153's, F-1152's and F-995's roadmap entries (by a script); F-1152's brief (its owned files);
`src/shared/glance.ts`, `src/renderer/ui/slots.tsx`, `tests/support/quiet.ts` and `src/renderer/ui/Quiet.tsx`, whole;
`tests/e2e/quiet-f995.spec.ts`, whole, and the head of `tests/unit/quiet-f995.spec.ts`;
`src/renderer/canvas/Canvas.tsx`, whole; in `src/renderer/field/`: `Legend.tsx` and `viewExtras.ts` whole, the
formatters of `colormap.ts`, the render and provenance builders of `FieldViewport.tsx` (lines 700 to 1093), the
sliders of `DerivedControls.tsx`; `src/renderer/provenance/sources.ts` (the `Rounded` facts, `snapshotFactValue`,
`cellValue`) and the `Value` row of `src/shared/provenance.ts`; F-995's registered reading `quiet.json` (the scratch
folder of F-995, its 33 E2 findings by element); and every existing spec that reads what this design changes, found by
searching `tests/` for each class, function and text it touches (`fv-caption`, `fv-legend-ticks`, `fv-readout-value`,
`fv-domain`, `fv-scalebar`, `cv-change`, `cv-step-fact`, `cv-setting`, `cv-panel-title`, `cv-title`, `mp-facts`,
`tickLabel`, `f32Text`, `lengthText`, `domainText`, `significant figures`, `slider-output`): the readers in
`field.spec.ts`, `compare.spec.ts`, `workspace.spec.ts`, `provenance.spec.ts`, `provenance-f828.spec.ts` (e2e and
unit), `field-derived.spec.ts`, `f837.spec.ts` (e2e and unit), `field-colormap.spec.ts`, `canvas-f978.spec.ts`,
`canvas-f979.spec.ts`, `canvas-f979-a1.spec.ts`, `canvas-f984.spec.ts`, `reason-f273.spec.ts`, `reason-f273-a1.spec.ts`,
`export-view-f980.spec.ts`, `export-view-f996.spec.ts`, `responsiveness.spec.ts`, `packaged-solid-run-f1003.spec.ts`,
`structural-run-f990.spec.ts`, `word-budget.spec.ts`, `a11y.spec.ts`, `primitives.spec.ts` and the static unit specs
that read every file of `src/` (`hand-only-retired`, `data-door-static`); `tsconfig.test.json`. Bytes read: about
230 000. No source outside the repository is used; the design follows from G22 and from the code read.

Findings before the design:

1. **Where F-995's 33 E2 findings come from.** By element: 15 visible `<p>` of the process panel (`p.cv-step-fact`,
   `p.cv-change`) and the setting panel (`p.cv-setting-value`), all in `canvas/Canvas.tsx`; 6 long floats and 2 hashes
   in those facts (the engine's exact residuals); 9 field captions `p.fv-caption` (`field/FieldViewport.tsx`); 4 mesh
   facts `p.mp-facts` (`case/MeshPreview.tsx`); 3 monitor axis ticks such as `0.1860070` (`plots/`). With the widened
   rule, more come from the same places: the run id in the caption (`r-20261028T152641-3900`, eight digits), the field
   legend's ticks (`{:.4e}`, five significant digits, such as `-4.4136e2`), the hover readout (`f32Text`, up to nine), and
   from the panels drawn by other views: the run panel (`workspace/RunWorkspace`), the case, mesh and table rows
   (`project/ProjectHome`'s tables), the mesh pictures (`case/MeshPreview`) and the plot axes (`plots/`).
2. **Ownership.** The brief gives F-1153 `canvas/` and `field/`; F-1152 owns the Studio views outside them. Six of the
   eleven panel kinds (case, mesh, table, run, mesh_picture and the axes of plot and monitor) are drawn by F-1152's
   components, as F-976 designed the Canvas ("each panel drawn by the Studio's existing view of its kind"). c1 on the
   whole page therefore depends on F-1152's work; what F-1153 can hold alone is the part its own files draw (open
   question Q1). Conversely the field view (mine) sits inside F-1152's run workspace.
3. **No design leaves every existing spec unedited while meeting c2.** The canvas side can (finding 4), the field side
   cannot: `field.spec.ts` holds the legend's visible ticks to `tickLabel` (`{:.4e}`), and four specs hold the hover
   readout's text to `f32Text`, the stored f32 written in full; G22 Layer 1 names "3–4 significant-digit formatted
   ticks/readouts" for the visible layer, and the widened rule flags both. Every way to keep their text was examined: the
   readout and the ticks are provenance members a person clicks (`provenance.spec.ts`, `provenance-f828.spec.ts` click
   them and compare the popover's value with their text), so they cannot be hidden for readers only. Seven edits remain,
   listed below; nothing else of the existing specs needs an edit.
4. **The canvas side can keep every reader.** The canvas specs read the change lines and step facts by class, attribute
   and `textContent`, never by visibility, and `export-view-f996.spec.ts` reads them as direct children of their step
   (`:scope > p.cv-change`); so they keep their element, class, place and text and are hidden at rest (the `hidden`
   attribute), shown by a disclosure one click away (G17, G22 Layer 1: "click/keyboard popover"). The setting value and the
   panel titles are read only by attributes and by `textContent` of `.cv-panel-title`.
5. **Run ids and cell numbers are not measurements.** A run id in the caption and the cell and triangle numbers of the
   readout are identifiers; written through `fmtGlance` they would become `2.03e7`. They keep their text in the element
   (specs read it by `textContent`) and are said to readers only (`Quiet`'s `sr-only`, which the reader of quiet.ts treats
   as not shown: its clip test), with the exact values in `data-*` and the provenance popover. The panel's title and the
   workspace's run list name the run on screen.
6. **The `Rounded` fact.** The provenance of a legend tick says "by the Studio, to 5 significant figures" and of the domain
   "to 4" (`provenance/sources.ts`, F-1152's side). With the ticks and the domain through `fmtGlance` both become "3 or 4
   significant figures"; the fact is replaced in the subject the field view builds (`Legend.tsx` and `FieldViewport.tsx`),
   so `sources.ts` and its unit spec are not touched, and `Compare.tsx`'s legend, which is drawn by `Legend.tsx`, says the
   same.

## Design

Everything below is in `canvas/` and `field/` (the brief's files) and in new test files; no file of F-1152's
(`glance.ts`, `quiet.ts`, the views outside `canvas/` and `field/`), no `slots.tsx`, no `view.rs`, nothing in `crates/`.

**D1, the canvas chrome through the slots** (`canvas/Canvas.tsx`). The canvas title (`h2.cv-title`) and each panel
title (`h3.cv-panel-title`) hold a `SlotLabel` (their text unchanged). The setting panel's `p.cv-setting-value` becomes
a `div` of the same class holding a `SlotLabel` (the setting path) and the value: a number through `SlotKpi` (so
`fmtGlance`, the exact value in its `data-value`), a string or a boolean as its text, anything else (an array, a table)
not shown but in a `SlotProvenance`; the panel's own `data-value` (the JSON the specs read) is unchanged. A failure
(`role="alert"`) is drawn by `SlotException` inside the element that holds it now. The pure choice of the shown text is
`settingGlance(value)` in `canvas/model.ts`.

**D2, the canvas audit layer** (`canvas/Canvas.tsx`). Every `p.cv-change` (the change line of the mesh, setting,
monitor and plot panels, and the who-and-why line of a process step) and every `p.cv-step-fact` keeps its element, class,
place, attributes and text and is `hidden` at rest; one icon button per panel or step (`ⓘ`, `aria-label` "Provenance of
<the panel's title or kind>" or "Provenance of step <n>", `aria-expanded`) shows them and hides them again. The step's
pick button stays its first button.

**D3, the field caption** (`field/FieldViewport.tsx`, both the plain and the learner caption): `p.fv-caption` becomes
a `div` of the same class with the same text; its `b` (the run's name or the view's title) stays its first child and is
said to readers only (`className="sr-only"`); the step and the time are shown through `fmtGlance` and their provenance
subjects take that text as `shown` (the exact value stays the subject's `exact`); the domain is shown as each extent
through `fmtGlance`, joined by ` × ` (`domainGlance` in `field/viewExtras.ts`), its `data-domain` unchanged
(`domainText`); the domain's `Rounded` fact says "by the Studio, to 3 or 4 significant figures (glance.ts)".

**D4, the legend** (`field/Legend.tsx`): each visible tick is `fmtGlance(v)`, its provenance subject takes that text as
`shown` and its `Rounded` fact is replaced by "by the Studio, to 3 or 4 significant figures (glance.ts)"; the title is
`SlotLabel` and `SlotUnit` with the same text (`p, Pa`); `LegendProps` extends `NoProse`; the group's `aria-label` keeps
`tickLabel` (not visible).

**D5, the readout** (`field/FieldViewport.tsx`): `output.fv-readout-value` shows `fmtGlance(value)` and carries the
stored value as `data-value` (`f32Text`, the text that reads back as the same f32, G3); its provenance subject takes the
glance text as `shown` and `f32Text` as `exact`, so the popover's value reads "glance (exact)"; `.fv-readout-where`
(cell and triangle) is said to readers only. The scale bar shows `fmtGlance(length)` (equal to `String(length)` for every
1, 2 or 5 times a power of ten from 1e-3 to 5e3).

**D6, the derived-picture panels** (`field/DerivedControls.tsx`, `field/field.css`): the sliders of the cut, iso and
streamline panels keep their inputs (the specs read `inputValue()`); their own output is not displayed (`display:
none` under `.fv-cut`) and a `span.fv-cut-value` beside each shows `fmtGlance(value)`.

**D7, the widened rule** (`tests/support/quiet-f1153.ts`, new; `quiet.ts` is F-1152's and is not edited): `longNumbers
(text)` lists every number of more than four significant digits. A number is a run of digits with optional thousands
groups, decimals and exponent, not preceded by a letter, a digit or a point; its significant digits are the digits of its
mantissa without leading zeros and, for a number without a point, without trailing zeros. `judgeWide(c)` is ADR 1056's
`judge(c)` plus one finding `machine/long number` per visible text that holds such a number. **E2o's mask**,
`maskForeign()`, adds a style that hides (CSS `visibility`, so the layout stays) what other views draw in a panel —
`.ws`, `.mp`, `.plot-frame`, `.ph-table` — and shows again the field view inside them (`section.fv` and its
descendants), so a reading measures what `canvas/` and `field/` draw.

**D8, the specs** (new): `tests/unit/quiet-f1153.spec.ts` (U1 to U3) and `tests/e2e/quiet-f1153.spec.ts` (E0b, E2,
E2o, E2i, E5, E4), the second following `quiet-f995.spec.ts`'s canvas part: the packaged Studio at 1440 by 900 starting
its own engine, the same project and the same seven views by `show_view`, each read once it has settled (its text the
same in three readings 500 ms apart, at most 30 s), photographed, read whole (E2, E2i) and read masked (E2o). Readings and
PNGs go to `RCFD_F1153_OUT` (the scratch folder's `run/` for the registered run).

## Existing-spec edits (rule 2; they wait for the maintainer's word)

Each edit changes what is read, never a limit. The readout's and the ticks' stored values stay checked bit for bit, read
from `data-value` and the provenance popover instead of the visible text.

| # | File | Test | Old | New | Why |
|---|---|---|---|---|---|
| X1 | `tests/e2e/field.spec.ts` | helper `hoverAt` (used by "G3 on the GPU (WebGPU)…", "F-819b…", "the 1e5-cell box…") | `text: o.textContent ?? ''` | `text: o.getAttribute('data-value') ?? ''` | D5: the stored value moves to `data-value`; every check of `h.text` against `f32Text` and its f32 read-back stays as it is |
| X2 | `tests/e2e/field.spec.ts` | "F-819b: no readout is taken while a button is held…" | `expect(await readout.textContent()).toBe(f32Text(shown['tiny']!.values[cell]!))` | `expect(await readout.getAttribute('data-value')).toBe(f32Text(shown['tiny']!.values[cell]!))` | D5 |
| X3 | `tests/e2e/field.spec.ts` | "keyboard: the view takes focus, arrow keys orbit…" | `expect(await out.textContent()).toBe(f32Text(shown['tiny']!.values[cell]!))` | `expect(await out.getAttribute('data-value')).toBe(f32Text(shown['tiny']!.values[cell]!))` | D5 |
| X4 | `tests/e2e/field.spec.ts` | "the legend bar is the table, its ticks rcfd-studio’s labels of the shown range"; and the import line of `colormap.js` | `toHaveText(ticks(r.lo, r.hi).map(tickLabel))`; `tickLabel` imported | `toHaveText(ticks(r.lo, r.hi).map(fmtGlance))`; `tickLabel` dropped from that import (else `noUnusedLocals` fails) and `import { fmtGlance } from '../../src/shared/glance.js'` added | D4 |
| X5 | `tests/e2e/compare.spec.ts` | "the difference field equals an independent f64 computation from the stored f64 bytes, bit for bit" | `await expect(out).toHaveText(f32Text(Math.fround(want[cell]!)))` | `await expect(out).toHaveAttribute('data-value', f32Text(Math.fround(want[cell]!)))` | D5 |
| X6 | `tests/e2e/workspace.spec.ts` | "one snapshot: field values, residual cursor, monitor readout and counter at a scrub position all belong to it" | `expect(await out.textContent()).toBe(f32Text(field(snapshot)[cell]!))` | `expect(await out.getAttribute('data-value')).toBe(f32Text(field(snapshot)[cell]!))` | D5 |
| X7 | `tests/e2e/provenance-f828.spec.ts` | "KL KD KS: the legend’s ticks in each range mode, the domain’s size and the scale bar of one field view" | `expect(f['Rounded']).toContain('5 significant figures')` | `expect(f['Rounded']).toContain('3 or 4 significant figures')` | D4: the ticks are shown with 3 or 4 |

Read and found unaffected, with the reason: `provenance.spec.ts` (the readout's popover value contains its visible
text: the value row is "shown (exact)"; the caption's step is digits); `provenance-f828.spec.ts`'s other checks (tick
`Value` contains the tick's text; exact values from the parentheses; the domain's `Rounded` contains "4 significant
figures"; the scale bar's text equals `${length} m` for the cavity's 0.2 m bar); `compare.spec.ts`'s legend `aria-label`
and caption text; `field.spec.ts`'s caption, backend and label texts; `f837.spec.ts` and `field-derived.spec.ts` (the
domain's and scale bar's attributes, `/ m$/`, the sliders' `inputValue()`); every canvas spec, `reason-f273*` and
`export-view-f980`/`f996` (finding 4); `responsiveness`, `packaged-solid-run-f1003`, `structural-run-f990` (the caption
by class and `textContent`); `word-budget.spec.ts` (budgets are ceilings; words only go); `a11y.spec.ts` (no canvas
surface; the new buttons are named); the unit specs of `colormap.ts`, `viewExtras.ts` and `sources.ts` (no exported
function changes; `domainGlance` and `settingGlance` are new).

## Checks (rule 14)

Release profile for cargo, `CARGO_TARGET_DIR` and `TMP` in the scratch folder, `CARGO_BUILD_JOBS` 8. Unit: `npx
playwright test tests/unit/quiet-f1153.spec.ts --project=unit`. E2e, after `npm run build` and `npm run package:dir` of
the code commit: `npx playwright test tests/e2e/quiet-f1153.spec.ts --project=electron` with `RCFD_F1153_OUT` set, once;
its readings are asserted in one last test with a soft assertion each (as ADR 1056 amendment 1 has it), so that a miss of
one does not stop the others. A missed limit is recorded with its number and held as `*_known_miss` with its limit intact
(rule 2).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| U1 | c1w, c1n: `longNumbers` on its controls: flagged `-4.4136e2`, `1.0133e5`, `12,345 cells`, `0.1860070`, `r-20261028T152641-3900`, `12345`, `9.600017471509944e-7`; not flagged `1234`, `0.0001234`, `1,024 cells`, `1.00e-4`, `10000`, `2026-12-05`, `rcfd 0.1.0`, `fnv64:0123abcd`; and `fmtGlance` of 150 values from 1e-6 to 1e8 never flagged | as stated | F-1153's acceptance (more than four significant digits); ADR 1056 question 3 (a) | holds | exact | code verification |
| U2 | c2: `settingGlance` (0.01 to `0.01`, 0.0123456 to `0.0123`, 101325 to `1.01e5`, `"upwind"` to `upwind`, true to `true`, an array to null) and `domainGlance` (extents 2, 1 to `2 × 1`; 0.0123456, 1 to `0.0123 × 1`) | equal | D1, D3 from glance.ts | holds | exact | code verification |
| U3 | c2, c3 static: in `Canvas.tsx`, `FieldViewport.tsx`, `Legend.tsx`, `DerivedControls.tsx`, 0 calls of `toFixed`, `toPrecision`, `toExponential`, `toLocaleString`, `NumberFormat`; 0 JSX children (a line whose code starts with `{` or holds `>{`) calling `tickLabel(`, `f32Text(`, `lengthText(` or `domainText(`; in the `field/` files, 0 `<p` tags without `role="alert"`; `Canvas.tsx` imports and uses `SlotLabel`, `SlotKpi`, `SlotException`; `Legend.tsx` uses `SlotLabel` and `SlotUnit` and `LegendProps` extends `NoProse` | 0; as stated | F-1153's acceptance (c2, c3); G22 Layer 3 | 0 | exact | code verification |
| U4 | c1n: ADR 1056's negative controls of `judge`, its unit test U2, unchanged: `npx playwright test tests/unit/quiet-f995.spec.ts --project=unit --grep U2` | pass | ADR 1056 U2 | pass | exact | code verification |
| E0b | c1n, c1w live: E0a's controls injected into the live page, with the ink control set up as a picture panel (a panel 400 px wide, an svg of 400 by 200 px, three block lines of `MMMMMMMMM` at 40 px: about 0.2 to 0.3 of the panel) and four more lines (`-4.4136e2`, `12,345 cells`, `1,024 cells`, `0.0012`), read by `judgeWide` | exactly: hash, ink, iso time, json, long float, paragraph, pid, run path, sentence, sentence and four long number (the long float, the run path, `-4.4136e2`, `12,345 cells`) | ADR 1056 E0a and D3; F-1153's acceptance | holds | exact | code verification |
| E2 | c1, c1w: the seven views, read whole by `judgeWide` | 0 findings | F-1153's acceptance | more than 0 unless F-1152 is merged first (finding 2: mesh facts, plot axes, run workspace, tables) | — | code verification |
| E2o | c1, c1w on what `canvas/` and `field/` draw: the seven views read with `maskForeign()` by `judgeWide` | 0 findings | F-1153's acceptance (Q1 (a)) | 0 | exact | code verification |
| E2i | c6: every picture panel of the seven views, read whole | text at most 0.15 of the panel | ADR 1056 D3 | at most 0.13 (ADR 1056's run panel) | 1.15 | code verification |
| E5 | c2 live: in `v1-seven-kinds`' field panel and `v3-pictures`' picture panel, the visible ticks equal `ticks(lo, hi).map(fmtGlance)` with lo and hi from `.fv-frame`'s `data-range`; after focus and ArrowLeft, the readout's text equals `fmtGlance(Number(data-value))`; in `v2-live-forms`' setting panel the value's text equals `fmtGlance(Number(data-value))` | all equal | F-1153's acceptance (c2) | holds | exact | code verification |
| E4 | coverage: the 11 panel kinds shown, the 4 layout views, a PNG of each of the 7 views | all hold | ADR 1056 E4 | holds | exact | code verification |
| B1 | c5: `git diff --stat ed53264a <head>`: only `canvas/`, `field/`, the new test files, this ADR, the proposal, the mutation patch and (after the maintainer's word) X1 to X7; nothing in `crates/`; `cargo test -p rcfd-api --release --test baseline_hashes` | as stated; pass | rule 3 | holds | exact | unchanged default output |
| B2 | c4, c5: the existing specs the change can reach pass: unit `canvas-f979`, `canvas-f984`, `canvas-f1150`, `canvas-f1151`, `field-camera`, `field-colormap`, `field-derived`, `field-surface`, `field-surface-values`, `f837`, `provenance-f828`, `quiet-f995`, `actions-static`, `data-door-static`, `hand-only-retired`, `tokens`, `security`; e2e every `canvas-*.spec.ts` (16 files), `export-view-f980`, `export-view-f996`, `reason-f273`, `reason-f273-a1`, `field`, `field-derived`, `compare`, `workspace`, `provenance`, `provenance-f828`, `f837`, `responsiveness`, `word-budget`, `a11y`; `npm run typecheck` (step 0 and before each commit), `npm run build`, `npm run package:dir` | pass, exit 0 | rule 2; rule 7 | pass | exact | unchanged default output |
| L3 | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1058-F-1153.json`; `python scripts/process_report.py --check` | pass (the last: only a generated file not current may fail) | rules 7, 9 | pass | exact | unchanged default output |

No crate is touched, so no `cargo fmt` or `cargo clippy` of a crate is run. Order, after the maintainer's word: the code
and the approved edits, typecheck, U1 to U4, build and package, the e2e run (E0b to E4, once), the mutations, B1, B2,
L3.

### Negative controls and mutations (rule 16)

U1 and E0b are the negative controls; U4 holds ADR 1056's. Each mutation is first type-checked, then run once on a
`git archive` copy of the code commit in the scratch folder with a fresh `npm ci` (and, for an e2e catcher, a fresh
`npm run build` and `npm run package:dir`), applied by a script that stops unless the mutated text is present before and
absent after. Each names its catcher; other checks in its reach are named too.

- **M1** (committed as `apps/studio-web/tests/unit/quiet-f1153.spec.mutation.patch`): `settingGlance` returns
  `JSON.stringify(v)` for a number. Catcher U2 (first line `# expect-fail: cd apps/studio-web && npx playwright test
  tests/unit/quiet-f1153.spec.ts --project=unit --grep U2`). Nothing else in reach: E5's setting is 0.01, which both write
  alike.
- **M2**: `longNumbers` flags more than five significant digits. Catcher U1; E0b in reach.
- **M3**: the caption is a `<p` again. Catcher U3; E2o in reach.
- **M4**: a canvas change line loses `hidden`. Catcher E2o (a visible `<p>`).
- **M5**: the legend's visible tick is `tickLabel(v)` again. Catcher E5; U3 in reach.

## Size

Size (agent): partial; 1; 2; 4; 230000

(Expected partial: E2 on the whole page waits for F-1152's views (Q1), and the code waits for the maintainer's word on
X1 to X7; one further registration if the answer to Q1 or Q2 asks for one; two heavy runs, the e2e and M4/M5's; four
questions; about 230 000 bytes read.)

## Decision rule

**done** for F-1153 if every clause c1 to c6 holds in its registered run with no amendment (U1 to U4, E0b, E2, E2o,
E2i, E5 and E4 met), the defaults are bit-identical (B1, B2) and each mutation is caught by its named check; **partial**
otherwise, with the numbers.

## Not covered

- The image-only review (G22 Layer 4) is not in F-1153's acceptance and is not made here.
- The exported page (`view.rs`, not edited) and its E3 reading: ADR 1056 E3 already holds there.
- Text shown after an action and not at rest: the saved PNG's path, the fixed range's typed numbers (inputs).
- Text the engine writes that the Canvas shows as it is (a process step's text, a panel title from the view
  specification).

## Open questions for the maintainer

- **Q1. The panels drawn by F-1152's views** (scope): case, mesh, table, run, mesh_picture and the plot and monitor
  axes are drawn by components F-1152 owns. (a) F-1153 holds what `canvas/` and `field/` draw (E2o) and its whole-page E2
  is run after F-1152 is merged, the branch merging main first; (b) F-1153 edits those components too (they are
  F-1152's files while both run); (c) the Canvas draws its own quiet versions of those kinds, leaving F-976's "existing
  view of its kind" and editing most canvas specs. Recommendation: (a).
- **Q2. The existing-spec edits X1 to X7** (rule 2): (a) all seven; (b) X4 and X7 only (the ticks), the readout kept
  exact (Q3 (b)); (c) none, the ticks and the readout left as they are and c2 and c1w recorded as misses there.
  Recommendation: (a).
- **Q3. The hover readout** (G3 and G22): (a) the glance value shown, the stored f32 in `data-value` and in the
  provenance popover's value ("glance (exact)"), as G22 Layer 1 names readouts; (b) the stored f32 shown in full on
  hover, as an exception to c2. Recommendation: (a).
- **Q4. The order with F-1152** (scope): F-1152's run workspace holds my field view and my run panel holds its
  workspace, so each item's whole-page reading includes the other's text. (a) Merge whichever is ready first and run the
  other's whole-page check after it; (b) one joint run after both. Recommendation: (a).

## Addendum 1 (2026-12-05): the maintainer's answers and the new base

Written before any code of F-1153 and before any run of its checks.

- **Q2, the existing-spec edits X1 to X7:** option (a), all seven, exactly as the table "Existing-spec edits" lists
  them: the maintainer's answer of 2026-12-05, recommended option taken. No other existing spec or golden is edited; if
  another would change, the work stops and reports.
- **Q1, the panels drawn by F-1152's views:** option (a): F-1153's check is held to E2o, and the whole-page E2 is run
  after F-1152 is merged. Taken on the maintainer's standing instruction of 2026-11-26 (take the recommendation).
- **Q3, the hover readout:** option (a): the readout shows 3 to 4 significant digits through `fmtGlance`, the stored f32
  in `data-value` and in the provenance popover. Taken on the maintainer's standing instruction of 2026-11-26 (take the
  recommendation).
- **Q4, the order with F-1152:** option (a): whichever of F-1152 and F-1153 is ready first merges first. Taken on the
  maintainer's standing instruction of 2026-11-26 (take the recommendation).

Consequence for the decision rule, unchanged: E2 (the whole page) is still run once in the registered run and recorded
as it comes out; while F-1152 is not merged it is expected to miss (finding 2), which makes the verdict partial by the
registered rule.

**New base.** The branch was brought up to date with `git merge origin/main`, which fast-forwarded it to
`53edc37ed18da26c19975ddc4ec7da365bc39e5c` (53edc37e, "Record F-1152 and F-1153 registrations (ADRs 1057, 1058)"),
since main already held the registration commit 8b3cba21. That commit replaces ed53264a as the base of every comparison
of the files this work changes (B1: `git diff --stat 53edc37e <head>`); the registration commit stays where it is.
F-1152 has no code on main at this base (only its registration, ADR 1057).

## Amendment 1 (2026-12-05): E2o's mask through the CSSOM

Written after the registered e2e run of the code commit f42e9276 (`f42e9276d2228bb1df8889cd810a35c4b5bc3128`) and
before any corrected run. Its results are recorded in addendum 2; nothing of them is changed here.

**The defect.** E2o's mask (D7, `maskForeign()` of `tests/support/quiet-f1153.ts`) appends a `<style>` element to the
page. The Studio's Content Security Policy refuses inline style elements (`style-src 'self'`, in
`src/renderer/index.html` and `src/main/security.ts`: "no inline script or style element"), so the mask was never
applied: in the registered run each of the seven masked readings equals its whole reading, finding for finding, and
the masked PNG of `v1-seven-kinds` is byte for byte the whole one. E2o therefore did not measure what it was registered
to measure (what `canvas/` and `field/` draw); its run does not decide, and is kept as an ignored record.

**The correction.** `maskForeign()` sets the same two rules through the CSSOM, which the policy does not refuse (E0a
and E0b set their controls' styles this way, and those took effect): each element matching `.ws, .mp, .plot-frame,
.ph-table` gets `visibility: hidden !important` on its own style, and each `section.fv` inside `.ws` gets `visibility:
visible !important`; `unmaskForeign()` removes both properties from the elements it set. Selectors, the reading
(`collectQuiet` of the body, `judgeWide`), the seven views, the limit (0 findings) and its source are unchanged. A new
guard records that the mask took effect: the number of elements it set is written beside the reading, and the masked
reading of `v1-seven-kinds` (which holds a run panel, a table and a plot) must differ from the whole one.

**Tests.** In `tests/e2e/quiet-f1153.spec.ts` the registered assertion test is split, its assertions unchanged: the
checks that met their limits in the registered run (E0b, E2i, E5, E4) stay in an active test; E2, which missed, becomes
`E2_known_miss` with its limit intact (rule 2); the old E2o becomes the ignored record `E2o_record`; and `E2o_a1`
asserts the corrected reading (0 findings, and the guard above). The corrected run is made once, with `--grep` selecting
the visit test and `E2o_a1` only, so no check that has had its registered run is run again; its readings go to the
scratch folder's `run-a1/`.

Estimate for `E2o_a1`, from the registered run's whole readings (before the run, without a corrected reading): more than
0 findings, from texts that `canvas/` draws as the engine wrote them (a process step's text, a layout's title naming a
run id), which "Not covered" leaves out of the design; the limit stays 0.

M4's catcher is E2o: M4 is run on the corrected spec and counts as caught if E2o_a1's reading holds a visible
`<p class="cv-change"` that the unmutated corrected reading does not hold.

## Amendment 2 (2026-12-05): the step's audit button out of the step's direct children

Written after B2's registered e2e run at 11e09129 (`11e09129e`, the head of the test commits, its source that of the code commit) and before any corrected run. B2 missed there on two tests, recorded in
addendum 2 with their numbers; nothing of that run is changed here.

**The defect.** `canvas-f978.spec.ts` "E2: each step opens the view of its state" clicks
`[data-canvas-kind="process"] li[data-step="<i>"] > button`, a strict locator; D2 put the step's `ⓘ` button beside the
pick button as a second direct child `button` of the `li`, so the locator resolved to two elements and the test stopped
at the first step. Finding 4 of this registration said the step's pick button stays its first button; the spec needs
it to be its only direct-child button. This is a defect of the design, not of the test; no existing spec is edited.

**The correction.** The step's `ⓘ` button (D2, `AuditToggle` in `canvas/Canvas.tsx`) is wrapped in a
`span.cv-step-audit`, so it is no longer a direct child of the `li`; its label, `aria-expanded`, place and behaviour are
unchanged, and the change lines and facts stay direct children of the step (`export-view-f996.spec.ts`'s `:scope > p`).
No other code changes. **Corrected run**, once, after `npm run build` and `npm run package:dir` of the corrected commit:
`npx playwright test tests/e2e/canvas-f978.spec.ts --project=electron` (limit: pass, the same as B2's), and U3 (static,
`tests/unit/quiet-f1153.spec.ts --grep U3`, whose file it reads). The other B2 miss, `canvas-f1150.spec.ts`'s set-up
check S1 (a camera move that did not move the camera of the second panel), is not touched by this change and is not
run again.

## Addendum 2 (2026-12-05): results

Code commit 71ff5334 (the design D1 to D8 and the edits X1 to X7 exactly as the table lists them), the mutation patch
f42e9276 (M1; the head of the registered runs, which amendment 1 calls the code commit), amendment 1 (2d18dd2c, its test b62cacaa), the known-miss records (11e09129), amendment 2
(5ce18c16, its code e1b0a511). Base 53edc37e (addendum 1). Logs and readings in the scratch folder (`logs/`, `run/`,
`run-a1/`, `mut/`).

| Id | Limit | Measured | Met |
|---|---|---|---|
| U1 | as stated | the 7 flagged, the 8 not flagged, 0 of 150 glance texts flagged | met |
| U2 | equal | all equal | met |
| U3 | 0; as stated | 0 findings, slots imported and used (run again once after amendment 2: pass) | met |
| U4 | pass | pass | met |
| E0b | the 14 registered kinds | exactly those 14, the 4 long numbers as registered, ink control 0.305 | met |
| E2 | 0 findings | 32 over the 7 views (run ids of the run panel and the tables, 4 mesh facts `p.mp-facts`, 3 plot ticks `0.1860070` twice by both rules, 5 process steps' texts, 4 layout titles) | missed: `E2_known_miss` |
| E2o | 0 findings | did not decide: the mask was refused by the Studio's CSP (amendment 1) | record `E2o_record` |
| E2o_a1 | 0 findings; guard: mask set, readings differ | guard met (9 elements in v1, every masked reading differs); 9 findings, each a text the engine wrote shown by `canvas/`: 5 process steps' texts (`run r-20261028T152641-f8c2: …`) and 4 layout titles naming a run id; 0 from `field/` | missed: `E2o_a1_known_miss` |
| E2i | at most 0.15 | at most 0.124 (v1's run panel) | met |
| E5 | all equal | 4 of 4 equal (v1 ticks, v1 readout `-150.1`, v2 setting `0.01`, v3 ticks) | met |
| E4 | all hold | 11 kinds, 4 layouts, 7 PNGs | met |
| B1 | as stated; pass | only `canvas/`, `field/`, the new tests, this ADR, the proposal, the patch and X1 to X7 (`compare`, `field`, `provenance-f828`, `workspace` specs); nothing in `crates/`; `baseline_hashes` 3 passed, 1 ignored | met |
| B2 | pass, exit 0 | typecheck, build, package exit 0; unit 115 passed, 1 skipped (ADR 1056's U4_known_miss); e2e 131 passed, 14 skipped, 2 failed, 1 not run: `canvas-f978` E2 (strict locator, two direct-child buttons, then E3 not run) and `canvas-f1150` S1 (the second panel's camera move did not move it, `held [true, false]`); after amendment 2 `canvas-f978` 3 of 3 passed | missed (f1150 S1); f978 met after amendment 2 |

`canvas-*.spec.ts` holds 15 files, not the 16 the registration counted; all 15 were run. The cause of `canvas-f1150`'s
S1 miss was not diagnosed: it is the spec's set-up check of a live run (a drag while the panel holds two field views),
and nothing this work changes is in the field panels it drags; it was not run again (rule 2).

Mutations, each type-checked and run on a `git archive` copy with a fresh `npm ci` (and, for M4 and M5, a fresh build
and package): **M1** caught by U2; **M2** caught by U1; **M3** caught by U3; **M5** caught by E5 (the ticks shown
`-1.5287e2 …` against `-152.9 …`); **M4 not caught**: no view of the E2 set holds a change entry (the project has no
journaled change of those panels), so the mutated `ChangeLine` drew nothing, and E2o_a1 was not reached in that run
(the serial file stopped at the soft failures of the test before it); its masked readings hold no `p.cv-change`.

Not run: the whole-page E2 after F-1152 (question 1, option (a)); `cargo fmt` and `clippy` (no crate touched).

Size (actual): partial; 0; 4; 2; 300000 (heavy runs: the registered e2e, the corrected E2o, M4 and M5's, B2's e2e).

**Decision by the registered rule: partial.** E2 and E2o_a1 missed, B2 missed on `canvas-f1150` S1, M4 was not caught,
and two amendments were needed.

## Open questions for the maintainer

- **Q5. The texts the engine writes that the Canvas shows** (scope; E2o_a1's 9 findings): (a) a further registration
  under F-1153 in which `canvas/` says a run id in a step's text or a layout's title to readers only (as D3 does for the
  caption's run name), with the exact text in the provenance; (b) the engine writes those texts without the run id
  (`crates/rcfd-workspace`, which changes engine output); (c) leave them as they are and narrow the acceptance.
  Recommendation: (a).
- **Q6. M4** (rule 16): (a) the registration of Q5 (a) adds a view holding a journaled change (an `edit` before
  `show_view`, as `canvas-f979.spec.ts` makes one) so that a change line is drawn and E2o reaches it; (b) leave M4
  as not caught. Recommendation: (a).

## For the lead: roadmap entries

> Status of F-1153: partial.

> ADR 1058, 2026-12-05, partial: the Canvas's chrome and the field view now go through the typed slots and glance.ts (U1 to U4, E0b, E2i at most 0.124, E5 and E4 met; 4 of 5 mutations caught); what canvas/ and field/ draw missed with 9 findings, all texts the engine wrote (process steps, layout titles naming a run id), and the whole page with 32, mostly F-1152's panels.

> Gap: Missing: 0 findings on what canvas/ and field/ draw (ADR 1058 E2o_a1: 9, each a text the engine wrote that the Canvas shows as it is: five process steps' texts and four layouts' titles naming a run id, which needs the engine's texts or the Canvas's treatment of them changed); the whole-page E2 of the seven views with 0 findings (32, mostly the case, mesh, table, run and plot panels drawn by F-1152's views), run after F-1152 is merged.

> Follow-ups: none (Q5 (a) is a further registration under F-1153, rule 13).

## Addendum 3 (2026-12-22): registration of F-1153's rest, the whole-page E2 with 0 findings; before any code

The coordinator's brief of 2026-12-22 sets F-1153 back to partial until E2 is met on the whole page of the 7 canvas
views, not on the masked reading. This registers that work. It is done beside F-1152 (ADR 1057 addendum 1), in the same
branch, in commits of its own.

**Base reading** (39b40d6b8, this spec's `whole` readings, an engine of 5c9d1859b, a diagnosis): 21 findings: 11 run ids
(the run panel's list and field line, the tables), 4 mesh facts `p.mp-facts`, and 3 plot ticks (`0.1860070`), each found
by two rules. The mesh facts and the ticks are drawn by F-1152's files and go with ADR 1057 D1 and D4.

**R3, the marks of `field/`.** The numbers of the field view's caption, scale bar and legend, which already come from
`fmtGlance` (D3, D4), get `data-glance=""` (`FieldViewport.tsx`, `Legend.tsx`). An attribute only: no text changes.
ADR 1057's E1g reads them.

**R4, run ids on the Canvas.** A new `ui/RunId.tsx`: `RunId({ id })` gives the id as it is, except inside a Canvas
(`canvas/Canvas.tsx` provides a React context), where `r-<date>T<time>-` is said to readers only (`Quiet`) and the
four last characters are shown. The element's text is the exact id in both cases. The four characters stay visible,
unlike ADR 1063 R1's titles, because two runs of one case in a list would otherwise look the same. An id of another form
is shown as it is. Used by `workspace/RunWorkspace.tsx` (the list and the field line) and `project/ProjectHome.tsx`
(the runs table); on the Canvas the exact id is also the element's `title`. The Studio's own views do not change.

| Id | Check | Limit | Source |
|---|---|---|---|
| U7 | `tests/unit/quiet-f1153-whole.spec.ts`: `RunId`'s markup outside and inside the Canvas, for `r-20261028T152641-3900` and for an id of another form | the text without tags is the id in all four; inside, only the first form is split, and its visible part is `3900` | R4 |
| E2w | `tests/e2e/quiet-f1153-whole.spec.ts`: E2's 7 views, the whole page (`body`, no mask), `judgeWide` of `quiet-f1153.ts` | 0 findings | F-1153's acceptance; the brief of 2026-12-22 |
| E2g | the same run: 7 views read, each root found; the run panel's list and the table of `v1-seven-kinds` hold the exact ids in their text | all hold | R4; the guard that nothing was emptied |
| B5 | the existing specs that show a Canvas or a changed file, each once at the head: every e2e `canvas-*`, `quiet-f1153`, `quiet-f1153-r2`, `field`, `compare`, `workspace`, `provenance-f828`, `word-budget`; unit `quiet-f1153`, `quiet-f1153-r2` | pass; none edited but by ADR 1057's X1 to X11 | rule 2 |
| M8 | mutation: the Canvas does not provide the context | caught by E2w | rule 16 |

E2w is run once, after F-1152's code and edits are committed. Its engine is that of ADR 1057 addendum 1. The held
`E2_known_miss` of `quiet-f1153.spec.ts` is an existing test and is not edited.

**Decision.** F-1153 is done if U7, E2w, E2g and B5 are met and M8 is caught; partial otherwise, with the numbers.

Not covered: run ids in panel titles a user writes, and the exported page.

## Addendum 4 (2026-12-22): results of addendum 3

Code 8488b6e2b; run at 1bcdf44d8, which holds F-1152's code and its edits X1 to X11, with the engine named in ADR 1057
addendum 2.

| Id | Limit | Measured | Met |
|---|---|---|---|
| U7 | as stated | pass | met |
| E2w | 0 findings | 0 over the 7 views, whole page, no mask (21 before) | met |
| E2g | all hold | 7 views, each root found; the list's 6 and the table's 2 run ids exact in the text | met |
| B5 | pass | the 16 `canvas-*` files, the 7 others and the 2 unit files: all passed, once each; `canvas-f979`, `canvas-f986` and `canvas-f986-a1` hold only skipped records | met |

**M8** is caught by E2w: 11 findings, each a run id.

A development run of E2w before the registered one also gave 0. The held `E2_known_miss` and `E2o_a1_known_miss` of
`quiet-f1153.spec.ts` stay as they are, skipped; whether they are taken back into the run is an edit of an existing
test and is left to the maintainer.

**Decision by addendum 3's rule: done.**

## For the lead: roadmap entries (addendum 4)

> Status of F-1153: done.

> Follow-ups: none.
