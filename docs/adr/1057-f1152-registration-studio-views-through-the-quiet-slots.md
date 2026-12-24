# ADR 1057: F-1152 registration: the Studio's views through the quiet slots and the one glance formatter

Status: **REGISTERED 2026-12-05, written before any code of F-1152 and before any run of its checks.** What was done
before this text: reading (below); set-up S1, `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p
rcfd-workspace` at the base, unchanged, into the scratch target (exit 0); `npm ci` in `apps/studio-web` (exit 0); S2
`npm run build` (exit 0) and S3 `npm run package:dir` (exit 0), both of the base; step 0, `npm run typecheck` (exit 0);
a reading of the base (finding 1): ADR 1056's e2e file copied, untracked, to a temporary spec that ran its Studio visits
alone and wrote every collected text to the scratch folder's `baseline/texts.json`, then deleted (no file of the
worktree changed); and, to test their spelling, `python scripts/roadmap_proposals.py check --help` and `python
scripts/process_report.py --help`; and `cargo test -p rcfd-cli --release --test docs_site` on this text, to check its
links. No code is written and no check of this registration was run. The work **stops after this commit** (section
"Existing specs this work would change"); results, if the work resumes, go in addenda at the end, and nothing above them
is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1152-studio-views-quiet-slots.md` ([the brief](briefs/f1152-studio-views-quiet-slots.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6, and G22 of
`docs/studio-guardrails.md` ([the guardrails](../studio-guardrails.md)). Branch `f1152-studio-views-quiet-slots`, at the
brief's commit ed53264a (`ed53264a332ce7316303bc904ddfef514af252f1`), the base of every comparison below; a check of
the files changed is made between that commit and the head of this work, never against `origin/main`. Scratch folder
`E:/projects/cfd/w49i-work/f1152-studio-views-quiet-slots-scratch`.

## The item

The acceptance of F-1152 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The Studio's views (ADR 1056's E1 set of 14) pass ADR 1056's universal quiet invariant with 0 findings and its long-float rule widened to any number of more than four significant digits, with ADR 1056's negative controls; every number they show goes through glance.ts and their chrome through the typed slots; each existing spec this changes is listed with its edit in the registration, and the edits wait for the maintainer's word (rule 2). Defaults and engine outputs keep their bits.

Clauses: **c1** the 14 views of ADR 1056's E1 pass its universal invariant (paragraph, machine, sentence rules) with 0
findings, the long-float rule widened to any number of more than four significant digits; **c2** with ADR 1056's
negative controls; **c3** every number they show goes through `glance.ts`; **c4** their chrome goes through the typed
slots; **c5** each existing spec this changes is listed with its edit here, and the edits wait for the maintainer's word;
**c6** defaults and engine outputs keep their bits.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, in full, before any other work, and again in full after a summary of
this conversation. ADR 1056 in full (design D1 to D5, its checks, amendment 1, addenda 1 and 2, questions Q1 to Q3);
G22 of the guardrails; `apps/studio-web/src/shared/glance.ts`, `src/renderer/ui/slots.tsx`, `tests/support/quiet.ts`,
`tests/unit/quiet-f995.spec.ts`, its mutation patch and `tests/e2e/quiet-f995.spec.ts`, in full; the brief of F-1153
(`docs/adr/briefs/f1153-canvas-panels-quiet-slots.md`, for the files it owns); ADR 1055 (the form of a registration that
stops for existing-test edits); in the Studio views, every call of `toFixed`, `toPrecision`, `toExponential`,
`toLocaleString` and `Intl.NumberFormat` under `src/renderer` and `src/shared` and the functions that hold them
(`case/estimateModel.ts` `short`, `case/MeshPreview.tsx` `number`, `plots/parts.tsx` `fmt` and `fmtResidual`,
`plots/range.ts` `tickLabel`, `plots/linePlot.ts`, `project/format.ts` `kilobytes` and `plain`, `runs/control-model.ts`
`mb`, `runs/model.ts` `plain`, `result` and `timeText`, `runs/RunExtras.tsx` `residualText`, `runs/RunsView.tsx`
`report`, `Num` and the selected run's numbers and reason, `workspace/TimePanel.tsx` `pct`, `workspace/model.ts`,
`shared/runner-lifetime.ts` `fmt` and `runLine`); the elements of the base's findings (`RunWorkspace.tsx`'s
`ws-source`, `CommandPalette.tsx`'s `cp-detail`, `MeshPreview.tsx`'s `mp-facts`, `estimate.tsx`'s `st-small`,
`FieldViewport.tsx`'s `fv-caption`); `tests/e2e/word-budget.spec.ts` and `tests/support/word-count.ts` (the head);
`tests/e2e/provenance-f828.spec.ts` (its exempt list and scan). Two read-only audits by subagents of the lead's tool
(`Explore`, the same model), each given this design's list of changes and asked to quote every assertion it would fail:
one over the 72 unit specs, one over the 89 e2e specs; every hit they reported was then read here at its line. Bytes
read: about 260 000.

Findings before the design:

1. **The base under the widened rule.** The reading of the base (`baseline/texts.json`, the 14 stops of ADR 1056's E1,
   collected by its `collectQuiet`) judged with ADR 1056's rules and the widened rule of D3 gives 41 findings: 12 visible
   `<p>`, 28 texts with a long number, 1 sentence. 25 of them are drawn by `src/renderer/field/` (the field viewport inside
   the run workspace): 5 `fv-caption` paragraphs and 20 legend ticks of five significant digits (`-4.4136e2`, from
   `field/colormap.ts`'s `tickLabel`) at the four stops that show a field. The other 16 are this work's: the paragraphs
   `ws-source` (1), `rv-why` (2), `cp-detail-text` and `cp-detail-eq` (2), `mp-facts` (1) and `st-small` (1); the long
   numbers `-0.00491139` (the Runs view's report value, 2) and the time panel's readouts such as `-0.004911` (6, by
   ADR 1056's old six-decimals pattern; four significant digits, so not by the widened part); the palette's sentence (1).
   The 14 stops show 338 number tokens (D3's tokenizer), none inside a slot.
2. **Files of another agent.** `field/` and `canvas/` are F-1153's (its brief). The 25 findings of finding 1 that
   `field/` draws cannot be removed by this work; c1 for the 14 views holds only with F-1153's change in the tree
   (question 2).
3. **Shared drawing code.** `case/MeshPreview.tsx`, `plots/` and `workspace/` are drawn by Canvas panels too (the mesh, plot
   and run panels); a change here changes text that Canvas specs read (section "Existing specs this work would change").
4. **ADR 1056's committed mutation patch** patches `glance.ts` at its line 6 to 12. Anything this work adds to `glance.ts`
   is appended after `fmtGlanceUnit`, so that the patch still applies (check P1).
5. **`word-budget.spec.ts`** counts chrome words (not `data`, `exception`, `disclaimer` or `help`) against a ceiling per
   surface; the design adds no visible word (a summary of the new `<details>` is a pictogram with an `aria-label`).

## Design

**D1, glance.ts (appended; nothing above `fmtGlanceUnit` changes).** `fmtGlanceTick(v, step)`: the tick text of an axis,
the algorithm of `plots/range.ts`'s `tickLabel` at the base (decimals from the step, exponent form outside [1e-3, 1e5)),
moved here unchanged, with one cap: where that text has more than four significant digits, `fmtGlance(v)` is given
instead. Axis ticks keep one number of decimals along an axis (G22 Layer 1 "3–4 significant-digit formatted ticks"),
which one value's formatter cannot. `plots/range.ts` keeps its export `tickLabel` as this function, so its callers and
`tests/unit/plots-range.spec.ts` are unchanged. No other formatter is added: every other number goes through `fmtGlance`.

**D2, slots.tsx (additions).** `SlotValue({ value, unit? })`: `<span className="gl-value" data-glance="" data-value=
{exact}>` with `fmtGlance(value)`, then the unit; `SlotTick({ value, step })`: the same with `fmtGlanceTick`;
`SlotGlance({ children })`: `<span data-glance="">` around a text a model function composed from `fmtGlance` output (a
band end "t = 0.5 s · it 25", a Runs result "t = 80 s, 1280 steps"), so that the pure model functions the unit specs read
keep returning strings. `SlotKpi` and `SlotRange` gain `data-glance=""` on their root. Every new props type extends
`NoProse`. `data-glance` marks an element whose numbers come from `glance.ts`; it is what c4's check reads.

**D3, the widened rule and the slot reader** (`apps/studio-web/tests/support/quiet-glance.ts`, new; ADR 1056's
`quiet.ts` is not edited). A number token is a maximal match of an optional sign (`-`, `−`, `+`), digits (or groups of
three after a comma), an optional fraction and an optional exponent, not touching a letter, digit, `_`, `.`, `-`, `/`,
`\` or `:` on either side (so a run id `r-20261028T152641-f8c2`, a date `2026-12-05`, a time `10:11`, a version `0.1.0`
and `re100` hold no token). Its significant digits: the mantissa without sign, exponent and commas, without leading
zeros, and, for a token without a point, without trailing zeros (so `20000` has 1, `1.000e-6` has 4). `judgeWide(c)`
is ADR 1056's `judge(c)` plus, for each text that ADR 1056's long-float pattern did not flag and that holds a token of
more than four significant digits, one `machine`/`long float` violation: the widened rule is the union of the old
pattern and the new one, so it finds all the old rule finds and more. `collectGlance(root)` runs in the page with the
visibility and exemption of ADR 1056's `collectQuiet` (copied, as the page function must be self-contained) and returns
every visible text node, not exempt, that holds a number token and has no `[data-glance]` ancestor (a "bare number");
`data-words="data"` exempts nothing here either.

**D4, the views.** Each file changed, with what changes (no file of `canvas/`, `field/` or `dev/`, and not `view.rs`):

- `runs/RunsView.tsx`: `report` gives `fmtGlance`; every number of the selected run's list (step, time, solver time,
  exit code, report values) through `SlotValue` inside its existing `Provenance`; the solver's pid leaves the glance
  layer (G22 Layer 1 lists PIDs for the audit layer): the cell shows the state's pictogram and the pid stays in that
  number's provenance and in `data-pid`; the reason of a run that did not fail moves into a collapsed `<details
  className="rv-why-audit">` whose summary is a pictogram with `aria-label="Why it ended"` (a failed run's reason stays
  an exception, as now).
- `runs/RunExtras.tsx` (`residualText` gives `fmtGlance`, values through `SlotValue`), `runs/model.ts` (`plain` gives
  `fmtGlance`), `runs/control-model.ts` (`mb` gives `fmtGlance` of the value rounded to one decimal below 10 MB, the
  precision it has now), and the Runs list's composed texts through `SlotGlance`.
- `workspace/RunWorkspace.tsx` (`<p className="ws-source">` becomes a `<div>`; the run's numbers through `SlotValue`),
  `workspace/TimePanel.tsx` (readouts and counters through `SlotValue`/`SlotGlance`; `pct`, a CSS position, without
  `toFixed`), `workspace/model.ts` (through `fmtGlance`), `workspace/Compare.tsx` (table cells through `SlotValue`).
- `plots/parts.tsx` (`fmt` and `fmtResidual` give `fmtGlance` for a finite value, and keep "not finite"),
  `plots/range.ts` (`tickLabel` is D1's), `plots/PlotFrame.tsx` (tick labels through `SlotTick`), `plots/MonitorPlot.tsx`
  and `plots/ResidualPlot.tsx` (readouts through `SlotValue`), `plots/linePlot.ts` (its `data-draw-ms` and
  `data-render-ms` written as `String(Math.round(ms * 100) / 100)`, no formatter: they are audit data, not shown).
- `project/format.ts` (`kilobytes` and `plain` give `fmtGlance`), `project/ProjectHome.tsx` and `project/Trash.tsx`
  (table numbers through `SlotValue`).
- `case/estimateModel.ts` (`short` gives `fmtGlance`), `case/estimate.tsx` (`<p className="st-small">` becomes a
  `<div>`, the line through `SlotGlance`), `case/MeshPreview.tsx` (counts through `fmtGlance`, no grouping; `<p
  className="mp-facts">` becomes a `<div>`, through `SlotGlance`).
- `commands/CommandPalette.tsx`: the focused command's description and its "Command line / Claude Code" line move into
  a collapsed `<details className="cp-detail">` whose summary is a pictogram with `aria-label="About this command"`.
- `shared/runner-lifetime.ts`: `fmt` gives `fmtGlance` (the close prompt's run lines).

The settings, the Studio settings and the decision show no number at rest (finding 1: 0 tokens) and are not changed.

**D5, the specs** (new): `tests/unit/quiet-f1152.spec.ts` (W1, W2, G1, S1, N1) and `tests/e2e/quiet-f1152.spec.ts`
(E0b, E1w, E1g, E4b), whose visits are those of ADR 1056's E1 (copied: ADR 1056's spec is not edited), read with
`judgeWide` and `collectGlance`; every reading and PNG written to `RCFD_F1152_OUT` (the scratch folder's `run/`).

## Checks (rule 14)

Release profile for cargo, `CARGO_TARGET_DIR` in the scratch folder, `CARGO_BUILD_JOBS` 8. Unit: `npx playwright test
tests/unit/quiet-f1152.spec.ts --project=unit`. E2e, after `npm run build` and `npm run package:dir` of the code commit:
`npx playwright test tests/e2e/quiet-f1152.spec.ts --project=electron` with `RCFD_F1152_OUT` set, once; every stop waits
until its root's text is the same in three readings 500 ms apart (at most 30 s), so a slow view under load is read when
settled. A missed limit is recorded with its number and the test held as `*_known_miss` with its limit intact (rule 2).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W1 | c1 | `quiet-f1152.spec.ts` W1: `judgeWide` on 7 long numbers (`-4.4136e2`, `12345`, `1.2345`, `0.0012345`, `99,999`, `1.0133e5`, and `-0.004911` by the old pattern) and 10 clean texts (`−0.223 Pa`, `1.23e4`, `1024`, `1,024 cells`, `r-20261028T152641-f8c2`, `rcfd 0.1.0`, `2026-12-05 10:11`, `1e-7`, `it 1280`, `Re 100`) | each long number found once as long float; the clean give none | F-1152's acceptance (more than four significant digits); ADR 1056 Q3 (a) | holds | exact | code verification |
| W2 | c2 | W2: ADR 1056's U2 controls through `judgeWide` | the same violations as `judge` gives on them | ADR 1056 U2 | holds | exact | code verification |
| G1 | c3 | G1: `fmtGlanceTick` equals the base's `tickLabel` on 12 pairs (value, step) whose text has at most 4 significant digits, gives `fmtGlance` on 3 pairs over 4, and has 1 to 4 significant digits for k times the step, k 0 to 10, steps 1, 2 and 5 times 1e-6 to 1e6 | equal; 0 out | G22 Layer 1; D1 | holds | exact | code verification |
| S1 | c4 | S1: in `slots.tsx` (source, comments removed) the bodies of `SlotKpi`, `SlotRange`, `SlotValue`, `SlotTick` and `SlotGlance` each hold `data-glance`; `SlotValue` calls `fmtGlance` and `SlotTick` `fmtGlanceTick`; every props type of the new slots extends `NoProse` | as stated | G22 Layer 3 | holds | exact | code verification |
| N1 | c3 | N1: files under `src/renderer` (but `canvas/`, `field/`, `dev/`) and `src/shared` (but `glance.ts`) that call `toFixed`, `toPrecision`, `toExponential`, `toLocaleString` or `Intl.NumberFormat` (comments removed) | 0 files | F-1152's acceptance (c3) | 0 (12 files at the base) | exact | code verification |
| E0b | c2 | E0b, at the first stop: ADR 1056's ten controls of E0a injected live, its ink control laid out as its amendment 1 meant (12 `W` at 60 px, no wrap, in a 400 px panel over a 400 by 200 svg: text about 0.23 of the panel), and four of this work (`-4.4136e2` inside `[data-glance]`; `42` bare; `7` bare inside `data-words="data"`; `1.23e4` inside `[data-glance]`) | exactly: hash, run path, json, pid, iso time, long float twice, paragraph, sentence twice, ink, and bare number at `4242`, `0.2231117`, `42` and `7` | ADR 1056 E0a and amendment 1; D3 | holds | exact | code verification |
| E1w | c1 | E1w: `judgeWide` over the 14 stops of ADR 1056's E1 | 0 findings | F-1152's acceptance | 0 with F-1153 in the tree; 25 without (finding 2) | — | code verification |
| E1g | c3, c4 | E1g: bare numbers (`collectGlance`) over the 14 stops | 0 | F-1152's acceptance | 0 with F-1153 in the tree; the field's numbers without | — | code verification |
| E4b | c1 | E4b: 14 stops read, each root found, every tab of the view bar visited, one PNG per stop | all hold | ADR 1056 E4 | holds | exact | code verification |
| B1 | c6 | `git diff --name-only ed53264a <head>`: only the files of D4, D1, D2, D5, this ADR, `docs/roadmap/proposals/1057-F-1152.json`, the mutation patch, and the existing-spec edits of the section below that the maintainer allows; nothing under `crates/`, `canvas/`, `field/`, no golden, `view.rs`, `quiet.ts`, `quiet-f995` file, `docs/roadmap.json`, ledger or index | as stated | rule 3; the brief's owned files | holds | exact | unchanged default output |
| B2 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| B3 | c5 | the existing specs this change reaches, at the head (with the edits allowed): unit `case-file-adr0737`, `runs`, `run-control`, `plots-range`, `provenance`, `provenance-f828`, `commands-palette`, `case-editor`, `workspace`, `runner-lifetime`, `sites`, `quiet-f995` and the static specs `actions-static`, `data-door-static`, `hand-only-retired`; e2e as listed in the section below | pass | rule 2; rule 7 | pass | exact | unchanged default output |
| P1 | c5 | ADR 1056's `tests/unit/quiet-f995.spec.mutation.patch` (its first line removed) passes `git apply --check` at the head | applies | rule 16 | applies | exact | code verification |
| T1 | c6 | `npm run typecheck` at each commit; `npm run build`; `npm run package:dir` | exit 0 | rule 7 | exit 0 | exact | unchanged default output |
| L3 | c5 | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1154 --at ed53264a332ce7316303bc904ddfef514af252f1 docs/roadmap/proposals/1057-F-1152.json`; `python scripts/process_report.py --check` | pass (the last: only a generated file not current may fail) | rules 7, 9 | pass | exact | unchanged default output |

