# ADR 1056: F-995 registration: one universal quiet invariant over every rendered view, typed visual slots with one glance formatter, and an image-only review

Status: **REGISTERED 2026-12-05, written before any code of F-995 was committed and before any run of its checks.**
What was done before this text: reading (below); set-up S1, `cargo build --release -p rcfd-cli -p rcfd-runner -p
rcfd-mcp -p rcfd-workspace` at the base, unchanged, into the scratch target (exit 0); `npm ci` in `apps/studio-web`;
S2 `npm run build` (exit 0) and S3 `npm run package:dir` (a first attempt exited 1 because S1 had not finished; run again
after it, exit 0), with the new files of this work present in the tree but imported by nothing the app builds; a draft
of the new files (below) in the working tree, uncommitted, type-checked with `npm run typecheck` (exit 0) and with each
mutation M1 to M5 applied (finding 4); a dry run of the e2e fixture, `RCFD_F995_DRY=1`, which visits and photographs the
views and reads nothing (finding 3); and, to test their spelling, `python scripts/roadmap_proposals.py check --help` and
`python scripts/process_report.py --help`; and, as the brief asks before an ADR is committed, `cargo test -p rcfd-cli
--release --test docs_site` on this text (2 passed), a check of its links, made again in L3. No other check of this
registration was run. Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f995-studio-quiet-architecture.md` ([the brief](briefs/f995-studio-quiet-architecture.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6, and G22 and G23 of
`docs/studio-guardrails.md` ([the guardrails](../studio-guardrails.md)). Branch `f995-studio-quiet-architecture`, at the
brief's commit a57f6fb7 (`a57f6fb795e88a752b6a9de85ba87b513041f846`), the base of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f995-studio-quiet-architecture-scratch`.

## The item

The acceptance of F-995 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Every live Studio surface, Canvas panel kind and exported HTML view separates the visible glance layer from the audit/test layer (Layer 1), routes figure and panel chrome through typed visual-slot components and one shared 3 to 4 significant-digit number formatter with no free-form prose caption parameter (Layer 3), passes one universal DOM and HTML quiet-invariant test covering every rendered view without per-surface registration or a data-words=data escape hatch for machine strings (Layer 2: zero visible <p> paragraphs outside <details>/exceptions/disclaimers, zero raw hashes, run paths, JSON, PIDs, ISO timestamps or 6+-decimal floats, zero sentence punctuation in visible labels, and a registered data-ink text-area ceiling on data panels, with negative controls), and passes an image-only visual-critic review on rendered 1440x900 PNGs of every Canvas layout and Studio view (Layer 4); once green across all surfaces, retire the superseded per-surface word-budget allow-list in apps/studio-web/tests/e2e/word-budget.spec.ts.

Clauses: **c1** (Layer 1) every live Studio surface, Canvas panel kind and exported view keeps machine values out of the
visible glance layer; **c2** (Layer 3) figure and panel chrome goes through typed visual slots and one shared 3 to 4
significant-digit formatter, with no prose caption parameter; **c3** (Layer 2) one universal DOM and HTML invariant test
over every rendered view, with no per-surface registration and no `data-words="data"` escape: c3a no visible `<p>`
outside details, exceptions and disclaimers; c3b no raw hashes, run paths, JSON, PIDs, ISO timestamps or floats of six
or more decimals; c3c no sentence punctuation in visible labels; c3d a registered data-ink ceiling on data panels; c3e
negative controls; **c4** (Layer 4) an image-only visual-critic review of 1440 by 900 PNGs of every Canvas layout and
Studio view; **c5** once all of that is green, the retirement of `apps/studio-web/tests/e2e/word-budget.spec.ts`.

## What was read

