# ADR 1037: F-994 registration: the Studio's Archivo fonts embedded in an exported page

Status: **REGISTERED 2026-12-05, written before any code of F-994 and before any run of its checks.** Before this text
no library, script, Studio or test code of F-994 was written and no file of the repository was changed. What was done:
the reading below, `npm ci` in `apps/studio-web` of the worktree (it writes only `node_modules/`, which git ignores), a
release build of the engine binaries at the base (no test run), and one probe of Electron in the scratch folder (below,
"What was found before the registration"). Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f994-export-page-archivo-fonts.md` ([the brief](briefs/f994-export-page-archivo-fonts.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f994-export-page-archivo-fonts`,
at the brief's commit c61bfe0bc738684f55f3392e2ee3e0b02694af24 (main plus the brief; the fixed base of every comparison
below, never origin/main). Scratch folder `E:/projects/cfd/w49i-work/f994-export-page-archivo-fonts-scratch`.

Size (agent): done; 0; 2; 0; 240000

## The item and the lead's decision

The acceptance of F-994 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The page of export_view carries the Archivo fonts the Studio shows (400, 500, 700) as data: fonts written by the Studio's build, with no network fetch, and the page's computed font in the e2e of ADR 0823 is Archivo with no font installed.

It is option (b) of question Q1 of [ADR 0823](0823-f980-registration-a-view-exported-as-one-self-contained-html-page.md),
which the maintainer's answer of 2026-11-26 made this follow-up. The lead's decision of 2026-12-04 (in the brief): F-994
is todo, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