No crate is touched, so no `cargo fmt` or `cargo clippy` of a crate is run. Order: T1's typecheck, W1 to N1, the build
and package, E0b to E4b (one run), the mutations, B1, B2, B3, P1, L3. The image-only review of G22 Layer 4 is not in
F-1152's acceptance and is not run.

### Negative controls and mutations (rule 16)

W1, W2 and E0b are the negative controls. Each mutation is run once on a `git archive` copy of the code commit in the
scratch folder, with a fresh `npm ci` (and for M4 a fresh `npm run build` and `npm run package:dir`), applied by a
scratch script that stops unless the mutated text is present before and absent after; each is type-checked first.

| Id | Mutation | Reach | Catcher |
|---|---|---|---|
| M1 | the widened rule's limit 4 becomes 5 in `quiet-glance.ts` | the long-number part of `judgeWide` | W1 |
| M2 | `RunsView.tsx`'s `report` back to `v.toPrecision(6)` | one file of N1's set | N1 |
| M3 | `SlotValue` loses `data-glance` | `slots.tsx` | S1 |
| M4 | `<div className="ws-source">` back to `<p>` | the run workspace's stops | E1w |
| M5 | `fmtGlanceTick`'s cap removed | D1 | G1 |

M1 is committed as `apps/studio-web/tests/unit/quiet-f1152.spec.mutation.patch`, made with `git diff`, first line
`# expect-fail: cd apps/studio-web && npx playwright test tests/unit/quiet-f1152.spec.ts --project=unit --grep W1`
(Playwright, so the brief's `--target-dir target/mutation`, a cargo option, does not apply; as ADR 1056's M1).