`AGENTS.md`, the rules (version 6), the brief and ADR 0833, whole; `docs/studio-guardrails.md`, whole (G13, G17, G22
and G23 are the ones this work keeps); F-995's, F-833's, F-976's, F-980's and F-996's acceptance (by a script);
`apps/studio-web/tests/e2e/word-budget.spec.ts`, `tests/support/word-count.ts` and the head of
`src/shared/word-budget.ts`, whole; `tests/e2e/export-view-f980.spec.ts`, whole; the heads of `canvas-f978`,
`canvas-f984`, `canvas-f1146` and `canvas-f1148` (their view specifications); `src/renderer/canvas/model.ts`; the
structure of `src/renderer/canvas/Canvas.tsx` (its test hooks and every `<p>`); `crates/rcfd-workspace/src/view.rs`,
the kinds and categories (lines 20 to 60, 1020 to 1045, 218 to 245) and `fmt_glance`, `page_references` and
`page_quiet_violations` (lines 2880 to 3060); `playwright.config.ts`, `tsconfig.test.json`; the static unit specs that
read every file of `src/` (`actions-static`, `data-door-static`, `hand-only-retired`, `settings-static`, `tokens`,
`plots-css`, `pictograms`, `security`), to their tests; ADR 1053's form. Bytes read: about 150 000.

Findings before the design:

1. The exported page's renderer is `crates/rcfd-workspace/src/view.rs`. It already has a glance formatter
   (`fmt_glance`), a typed panel output (`PanelOutput`: glance, audit facts, sources) and a string check of its own page
   (`page_quiet_violations`). The lead's instruction for this work is that `view.rs` is not edited; so this work changes
   nothing of the exported page and reads it as it is.
2. `fmt_glance` shows 3 or 4 significant digits in every decade but one: from 1000 to 10000 it keeps one decimal
   (`format!("{v:.1}")` for `a >= 100.0`), 5 digits (1234.5). The Studio's formatter below follows it in every other
   decade and keeps 4 digits there.
