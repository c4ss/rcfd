# ADR 0848: F-996 registration: the process panel in an exported page

Status: **REGISTERED 2026-11-28, written before any code of F-996 and before any run of its checks.** Before this text no
library, server, Studio or test code of F-996 was written and no file of the repository was changed. What was done:
reading (below), searches of the source tree, `git apply --check` of the 101 committed mutation patches on the unchanged
tree (all 101 apply), and a release build of the unchanged tree (c3cf3b0b: the binaries of `rcfd-cli`, `rcfd-runner`,
`rcfd-mcp` and `rcfd-workspace`, 1 min 27 s, CPU load 37 % before it) into the scratch target, of which `rcfd-mcp.exe`,
`rcfd.exe` and `rcfd-runner.exe` were copied to `w49i-work/f996-process-view-export-scratch/base-bin` (`rcfd-mcp.exe`
sha256 `c63d8971cd81f3f9ddffde35101778d7262d25162b5647b1dd5366e4598a56e5`) as the base build of K1. Neither is a check.
Results go in addenda at the end; nothing above them is changed afterwards. Written by Claude Opus 5.5
(`claude-opus-5-5`), as a background agent of the lead.

It answers the brief `docs/adr/briefs/f996-process-view-export.md` ([the file](briefs/f996-process-view-export.md)) and
follows [docs/process/agent-rules.md](../process/agent-rules.md), version 5. Branch `f996-process-view-export` from
c3cf3b0b, scratch `w49i-work/f996-process-view-export-scratch`. It builds on
[ADR 0823](0823-f980-registration-a-view-exported-as-one-self-contained-html-page.md) (F-980: `export_view`, the page,
its registered comparison), [ADR 0826](0826-f978-registration-the-process-view-of-a-case.md) (F-978: the kind `process`,
`process_steps`, the Studio's `ProcessPanel`; its answer 1 made this item),
[ADR 0837](0837-f273-registration-the-reason-of-a-change-on-the-canvas.md) (F-273: the reason in the process rows),
[ADR 0828](0828-f978-registration-process-view-rows-and-runner-teardowns.md) (the runner teardowns) and
[ADR 0825](0825-g22-four-layer-quiet-architecture-record.md) (G22, the four-layer quiet architecture that binds exported
pages, [studio-guardrails.md](../studio-guardrails.md) G22 and G23).

## What is asked

Roadmap item F-996 (deps F-978, F-980), the binding acceptance, read with a script:

> Every limit not stated here is registered in the ADR before the run. export_view draws a process panel as the list of the case's steps with the values the open Studio shows for them (the registered comparison of ADR 0823), instead of refusing it; every other default unchanged.

Clauses: **a1** `export_view` draws a process panel as the list of the case's steps, instead of refusing it; **a2** with
the values the open Studio shows for them, by the registered comparison of ADR 0823 extended to the process panel;
**a3** every other default unchanged. From the brief: **a4** the page still makes no request beyond its own file.

## What was read

`AGENTS.md`, the rules (version 5) and the brief, whole; [ADR 0823](0823-f980-registration-a-view-exported-as-one-self-contained-html-page.md)
and [ADR 0826](0826-f978-registration-the-process-view-of-a-case.md) whole; of
[ADR 0837](0837-f273-registration-the-reason-of-a-change-on-the-canvas.md) the design (D1 to D5); of
[ADR 0825](0825-g22-four-layer-quiet-architecture-record.md) the context, the direction and the four layers; of
`crates/rcfd-workspace/src/view.rs` the constants, `export_view`, `page_of`, `panel_html`, `num`, `js_json`,
`fmt_glance`, `page_references`, `page_quiet_violations`, the F-978 part (`time_key` to `process_steps`) and the unit tests
from `r3_f980_...` to the end; of `crates/rcfd-workspace/src/feed.rs` `short` and `journal_text`; of
`crates/rcfd-mcp/src/project.rs` the entries of `read_view` and `export_view` and the dispatch of `export_view`; of
`crates/rcfd-mcp/tests/export_view_f980.rs` its head (to `ok`), of `canvas_process_f978.rs` its head and B2, B3 and the
asserts (lines 1 to 31, 200 to 266); `apps/studio-web/src/renderer/canvas/Canvas.tsx` lines 1 to 200 (`ProcessPanel`,
`stepFacts`, `stepPid`); `whyOf` and `MAX_REASON` of `src/renderer/project/activity.ts`; `ProcessStep` and
`CanvasProcess` of `src/shared/project.ts`; `tests/e2e/export-view-f980.spec.ts` and `tests/e2e/canvas-f978.spec.ts`
whole; `endProjectRunner` of `tests/support/runner.ts`; the quick-start example's cases, runs, and the run records of
`r-20261028T152641-f8c2` (`run.json`, `status.json`, `events.jsonl`); the rows of
[tolerances.md](../process/tolerances.md); `sec_r` of `scripts/process_report.py`. Bytes read: about 250 000.

## Findings of the reading (before any code)

1. **Where export_view refuses a process panel today:** `crates/rcfd-workspace/src/view.rs` lines 1691 to 1702 (in
   `Workspace::export_view`): after `view_errors`, each panel of kind `process` adds the error at `panels[<i>].kind`,
   "'process' is shown in the open Studio only: the exported page does not draw it (ADR 0826 Q1)", and the view is
   refused (1003) before anything is written. `panel_html` (line 1854) has no arm for `process`; its last arm (line 2217)
   would fail with -32000.
2. **What the open Studio's process view shows**, per step (`ProcessPanel`, `Canvas.tsx` lines 123 to 176), from
   `read_view`'s `process[k]` (`process_steps`, view.rs line 2631): the list `ol.cv-process` with `data-steps` (the
   steps given) and `data-steps-total`; one `li.cv-step` per step with `data-step` (i), `data-step-kind` (step),
   `data-phase`, `data-source`, `data-seq`, `data-run`, `data-t` (each absent where the step has none); a button whose
   text is `<phase> <text>` (`text` the engine's: for a journal line the feed's text,
   `<who> by <actor>: <what>; why: <reason>`, `feed.rs` line 256); for a journal step one `p.cv-change`
   (ADR 0837 D4): `by <client> (pid N); ` where the actor has a client, then `why: <whyOf(reason).text>`, with
   `data-actor`, `data-pid`, `data-why` (`given` or `none`) and `data-reason-cut` (`true` when cut); for a run step that
   is not a state step and has a reason or an actor client, a `p.cv-change` of `by <client>` and ` : <reason>`; then one
   `p.cv-step-fact` per fact of `stepFacts` (line 104): per change `<path>: <JSON.stringify(old ?? null)> to
   <JSON.stringify(new ?? null)>`, a state step's reason, per `last` entry `<series> <String(value)> at step <step>`,
   and `fields <f1, f2, ...> at the last of <snapshots> snapshots`. `whyOf` (activity.ts line 82): not a string or blank
   after `trim()` gives `not given`; else the reason, cut after `MAX_REASON` = 500 code points with `…` added.
