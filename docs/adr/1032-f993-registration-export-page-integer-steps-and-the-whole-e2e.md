# ADR 1032: F-993 registration: the exported page writes each step and count as an integer, and the e2e of ADR 0823 runs whole

Status: **REGISTERED 2026-12-05, written before any code of F-993 and before any run of its checks.** Before this text
nothing of F-993 was written or run; what was done: reading (below), a release build of `rcfd-cli`, `rcfd-runner` and
`rcfd-mcp` at the base, `npm ci` in `apps/studio-web`, the spelling of every registered command tested at the base
(`--list`, `--no-run`, `--help` or a run of zero tests), and the two code mutations type-checked as their analogues on a
copy of the base (below). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f993-export-page-integer-steps.md` ([the brief](briefs/f993-export-page-integer-steps.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f993-export-page-integer-steps`,
at the brief's commit d61db7d5 (`d61db7d5aaaed4d46651dc28346a9e539159c710`), the base of every comparison below; every
check of the files changed is made between that base and the head of this work, never against `origin/main`. Scratch
folder `E:/projects/cfd/w49i-work/f993-export-page-integer-steps-scratch`, `CARGO_TARGET_DIR` its `target`, 8 build jobs.

## The item

The acceptance of F-993 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The page of export_view writes each step and count as an integer, as the Studio shows it; the e2e of ADR 0823 (E1 to E6 on X1 to X5) holds every value of the registered comparison and makes no request beyond the page's own file.

Its clauses: **a1** the page of `export_view` writes each step and count as an integer, as the Studio shows it; **a2** the
e2e of [ADR 0823](0823-f980-registration-a-view-exported-as-one-self-contained-html-page.md) (E1 to E6 on X1 to X5) holds
every value of the registered comparison (its D3); **a3** and makes no request beyond the page's own file.

The lead's decision of 2026-12-04 (in the brief): F-993 is todo, from ADR 0823's addendum 1 (E1 missed on the monitor's
last step, `278.0` against `278`), on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always).

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, before any other work. ADR 0823 in full (62 145 bytes),
with its amendments 1 to 6 and addenda 1 to 3. The F-993 entry of `docs/roadmap.json` (by a script).

Code, at d61db7d5: `crates/rcfd-workspace/src/view.rs` lines 1390 to 1480 (`num`, `js_json`), 1871 to 1990 (`Series`,
`counts`, `studio_series`), 2330 to 2620 (the table, run, field, plot, monitor and process panels of the page) and 3254 to
3320 and 4040 to 4070 (the test fixtures `quick_start`, `valid`, R3 unit); `crates/rcfd-tsstore/src/lib.rs` line 165
(`SnapInfo::step: u64`); `apps/studio-web/src/renderer/canvas/Canvas.tsx` lines 440 to 460 (the monitor panel's
`data-last-step={last?.step}`, the last `x` of the series, a JavaScript number); `apps/studio-web/tests/support/project.ts`
lines 1 to 40 (`findMcp`, `copyExample`, `scratch`); `apps/studio-web/playwright.config.ts` (one worker, `retries: 0`);
`apps/studio-web/package.json` (scripts); `scripts/push_main.py` at its mutation steps (lines 34 to 48, 95, 384 to 405);
`docs/mcp-tools.md` line 289 (the entry of `export_view`, which names no number format, so it is not edited).