## Existing specs this work would change

Rule 2, and the lead's instruction for this work that it has no exception. Every assertion below fails under D4 by
what it pins, not by a defect; each was found by the audits of "What was read" and read here at its line, with the
test's fixture values worked through `fmtGlance`. Nothing else of any existing spec changes. The edits, if the
maintainer allows them, are one commit of their own, after the code commit and before the registered run, named in the
addendum.

| Edit | Spec, line | Test | Old | New | Why |
|---|---|---|---|---|---|
| X1 | `tests/unit/case-file-adr0737.spec.ts`:176 | read from case.facts: numbers with units; the words say the runner defaults when there is no project | `toEqual(['1.23e-7', '0.0001235', '12350'])` | `toEqual(['1.23e-7', '1.23e-4', '1.23e4'])` | `short` becomes `fmtGlance`, whose exponent form starts below 1e-3 and from 1e4 |
| X2 | `tests/unit/runs.spec.ts`:135 | G3: time is the engine number only where it is a simulated time; otherwise words, never 0 | `toBe('0.4125')` | `toBe('0.412')` | `timeText` through `fmtGlance`: 3 decimals in [0.1, 1), and the double 0.4125 lies just below the half |
| X3 | `tests/e2e/case-file-adr0737.spec.ts`:83 | a case file outside a project opens with no project, and the estimate line is the engine's | `page.locator('.ce-estimate p[data-words="data"]')` | `page.locator('.ce-estimate div.st-small[data-words="data"]')` | the estimate line is a `<div>` (a visible `<p>` is a finding); its text is unchanged |
| X4 | `tests/e2e/case-file-adr0737.spec.ts`:96 | Refine x2 doubles the counts as unsaved changes; the estimate follows; Save writes the lines and keeps the comment | `page.locator('.ce-estimate p[data-words="data"]')` | `page.locator('.ce-estimate div.st-small[data-words="data"]')` | as X3 |
| X5 | `tests/e2e/f836.spec.ts`:92 | a generator mesh is drawn before any run, from the store the engine wrote; its words stay within the budget | `toContainText('1,024 cells')` | `toContainText('1024 cells')` | counts through `fmtGlance`, which does not group digits |
| X6 | `tests/e2e/f836.spec.ts`:153 | an edit of the session, not saved, draws the new mesh | `toContainText('1,280 cells')` | `toContainText('1280 cells')` | as X5 |
| X7 | `tests/e2e/f836.spec.ts`:179 | a [mesh.adapt] case shows the mesh the run starts on, and the adapted mesh on request with its cost said first | `toContainText('2,799 cells', { timeout: 90_000 })` | `toContainText('2799 cells', { timeout: 90_000 })` | as X5 |
| X8 | `tests/e2e/canvas-f979.spec.ts`:132 (in `shownInPage`, waited for by E0) | E0: the live view is shown with the mesh drawn, the settings and the monitors as the engine gives them | `facts.startsWith('1,024 cells')` | `facts.startsWith('1024 cells')` | the Canvas mesh panel draws `case/MeshPreview.tsx` (finding 3); as X5 |
| X9 | `tests/e2e/canvas-f979.spec.ts`:191 | E1: a mesh refined by an MCP tool is drawn again within 1.6 s, with its actor and reason | ``startsWith(`${a.cells.toLocaleString('en-US')} cells`)`` | ``startsWith(`${a.cells} cells`)`` | as X5; the count (4096) is below 1e4, where `fmtGlance` writes the integer as it is |
| X10 | `tests/e2e/canvas-f979-a1.spec.ts`:131 (in `shownInPage`, waited for by E0) | E0: the live view is shown with the mesh drawn, the settings and the monitors as the engine gives them | `facts.startsWith('1,024 cells')` | `facts.startsWith('1024 cells')` | as X8 |
| X11 | `tests/e2e/canvas-f979-a1.spec.ts`:195 | E1: a mesh refined by an MCP tool is drawn again within 1.6 s, with its actor and reason | ``startsWith(`${a.cells.toLocaleString('en-US')} cells`)`` | ``startsWith(`${a.cells} cells`)`` | as X9 |