3. **G22 binds the exported page** (ADR 0825; G23: "Both the live canvas and exported HTML pages obey G22's four-layer
   quiet architecture"), and `page_quiet_violations` (view.rs line 2316) is its check: no visible `<p>` outside
   `.cv-change` and alerts, no `fnv64:`, `runs/r-`, JSON actor, ISO time, six-decimal float, `; ` or a closing `.` in
   visible text. The Studio's step texts break it: a journal step's text holds `; why: <reason>` (uncut) and the actor
   with its pid, a fact holds full round-trip floats, and the facts are visible `<p>`. So the page cannot show those
   texts at rest; G22 Layer 1 puts them in the collapsed audit layer (`<details class="xv-audit">`) and `data-*`, as
   F-980's panels keep their exact values in `data-*` (D2, Q1).
4. **An existing test asserts the refusal F-996 removes:** `crates/rcfd-mcp/tests/canvas_process_f978.rs` B2 (the
   assertion at lines 253 to 256, in `b1_b2_b3_the_process_of_a_case_built_through_the_binary` and in the ignored
   `b1_b2_b3_under_the_load_of_arm_h_adr0836`) expects `export_view` of the process view to be refused at
   `panels[0].kind`. After this item that assertion fails. It is not a golden (rule 3) and not a file this item owns; it
   is not edited here (rule 2), its failure is registered in L1 as the only expected failure, and its edit is the lead's
   (Q2). No other test, golden or Studio spec names the refusal (searched: the text of the reason, `ADR 0826 Q1`).
5. **`export_view`'s description and schema do not mention the refusal** (`project.rs` lines 548 to 562, pinned by
   `tests/golden/tools_list_project_f270.json`), so `project.rs` is not changed: the tool list, its goldens and the
   capability inventory stay as they are.
6. **The registered cases need a failed step without a runner.** No example run has failed. A run record set written by
   the test (D3, P2) gives a failed state step through the same reading code as any run; no runner is started by the
   new tests, so ADR 0828's teardown is called only as a guard in the e2e's `afterAll` (`endProjectRunner`).

## Design

### D1. export_view draws the process panel (view.rs, `export_view`)

The block of finding 1 (lines 1691 to 1702) is removed: a valid view with process panels is drawn. `view_errors` is
unchanged, so an invalid process panel is still refused at its key (R6). `page_of` passes the panel's index to
`panel_html` (as it does now), which gains the arm `process` (D2). Nothing else in `export_view` or `page_of` changes.

### D2. The panel (view.rs, `panel_html`, additive)

For panel `p` of kind `process` with case `C`: `steps = self.process_steps(C)` (the function `read_view` gives the
Studio). The panel's glance:

```
<ol class="cv-process" data-steps="<steps given>" data-steps-total="<steps_total>">
  <li class="cv-step" data-step data-step-kind data-phase data-source [data-seq] [data-run] [data-t]>
    <span class="cv-step-phase">PHASE</span>[ <span class="xv-step-label">LABEL</span>]
    <details class="xv-audit xv-step-audit"><summary aria-label="Step details">i</summary>
      <p class="cv-step-text">PHASE TEXT</p>
      [the Studio's p.cv-change, its attributes and text]
      [one p.cv-step-fact per fact, in the Studio's order]
    </details>
  </li> ...
</ol>
```