The existing tests that touch `export_view` or its page (rule 2): `apps/studio-web/tests/e2e/export-view-f980.spec.ts`
(ADR 0823's spec) in full; `apps/studio-web/tests/e2e/export-view-f996.spec.ts` lines 1 to 80 and every line naming a step
or count; of `crates/rcfd-mcp/tests/export_view_f980.rs` the R2 checks (lines 196 to 300: a field's `data-step` against
`field_summary`'s step as JSON text, a monitor's `data-last-step` parsed as `f64`, `data-drawn`, `data-skipped`, a run's
and a table's `data-step` against `list_runs`'s step as text); the lines of `export_view_f996.rs`,
`canvas_picture_f984.rs`, `canvas_follow_f986.rs`, `canvas_process_f978.rs`, `show_view_section_f1007.rs`,
`build_mesh_f1088.rs`, `inspect_mesh_list_f1023.rs`, `project_list_f270.rs`, `tool_list_f275.rs` and
`canvas_view_f976.rs` that name `export_view` or a step hook (the last six name only the tool list or a refusal); the
committed patches `crates/rcfd-mcp/tests/export_view_f980.mutation.patch` and `crates/rcfd-workspace/src/view.mutation.patch`
(first lines). Bytes read: about 150 000.

## Findings of the reading (before any code)

1. **ADR 0823 amendment 4 already writes the monitor's step as the Studio does.** `num` (view.rs line 1399) writes an
   `f64` as JavaScript's `String(x)`, so an integral step is written `278`; ADR 0823 addendum 3 records E1 to E6 passing
   whole (C1, C2, L7) after the fix, at the F-980 branch. Main has since gained F-984, F-986, F-996 and F-1007 in the same
   page writer and the Studio, and the spec was not run whole for F-993's acceptance; this work runs it as it stands.
2. **Where a step or count of the page comes from.** The field's `data-step` is the store's `u64` and `data-snapshot` a
   `usize` index; `data-drawn`, `data-skipped`, `data-triangles`, `data-snapshots`, `data-steps` and `data-steps-total` are
   `usize` or `u64` counts; a run's and a table's `data-step` are `list_runs`'s step by `js_json`. Only the monitor's
   `data-last-step` (and the facts line "at step N") is the `x` of a series of `read_residuals`, an `f64`, written by `num`:
   an integer by text, not by type.
3. **No existing test changes.** The new writer below gives the same bytes as `num` for every integral `f64` of magnitude
   below 2^53 (both write the integer's decimal digits; `num` writes digits and zeros for 1 <= n <= 21); T1 checks it. No golden, tool description, hash table or existing test is edited; the spec
   of ADR 0823 is run unedited.
4. **The committed patch has its own file.** `crates/rcfd-workspace/src/view.mutation.patch` is F-978's; this work's unit
   tests go in a new test module file beside view.rs, so its patch is beside it under its own name.
5. **The spec of ADR 0823 is serial** (`mode: 'serial'`): a failure of E1 skips E2 to E6, which is how ADR 0823 addendum 1
   left E2 to E6 unrun; its E6 reads the theme E1 recorded. The new spec runs each of E1 to E6 on its own.

## Design

### D1. The step written as an integer (`crates/rcfd-workspace/src/view.rs`)

A function `step_text(x: f64) -> String`: when `x` is finite, integral (`x.fract() == 0.0`) and `|x| < 2^53`, the decimal
digits of `x as i64` (`-0` writes `0`); otherwise `num(x)`, the text the Studio shows for a number that is not an integer
(`String(x)`). The monitor's `data-last-step` and its facts line "<m> at step N" use it in place of `num`. Nothing else of
the page changes. Set-up edits to the existing file `view.rs`, exactly 4: (1) the function `step_text` after `js_json`;
(2) `data-last-step` by `step_text`; (3) the facts line by `step_text`; (4) the declaration
`#[cfg(test)] #[path = "view_f993.rs"] mod f993_tests;`. New files: `crates/rcfd-workspace/src/view_f993.rs` (the unit
tests T1, T2), `crates/rcfd-workspace/src/view_f993.mutation.patch` (M1), `apps/studio-web/tests/e2e/export-view-f993.spec.ts`
(F1 to F6, N1), this ADR and `docs/roadmap/proposals/1032-F-993.json`.

### D2. The whole e2e (`apps/studio-web/tests/e2e/export-view-f993.spec.ts`, new)

The method of ADR 0823's spec, on the same f980 project (a copy of quick-start with `meshes/box.msh`, the cylinder's case
and run `r-20261028T152128-d5cb` of wind-tunnel and the fan's case and run `r-20261030T223519-0489` of axial-fan), the
same specifications X1 to X5 (ADR 0823 D3), the same reading of the Studio's values and the page's (ADR 0823 finding 3,
D2) and the same agreement (`lo`, `hi`, `value` within 1e-12 relative; every other value exactly as text). It differs in
three ways, none of which loosens a limit:

- Not serial: each of E1 to E6 is its own test that compares every value of every panel before it asserts, so a miss in
  one does not stop the others (the configuration's one worker starts a fresh Studio and project after a failure;
  `retries` is 0). E6 shows and exports X1 itself.
- The requests: a request counts as the page's own only when it is a `file:` URL whose path is the exported file's
  (`fileURLToPath`, compared case-blind on Windows); every other request is counted (ADR 0823's spec let the first request
  pass when it was any `file:` URL).
- The integer check of a1: every step and count hook of the page and of the Studio (field `step`, `snapshot`; monitor
  `step`; run `step`, `snapshots`; table `steps`, each; plot `drawn`, `skipped`; mesh `triangles`) matches `^-?[0-9]+$`.

N1, the negative control of the request count: in the same offline session, a page written by the test with
`<img src="http://127.0.0.1:9/f993.png">` and no CSP is opened; the counter must count its request.

## Checks (rule 14)

Release profile; the binaries `rcfd`, `rcfd-runner`, `rcfd-mcp` built at the head into `CARGO_TARGET_DIR` before the e2e,
`RCFD_MCP_BIN` set to that `rcfd-mcp.exe`; the Studio built and packaged once (`npm run build && npm run package:dir`, which
runs the typecheck). CPU load recorded at each run.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a1 | unit `view_f993.rs` `t1_f993_step_text_writes_an_integer`: `step_text` of 278, 0, -0, 1, 2400, -3, 1e15, 9007199254740991, 0.5, -152.5, NaN | `278`, `0`, `0`, `1`, `2400`, `-3`, `1000000000000000`, `9007199254740991`, `0.5`, `-152.5`, `null`; and equal to `num` for each of the eight integral ones; 11 of 11 | F-993 acceptance (an integer, as the Studio shows it); finding 3 (the same bytes as before) | 11 of 11 | exact | code verification |
| T2 | a1 | unit `view_f993.rs` `t2_f993_every_step_and_count_of_the_pages_is_an_integer`: `export_view` of X1 (`valid()`), X2 (`live()`) and X4 (`{version: 1, run: 3900}`) in a copy of quick-start; every value of `data-step`, `data-last-step`, `data-snapshot`, `data-snapshots`, `data-drawn`, `data-skipped`, `data-triangles` and every "at step N" | each matches `^-?[0-9]+$`; each of the seven names found at least once over the three pages | F-993 acceptance | all | exact | code verification |
| F1 | a1, a2, a3 | e2e `export-view-f993.spec.ts` E1, X1 | every value of ADR 0823 D3 equal (`lo`, `hi`, `value` within 1e-12 relative, the rest exactly); every step and count hook integer text, page and Studio; 0 requests other than the page's own file | ADR 0823 D3 (tolerances.md, "Same discrete problem by two routes"); F-993 acceptance | 0 differ; 0 | exact | code verification |
| F2 | a1, a2, a3 | the same, E2, X2 | as F1 | as F1 | as F1 | exact | code verification |
| F3 | a1, a2, a3 | the same, E3, X3 | as F1 | as F1 | as F1 | exact | code verification |
| F4 | a1, a2, a3 | the same, E4, X4 | as F1 | as F1 | as F1 | exact | code verification |
| F5 | a1, a2, a3 | the same, E5, X5 (3D store) | as F1 | as F1 | as F1 | exact | code verification |
| F6 | a2 | the same spec, E6: X1 shown and exported in the test itself | the page's `.cv` computed `font-family`, `color`, `background-color` equal the Studio's canvas root; 0 colour literals in `export.css` | ADR 0823 E6 | equal; 0 | exact | code verification |
| N1 | a3 | the same spec, N1: the test's page with an `http:` image opened in the offline session | at least 1 request other than the page's own counted | negative control (rule 16) | 1 | exact | code verification |
| L1 | a2 | ADR 0823's spec `export-view-f980.spec.ts` and `export-view-f996.spec.ts`, unedited, in the same Playwright run as F1 to N1 | 6 passed and 4 passed (every test of the two files), 0 failed | rule 2; ADR 0823 addendum 3 L7 | pass | exact | unchanged default output |
| L2 | a1 | `cargo test --release -p rcfd-workspace --lib`; `cargo test --release -p rcfd-mcp --test export_view_f980 --test export_view_f996 --test canvas_process_f978 --test canvas_follow_f986 --test canvas_picture_f984` | 0 failed; the ignored records stay ignored | rule 2; rule 7 | pass | exact | unchanged default output |
| L3 | - | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| L4 | - | `git diff --name-only d61db7d5aaaed4d46651dc28346a9e539159c710 <head>` | only the files of D1 (view.rs and the five new files) and nothing under `crates/*/tests/golden`, no existing test, `docs/roadmap.json`, the ledger or `Canvas.tsx` | the brief (files owned); rule 3 | as stated | exact | unchanged default output |
| L5 | - | `cargo fmt -p rcfd-workspace --check`; `cargo clippy -p rcfd-workspace --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1147 docs/roadmap/proposals/1032-F-993.json`; `python scripts/process_report.py --check` | clean; pass; pass; pass; only a generated file not current | rule 7; rule 9 | pass | exact | code verification |

The e2e of the four rows F1 to N1 and L1 is one command, run once:
`npx playwright test tests/e2e/export-view-f993.spec.ts tests/e2e/export-view-f980.spec.ts tests/e2e/export-view-f996.spec.ts --project=electron`
in `apps/studio-web`. The test counts of L1 (6 and 4) are those of the two files at the base (`--list`).

### Negative controls and mutations (rule 16)

The negative control is N1. Mutations, each on a scratch copy (`git archive` of the head) with the named check, each
restored:

| Id | Mutation | Must fail |
|---|---|---|
| M1 | `step_text`'s integer branch writes `format!("{x:?}")` (`278.0`) | T1 and T2 |
| M2 | M1's patch, with `rcfd-mcp` built from the mutated copy and the new spec run against it (`RCFD_MCP_BIN`) | F1 to F5, each at the monitor's step |
| M3 | the field's `data-step` written with a trailing `.0` | T2 |

M1 is committed as `crates/rcfd-workspace/src/view_f993.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-workspace --lib --target-dir target/mutation -- f993`. Their analogues on the
base's code (`num(x)` of `data-last-step` written as `format!("{x:?}")`; the field's `data-step="{}.0"`) type-check
(`cargo check -p rcfd-workspace` on the copy of the base).

## Size

Size (agent): done; 0; 2; 0; 150000

(Expected outcome done; no further registration; two heavy runs on the shared machine, the Playwright run with the
Studio's build and package, and M2's build of `rcfd-mcp` from the mutated copy; no question for the maintainer; about
150 000 bytes read.)

## Decision rule

**done** for F-993 if T1, T2, F1 to F6, N1 and L1 to L5 hold in their registered run with no amendment, the defaults are
bit-identical (L3, L4) and M1 to M3 are each caught by a registered check; **partial** otherwise, naming the check that
missed or did not run. A missed limit is recorded with its number and held as a `*_known_miss` record (rule 2).

## Not covered

- A step that is not an integer: no store or series of the registered runs has one; the page writes it as the Studio
  would (`String(x)`).
- The process panel's own steps (F-996): indices and counts already written from integers, checked by ADR 0848's spec,
  run here unedited (L1).
- The Archivo fonts (F-994), Linux and macOS.

## Open questions for the maintainer

None. The scope is the brief's.

## Amendment 1 (2026-12-05): the format of the new test file

Written after the registered run of L5's `cargo fmt -p rcfd-workspace --check` and before the edit and the run it covers;
nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). That check missed: exit 1, one statement of
`crates/rcfd-workspace/src/view_f993.rs` (line 134, the `eprintln!` of T2, 4 + 107 columns, which rustfmt writes over four
lines). The miss stays a miss of L5 in the result. So that the branch carries formatted code, the edit is
`cargo fmt -p rcfd-workspace` (a write), whitespace only, in that file only, and then, each once:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L5a | `cargo fmt -p rcfd-workspace --check` after the edit | exit 0 | rule 7 | pass | exact | code verification |
| L5b | `git diff -w` of the edit's commit against the commit before it, and its `--stat` | no change but whitespace; one file, `view_f993.rs` | rule 2 (no test loosened) | as stated | exact | code verification |