Held by the design rather than edited: `tests/unit/run-control.spec.ts`:579 pins `6.3 MB` for 6 553 600 bytes, which a
bare `fmtGlance` would write `6.25 MB`; D4's `mb` rounds to one decimal first, as now, so it still reads `6.3 MB`.
`tests/unit/plots-range.spec.ts` is held by D1 (`tickLabel` keeps its output). `word-budget.spec.ts` and
`provenance-f828.spec.ts` (its scan of visible digits, and `.rv-why` in its exempt list) are held because the new
summaries carry a pictogram and an `aria-label`, no visible word or digit; both are in B3. ADR 1056's files
(`quiet.ts`, `quiet-f995.spec.ts`, its patch) are not edited (D3, P1).

B3's e2e list: `case-file-adr0737`, `f836`, `canvas-f979`, `canvas-f979-a1`, `canvas-f984`, `word-budget`,
`provenance`, `provenance-f828`, `workspace`, `runs`, `f837`, `runner-lifetime`, `export-view-f980`, `commands`,
`compare` and `quiet-f995`, each by `npx playwright test tests/e2e/<name>.spec.ts --project=electron`, once, after the
build and package of the head; X3 to X11 are in four of them.

So none of D1 to D5 is written here; question 1 asks for the maintainer's word. With it, the code, the edits and the run
follow this registration unamended.