Clauses: **a1** every limit not stated is registered here before the run; **a2** the page of `export_view` carries the
Archivo fonts the Studio shows, weights 400, 500 and 700, as data; **a3** the fonts are the files the Studio's build
writes; **a4** no network fetch; **a5** the page's computed font, in the e2e of ADR 0823 (the exported page opened offline
in the Studio's Electron), is Archivo; **a6** with no Archivo font installed on the machine.

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full and first; ADR 0823 in full (registration, amendments 1 to
6, addenda 1 to 3, the answer and the lead's re-record); the roadmap entries of F-993 and F-994 (by a script). Every
existing test and spec that touches `export_view` or its page, for rule 2: `crates/rcfd-mcp/tests/export_view_f980.rs`
(its helpers, the a2 test, R5, R6, R3f, lines 1 to 330 and 760 to the end; the ignored records in between are the same
code), `crates/rcfd-mcp/tests/export_view_f996.rs` (lines 1 to 200 and 380 to the end), the `export_view` calls of
`canvas_process_f978.rs`, `canvas_follow_f986.rs`, `canvas_picture_f984.rs`, and the tool-list tests that name it
(`build_mesh_f1088.rs`, `inspect_mesh_list_f1023.rs`, `show_view_section_f1007.rs`, `project_list_f270.rs`,
`tool_list_f275.rs`, `canvas_view_f976.rs`: they pin the tool list and its description, which this work does not change);
`apps/studio-web/tests/e2e/export-view-f980.spec.ts` in full; the unit test `r3_f980_the_page_of_x1_is_self_contained`
of `crates/rcfd-workspace/src/view.rs`; the first lines and hunks of the eight committed mutation patches that touch
`view.rs` (`canvas_follow_f986`, `canvas_layout_f977`, `canvas_live_f979`, `canvas_picture_f984`, `canvas_process_f978`,
`canvas_view_f976`, `export_view_f980`, `export_view_f996`). Of `view.rs`: the export constants (`EXPORT_CSP`,
`EXPORT_STYLES`, lines 1352 to 1385), the head of `page_of` (lines 2120 to 2175), `page_references` and
`page_quiet_violations` (lines 2875 to 2960). `rcfd_api::service::base64` (`crates/rcfd-api/src/service.rs` lines 317
to 332, tested there by `base64_matches_known_vectors`). Of the Studio: `package.json`, `vite.config.ts`, the font
imports of `src/renderer/main.tsx` (lines 13 to 15: `@fontsource/archivo/400.css`, `500.css`, `700.css`), the CSP of
`src/renderer/index.html`, the font lines of `design/tokens.css` and the weights of `base.css` and `canvas/export.css`,
`scripts/write-tokens-css.mjs`, `scripts/package-dir.mjs` (lines 1 to 48), `scripts/installer-config.mjs`
(`ENGINE_BINARIES`), `tests/support/studio.ts` (lines 1 to 80), `playwright.config.ts`, and the unit specs that walk the
source tree (they read `.ts`, `.tsx` and, in `hand-only-retired.spec.ts`, `.css` files for patterns a font file and its
CSS do not hold). Of the npm package `@fontsource/archivo` 5.3.0 (the version `package.json` pins, installed by `npm ci`):
`400.css`, `package.json`, `LICENSE` in full, the sizes of `files/archivo-{latin,latin-ext,vietnamese}-{400,500,700}-normal.woff2`.
`THIRD_PARTY_LICENSES.md` (the `@fontsource/archivo` lines). `docs/mcp-tools.md` (the `export_view` row: it names no
font, so it is not edited). [The tolerance table](../process/tolerances.md) (its rows); `scripts/process_report.py`
(`checks_table`, `sec_r`); `scripts/fmt_check.py` (its docstring); the newest registration
[ADR 1023](1023-f970-registration-blasius-plate-checks-in-the-gate.md) (its form); `docs/roadmap/proposals/0823-F-980.json`.
Bytes read: about 240 000.

No published source is used: the work is a file copy and an encoding. The encoding is `rcfd_api::service::base64`
(standard alphabet, padded), already in the workspace with its own test of known vectors; the page names each font as a
`data:` URL of media type `font/woff2`. What the page's Content-Security-Policy does to a `data:` font was established
by the probe below, in the Studio's own Electron, not taken from a document.

### The fonts' licence

`node_modules/@fontsource/archivo/LICENSE` (package `license` field `OFL-1.1`): "Copyright 2020 The Archivo Project
Authors", under the **SIL Open Font License, Version 1.1**. Its grant: "to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font Software", under five conditions; condition 2: copies
"may be bundled, redistributed and/or sold with any software, provided that each copy contains the above copyright
notice and this license", which "can be included either as stand-alone text files, human-readable headers or in the
appropriate machine-readable metadata fields"; condition 5: the fonts stay under the OFL, a requirement that "does not
apply to any document created using the Font Software". `THIRD_PARTY_LICENSES.md` of the repository records the same:
the OFL text "must ship with any distribution that contains them; the fonts may not be sold by themselves". Embedding is
allowed; this work keeps condition 2 by carrying the licence file beside the font files in the repository and its text
in every exported page (D3), and changes nothing in the fonts (no Modified Version, so condition 3 does not arise).

## What was found before the registration

1. **Where the Studio's fonts come from.** `main.tsx` imports `@fontsource/archivo/400.css`, `500.css` and `700.css`;
   each declares three `@font-face` rules (subsets vietnamese, latin-ext, latin, each with its `unicode-range`), each
   with a `woff2` source and a `woff` fallback. Vite copies the files into `dist/renderer/assets` (`assetsInlineLimit: 0`)
   and the packaged Studio serves them. Nine `woff2` files, 100 192 bytes; as base64, 133 596 characters
   (latin 19 600, 19 468, 19 344; latin-ext 17 240, 17 552, 17 696; vietnamese 7 568, 7 544, 7 584), computed with
   Python's `base64` here. None of the nine encodings holds `src=` in lower case (the one sequence of `page_references`
   that base64 text could form, by `=` padding); the others need `<`, `:`, `(` or `@`, which base64 does not use.