No other row, limit, mutation or the decision rule changes; by that rule this amendment makes the outcome partial.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Release profile,
`CARGO_TARGET_DIR` `w49i-work/f993-export-page-integer-steps-scratch/target`, 8 build jobs. Commits: fde6a67d (this
registration, alone), 1b825ea2 (`step_text`, T1, T2, the spec), 942524ef (the committed mutation M1), f188973d
(amendment 1), a69a07f0 (`cargo fmt`, whitespace only), then this addendum and the proposal. CPU load (Windows
`LoadPercentage`): 79 to 88 % at `--lib`, 90 to 96 % at the named tests, 97 % at `baseline_hashes` and fmt, 100 % at
clippy, 100 % at the start and 71 % at the end of the Playwright run, 77 to 100 % at the mutations.

Deviations: the first `npm run package:dir` stopped before packaging, finding no engine in the worktree's `target/release`
(`CARGO_TARGET_DIR` was not set in its shell); it was run again with `CARGO_TARGET_DIR` set, after
`cargo build --release -p rcfd-workspace` (its `rcfd-solid-run`, which the packaging takes). That is a set-up step, not a
check; `npm run build` (with the typecheck) passed once. L5's fmt check missed (amendment 1).

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | 11 of 11 texts; the integral ones equal to `num` | 11 of 11 (`rcfd-workspace --lib` 30 passed, 0 failed) | yes |
| T2 | every hook integer text; each of 7 names found | every hook integer (same run); under M1 the counts were 10, 5, 4, 1, 7, 7, 1 hooks of the seven names and 5 facts lines | yes |
| F1 | X1: 0 differ; integers; 0 other requests | 0 values differ, 0 not integer, 0 other requests; monitor step Studio 278, page 278 | yes |
| F2 | X2 | 0, 0, 0; monitor steps 278 and 121 on both sides (442 084 bytes) | yes |
| F3 | X3 | 0, 0, 0; monitor steps 1280 and 1280 (960 865 bytes) | yes |
| F4 | X4 | 0, 0, 0; monitor steps 278 and 278 (505 630 bytes) | yes |
| F5 | X5 (3D store) | 0, 0, 0; monitor steps 1500 three times (2 822 653 bytes) | yes |
| F6 | theme equal; 0 literals | both `Archivo, "Helvetica Neue", Arial, sans-serif`, `rgb(29, 58, 95)`, `rgba(0, 0, 0, 0)`; 0 literals | yes |
| N1 | at least 1 other request counted | 1 (`http://127.0.0.1:9/f993.png`) | yes |
| L1 | the two unedited specs: 6 and 4 passed | 6 and 4 passed; the whole Playwright run 17 passed, 0 failed, 50.5 s | yes |
| L2 | 0 failed, ignored records ignored | `rcfd-workspace --lib` 30 passed; `canvas_follow_f986` 1, `canvas_picture_f984` 1, `canvas_process_f978` 1 (1 ignored), `export_view_f980` 4 (2 ignored), `export_view_f996` 2 (1 ignored) passed | yes |
| L3 | `baseline_hashes` passes | 3 passed, 1 ignored | yes |
| L4 | only the files of D1 | at a69a07f0: `export-view-f993.spec.ts`, `view.rs`, `view_f993.mutation.patch`, `view_f993.rs` and this ADR; no golden, existing test, roadmap, ledger or `Canvas.tsx` | yes |
| L5 | fmt, clippy, `docs_site`, proposal check, process report | **fmt exit 1** (`view_f993.rs` line 134, amendment 1); clippy exit 0; `docs_site`, the proposal check and the process report after this addendum, in the report | **no** |
| L5a | fmt after the edit: exit 0 | exit 0 | yes |
| L5b | whitespace only, one file | one file, 4 insertions and 1 deletion; the two texts with all whitespace removed are equal (md5 `5703d19c...`); `git diff -w` is not empty because it keeps line breaks | yes |