## Size

Size (agent): partial; 1; 2; 3; 260000

(Expected partial: the work stops here for questions 1 to 3, and E1w and E1g hold only with F-1153's change in the
tree; one further registration expected, the run after the answers or an amendment for them; two heavy runs when it
resumes, the e2e and M4's; three questions; about 260 000 bytes read.)

## Decision rule

**done** for F-1152 if W1, W2, G1, S1, N1, E0b, E1w, E1g, E4b, B1, B2, B3, P1, T1 and L3 are met in their registered
run with no amendment and each of M1 to M5 is caught by its named check; **partial** otherwise, naming the check that
missed or was not run. A missed limit is recorded with its number and held as a `*_known_miss` record (rule 2). If the
work stops here, F-1152 stays todo with this registration as its record.

## Not covered

- The field viewport's text (`field/`) and the Canvas panels (`canvas/`): F-1153's (question 2).
- The image-only review (G22 Layer 4), the data-ink ceiling on the Studio's own figures, and the retirement of
  `word-budget.spec.ts` (ADR 1056 Q2): not in F-1152's acceptance.
- Chrome that is not a number: c4 is checked through its numbers (E1g, S1); a noun label outside a slot is not found,
  only its form (no paragraph, no sentence) by E1w.
- Surfaces ADR 1056's E1 does not reach (the trash, the Claude Code panel, the Sites list, error pages); their files
  are changed by D4 where they share a formatter, and only the specs of B3 read them.
- The exported page (`view.rs`), not edited.

## Open questions for the maintainer

1. **The eleven existing-spec edits X1 to X11** (rule 2). (a) Allow them as listed, nothing else of those specs
   changed (recommended: c3 asks for one formatter for every number, and each edit only follows the new text); (b) keep
   digit grouping for counts below 1e4 with a second count formatter in `glance.ts`, which avoids X5 to X11 but gives the
   Studio two ways to write a count (`1,024 cells` beside `it 1280`) and keeps X1 to X4; (c) allow none: the work then
   changes only what no spec reads, and N1, E1w and E1g miss (partial). Recommended (a). Not taken: an edit of existing
   tests needs the maintainer's word. Until it is answered the work stops here.
2. **The field viewport inside the 14 views** (scope). 25 of the base's 41 findings (finding 1) and the numbers of the
   field's caption and legend are drawn by `field/`, which F-1153 owns. (a) The registered e2e run of this work is made
   on a base that holds F-1153's merged change, and E1w and E1g count the 14 views whole (recommended: the acceptance
   names the 14 views); (b) this work also owns the parts of `field/` the Studio views show (`FieldViewport.tsx`'s caption,
   `colormap.ts`'s `tickLabel`), which overlaps F-1153's files; (c) E1w and E1g leave out the field viewport's subtree, an
   amended acceptance. Recommended (a); not taken, a question of scope.
3. **`slots.tsx` and shared drawing code** (scope). D2 adds `SlotValue`, `SlotTick` and `SlotGlance` and the
   `data-glance` mark to `slots.tsx`, and D4 changes `case/MeshPreview.tsx` and `plots/`, which Canvas panels draw too.
   (a) This work owns those additions and files, and F-1153 uses the slots and `data-glance` after this merges
   (recommended: one set of slots, one mark for both readers); (b) F-1153 adds its own slots in `canvas/`. Recommended
   (a); not taken, since it sets what another agent's files may do.

## Addendum 1 (2026-12-22): the answers, the base, the order; before any code

**Answers.** The maintainer's answer of 2026-12-22 (third list, 6): the eleven edits X1 to X11 are allowed as listed and
nothing else in those specs. Questions 2 and 3 are taken by their recommendations, (a) and (a), as the coordinator's
brief of that day says. A twelfth edit is not covered: the work would stop at it and list it.

**Base.** 39b40d6b8, which holds F-1153's changes of ADRs 1058 and 1063. The files D4 names are unchanged since
ed53264a, and X1 to X11 still match their lines (X2's is now 136). ADR 1058 addendum 3, written with this one, registers
F-1153's rest: the `data-glance` marks of `field/` that E1g needs, and the run ids on the Canvas. That code is committed
first. **B1 compares with that commit** (named in the results), not with ed53264a; L3 checks the proposal against the
roadmap of the head.

**What the unchanged app gives.** A reading of 2026-12-22 with the specs of D3 and D5 on this base, with an engine of
5c9d1859b (a diagnosis, no registered run): 14 findings over the 14 stops, and bare numbers at 11 of them. E0b found
its registered controls. The reading shows bare numbers in places D4 does not name. They are added here, and to B1's
list of files:

- `project/HomeCounts.tsx`: the home's counts, through `SlotValue`.
- `settings/SettingsSurface.tsx`: the count of the settings set in a section, through `SlotValue`.
- `ui/Select.tsx`: an option can say `glance: true`, and its label is then in a `SlotGlance` (the Runs filter's counts,
  whose text a model composes).
- `commands/CommandPalette.tsx`: a key cap is in a `SlotGlance`. Its digit (`Ctrl+1`) is a key's name and no value; the
  reader cannot tell the two apart, and the mark says that nothing formats it.
- `runs/RunsView.tsx`: in the state changes of a run that did not fail, a reason goes into the same collapsed block as
  the run's reason (it repeats that text at rest). A failed run's stay as they are.
- `provenance/sources.ts`: the "Rounded" fact of a residual says 3 or 4 significant figures by the decade, as
  `fmtGlance` rounds. It says 3 for every value now, which would be false from 1 to 1e4.
- The style sheets of the changed elements (`runs/runs.css`, `commands/palette.css`).

**E2e form.** E0b, E1w, E1g and E4b are soft assertions of one test after the visits, so that a miss of one does not
stop the others in the serial file. Their limits are the registered ones.

**B3.** Added, as they are new or changed since the registration and read a view this work changes: e2e
`export-view-f993`, `export-view-f1006`, `runs-f1164`, `a11y`, `theme-surfaces`, `shell`, `field`, `quiet-f1153` and
`quiet-f1153-r2`; every tracked `*.mutation.patch` must still pass `git apply --check` (P1 widened).

**Engine.** The registered e2e runs use the engine of 39b40d6b8, built and tested (B2) by a hosted job on the throwaway
branch `gate/f1152-engine`, since the local processor is fully used. No file under `crates/` changes here, so it is the
engine of the head too. `CARGO_BUILD_JOBS` is 2 for what is built locally.

The decision rule is unchanged. This addendum adds files and checks and loosens no limit.

## Amendment 1 (2026-12-22): the reason of a run that did not fail; before the registered runs

A development run of `provenance-f828.spec.ts` (B3) on the code of ab4768cbc missed: the spec pins the number of Tab
stops, 32 in the Runs view and 41 with the budgets open, and D4's `<details className="rv-why-audit">` adds one (its
summary; 33 and 42 measured). Keeping it would need a twelfth edit of an existing spec, which the maintainer's answer
does not cover, and a summary that the keyboard cannot reach would be worse than none.

**Changed.** The `<details>` is not made. The reason of a run that did not fail, and the reasons of its state changes,
are said to readers at rest (`Quiet`), and are shown by the Log and events panel, which already lists each state change
with its reason and is opened by the button that was there before: still one click away, with no new Tab stop. A failed
run's reason stays as it is. This replaces that one clause of D4 and the matching line of addendum 1. No check, limit,
spec or edit of the list X1 to X11 changes.

**The rest of the development runs** before the registered ones, each on ab4768cbc's code with the engine of 5c9d1859b,
so that nothing here is hidden: E0b, E1w, E1g and E4b once (0 findings, 0 bare numbers), ADR 1058's E2w once (0
findings), and one run each of 13 specs of B3 and B5. All but the one above are named with their outcome in the results.