3. The dry run of the e2e fixture (`RCFD_F995_DRY=1`, the scratch folder's `dry/`, logs `dry1.log` to `dry6.log`) took
   six attempts, each a set-up fault of the fixture, none a reading: (1) the canvas was waited for on the settings page
   (the visits now go back to the project); (2) a hidden offline window never paints, so its screenshot waited (it is now
   shown, transparent, without a taskbar button or the focus, as the Studio's own test window); (3) against an attached
   `rcfd serve` (no `--ui`) a mesh panel says the engine has no mesh preview and never draws (the Studio now starts its
   own engine, as `export-view-f980.spec.ts` has it); (4) a slice at y = 0.5 is outside the fan's mesh (y from −0.183 to
   0.074 m; now −0.05); (5) `export_view` refuses the picture kinds (F-984: shown in the Studio only), so `v3-pictures` is
   read live and not exported. The sixth attempt reached every stop: 14 Studio PNGs, 7 Canvas, 6 exported, exit 0.
4. Each mutation M1 to M5, applied by the scratch script `mutate.py` with a guard that the mutated text is present, was
   type-checked (`npm run typecheck`, exit 0 each) and the file restored after each.
5. The view bar lists Home, Runs and Workspace while no view has been shown; the Canvas tab appears with the first
   `show_view`, and its content is what E2 reads.
6. Changing an existing Studio surface to route its chrome through the slots (c2 on the live views) changes visible text
   that existing specs read: `word-budget.spec.ts` holds each surface to its count of words, and others read visible
   text (for example `export-view-f980.spec.ts` reads `.ws-grid dd` text and `td.ph-num` text). Rule 2 does not allow
   editing them, and the brief says to stop where an existing spec would fail. This registration therefore changes no
   existing file: it adds the slots, the formatter, the universal invariant and its tests, measures every surface with
   them, and leaves the adoption by the existing surfaces to a registration with the maintainer's word on the
   existing-test edits (open question Q1).

## Design

**D1, the one glance formatter** (`apps/studio-web/src/shared/glance.ts`, new): `fmtGlance(v)` gives `—` for a value
that is not finite and `0` for zero; for 1e-3 ≤ |v| < 1e4 it rounds to a fixed number of decimals by decade (0 from
1000, 1 from 100, 2 from 10, 3 from 0.1, 4 from 0.01, 5 below), drops trailing zeros and a trailing point, and writes
`-0` as `0`; outside that range it writes the exponent form with two decimals (`1.23e4`, `1.00e-4`). Each decade then
shows 3 or 4 significant digits: from first principles, a decade [10^k, 10^(k+1)) with d decimals shows k + 1 + d
digits, which is 4 for k = 3, 2, 1, 0 with d = 0, 1, 2, 3, and 3 for k = −1, −2, −3 with d = 3, 4, 5 (leading zeros of
a fraction are not significant). The exact value is never shown by it; it stays in `data-*` and in the audit block.
`fmtGlanceUnit(v, unit)` writes the value with its unit.

**D2, the typed visual slots** (`apps/studio-web/src/renderer/ui/slots.tsx`, new): `SlotLabel`, `SlotUnit`, `SlotKpi`
(label, value, unit), `SlotRange` (lo, hi, unit), `SlotException` (the one slot in words, `role="alert"`),
`SlotProvenance` (facts and sources in a collapsed `<details>`, each fact also a `data-*` attribute) and `SlotPanel`
(every slot of a panel around its picture). Every props type extends `NoProse`, whose `caption`, `note`, `description`,
`explanation` and `subtitle` are typed `never`. Every number they show goes through `fmtGlance`; the exact value is kept
in `data-value`, `data-lo` and `data-hi`.

**D3, the universal invariant** (`apps/studio-web/tests/support/quiet.ts`, new). `collectQuiet(root)` runs in the page
and reads the whole document (or the root it is given), with no list of surfaces: every text node that is rendered
(`checkVisibility` with visibility and opacity, a box of at least 2 by 2 px, not clipped by a box under 2 px or the
`inset(50%)` clip of the visually hidden pattern), every visible `<p>`, and every data panel. What is exempt is decided
by the kind of element alone: `<details>` (the audit layer, G17, open or not); an exception (`role="alert"`,
`data-words="exception"`, `.exception`, `.xv-exception`); a disclaimer (`data-words="disclaimer"`, `.disclaimer`,
`.xv-disclaimer`); user-authored text (`pre`, `textarea`, `input`, `select`, `contenteditable`); a provenance dialog
(`role="dialog"` whose `aria-label` starts with `Provenance`, G17's popover one click away); and `script`, `style`,
`template` and `title`. `data-words="data"` exempts nothing (it is only counted, for the report). `judge` then finds:

- **paragraph**: a visible `<p>` outside the exempt kinds (c3a);
- **machine** (c3b, and c1): `fnv64:` or 16 hexadecimal digits (a hash); `runs/r-` or `runs\r-` (a run path); `{"…":`
  (JSON); the word `pid`; `Thh:mm:ss` or `yyyy-mm-ddThh` (an ISO time); a digit, a point and six or more digits (a long
  float);
- **sentence** (c3c): a `;`, a trailing full stop that is not an ellipsis, or a full stop between a lower-case letter
  and an upper-case one after a space;
- **ink** (c3d): a data panel that draws a picture whose visible text covers more than **0.15** of its area. A data panel
  is a Canvas panel (`[data-canvas-panel]` live, `.cv-panel` in an exported page); it draws a picture when a visible
  `canvas` or `svg` in it covers at least a quarter of its area; the text area is the sum of the client rectangles of its
  visible text nodes that are not exempt, clipped to the panel.

The ceiling's derivation (rule 15, from G22 Layer 3's slot set): a picture panel's chrome at rest is a label line
(about 18 by 200 px = 3 600 px²), a unit and a legend (2 × 18 × 60 = 2 160), two axes of six ticks (12 × 18 × 40 = 8
640) and one key value (24 × 120 = 2 880): about 17 300 px². The smallest panel of a three-column canvas at 1440 by 900
is about 460 by 300 px = 138 000 px², so the slot set fills 12.5 % of it; 0.15 is that, rounded up. The source is this
arithmetic from G22's slot list; no tolerance-table row or published number covers it.

The exported page is read by the same DOM reader, opened offline in a window of the Studio's Electron at 1440 by 900
(as `export-view-f980.spec.ts` opens it); this is the "HTML" reading of c3. `page_quiet_violations` of `view.rs` stays as
it is and is not this check.

**D4, the e2e** (`apps/studio-web/tests/e2e/quiet-f995.spec.ts`, new). The packaged Studio at 1440 by 900, with the engine it starts itself
(`rcfd serve --ui`) and `rcfd-mcp` (the project), on a copy of `example-projects/quick-start` with the
cylinder case and run of `wind-tunnel`, the fan case and run of `axial-fan` and `meshes/hex.msh` (rcfd-io's
`hex_v2.2_ascii.msh`). Every stop waits until the text of its root is the same in three readings 500 ms apart (at most
30 s), so a view that loads slowly under load is read when it has settled; a stop then photographs the window (PNG,
`scale: 'css'`) and reads the whole body. Stops: the project home empty; the Studio settings; the project home open;
**every tab of the view bar, as the page lists them** (none named here); the Runs view with a converged run selected,
and its provenance popover; the run workspace on that run, then compare mode; the command palette; the case editor on
`cases/cavity-re100.toml`; a session's settings from the defaults and the decision Close session asks for. Then seven
Canvas views by `show_view`, each read live, then exported by `export_view {}` and read offline in a window
shown transparent (a hidden window never paints): `v1-seven-kinds` (case,
run, field, mesh, plot, monitor, table), `v2-live-forms` (mesh of a case, setting, monitor of a case, process),
`v3-pictures` (a slice picture of the fan run at y = −0.05 m, a mesh picture; read live only, since `export_view`
refuses the picture kinds), and the category layouts `{version: 1, run}` of the four
example categories that have a stored run: general (the Re 100 cavity), heat transfer (the heated cavity), external
aerodynamics (the cylinder), internal flow and turbomachinery (the fan). Every reading and every PNG path is written to
`quiet.json` beside the PNGs, in `RCFD_F995_OUT` (the scratch folder's `run/` for the registered run).

**D5, Layer 4.** After the e2e run, one fresh subagent of the lead's tool (`general-purpose`, the same model) reviews the
PNGs of the registered run. It is given only the list of PNG paths and the text below; it is told to open nothing but
those PNGs, with its image reader. Its whole answer is kept in the scratch folder (`review.md`) and counted. The text:

> You review screenshots of a desktop application, one by one. Open each PNG listed below with your file reader and look
> only at the image; open no other file and read no code. For each image, list every piece of visible text that is
> (A) inferable from the graphic itself, (B) redundant with other visible text, (C) machine-formatted (a hash, a file
> path, a process id, JSON, a timestamp, a number with more than four significant digits), or (D) written as a
> sentence (more than one clause, or ending in a full stop). Ignore text that reports a failure, a loss, a conflict,
> something blocked, an unvalidated model or a disclaimer. Answer with one section per image, headed by its file name,
> with one line per flagged text: the class letter, the text as shown, and three to eight words on why; write "none" for
> an image with nothing flagged. End with one line: "TOTAL <n>", the number of flagged texts.

Pass rule: TOTAL is 0 (G22 Layer 4: the review flags any such text, so a pass is a review that flags none).

**D6, c5.** The retirement of `word-budget.spec.ts` is an edit of an existing test (rule 2): it is this item's last step
and is not made here; it waits for the maintainer's word (Q2), and only once E1 to E4, U4 and V4 are green.

No existing file is changed: the Studio's build gains no import of the new modules (they are not yet used by a view,
Q1), and nothing in `crates/` or any golden is touched.

## Checks (rule 14)

Release profile for cargo, `CARGO_TARGET_DIR` in the scratch folder, `CARGO_BUILD_JOBS` 8. Unit:
`npx playwright test tests/unit/quiet-f995.spec.ts --project=unit` (U1 to U4). E2e, after `npm run build` and `npm run
package:dir` of the code commit: `npx playwright test tests/e2e/quiet-f995.spec.ts --project=electron` with
`RCFD_F995_OUT` set to the scratch folder's `run/` (E0 to E4), once. A missed limit is recorded with its number and the
test is then held as `*_known_miss` with its limit intact (rule 2).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| U1 | c2: `fmtGlance` on the table of 22 values in the unit spec (each `fmt_glance`'s output by its code, except 1234.56 to 1235 and 9999.4 to 9999), and 1 to 4 significant digits for 150 values from 1e-6 to 1e8 | equal; 0 out | G22 Layer 3 (3 to 4 digits); finding 2; D1's arithmetic | holds | exact | code verification |
| U2 | c3e: `judge` on its negative controls: 8 machine strings each found with its kind; one inside `data-words="data"` found; 3 sentences; 1 paragraph; a picture panel at 0.151 flagged, at 0.150 not, a panel without picture at 0.9 not; 6 clean labels give nothing | as stated | G22 Layer 2; D3 | holds | exact | code verification |
| U3 | c2: `slots.tsx` has at least 5 prose props, every one typed `never`; no `toFixed`, `toPrecision`, `toExponential`, `toLocaleString` or `NumberFormat`; `fmtGlance` imported and called at least 3 times | as stated | G22 Layer 3 | holds | exact | code verification |
| U4 | c2's reach: files of `src/renderer` and `src/shared` (but `glance.ts`, and `src/renderer/dev`, the developer's gallery) that format a number themselves | 0 files | F-995's acceptance (c2) | 13 files (a miss, as finding 6 says) | — | code verification |
| E0 | c3e: the DOM reader on a block injected into the live page: a `<p>`, a hash, a run path inside `data-words="data"`, JSON, a pid, an ISO time, a long float, 2 sentences, a picture panel of large text; and not the same strings inside `<details>` or a `role="alert"` paragraph | exactly those 10 findings | G22 Layer 2; D3 | holds | exact | code verification |
| E1 | c1, c3a to c3c on every Studio view of D4 | 0 findings | F-995's acceptance | more than 0 (the Studio's views are not yet changed, finding 6) | — | code verification |
| E2 | c1, c3a to c3d on the 7 Canvas views live | 0 findings | F-995's acceptance; D3's ceiling 0.15 | more than 0 (the process view's change rows are `<p>` marked data, finding 6) | — | code verification |
| E3 | c1, c3a to c3d on the 6 exported pages (all but `v3-pictures`), offline | 0 findings | F-995's acceptance; D3's ceiling 0.15 | 0 | exact | code verification |
| E4 | c3 and c4 "every": every tab of the view bar visited; the 11 panel kinds and the 4 category layouts shown; one PNG per stop (Studio stops plus 13) | all hold | F-995's acceptance | holds | exact | code verification |
| V4 | c4: D5's review of every PNG of the registered run | TOTAL 0 | G22 Layer 4 | more than 0 | — | code verification |
| R5 | c5: `word-budget.spec.ts` retired | not made here (rule 2, Q2) | the brief | not made | rule | code verification |
| B1 | defaults: `git diff --stat a57f6fb7 <head>` lists only added files (the ADR, the proposal, the five new files and the mutation patch); `cargo test -p rcfd-api --release --test baseline_hashes` | only additions; pass | rule 3 | holds | exact | unchanged default output |
| B2 | existing specs the new files can reach (the static specs that read every file of `src/`): `npx playwright test tests/unit/actions-static.spec.ts tests/unit/data-door-static.spec.ts tests/unit/hand-only-retired.spec.ts --project=unit`; `npm run typecheck`, `npm run build`, `npm run package:dir` | pass, exit 0 | rule 2; rule 7 | pass | exact | unchanged default output |
| L3 | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1152 docs/roadmap/proposals/1056-F-995.json`; `python scripts/process_report.py --check` | pass (the last: only a generated file not current may fail) | rules 7, 9 | pass | exact | unchanged default output |

No crate is touched, so no `cargo fmt` or `cargo clippy` of a crate is run; the Studio's typecheck is run at each
commit. Order: B2's typecheck, U1 to U4, the build and package, E0 to E4 (one run), V4, the mutations, B1, B2's static
specs, L3.

### Negative controls and mutations (rule 16)

U2 and E0 are the negative controls. Each mutation is run once on a `git archive` copy of the code commit in the scratch
folder, with a fresh `npm ci` (and for M3 a fresh `npm run build` and `npm run package:dir`), applied by `mutate.py`,
which stops unless the mutated text is present before and absent after.

- **M1** (committed as `apps/studio-web/tests/unit/quiet-f995.spec.mutation.patch`): `glance.ts` keeps one decimal from
  1000, as `fmt_glance` does. Catcher: U1. First line `# expect-fail: cd apps/studio-web && npx playwright test
  tests/unit/quiet-f995.spec.ts --project=unit --grep U1`.
- **M2**: the ISO-time pattern of `MACHINE` never matches. Catcher: U2.
- **M3**: `data-words="data"` is added to the reader's exempt kinds (the escape hatch). Catcher: E0 (run alone with
  `--grep E0`).
- **M4**: the ink rule compares with ten times the ceiling. Catcher: U2.
- **M5**: `NoProse`'s `caption` is typed `string`. Catcher: U3.

## Size

Size (agent): partial; 1; 2; 2; 150000

(Expected partial: c5 is not made here, and U4, E1, E2 and V4 are expected to miss while the Studio's views are not
changed; one further registration, the adoption by the existing views and the retirement; two heavy runs, the e2e and
M3's; two questions, Q1 and Q2; about 150 000 bytes read.)

## Decision rule

**done** for F-995 if every clause c1 to c5 holds in its registered run with no amendment (U1 to U4, E0 to E4 and V4
met, R5 made), the defaults are bit-identical (B1, B2) and each mutation is caught by its named check; **partial**
otherwise, with the numbers. Since R5 is not made here, the expected outcome is partial.

## Not covered

- The exported page's renderer (`view.rs`) is not changed (the lead's instruction for this work): its formatter's
  5 digits from 1000 to 10000 stay, and the exported page is only read.
- The multiphase and structural category layouts: no example project has a stored run of either.
- The exported page of the picture kinds: `export_view` refuses them (F-984), so only their live view is read.
- The ink ceiling on the Studio's own figures (the run workspace's field view, the Runs plots): only Canvas panels are
  data panels of c3d here.
- Surfaces not reached by D4's stops: the trash, the Claude Code panel, the Sites list, the opening's progress row and
  the error pages. A view the tabs do not reach is not read.
- Text that a user wrote outside the exempt elements (a project's title, a note) is read as chrome.

## Open questions for the maintainer

- **Q1. The adoption by the existing views** (scope; rule 2): routing every live surface's chrome through the slots and
  `fmtGlance` changes visible text that existing specs read, `word-budget.spec.ts` first. (a) One further registration
  that converts every surface and edits the existing specs that read the old text, with the maintainer's word on those
  edits listed one by one; (b) one registration per surface group (Canvas, run workspace, project home, runs, settings
  and case editor), each with its own list of spec edits; (c) leave the existing views and apply the slots only to new
  views. Recommendation: (b), since each group's spec edits can then be read and approved alone; not taken here, since it
  is a question of scope and of existing tests.
- **Q2. The retirement of `word-budget.spec.ts`** (rule 2): (a) retire it in the registration that makes E1 to E4, U4
  and V4 green; (b) keep it beside the universal invariant for good. Recommendation: (a), as G22 says.

## Amendment 1 (2026-12-05): E0's set-up, and the readings asserted together

Written after the registered unit run (U1 to U4) and the first e2e run, and before the corrected e2e run; nothing above
is changed. The e2e run of commit 4a09dbb3 (scratch `logs/run-e2e.log`) ran E0 first, and E0 failed: the reader found
the paragraph, the six machine strings (the run path inside `data-words="data"` too), the two sentences, and nothing
inside `<details>` or the alert, but not the ink control. Its cause is the control's set-up, not the reader: the
injected panel was a block as wide as its 600 px container and about 165 px high (99 000 px²), and its svg of 200 by 100
px (20 000 px²) is under a quarter of that, so by D3 it is not a picture panel and the ceiling does not apply to it.
Because the spec runs in serial mode, E0's failure stopped the file: E1 to E4 did not run, so nothing of them was read.

Corrected set-up, for one corrected run (rule 2):

- **E0a** replaces E0, with its expected findings unchanged (the same ten): the injected panel is 400 px wide, holding an
  svg of 400 by 200 px and one line of 60 px text, so the svg covers more than a quarter of the panel and the text about
  0.23 of it (over the 0.15 ceiling). E0 stays in the file as an ignored record (`test.skip`, with this amendment named).
- E0a's reading is made at the start of the visits (on the empty project home, as E0 was), and E0a, E1, E2, E3 and E4
  are asserted in one last test with a soft assertion each (`expect.soft`, its message naming the check), so that a miss
  of one does not stop the reading of the others. Their limits are unchanged.

Every other check, limit and mutation is as registered. M3's catcher is E0a.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Unit run on 4a09dbb3 (`logs/run-unit.log`); the build and package of
4a09dbb3 (exit 0 each); the e2e run of 4a09dbb3 (`logs/run-e2e.log`, stopped at E0, amendment 1) and the corrected e2e
run of 0cee0720 (`logs/run-e2e-a1.log`, readings in `run/quiet.json`), whose packaged Studio is that of 4a09dbb3 (no
file under `src/` changed between them). Each registered run was made once. Then U4, E0a, E1 and E2 were held as known
misses (commit 9ed7b76c): `U4_known_miss` and `E0a_E1_E2_known_miss` are skipped with their limits intact, and E3 and E4
stay active in their own test.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| U1 | the table; 0 out of 1 to 4 digits | equal on 22 values; 0 of 150 out | yes |
| U2 | as registered | passed | yes |
| U3 | as registered | passed | yes |
| U4 | 0 files | 15 files, 25 calls (estimate was 13 files) | **missed** |
| E0 | the ten findings | nine found, the ink control not (its set-up, amendment 1) | **missed** (record) |
| E0a | the ten findings | nine found (the run path inside `data-words="data"` too; nothing inside `<details>` or the alert); the ink control's text covered 0.104 of its panel, under the ceiling, so it was not found | **missed**: the control's text is one short word, not a full line; amendment 1's "about 0.23" assumed a full line |
| E1 | 0 findings | 21 over 14 Studio views: 12 visible `<p>` (field captions, the palette's detail lines, the workspace source line, case-editor lines), 8 long floats (monitor readouts such as −0.004911), 1 sentence (the palette's detail text) | **missed** |
| E2 | 0 findings, ink at most 0.15 | 33 over 7 views: 24 visible `<p>` (the process panel's rows, field captions, mesh-preview notes), 7 long floats and 2 hashes (the process panel's raw values such as 9.600017471509944e-7, whose 16 digits also match the hash pattern; the fan's ticks 0.1860070); ink at most 0.130 (v1), others 0.019 to 0.044 | **missed** (ink met) |
| E3 | 0 findings, ink at most 0.15 | 0 over 6 exported pages; ink at most 0.019 | yes |
| E4 | all hold | tabs Home, Runs, Workspace, all visited; the 11 kinds shown; 4 layout views; 27 PNGs (14 + 7 + 6) | yes |
| V4 | TOTAL 0 | **TOTAL 271** (Studio 158 over 14 PNGs, Canvas 103 over 7, exported 10 over 6) | **missed** |
| R5 | not made here | not made | as registered (c5 not met) |
| B1 | only additions; pass | `git diff --stat a57f6fb7 9ed7b76c`: 7 files, 1151 insertions, 0 deletions, all added; `baseline_hashes` 3 passed, 1 ignored | yes |
| B2 | pass | typecheck exit 0 at each commit; build and package exit 0; the three static specs 6 passed | yes |
| L3 | pass | in addendum 2 | see there |

Seen, not registered: the `layout-general` view of the Re 100 cavity is categorised by the engine as internal flow and
turbomachinery, so the four layout views cover three categories (internal flow twice); E4 counted layout views, as
registered. The review flagged field-legend ticks with five significant digits in exponent form (−4.4136e2) in the
Studio and the live Canvas, which E1 and E2's long-float rule (six or more decimals after a point) does not see. The
exported page's header carries the case path and run id; the invariant reads that as a label (no `runs/r-` path). The
review's whole answer came back as a message in this agent's conversation; the scratch `review.md` holds its counts per
image and kinds, not the whole text (its extraction from the transcript failed).

### Mutations

| Id | Caught by | Result |
|---|---|---|
| M1 (committed patch) | U1 | **caught** (fresh `git archive` copy of 4a09dbb3, `npm ci`, guard passed, typecheck exit 0; U1 failed, exit 1) |
| M2 | U2 | **caught** (as M1; U2 failed) |
| M3 | E0a | **caught** (fresh copy of 0cee0720, `npm ci`, build, package; E0a's reading lost the run path inside `data-words="data"`, eight findings instead of nine; the test also fails unmutated through the ink control, so the catch is read from the reading, `logs/mut-M3-e2e.log`) |
| M4 | U2 | **caught** (U2 failed) |
| M5 | U3 | **caught** (U3 failed) |

Deviations: amendment 1 (E0's set-up and the joint assertion); E0a's ink control still missed; M3's catch read from the
reading. Not run: c5 (rule 2), the multiphase and structural layouts (no stored run). Actual size: partial; 1 further
registration; 2 heavy runs (the corrected e2e and M3, plus the stopped first e2e); 2 questions; about 160 000 bytes read.

Decision by the registered rule: **partial**. The defaults are bit-identical and each mutation was caught, but U4, E1,
E2 and V4 missed (the Studio's views and the live Canvas are not yet routed through the slots), E0a's ink control did
not reach the ceiling, an amendment was needed, and c5 was not made.

## Open questions for the maintainer (addendum 1)

Q1 and Q2 above stand, with their recommendations. One more:

- **Q3. The long-float rule** (scope): the review found five-digit exponent ticks (−4.4136e2) that the registered
  pattern does not catch. (a) The next registration widens the machine rule to any number with more than four
  significant digits, as G22 Layer 1's "3–4 significant-digit" readouts imply; (b) keep the pattern as G22 Layer 2
  words it. Recommendation: (a); not taken here, since the pattern is registered.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1056, 2026-12-05, partial: one universal quiet invariant (DOM reader, no surface registered, data-words exempts nothing), typed visual slots and one glance formatter were added and measured; the exported pages held it (0 findings, ink at most 0.019), the Studio views (21 findings) and live Canvas views (33) did not, 15 files still format numbers themselves, and word-budget.spec.ts was not retired (rule 2).

> Gap: Missing: the Studio's views and Canvas panels routed through the typed slots and fmtGlance (U4: 15 files, 25 calls format numbers themselves), so the universal invariant holds live (ADR 1056: 21 findings over 14 Studio views, 33 over 7 Canvas views, mostly visible <p> captions and long floats); a passing image-only review; the ink negative control set up to pass the ceiling; then the retirement of word-budget.spec.ts, which needs the maintainer's word on existing-test edits.

> Follow-ups: none new; the adoption is a further registration under F-995 (Q1), with the maintainer's word on the existing-test edits it lists.

The same entries are `docs/roadmap/proposals/1056-F-995.json`.

## Addendum 2 (2026-12-05): L3

Written after that run, on da43a69b; nothing above is changed. `cargo test -p rcfd-cli --release --test docs_site`: 2
passed. `python scripts/roadmap_proposals.py check --start 1152 docs/roadmap/proposals/1056-F-995.json`: passed (todo to
partial, gap set). `python scripts/process_report.py --check`: 1 failure, `docs/adr/index.md` not current, a generated
file left to the lead (rule 9). **Met** as registered.