(`i` above stands for the information sign the panels of F-980 use.) The `li` attributes are written as the Studio
writes them: `data-seq` the integer, `data-t` the string, each left out where the step has none. LABEL, the visible word
beside the phase: for a `state` step its `to`; `warning` for a warning, `stopped` for a stop, `residuals` for the
residuals step; none otherwise. The texts in the step's `<details>` are the Studio's, character for character: the
pick text `<phase> <text>`; the change line by finding 2 (`why` of D2b); the facts of `stepFacts`, each number by
`num` (JavaScript's `String`, ADR 0823 amendment 4), each `JSON.stringify` by `js_json`, a null value `null`. The
panel's sources (G17): the case file; `.rcfd/edits.jsonl` when a step is from the journal; for each run of a run step
`runs/<r>/events.jsonl`, and `runs/<r>/residuals.jsonl` when it has a residuals step, `runs/<r>/fields/store.rts` when it
has a results step. Its audit facts: `The process of <case>: <n> of <steps_total> steps.`

**D2b. `why(reason)`** in Rust, as ADR 0837 D2 and `whyOf`: not a string, or empty after removing leading and trailing
white space (the characters JavaScript's `trim` removes: tab, line tabulation, form feed, the space separators of
Unicode category Zs, U+FEFF, line feed, carriage return, U+2028, U+2029), gives `not given`, given false; else, counted
in `chars()` (code points), at most 500 gives the reason, more gives the first 500 and `…`, cut true.

No style is added: `canvas.css` (carried by the page) already has the list's rules from F-978, and `export.css` the
audit layer's. The Studio's renderer is not changed.

### D3. The registered set and the comparison

The **f996 project**: a copy of `example-projects/quick-start`, prepared by each test (the binary and the e2e alike):

1. `cases/quiet-cavity.toml`, a file copy of `cases/cavity-re100.toml` written by the test (no journal line, no run).
2. Through the MCP tools, the test as client: `edit_case` of `cases/cavity-re100.toml` `physics.nu` to 0.02 with the
   reason `F-996: set-up`; `edit_case` of it `solver.max_iterations` to 400 with no reason; `refine_case_mesh` of it,
   factor 2, with the reason `F-996: mesh`. Its run `r-20261028T152641-f8c2` is the example's.
3. `cases/failed-cavity.toml`, a file copy of `cases/cavity-re100.toml`, and the run folder
   `runs/r-20261128T120000-fa11`, a copy of `r-20261028T152641-f8c2` with: in `run.json` `id` the new id and `case`
   `cases/failed-cavity.toml`; in `status.json` `state` `failed`; `events.jsonl` the first four lines of f8c2's (state
   to queued, estimate, launched, state to running), then a warning `{"kind": "warning", "event": "warning", "message":
   "the residual of p rose for 20 steps", "t": "2026-10-28T15:26:42.500000000Z"}`, a stop `{"kind": "stop", "event":
   "stop", "reason": "diverged", "t": "2026-10-28T15:26:42.600000000Z"}` and a state `{"kind": "state", "event":
   "state", "from": "running", "to": "failed", "state": "failed", "reason": "diverged: the residual of p rose above
   1e+10", "t": "2026-10-28T15:26:42.700000000Z"}`. Then, through the tools, `edit_case` of
   `cases/failed-cavity.toml` `physics.nu` to 0.005 with a reason of 600 code points: `F-996: a long reason é ` (22
   code points) repeated until 600 code points (cut at 600).

The registered views, each `{version: 1, title: "Process", panels}`:

| Id | panels | what it holds |
|---|---|---|
| V0 | `[{kind: process, case: cases/quiet-cavity.toml}]` | a case with no steps |
| V1 | `[{kind: process, case: cases/cavity-re100.toml, title: "Cavity"}]` | changed steps (two set-ups, one with no reason, a mesh) and a finished run |
| V2 | `[{kind: process, case: cases/failed-cavity.toml}]` | a failed step, a warning, a stop, a reason cut at 500 |
| V3 | the three panels of V0, V1 and V2 in one view, `layout {columns: 3}` | panel indices |