## Addendum 2 (2026-12-22): results

Commits: the registration's addendum 503973af3; F-1153's part 8488b6e2b (B1's base); the code ab4768cbc; X1 to X11
688c1acce; M1's patch 6edb220c6; amendment 1 with its code 1bcdf44d8, the head of the registered runs. Engine: a hosted
Windows build of the base's crates (run 51084643536; its commit 2ee5ca8bd differs from 39b40d6b8 in `ci.yml` only).

| Id | Limit | Measured | Met |
|---|---|---|---|
| W1, W2, G1, S1, N1 | as stated | pass; N1 0 files | met |
| E0b | exactly the registered controls | exactly those 11 findings and 4 bare numbers | met |
| E1w | 0 findings | 0 over the 14 stops (16 before the change, the same reader) | met |
| E1g | 0 | 0 bare numbers (311 before) | met |
| E4b | all hold | 14 stops, 3 of 3 tabs, 14 PNGs | met |
| B1 | the listed files | only those of D1 to D5, addendum 1, the specs of X1 to X11, the patch and this ADR; nothing under `crates/`, `canvas/`, `field/` | met |
| B2 | pass | `baseline_hashes` 3 passed, 1 ignored (the hosted job) | met |
| B3 | pass | 19 unit files, W1 to N1 and U7 among them: 176 passed, 1 skipped; e2e: every file of the list and of addendum 1 passed, once each | met |
| P1 | applies | all 411 tracked mutation patches apply | met |
| T1 | exit 0 | typecheck, build, package 0 | met |
| L3 | pass | `docs_site` 2 passed; the proposal check: todo to partial; `process_report.py --check`: only `docs/adr/index.md` not current | met |

`canvas-f979.spec.ts` (X8, X9) holds only skipped records, so those two edits are type-checked and not run; their like
in `canvas-f979-a1.spec.ts` (X10, X11) ran and passed. X1 to X11 were made as listed; no other line of an existing spec
changed. Run besides, not registered, once each: `cancel`, `claude-code`, `close-guard`, `project`, `reason-f273`,
`reason-f273-a1`, `responsiveness`, `run-control`, `settings-rcfd`, `sites`, `theme`: all passed. The whole `npm test`
was not run.

Mutations on a `git archive` copy, each type-checked: **M1** caught by W1, **M2** by N1, **M3** by S1, **M4** by E1w
(the visible `<p class="ws-source">`), **M5** by G1. M4 was built in one copy with ADR 1058's M8.

**Correction.** Addendum 1 gives 14 findings and bare numbers at 11 stops for the unchanged app; its reading holds 16
findings, and 311 bare numbers at 10 stops.

The development runs of amendment 1: of the 13 specs, `provenance-f828` missed as said there and `canvas-f979` was
skipped; the other 11 passed. G1's table had one hand-written value wrong (`1e5` for the base's `1.0e5`); it was
replaced before any registered run by the output of the base's `tickLabel`.