2. **The engine cannot read `node_modules` or `dist/`** at build time (CI's Rust jobs install no npm packages), so the
   Studio's build must write the files into the repository, as `npm run tokens:css` writes `design/tokens.css`.
3. **The probe** (scratch `probe/`, Electron 45.3.3 of `node_modules/electron`, three pages with a `data:` woff2 of
   `archivo-latin-400-normal`, each opened in a session whose `webRequest.onBeforeRequest` records and cancels every URL
   other than `file:`, as `openOffline` of the ADR 0823 spec does): with the page's CSP of today
   (`default-src 'none'; style-src 'unsafe-inline'; img-src data:`) the face's status is `error` and the text is drawn in
   Arial (`CSS.getPlatformFontsForNode`: `Arial`, `isCustomFont` false); with `; font-src data:` added the face is
   `loaded` and the text is drawn in the page's font (`familyName` `Archivo SemiBold`, `postScriptName`
   `ArchivoSemiBold-Regular`, `isCustomFont` true: the names the subset file carries); without a `@font-face` the text
   is in Arial. In all three the recorded requests were the page's own `file:` URL only: a `data:` font is not a request
   that `webRequest` sees, so the ADR 0823 spec's count of other requests is not changed by it. So the CSP must gain
   `font-src data:`; nothing else of the page's head changes.
4. **No Archivo is installed.** `HKLM` and `HKCU` `...\Windows NT\CurrentVersion\Fonts` hold one entry with "archivo" in
   its name, `Archivo-Black (TrueType)`, file `C:/Windows/Fonts/Archicoco.ttf`, whose name table (read with a script)
   gives family `Archicoco`, full name `Archivo-Black`; no family `Archivo`. The probe's third page agrees (Arial). F4
   below checks it again in the registered run.
5. **What could break existing tests (rule 2).** Every Rust test compares the page's CSP with the constant `EXPORT_CSP`,
   not a literal, so adding `font-src data:` to the constant keeps them; `page_references` holds against the font faces
   (finding 1) and against the licence if `http:` in it is written `http&#58;` (D3); `page_quiet_violations` strips the
   head, every `<details>` and `<pre>`; the panels are split at `<div class="cv-panel"`, which the additions do not
   contain; no test pins the page's size or bytes (R1 compares the reply with the file; Z1 of ADR 0823 recorded a size).
   The ADR 0823 spec compares panel values and the computed `font-family`, `color` and `background-color` of `.cv`,
   which the additions do not change. The tool's description, the tool list and every golden are unchanged. So no
   existing test is expected to fail and no golden edit is needed.

## Design

### D1. The Studio's build writes the fonts (`apps/studio-web`)

A new script `scripts/write-export-fonts.mjs`, run as `npm run fonts:export` and as the first step of `npm run build`
(`package.json`: one script added, `build` prefixed with `npm run fonts:export && `; nothing else of the file changes).
It reads `node_modules/@fontsource/archivo/400.css`, `500.css` and `700.css` (the three files `main.tsx` imports, in that
order), and writes into `src/renderer/canvas/export-fonts/`:

- the nine `woff2` files their rules name, byte copies, under their package names;
- `archivo.css`: a leading comment that names the script, the package and its version, then the nine rules as the
  package writes them, each `src` reduced to its `woff2` source with the folder dropped
  (`url(./archivo-latin-400-normal.woff2) format('woff2')`), every line ending LF;
- `LICENSE`: the package's `LICENSE`, its line endings LF.

The files are committed, as `design/tokens.css` is. The Studio itself is not changed: `main.tsx` keeps its imports, so
the Studio's own bundle is the bytes it was.

### D2. The page carries the fonts as data (`crates/rcfd-workspace/src/view.rs`, additive)

New public constants beside `EXPORT_STYLES`: `EXPORT_FONT_CSS` (`include_str!` of `archivo.css`), `EXPORT_FONTS` (the
nine names with `include_bytes!` of each file) and `EXPORT_FONT_LICENCE` (`include_str!` of `LICENSE`); a public
function `export_font_faces()`, `archivo.css` with each `url(./<name>)` replaced by
`url(data:font/woff2;base64,<base64 of the file>)`. `EXPORT_CSP` becomes
`default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:`. In `page_of`, after the four stylesheets:
a comment line `/* apps/studio-web/src/renderer/canvas/export-fonts/archivo.css: Archivo, SIL Open Font License 1.1 */`
and `export_font_faces()`, inside the same `<style>`. The edits of `view.rs` are those three places and the new items;
`step_text` and the monitor writer are not touched.