**The comparison** (ADR 0823 D3 extended): for each process panel, the page's value against the open Studio's value of
the same panel of the same view: kind and title; `data-steps`, `data-steps-total`; per step, in order: `data-step`,
`data-step-kind`, `data-phase`, `data-source`, `data-seq`, `data-run`, `data-t` (absent as absent), the pick text
(Studio: the button's text; page: `.cv-step-text`), the change line's text and its `data-actor`, `data-pid`, `data-why`
and `data-reason-cut` (absent as absent, and no line as no line), the facts' texts in order. Limit: every value equal as
text, exactly (ADR 0823 D3: "counts, ids, paths and text exactly"; the numbers in these texts are the Studio's own text
of a number, which `num` writes by ADR 0823 amendment 4). Estimate: equal.

## Checks (rule 14)

Release profile. New: unit tests in `crates/rcfd-workspace/src/view.rs`; `crates/rcfd-mcp/tests/export_view_f996.rs`
(the binary); `apps/studio-web/tests/e2e/export-view-f996.spec.ts` (the Studio). The CPU load is recorded with each
timed run.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| U1 | a2 | unit: `why` of 7 reasons: none; `42` (not a string); `"   "`; `"x"`; 500 code points with an `é`; 501 code points; 600 code points | `not given` (given false) three times; `x`; the 500 whole, not cut; the first 500 and `…`, cut, twice | ADR 0837 D2 (`whyOf`, `MAX_REASON` 500) | 7 of 7 | exact | code verification |
| U2 | a1, a4 | unit: the quick-start copy after one `edit_case` of `cases/cavity-re100.toml` with a reason, through `Workspace::call`; `export_view` of `{panels: [process of it]}` | exported; one `ol.cv-process` whose `data-steps` and `data-steps-total` equal `process_steps`' counts, its `li` in order with `data-seq` the journal steps' seq; `page_references` empty; `page_quiet_violations` empty | F-996 acceptance; ADR 0823 R3; G22 Layer 2 | as stated | exact | code verification |
| R1 | a1 | binary, the f996 project: `export_view {view: Vk}` for V0 to V3 | each `{exported: true}`, the file has one `.cv-panel` per panel and one `ol.cv-process` per process panel, its `data-steps` equal to the length of `read_view`'s `process[k].steps` after `show_view` of the same view to a `--canvas` process (V0: 0); one `view_exported` journal line per export; 4 of 4 | F-996 acceptance ("instead of refusing it"); ADR 0823 D1 | 4 of 4 | exact | code verification |
| R2 | a2 | binary: each step of each process panel of V1 to V3 against `read_view`'s steps, by the Studio's rules of finding 2 written again in the test from `Canvas.tsx` and `activity.ts` (not from the engine) | the hooks and texts of D3 equal as text, but numbers inside texts, which are compared as numbers (equal `f64`) and, where integral below 1e21, written with no `.` and no `e`; V2's long reason cut to 500 code points and `…` with `data-reason-cut` `true`; V2's failed state step with its reason as a fact; every step | D3; ADR 0837 D2, D4; ADR 0823 amendment 4 | equal | exact | code verification |
| R3 | a4 | binary: the pages of V0 to V3 | `page_references` empty; the CSP meta of ADR 0823 D2; 4 of 4 | F-980 acceptance ("no network fetch"); ADR 0823 R3 | 4 of 4 | exact | code verification |
| G1 | a3 | binary: the pages of V0 to V3 | `page_quiet_violations` empty; 4 of 4 | G22 Layer 2 (ADR 0825; studio-guardrails G22, G23) | 4 of 4 | exact | code verification |
| R4 | a2 | binary: provenance of the process panels of V0 to V3 | every file of each panel's `data-sources` exists and its hash in `data-hashes` equals `hash_project_file`'s; the sources are those of D2 | G17; ADR 0823 R4 | all | exact | code verification |
| R6 | a3 | binary, negative controls: `export_view` of `{panels: [{kind: process}]}` and of `{panels: [{kind: process, case: cases/nope.toml}]}` | 1003 at `panels[0].case` each; no `exports/` file and the journal byte-identical after each; 2 of 2 | ADR 0826 V8; ADR 0823 R6 | 2 of 2 | exact | code verification |
| K1 | a3 | the f980 project (ADR 0823 D3): `export_view {view: Xn, out: exports/xn.html}` for X1 to X5 through the base build's `rcfd-mcp` (base-bin, c3cf3b0b) and through the branch's, each in a fresh copy, by a scratch script | the two files of each Xn byte-identical once the head's `<p class="xv-note">...</p>` (the export time and the actor's pid) is replaced by one fixed text in both; 5 of 5 | rule 3; F-996 acceptance ("every other default unchanged"); tolerances.md "Bit-identity of default output" | 5 of 5 | exact | unchanged default output |
| E1 | a2, a4 | e2e: the packaged Studio with the f996 project open, the test as MCP client (`rcfd-mcp --project`) prepares it (D3), `show_view` of V0, waits until each process panel's `ol.cv-process` has `data-steps` and as many `li` as `read_view` gives, reads the Studio's values; `export_view {}`; the file opened in a new window of the Studio's Electron in its own session with every request other than the page's own `file:` URL cancelled and counted (as ADR 0823 E1) | every value of D3 equal; 0 requests other than the page's own | D3; ADR 0823 E1 | equal; 0 | exact | code verification |
| E2 | a2, a4 | e2e: the same for V1 | as E1 | as E1 | as E1 | exact | code verification |
| E3 | a2, a4 | e2e: the same for V2 | as E1 | as E1 | as E1 | exact | code verification |
| E4 | a2, a4 | e2e: the same for V3 | as E1 | as E1 | as E1 | exact | code verification |
| P1 | a1 | e2e: a PNG of V1's page at 1440 by 900, written by the spec into `test-results`, looked at by the agent | recorded: what it shows, and whether any visible text is of a kind G22 Layer 2 bans | G22 Layer 4 (studio-guardrails G13, G22) | recorded | - | code verification |
| L1 | a3 | unedited existing tests, release: `rcfd-workspace --lib`, `rcfd-mcp --lib`; `export_view_f980`, `canvas_view_f976`, `canvas_layout_f977`, `canvas_live_f979`, `feed_f273`, `project_list_f270`; `canvas_process_f978` | pass; `canvas_process_f978` failing only at B2's assertion (finding 4), every assertion before it holding | rule 3; rule 7 | as stated | exact | unchanged default output |
| L2 | a3 | `npm ci`, then `npm test` in `apps/studio-web` once, every spec unedited but the new one, against the branch's binaries (`RCFD_BIN` the scratch target's release folder) | pass, but main's 7 registered skips | rule 7; G13 | pass | exact | unchanged default output |
| L3 | a3 | `git apply --check` of every committed `*.mutation.patch` at the final commit | 101 of 101 apply, as on c3cf3b0b | rule 16 (the push applies them) | 101 of 101 | exact | code verification |
| L4 | - | `cargo fmt -p rcfd-workspace -p rcfd-mcp --check` (else `rustfmt --check` of the files touched); `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check`; `python scripts/process_report.py --check` | clean; pass; pass; pass; only a generated file not current | rule 7; rule 9 | pass | exact | code verification |

No shared solver file is touched, so `baseline_hashes` is not run. `project.rs` is not changed (finding 5).

### Negative controls and mutations (rule 16)

The controls are R6 (two refusals, nothing written), G1's and R3's own controls (the unit tests of F-980 that the
checkers find a banned text and a reference) and the counted requests of E1 to E4. Mutations, each on a scratch copy of
the final commit (`git archive`), with the named test only, each restored afterwards:

| Id | Mutation | Must fail |
|---|---|---|
| M1 | the page writes the steps in reverse order | R2 |
| M2 | `why` cuts after 499 code points | U1, R2 |
| M3 | the refusal of finding 1 restored | R1 |
| M4 | a state step's reason left out of its facts | R2 (V2's failed step) |
| M5 | a fact's number written with `serde_json`'s text (`121.0`) instead of `num` | R2 |
| M6 | a `<link rel="stylesheet" href="https://example.org/x.css">` written in the process panel | R3 |

M1 is committed as `crates/rcfd-mcp/tests/export_view_f996.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --test export_view_f996 --target-dir target/mutation`.

## Size

Size (agent): done; 0; 2; 2; 250000

(Expected done; no further registration; two heavy runs on the shared machine, the whole `npm test` and the build of the
scratch copy for the mutations; two questions, Q1 and Q2; about 250 000 bytes read.)

## Decision rule

**done** if U1, U2, R1 to R4, R6, G1, K1, E1 to E4, L1 to L4 hold, P1 is recorded, and M1 to M6 are each caught, with
B2 of `canvas_process_f978` as the only failure of an existing test (L1); **partial** otherwise, naming the check that
missed or did not run. A missed limit is recorded with its number and held as a `*_known_miss` record (rule 2).

## Not covered

- Opening a step's view from the page: the page has no script (ADR 0823 D2), so a step does not open the view of its
  state as the Studio's does (ADR 0826 D4); the page lists the steps only.
- The Studio's own process panel and G22: the Studio shows the texts of finding 2 at rest; bringing it to G22 is the
  follow-up of ADR 0825 (`gui-quiet-four-layers`), not this item.
- A process of more than `MAX_STEPS` steps (the page writes the steps `process_steps` gives, as the Studio does), a run
  of a case running while it is exported (the page is a picture of the time of the export), a failure written by the
  solver rather than by the test's records (P2's records are read by the same code), Linux and macOS.

## Open questions for the maintainer

- **Q1. Where the page puts a step's texts (scope).** (a) at rest the phase and a one-word label; the Studio's pick text,
  change line (actor, pid, reason) and facts in the step's collapsed `<details class="xv-audit">`, equal to the Studio's
  (D2); (b) all of them visible, as the open Studio shows them today, which breaks G22 in the page (finding 3); (c) the
  reason visible beside the phase, the rest collapsed, which breaks G22 for a reason with `; ` or a closing `.`.
  Recommendation: (a), since G22 binds exported pages and the values are kept whole; taken on the maintainer's standing
  instruction of 2026-11-11 (take the recommendation).
- **Q2. B2 of `canvas_process_f978` (finding 4).** It asserts the refusal this item removes, in the default test and in
  the ignored record of ADR 0836. (a) the lead replaces that one assertion, in both functions, by one that `export_view`
  of the process view answers `exported: true` and the page holds one `ol.cv-process`, at the merge, with the diff in
  the ledger; (b) B2 is left failing as a record. Recommendation: (a). It is an edit of an existing test, so it is the
  lead's (rule 2), and it is not made here.

## Amendment 1 (2026-11-28): the set-up of R4's journal hash and of R2's numbers

Written after the code was written and compiled, and before its commit and before any run of a check; nothing above is
changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Two defects of the binary test's set-up, found by reading it:

1. **R4, the journal.** The page hashes `.rcfd/edits.jsonl` as it reads it to build the page; `export_view` then appends
   its own `view_exported` line (ADR 0823 D1), so `hash_project_file` of the journal after the export cannot give the
   page's hash. R4 checks the journal's listed hash against `fnv64` (`rcfd_project::records::hash_bytes`) of the
   journal's bytes without its last line (the export's own), read by the test; every other source against
   `hash_project_file`, as registered.
2. **R2, the numbers inside texts.** The rule "integral below 1e21, written with no `.` and no `e`" is for the numbers the
   Studio writes with `String` (the facts of `last` and of `changes`); a text from the records, such as V2's state reason
   `... above 1e+10`, is compared as text. So a fact agrees when it equals the test's text exactly, or else word for
   word with the registered number rule. The test's check that V2's reason is cut counts the code points after `why: `
   (501, the last `…`), not the whole line, which begins with the actor.

No limit, source, view, mutation or the decision rule changes.

## Amendment 2 (2026-11-28): the long reason written by hand

Written after the first run of `export_view_f996` and before any corrected run; nothing above is changed. Written by
Claude Opus 5.5 (`claude-opus-5-5`).

The first run of `r1_r2_r3_g1_r4_the_process_pages_of_the_registered_set` stopped in the set-up, at the test's own
`edit_case` of `cases/failed-cavity.toml` with the reason of 600 code points: the tools refuse a reason of more than 500
characters (-32602, "reason: at most 500 characters (this one has 600)", `journal::reason_arg`, ADR 0188 J4), so item 3
of D3 cannot be made through the tools. Nothing of R1 to R4 or G1 was measured; R6 (`r6_invalid_process_panels_write_nothing`)
held 2 of 2 in the same run. A defect of the set-up, not of the page. That test stays as an ignored record, its code
unchanged.