| Mutation | Caught by |
|---|---|
| M1 (`step_text` writes `278.0`; the committed patch, its command run on a `git archive` copy of 942524ef) | T1 (8 of 11 differ) and T2 (10 hooks and facts, e.g. `X1 data-last-step=278.0`); exit 101 |
| M2 (M1's `rcfd-mcp` against the new spec) | F1 to F5 each failed at the monitor's step (e.g. E1 "Studio 278, page 278.0"); E6 and N1 passed, as expected; the five ran though each failed |
| M3 (the field's `data-step` with `.0`) | T2 (`X1 data-step=278.0` and three more); T1 passed, as expected |

Not run: `npm test` in whole (the brief names the spec files only).

Actual size: partial; 1 further registration (amendment 1); 2 heavy runs (the Playwright run with the Studio's build,
M2's build and spec run); 0 questions; about 160 000 bytes read.

Decision by the registered rule: **partial**. Every clause of the acceptance held (T1, T2, F1 to F6, N1), the defaults are
bit-identical (L3, L4), the existing tests pass unedited (L1, L2) and M1 to M3 are caught; but L5's registered fmt check
missed and amendment 1 was needed, which the rule counts as partial.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1032, 2026-12-05, partial: export_view's page writes a monitor's last step by step_text (the digits of an integral f64, the same bytes as before), and a new spec runs ADR 0823's E1 to E6 on X1 to X5 each on its own: every value equal (78 values), every step and count integer text, 0 requests beyond the page's file, the theme equal, the request counter's negative control counted; ADR 0823's spec passed unedited; M1 to M3 caught; the registered cargo fmt check missed on the new test file and was corrected by amendment 1.

> Gap: The acceptance held in its registered run; ADR 1032's rule gives partial only because the registered cargo fmt check missed on the new test file view_f993.rs (one eprintln over the width), corrected by amendment 1 (whitespace only, fmt then clean).

The same entries are `docs/roadmap/proposals/1032-F-993.json`.

## Open questions for the maintainer (addendum)

None.