### D3. The page carries the fonts' licence

After `</main>`, one `<details class="xv-audit xv-fonts"><summary>Fonts</summary><pre>...</pre></details>`, the `<pre>`
holding the text of `LICENSE`, HTML-escaped as the page escapes text (`esc`), and then `http:` and `https:` written
`http&#58;` and `https&#58;` (a numeric reference to `:`, which a browser shows as `:`), so that the page holds no
`http:` (R3 of ADR 0823). Collapsed, it is outside the glance layer (G22). No link.

## Checks (rule 14)

Release profile; `CARGO_TARGET_DIR` `E:/projects/cfd/w49i-work/f994-export-page-archivo-fonts-scratch/target`,
`CARGO_BUILD_JOBS=8`. New tests: `crates/rcfd-mcp/tests/export_fonts_f994.rs` (through the `rcfd-mcp` binary; it names
ADR 1037 and F-994 in its leading comment) and `apps/studio-web/tests/e2e/export-fonts-f994.spec.ts` (it names F-994 and
ADR 1037 at its head). The **f994 project** is a copy of `example-projects/quick-start` with `meshes/box.msh` (the stub
of ADR 0823 D3); the view is **X1** of ADR 0823 (seven panels). Each check is made once, in the run below.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | a2, a3 | binary `export_fonts_f994`, `export_view {view: X1}` in the f994 project: the page's `@font-face` rules | 9 rules, each `font-family: 'Archivo'`, `font-style: normal`, weight 400, 500 or 700 (3 each), one source `url(data:font/woff2;base64,...) format('woff2')`; each payload decoded equals byte for byte the file its rule's comment names in `apps/studio-web/src/renderer/canvas/export-fonts/`, read at the time of the test; its weight and `unicode-range` equal that file's rule in `archivo.css` read then; the nine named are the folder's nine `.woff2` files; 9 of 9 | F-994 acceptance ("the Archivo fonts ... (400, 500, 700) as data", "written by the Studio's build"); D1, D2 | 9 of 9 | exact | code verification |
| K2 | a4 | the same page | `page_references` empty; the page's CSP meta is the literal `default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:` (written in the test, not the constant); the control: `page_references` of `url(./archivo-latin-400-normal.woff2)` is not empty | F-994 acceptance ("with no network fetch"); ADR 0823 R3 | pass | exact | code verification |
| K3 | a2 | the same page | one `details.xv-fonts`; its `<pre>` text, with the page's escapes undone and `&#58;` read as `:`, equals `export-fonts/LICENSE` read at the time of the test | OFL 1.1 condition 2; `THIRD_PARTY_LICENSES.md` | equal | exact | code verification |
| S1 | a3 | `npm run fonts:export` in `apps/studio-web` of the worktree at the head, then `git status --short` | the script exits 0 and `git status --short` is empty: the committed files are the build's output | F-994 acceptance ("written by the Studio's build"); D1 | empty | exact | code verification |
| F1 | a2, a5 | e2e `export-fonts-f994.spec.ts`: the packaged Studio with the f994 project open; the test as MCP client: `show_view` X1, wait until the canvas of the shown view has its seven panels and `document.fonts.ready`; `export_view {}`; the page opened offline as ADR 0823's `openOffline` (own session, every request other than `file:` cancelled and counted); in the page, for each weight 400, 500, 700, the first visible element in `body` with a text node of its own and that computed `font-weight`; its fonts by CDP `CSS.getPlatformFontsForNode`; the same choice in the Studio's window (the shown canvas first, else the whole window) | for each of the 3 weights: every font of the page's element `isCustomFont` true and its `familyName` starts `Archivo`; the page's first font's `postScriptName` equals the Studio's for that weight; 3 of 3 | F-994 acceptance ("the page's computed font in the e2e of ADR 0823 is Archivo"; "the Archivo fonts the Studio shows") | 3 of 3 | exact | code verification |
| F2 | a4 | e2e, the same opening | 0 requests other than the page's own `file:` URL (the rule of ADR 0823 E1); the page's `document.fonts` holds 9 faces of family Archivo, weights 400, 500, 700, none with status `error`, at least one `loaded` per weight | F-994 acceptance ("no network fetch"); ADR 0823 D3 | 0; 9; 0 | exact | code verification |
| F3 | a3 | e2e: the page's nine payloads against the Studio's build output `apps/studio-web/dist/renderer/assets` (what the packaged Studio serves) | each payload decoded equals byte for byte one `.woff2` of `dist/renderer/assets`; the Archivo `@font-face` rules of the built CSS there with weight 400, 500 or 700 and style normal are 9, and for each, the page's rule of the same bytes has the same weight and `unicode-range` (whitespace removed, upper case); 9 of 9 both ways | F-994 acceptance ("fonts written by the Studio's build", "the Archivo fonts the Studio shows") | 9 of 9 | exact | code verification |
| F4 | a6 | e2e negative control: a copy of the page's file with every `@font-face` rule taken out, opened the same way, the same three elements | for each of the 3 weights the first font has `isCustomFont` false and a `familyName` that does not start `Archivo`: no Archivo is installed, so F1's Archivo is the page's; 3 of 3 | F-994 acceptance ("with no font installed") | 3 of 3 | exact | code verification |
| Z1 | a2 | the size of the X1 page in K1, and of the font faces and the licence in it | recorded | F-994 acceptance (a1: a size is recorded, as ADR 0823 Z1) | about 410 000 bytes (ADR 0823's 268 147 plus 133 596 of base64 and about 9 000 of rules and licence) | - | code verification |
| L1 | a1 | unedited existing tests that export a page: `export_view_f980` (4 passed, 2 ignored), `export_view_f996`, `canvas_process_f978`, `canvas_follow_f986`, `canvas_picture_f984`; `rcfd-workspace --lib`, `rcfd-mcp --lib` | pass, the ignored records ignored | rule 2; rule 3; tolerance table "Bit-identity of default output" | pass | exact | unchanged default output |
| L2 | a5 | the e2e specs of ADR 0823 (`export-view-f980.spec.ts`, E1 to E6) and of ADR 0848 (`export-view-f996.spec.ts`), unedited, in the same Playwright run as F1 to F4 | every test passes | rule 2; ADR 0823 E1 to E6 | pass | exact | unchanged default output |
| L3 | - | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table "Bit-identity of default output" | pass | exact | unchanged default output |
| L4 | - | `git apply --check` at the head of each of the eight committed mutation patches that touch `view.rs` | 8 of 8 apply | rule 16 (the push script applies them) | 8 of 8 | exact | unchanged default output |
| L5 | - | `python scripts/fmt_check.py rcfd-workspace rcfd-mcp`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; `npm run typecheck` (part of `npm run build`); `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1148 docs/roadmap/proposals/1037-F-994.json`; `python scripts/process_report.py --check` | clean; pass; only a generated file that is not current may fail | rule 7; rule 9 | pass | exact | code verification |

The e2e run: `npm run build && npm run package:dir` in `apps/studio-web` (the build runs D1's script and the typecheck;
the package takes the engine from the scratch target), then one `npx playwright test` of the three spec files with
`RCFD_MCP_BIN`, `RCFD_BIN` and `CARGO_TARGET_DIR` set to the scratch target; `rcfd`, `rcfd-mcp`, `rcfd-runner` and
`rcfd-solid-run` built there first (`-p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`). The CPU load is
recorded at each timed run. No `npm test` (the lead's push runs it).

### Defaults

Nothing that does not export a page changes: no solver file, case, mesh, hash table, tool description, tool list or
golden is edited (L1, L3). The page of `export_view` changes by addition, as the acceptance asks (the CSP gains
`font-src data:`, the style gains the font faces, the body gains the licence); `baseline_hashes.rs` and the goldens are
not touched. The Studio's own bundle is unchanged (D1).

### Negative controls and mutations (rule 16)

Controls: F4 (the page without its faces is not drawn in Archivo), K2's control (`page_references` finds a `url(` that is
not `data:`). Mutations, each on a `git archive` copy of the final code commit in the scratch folder, built with its own
target folder, with `cargo test --release -p rcfd-mcp --test export_fonts_f994`, one at a time and restored. They act on
code this work writes, so they are compiled on the copy after that code exists and before any run of the checks; one
that does not compile is recorded as such.

| Id | Mutation | Must fail |
|---|---|---|
| M1 | `EXPORT_FONTS`'s entry `archivo-latin-700-normal.woff2` with `include_bytes!` of the latin 400 file | K1 (the payload of that rule is not its file) |
| M2 | `EXPORT_CSP` without `; font-src data:` | K2 (the literal); F1 would see it too, but is not run on the copy |
| M3 | `page_of` without the push of `export_font_faces()` | K1 (0 of 9 rules) |
| M4 | `page_of` without the licence's `<details>` | K3 |

M1 is committed as `crates/rcfd-mcp/tests/export_fonts_f994.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --test export_fonts_f994 --target-dir target/mutation`.

## Decision rule

**done** if K1, K2, K3, S1, F1 to F4 and L1 to L5 hold in their registered run with no amendment, Z1 is recorded, the
defaults are bit-identical (L1, L3) and M1 to M4 are each caught by a registered check; **partial** otherwise, naming the
check that missed or did not run. A missed limit is recorded with its number and held as a `*_known_miss` record
(rule 2).

## Not covered

- The italic faces and the weights other than 400, 500 and 700: the Studio does not load them.
- The `woff` fallbacks of the package's rules: Electron draws `woff2`, and the page carries only those.
- A page opened in a browser other than the Studio's Electron, Linux and macOS.
- The Studio's own fonts are still bundled from the npm package; the committed copies are for the engine's page only.

## Open questions for the maintainer

None. The scope is the acceptance's; the choice to carry the licence's text in each page follows the licence and the
repository's own record of it, and is not a change of scope.

## Amendment 1 (2026-12-05): the style of the page read to its end in K1 and F3

Written after the first run of `export_fonts_f994` and before any corrected run; nothing above is changed. Written by
Claude Opus 5.5 (`claude-opus-5-5`).

Before the registered run the four mutations were compiled on the scratch copy of e0ad77ee (each `cargo test --release
-p rcfd-mcp --test export_fonts_f994 --no-run`, exit 0), and M1 was committed as its patch (facb9148).

The first run of `k1_k2_k3_z1_the_page_carries_the_studio_fonts_as_data` (CPU load 44 %) stopped at the test's own
reading of the page: "K1: the font faces' head line in the style" (`export_fonts_f994.rs` line 148). The test takes the
style as the text between the first and the second `<style>` of the page; `base.css` (line 60) has the text `<style>` in
a comment ("would add this rule as an inline <style> element"), so the text it took ended inside `base.css`, before the
font faces. The page itself holds the faces in its one style element (the page's lines 684 to 778, read after the run).
A defect of the test's set-up, not of the page; nothing of K1, K2 or K3 was measured. That test stays as an ignored
record, its code unchanged. The corrected test `k1_k2_k3_z1_a1_the_page_carries_the_studio_fonts_as_data` is the same
but takes the style from the first `<style>` to the first `</style>` after it. The e2e's F3, not yet run, reads the
style the same defective way (`split('<style>')[1]`); it is corrected the same way before its first run. No row, limit,
source, mutation or the decision rule changes, except that the decision rule's "with no amendment" now cannot hold:
by the registered rule this work is partial whatever the corrected runs give.

## Amendment 2 (2026-12-05): F3's ranges compared as sets of code points, and F4 run

Written after the one Playwright run of the three specs and before any further run; nothing above is changed. Written
by Claude Opus 5.5 (`claude-opus-5-5`).

In that run (CPU load 99 % at the start, 87 % at the end) F1 and F2 held, and F3 missed: the page's nine payloads are
each, byte for byte, a `.woff2` of `dist/renderer/assets` (9 of 9), and each of the nine built rules has its file in the
page, but for none were "weight and range equal" (0 of 9). Diagnosis, from the built stylesheet read after the run
(`dist/renderer/assets/index-BlJGFQds.css`): the build's CSS minifier writes each `unicode-range` in a shorter equivalent
form, leading zeros dropped and a whole block as a wildcard (`U+0000-00FF,U+0131,...` is written `U+??,U+131,...`), so
the registered comparison of the ranges as text, whitespace removed and upper case, cannot hold although the ranges are
the same. A defect of the check's set-up, not of the page: the bytes, the weights and the code points agree. F4 did not
run (the spec is serial and stopped at F3).

F3 stays in the spec as a record, skipped (`test.skip`), its code unchanged, its limit intact. A new test F3a is F3 with
the ranges compared as the sets of code points they name (each `U+X`, `U+X-Y` and `U+X?..` read as the code points it
covers; a `?` stands for any hex digit). F3a and F4 run once, in one run of the spec with `-g "F3a|F4"` (the set-up
runs again; F1 and F2 are not run again and stand as measured).

| Id | Check | Limit | Source | Kind |
|---|---|---|---|---|
| F3a | F3, the ranges as sets of code points | 9 of 9 page payloads of the build; 9 built rules, each with the page rule of the same bytes at the same weight and the same set of code points | F-994 acceptance; F3 | code verification |

The decision rule is the registration's, with F3a in place of F3; by amendment 1 the work is partial in any case.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Release profile,
`CARGO_TARGET_DIR` in the scratch folder (`target`; the copy's `target-mut`), 8 build jobs. Commits: 1bf39d68
(registration), ae5c5e8f (the build's fonts and the page), e0ad77ee (tests), facb9148 (M1's patch), 15d65c97 and
d12d8d5d (amendment 1 and its test), 8db984dd and b4d32c31 (amendment 2 and its test), then this addendum and the
proposal. CPU load (`LoadPercentage`): 44 % at the first `export_fonts_f994`, 100 % at the corrected one and at L1 and
L3, 99 % and 87 % at the start and end of the Playwright run, 100 % at amendment 2's run.

| Id | Limit | Measured | Met |
|---|---|---|---|
| K1 (first test) | 9 of 9 | not measured: the test stopped at its own reading of the style (amendment 1) | **no** (set-up) |
| K1 | 9 of 9 rules as the build's files | 9 of 9: each payload decoded equals its file (5 676 to 14 700 bytes), weights 3, 3, 3, ranges as `archivo.css`; the nine named are the folder's nine | yes |
| K2 | no reference; the CSP literal; the control | references none; the CSP meta present; the control finds `url(./archivo-latin-400-` | yes |
| K3 | the licence in the page | one `details.xv-fonts`; 4 503 bytes equal to `LICENSE` | yes |
| S1 | `npm run fonts:export` exits 0, `git status --short` empty | exit 0; 0 lines | yes |
| F1 | 3 of 3 weights in a custom Archivo font, the Studio's | 3 of 3: page and Studio `ArchivoSemiBold-Regular`, `ArchivoSemiBold-Medium`, `ArchivoSemiBold-Bold` (family `Archivo SemiBold`, `Archivo SemiBold Medium`, `isCustomFont` true) | yes |
| F2 | 0 other requests; 9 faces, none in error, one loaded per weight | 0; 9 faces of weights 400, 500, 700; 0 in error; 400, 500, 700 loaded | yes |
| F3 | 9 of 9 both ways, ranges as text | page payloads of the build 9 of 9; built rules with their page rule at the same weight and range text 0 of 9 (the minifier's `U+??`, amendment 2); held as a skipped record | **no** |
| F3a | 9 of 9 both ways, ranges as code points | 9 of 9 and 9 of 9 | yes |
| F4 | 3 of 3 not Archivo without the faces | 3 of 3 `Arial` (`ArialMT`, `ArialMT`, `Arial-BoldMT`), `isCustomFont` false; 0 other requests | yes |
| Z1 | recorded | X1 414 086 bytes (estimate about 410 000); font faces 137 247 bytes, of which base64 133 596; the licence's details 4 659 bytes. In the e2e: X1 414 248, X2 584 007, X3 1 102 788, X4 647 553, X5 2 964 576 bytes | recorded |
| L1 | pass | `export_view_f980` 4 passed 2 ignored; `export_view_f996` 2 passed 1 ignored; `canvas_process_f978` 1 passed 1 ignored; `canvas_follow_f986` 1; `canvas_picture_f984` 1; `rcfd-mcp --lib` 18 passed 1 ignored; `rcfd-workspace --lib` 28 passed | yes |
| L2 | every test passes | `export-view-f980.spec.ts` E1 to E6 6 passed (0 values differ, 0 other requests, E6 theme equal); `export-view-f996.spec.ts` 4 passed | yes |
| L3 | pass | `baseline_hashes` 3 passed, 1 ignored | yes |
| L4 | 8 of 8 apply | 8 of 8 (and this work's own patch) | yes |
| L5 | clean; pass | `fmt_check.py` exit 0; clippy exit 0; `npm run typecheck` in `npm run build` exit 0; `docs_site`, the proposal check and the process report after this addendum, in the report | yes (see the report for the last three) |

| Mutation | Caught by |
|---|---|
| M1 (latin 700 payload the latin 400 file; committed) | K1 (8 of 9 rules held, `export_fonts_f994.rs` line 381) |
| M2 (CSP without `font-src data:`) | K2 (the CSP meta, line 384) |
| M3 (no font faces in the page) | K1 (0 rules, line 380) |
| M4 (no licence) | K3 (0 `details.xv-fonts`, line 386) |

Deviations: two set-up defects of my own tests, each corrected by an amendment before its corrected run, the first
tests kept as records (amendments 1 and 2). fmt, clippy and the test typecheck were also run while writing the code,
before each commit, on the lead's instruction. Not run: `npm test` (the lead's push runs it), F2's control of requests
on a mutated page.

Actual size: partial; 2 further registrations (amendments 1 and 2); 2 heavy runs (the copy's build for the mutations;
the Studio's build, package and e2e); 0 questions; about 250 000 bytes read.

Decision by the registered rule: **partial**. Every check of the acceptance held in a registered run (K1 to K3, S1, F1,
F2, F3a, F4, L1 to L5; Z1 recorded) and M1 to M4 were each caught, but two checks held only after an amendment
(K1 to K3 after amendment 1, F3 as F3a after amendment 2), and the rule asks for no amendment.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1037, 2026-12-05, partial: the Studio's build writes the Archivo faces it shows (400, 500, 700; nine woff2 files, their rules and the OFL licence) into apps/studio-web/src/renderer/canvas/export-fonts, and export_view's page carries them as data (CSP font-src data:, 137 kB of rules, the licence collapsed); in the Studio's Electron the offline page is drawn in the Studio's Archivo faces at each weight with no request beyond its file, and in Arial without them; every check held, two of them after an amendment of the test's own set-up.

> Gap: Every check of F-994's acceptance held in ADR 1037's runs, but K1 to K3 held only after amendment 1 (the test read the page's style only to a comment of base.css) and F3 only as F3a after amendment 2 (the build's minifier writes unicode ranges shorter), and the registered rule asks for no amendment; nothing of the page or the build is missing.

The same entries are `docs/roadmap/proposals/1037-F-994.json`.

## Open questions for the maintainer (addendum)

None.