The corrected item 3: through the tools, `edit_case` of `cases/failed-cavity.toml` `physics.nu` to 0.005 with the
reason `F-996: failed set-up`; then the test appends to `.rcfd/edits.jsonl` one line written by hand, as
[ADR 0837](0837-f273-registration-the-reason-of-a-change-on-the-canvas.md) R1 did: `{"kind": "edit", "t": <the t of the
journal's last line>, "seq": <its seq + 1>, "path": "cases/failed-cavity.toml", "who": "edit_case", "actor": {"client":
"mcp", "instance": {"pid": 4242, "started": "2026-11-28T00:00:00Z"}}, "changes": [{"path": "physics.nu", "old": 0.005,
"new": 0.004}], "reason": <the 600 code points of D3>}`. The feed reads its reason whole (`feed::journal_entry`), so the
step's reason has 600 code points and the Studio cuts it to 500 (ADR 0837 D2). The corrected binary test is
`r1_r2_r3_g1_r4_a2_the_process_pages_of_the_registered_set`; the e2e spec, not yet run, prepares the project the same way.
(D3 says the repeated text has 22 code points; it has 23, `F-996: a long reason é ` with its last space. The 600 code
points are the same in every test.) No row, limit, source, view, mutation or the decision rule changes.

## Amendment 3 (2026-11-28): a type of the binary test named for clippy

Written after the first run of L4's clippy and before the corrected run; nothing above is changed. Written by Claude
Opus 5.5 (`claude-opus-5-5`).

The first run of `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` (CPU 91 %) failed with one
error, `clippy::type_complexity` at `crates/rcfd-mcp/tests/export_view_f996.rs` line 189 (the field `change` of the test's
`Row`, `Option<(Vec<(&'static str, Option<String>)>, String)>`): a defect of this work's new test, not of the page. The
correction names the type `Attrs = Vec<(&'static str, Option<String>)>` and uses it for `attrs` and `change`; no
expression, value or assertion of the test changes, so the test's registered run (amendment 2) is not made again and its
results stand. Clippy is then run once more, as L4 registers it, and L4 is decided by that run; the first run is recorded
as a miss in the addendum. No row, limit, source, mutation or the decision rule changes.

## Addendum 1: results (2026-11-28)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Release profile,
`CARGO_TARGET_DIR` `w49i-work/f996-process-view-export-scratch/target`, 8 build jobs; the mutations in
`mut-copy/target/mutation`. Commits: 202e028d (this registration, alone), e7046e95 (amendment 1), 6e563269 (the code
and the tests), 3d1196ce and its test commit (amendment 2), ddc68311 (the committed mutation), 86e0aa33 and 41432cef
(amendment 3 and its type), then this addendum and the proposal. Logs: `f996-binary*.log`, `l1-named*.log`, `k1.log`,
`mut.log`, `mut-logs/`, `clippy*.log`, `npm-test.log` in the scratch folder.

Deviations: `cargo fmt` (a write) before the code commit; the first `rcfd-workspace --lib` run was followed at once by a
second, made by the same command only to count its passing lines (22 of 22 passed); the registered result is the
first. Cargo stopped L1's run after `canvas_process_f978` failed, so the four files after it ran in a second command,
their first run. Three set-up defects were corrected by amendments 1 to 3 before their corrected runs.