**What a reader of the Studio will notice.** Numbers show at most 4 figures (`-0.004911` is `-0.00491`), a step count
from 1e4 on is written `1.23e4`, a residual from 1e-3 on without an exponent (`0.0012`), and mesh counts have no
thousands comma. The exact value is in each number's provenance or `data-value`.

**Decision by the registered rule: partial**, by its words "with no amendment" alone: every check is met and every
mutation caught, and nothing of F-1152's acceptance is missing.

## Open question for the maintainer (addendum 2)

- **Q4.** F-1152 meets its acceptance, but amendment 1 changed one clause of D4 before the registered runs, to avoid a
  twelfth edit. (a) Set F-1152 to done on these results (recommended: the amendment loosened no limit); (b) keep it
  partial until a further registration is run again unamended.

## For the lead: roadmap entries (addendum 2)

> Status of F-1152: partial (done if Q4 (a)).

> Follow-ups: none.

## Addendum 3: whole step and iteration counts in full (2026-12-24, the maintainer's answer, item 75)

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It rests on the maintainer's answer of 2026-12-24, item 75: "yes, show whole iteration and step counts in full", as the lead passed it on.

Addendum 2 states the effect: "a step count from 1e4 on is written `1.23e4`". On the hosted Windows machine a run was cancelled at iteration 12107 and the Runs view said "Stopped at iteration 1.21e4" (CI run 51570549130, `tests/e2e/runs.spec.ts:334`, a test older than this ADR's rule and never edited for it). A person compares this count with the solver's log and with the case's iteration limit, digit by digit.

**The exception.** A whole count of steps or iterations is written in full, without a separator: `12107`. It is the only one. Times, residuals, cells, faces, bytes, snapshots and lines keep the rule of four significant digits, and so do the ticks of an axis that counts iterations.

- `fmtCount` in `src/shared/glance.ts` and the slot `SlotSteps` in `src/renderer/ui/slots.tsx`. `fmtGlance` and `SlotValue` are unchanged.
- Used for the step of a run in the Runs view (its words, its numbers and their provenance), the project home's table, the workspace's numbers, bands and flag.

**The rule's own tests are not edited and do not know the exception.** `'12345'` stays on the lists of flagged texts (`tests/unit/quiet-f1152.spec.ts:21`, `tests/unit/quiet-f1153.spec.ts:20`). So an e2e scan (`judgeWide`) would report a count of five digits or more in a view it reads. None does today: the runs of the quick-start project they read have at most three digits. A later scan of a longer run needs the exception in its reader (`tests/support/quiet.ts`, `quiet-glance.ts`, `quiet-f1153.ts`); those are existing test files, and the edit is not made here.

Test: `tests/unit/whole-counts-f1382.spec.ts`.

**Prepared for the day a scan reads such a run** (not run; the edit of the existing files needs the maintainer). The product marks the elements that show a whole count (`SlotSteps`, the words of a run, the band's label, the flag) with `data-count`, and:

| File under `apps/studio-web/tests/support` | Old | New |
|---|---|---|
| `quiet.ts:17` | `readonly data: boolean;` | the same, and after it `readonly count?: boolean;` |
| `quiet.ts:149` | `({ text: n.text, data: n.data })` | `({ text: n.text, data: n.data, count: n.parent.closest('[data-count]') !== null })` |
| `quiet-glance.ts`, `judgeWide` | `.some((n) => significantDigits(n) > 4)` | `.some((n) => !(t.count && /^\d+$/.test(n)) && significantDigits(n) > 4)` |
| `quiet-f1153.ts`, `judgeWide` | `if (longNumbers(t.text).length > 0)` | `if (longNumbers(t.text).some((n) => !(t.count && /^\d+$/.test(n))))` |

Only a whole number inside a marked element passes then; a time beside it is still judged.