| Id | Limit | Measured | Met |
|---|---|---|---|
| U1 | 7 of 7 | 7 of 7 (CPU 54 %) | yes |
| U2 | as stated | 1 list, its counts, 6 of 6 items, journal seq [1] against [1], no reference, no quiet violation | yes |
| R1 | 4 of 4 | 4 of 4: V0 19 739 bytes, data-steps [0]; V1 24 945, [8]; V2 26 271, [9]; V3 32 741, [0, 8, 9]; each equal to `read_view`, one `view_exported` line each (CPU 57 %) | yes |
| R2 | every step equal | 6 of 6 panels, 0 differences; V2's reason cut to 500 code points with `…` and its failed state's reason seen | yes |
| R3 | 4 of 4 | 4 of 4, no reference, the CSP | yes |
| G1 | 4 of 4 | 4 of 4, no quiet violation | yes |
| R4 | all | 6 of 6 panels, 1 or 5 sources each, every hash equal | yes |
| R6 | 2 of 2 | 2 of 2: 1003 at `panels[0].case`, nothing written | yes |
| K1 | 5 of 5 | 5 of 5 byte-identical after the note (272 163, 441 922, 960 703, 505 468 and 2 822 491 bytes; CPU 57 %) | yes |
| E1 | equal; 0 | 2 values, 0 differ; 0 other requests | yes |
| E2 | equal; 0 | 34 values, 0 differ; 0 other requests | yes |
| E3 | equal; 0 | 38 values, 0 differ; 0 other requests | yes |
| E4 | equal; 0 | 74 values, 0 differ; 0 other requests | yes |
| P1 | recorded | **not recorded**: the screenshot of the hidden window timed out after 30 s, no PNG | **no** |
| L1 | pass, `canvas_process_f978` failing only at B2 | `rcfd-workspace --lib` **21 passed, 1 failed**: `l1_f977_the_layouts_of_the_example_runs` at its fixture's `std::fs::copy(...).unwrap()` (view.rs line 2906, the copy of an example file refused; the error text was not kept by the output filter; cause not found); `rcfd-mcp --lib` 18 passed (1 ignored); `canvas_layout_f977` 1, `canvas_live_f979` 2, `canvas_view_f976` 4, `export_view_f980` 4 (2 ignored), `feed_f273` 3, `project_list_f270` 1 passed; `canvas_process_f978` failed only at B2's assertion (line 253), B1 held (10 steps, seq 1 to 5, 10 of 10 views), the page exported (26 114 bytes) | **no** (the `--lib` failure) |
| L2 | pass but 7 skips | **695 passed, 55 failed, 7 skipped, 168 did not run**, 15.8 min, CPU 62 % at the start, 51 % at the end. Defective set-up: `RCFD_BIN` was set to the release folder, which `package:dir` reads as a folder but `tests/support/rcfd.ts` takes as the path of `rcfd.exe`; a folder exists, so the specs that spawn `rcfd` failed at once (e.g. `capabilities.spec.ts:175`, `settings-schema.spec.ts:223`). This work's spec and F-980's spec passed in it | **no (not decided)** |
| L3 | 101 of 101 | 102 of 102 apply (the 101 and this work's patch) | yes |
| L4 | clean; pass | fmt clean; clippy's first run 1 error (amendment 3), its corrected run clean; `docs_site`, the proposal check and the process report in the report | yes (with the report) |

| Mutation | Caught by |
|---|---|
| M1 (committed, `export_view_f996.mutation.patch`) | R2 (steps out of order, line 683 of the copy) |
| M2 (cut after 499) | U1 (3 of 7 missed) and R2 |
| M3 (the refusal restored) | R1 (1003 at `panels[0].kind`, the test's `ok`, line 75) |
| M4 (a state reason left out) | R2 |
| M5 (`121.0`) | R2 |
| M6 (a link in the panel) | R3 (`<link`, `https:`, `href=`) |

Not run: `baseline_hashes` (no solver file); a corrected `npm test` (one registered run; its correction is a new
amendment's, `RCFD_BIN` the path of `rcfd.exe` and the release folder through `CARGO_TARGET_DIR`).

Actual size: partial; 3 further registrations (amendments 1 to 3); 2 heavy runs (`npm test`, the copy's build); 2
questions; about 260 000 bytes read.

Decision by the registered rule: **partial**: every check of the acceptance held (R1 to R4, R6, G1, K1, E1 to E4) and
M1 to M6 were caught, but L2 did not decide (its set-up), P1 was not recorded and L1 had one failure beyond B2.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0848, 2026-11-28, partial: export_view draws a process panel (the case's steps with the Studio's hooks, the phase at rest, the Studio's texts in a collapsed audit layer) instead of refusing it; the e2e held every value against the open Studio on V0 to V3 (2, 34, 38, 74 values, 0 differ, 0 requests), the pages of X1 to X5 are byte-identical to the base build's, and M1 to M6 were caught; the one npm test run was defective (RCFD_BIN set to a folder) and P1's PNG was not written.

> Gap: Missing: a passing npm test of the Studio with this work (its one run had RCFD_BIN set to the release folder, which tests/support/rcfd.ts takes as the rcfd.exe path, so the specs that spawn rcfd failed at once); P1, the PNG of V1's page (the screenshot of the hidden window timed out); a clean rcfd-workspace --lib run (l1_f977's fixture copy refused by the OS once). canvas_process_f978's B2 asserts the removed refusal (Q2).

The same entries are `docs/roadmap/proposals/0848-F-996.json`.

## Open questions for the maintainer (addendum)

Q1 and Q2 above stand; Q1 taken (a). Q2 is the lead's: B2 of `canvas_process_f978` fails until its assertion is
replaced (recommendation (a)).

## Amendment 4 (2026-11-28): the lead's answers, B2 of canvas_process_f978, the corrected npm test and P1's capture

Written after addendum 1 and before any edit or run it covers; nothing above is changed. Written by Claude Opus 5.5
(`claude-opus-5-5`), as a background agent of the lead. The lead's answers of 2026-11-28, taken on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always): `RCFD_BIN` is the path of `rcfd.exe` itself
(the folder was the lead's error in the brief's notes); Q1 (a); Q2 (a), and this work now owns B2 of
`crates/rcfd-mcp/tests/canvas_process_f978.rs`.

1. **B2.** In `b1_b2_b3_the_process_of_a_case_built_from_new_to_a_finished_run` (lines 205 to 213 and 253 to 256 at
   fb7b10bf; the ignored record of ADR 0836, `b1_b2_b3_under_the_load_of_arm_h_adr0836`, calls that function, so the one
   edit covers both), the refusal assertion is replaced by B2': `export_view` of the process view answers
   `exported: true` and the page at its `path` holds exactly one `<ol class="cv-process"`. Nothing else in the file
   changes; the file's header line for B2 says the same.
2. **P1's capture.** Playwright's screenshot of the hidden window timed out (addendum 1). In E2 only, after the page's
   values are read, the main process shows the page's window without focus (`showInactive`), waits 500 ms, captures it
   with `webContents.capturePage()` and hands the PNG to the test, which writes it as `f996-v1.png` in the test's output
   folder; a failure is logged, not thrown, as before. Nothing else in the spec changes.
3. **The runs**, each once, CPU load recorded:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B2' | `cargo test --release -p rcfd-mcp --test canvas_process_f978` (its default test; the ADR 0836 record stays ignored and is not run) | pass: B1 and B3 as ADR 0826 registers them, B2' as above | F-996 acceptance; Q2 (a) | pass | exact | code verification |
| L1' | `cargo test --release -p rcfd-workspace --lib`, once, its whole output kept | 22 passed; a refused file copy is recorded as it comes out, not run again | rule 7 | pass | exact | unchanged default output |
| L2' | `npm test` in `apps/studio-web` once, `RCFD_BIN` the path of the scratch target's `release\rcfd.exe`, `CARGO_TARGET_DIR` the scratch target (E1 to E4 of this work run in it again) | pass, but main's 7 registered skips; E1 to E4 as registered | rule 7; G13 | pass | exact | unchanged default output |
| P1' | the PNG of item 2, looked at by the agent | recorded: what it shows, and any visible text of a kind G22 Layer 2 bans | G22 Layer 4 | recorded | - | code verification |
| L3' | `git apply --check` of every committed `*.mutation.patch` | 102 of 102 | rule 16 | 102 of 102 | exact | code verification |
| L4' | `cargo fmt -p rcfd-mcp --check`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; `docs_site`; the proposal check; the process report | clean; pass; only a generated file not current | rule 7; rule 9 | pass | exact | code verification |
| M3' | M3 (the refusal restored) on the scratch copy with this amendment's `canvas_process_f978.rs` | fails B2' | rule 16 | caught | exact | code verification |

Decision rule, replacing the registration's for this item: **done** if U1, U2, R1 to R4, R6, G1, K1 (addendum 1),
E1 to E4 (in L2'), B2', L1', L2', L3', L4' hold, P1' is recorded, and M1 to M6 (addendum 1) and M3' are each caught;
**partial** otherwise, naming the check that missed. No earlier limit, source or result changes.

## Amendment 5 (2026-11-28): M3' set-up

Written after M3''s first run and before its corrected run; nothing above is changed. M3' as amendment 4 registered it
ran once on the scratch copy (`cargo test --release -p rcfd-mcp --test canvas_process_f978 --target-dir target/mutation`,
exit 101) and did not decide: the test stopped in `common::binaries()` (`crates/rcfd-mcp/tests/common/mod.rs` line 147)
because `target/mutation/release/rcfd.exe` was missing, before B1 or B2' ran. That run is recorded as not deciding, not as
caught. The corrected M3': on the same scratch copy with the same mutation applied, first
`cargo build --release -p rcfd-cli -p rcfd-runner --target-dir target/mutation`, then the same test command once, after
L2' has ended; the copy's `view.rs` is restored after it. Its limit is unchanged: it fails B2'. Also recorded: the rules,
AGENTS.md and the brief were read again in full after the conversation's summary only after amendment 4 and its edits
were committed, not before them; nothing in amendment 4 conflicts with them.

## Addendum 2 (2026-11-28): results of amendments 4 and 5

Each run below was made once; nothing above is changed. Scratch logs are in the brief's scratch folder.

| Check | Limit | Measured | Met |
|---|---|---|---|
| B2' | pass | 1 passed, 1 ignored; B1 10 steps, journal seq 1 to 5; B2' exported (26 114 bytes), one process list; B3 held | met |
| L1' | 22 passed | 22 passed, 0 failed | met |
| L2' | pass, but main's 7 skips | 885 passed, 3 failed, 7 skipped, 30 did not run (13.7 min; CPU 64 % at start, 54 % at end); E1 to E4 passed | missed |
| P1' | recorded | the PNG of V1's page was written (`f996-v1.png`, 1424 by 820): the title, the case, each step's phase and label, a collapsed audit marker per step; no visible text of a kind G22 Layer 2 bans | recorded |
| L3' | 102 of 102 | 102 of 102 | met |
| L4' | clean, pass | see below | see below |
| M3' | caught by B2' | first run did not decide (amendment 5); corrected run: B1 and B3 held, B2' failed on the restored refusal | caught |

L2''s three failures, recorded as they came out and not run again: `tests/unit/data-routes.spec.ts` P12 tiny raw
(`lengthUnit` of the two routes not `[null, "m"]`, its three sibling cases then did not run), `tests/e2e/data.spec.ts`
"open: both routes describe the same store" (the same `lengthUnit` comparison), and `tests/e2e/trash.spec.ts` (EPERM
opening a temporary project's `.rcfd/locks/journal.lock`, a file refused by the operating system under the machine's
load). This work changes neither the store readers, the data routes nor the trash; the `lengthUnit` cause is not
diagnosed here (the specs date from F-837, ADR 0738 P5).

Deviation: the rule-files re-read after the summary came after amendment 4 (amendment 5 records it).

Decision by amendment 4's rule: **partial**. Every check of the export holds (U1, U2, R1 to R4, R6, G1, K1, E1 to E4,
B2', L1', L3') and every mutation is caught, but L2' missed: `npm test` did not pass.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0848, 2026-11-28, partial: export_view draws a process panel (the steps with the Studio's hooks, the phase at rest, the texts in a collapsed audit layer); every value held against the open Studio on V0 to V3, X1 to X5 unchanged, B2 of canvas_process_f978 now expects the page, M1 to M6 and M3' caught; the corrected npm test had 3 failures outside this work (two store lengthUnit specs, one EPERM in trash.spec).

> Gap: Missing: a passing npm test of the Studio with this work; its one corrected run (ADR 0848 addendum 2) failed data-routes P12 tiny raw and data.spec's both-routes test on the store's lengthUnit (cause not diagnosed; the specs are F-837's) and trash.spec on an EPERM of journal.lock under load.

## Addendum 3 (2026-11-28): L4' result

L4', run once after addendum 2: `cargo fmt --check` of rcfd-mcp and rcfd-workspace clean; clippy of both crates with
`--all-targets -D warnings` clean; `docs_site` 2 passed; the proposal check passed (F-996: todo to partial, gap set);
`process_report.py --check` named two failures: `docs/adr/index.md` not current (generated, left to the lead) and the
brief's reading list above the limit (corrected on main in a6642c9b, as the lead said). L4' met. The decision stays
**partial** (L2').

## Answers of the maintainer (2026-11-28), written by the lead

1. The `lengthUnit` failures of data-routes P12 and `data.spec.ts`: option (a), they are diagnosed under F-837, not F-996; taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).
   They did not recur in the push's whole `npm test` of f10a83bc, which passed in its first run, so no follow-up is entered
   now; one is entered under F-837 if they recur.

Merged at f10a83bc and pushed at 9c3cfbec.
