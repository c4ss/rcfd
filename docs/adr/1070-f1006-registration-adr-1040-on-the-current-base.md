# ADR 1070: F-1006 registration: ADR 1040 on the current base, with the B7 and B10 edits allowed

Status: **REGISTERED 2026-12-05, written before any code of F-1006 and before any run of its checks.** Before this text
no library, Studio or test code of F-1006 was written. What was done: the reading below, `git merge origin/main` into the
branch (a merge commit, no conflict), searches of the source tree, and on the merged tree at the base `python
scripts/fmt_check.py rcfd-workspace rcfd-mcp` (exit 0) and `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets
-- -D warnings` into the scratch target (exit 0; step 0, neither a check of this item). Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1006-export-page-pictures.md` ([the brief](briefs/f1006-export-page-pictures.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. It carries
[ADR 1040](1040-f1006-registration-pictures-mesh-pictures-and-case-field-panels-in-an-exported-page.md) onto the current
base under the maintainer's answer to its question Q1. Branch `f1006-export-page-pictures`, at the merge commit
53edc37ed18da26c19975ddc4ec7da365bc39e5c (ADR 1040's commit c533fd0d with origin/main merged; the fixed base of every
comparison below, never origin/main). Scratch folder `E:/projects/cfd/w49i-work/f1006-export-page-pictures-scratch`.

Size (agent): done; 0; 1; 0; 60000

## Why

ADR 1040 registered the design and checks of F-1006 and stopped before any code (rule 2): two existing tests, B7 of
`crates/rcfd-mcp/tests/canvas_picture_f984.rs` and B10 of `crates/rcfd-mcp/tests/canvas_follow_f986.rs`, assert the
refusal that F-1006 removes. Main has moved about 150 commits since its base bdc173b1, so its line numbers and its fixed
base no longer name the files as they are. This registration restates ADR 1040's design and checks on the merged base,
unchanged in meaning, with the two edits the maintainer allowed.

## The maintainer's answer (2026-12-05)

Recorded as the lead relayed it: to ADR 1040 Q1, option **(a)**, the recommended option: the B7 and B10 refusal
assertions may be edited, the old ones kept as `*_retired` records. Those are exactly the edits ADR 1040 lists, and no
other edit of an existing test or golden is allowed by it.

ADR 1040 Q2 (the show_view section's sentence of `docs/mcp-tools.md`) was not answered. Its recommended option (b),
leaving the sentence and its pinning test as they are and proposing a follow-up, is taken here on the maintainer's
standing instruction of 2026-11-11 (take the recommendation): it keeps this item inside its owned files and edits no
existing test (rule 6). The follow-up is proposed in the addendum.

## The item

The acceptance of F-1006, unchanged from ADR 1040 (read from `docs/roadmap.json` by a script there):

> Every limit not stated here is registered in the ADR before the run. export_view writes the panel kinds picture and mesh_picture, and a field panel that names a case (drawn for its newest run), into its self-contained page instead of refusing them: the page's pictures against the open Studio's on a registered set of cases within registered limits, the page making no request beyond its own file, every other panel's output and every default unchanged.

Clauses a1 to a8 as ADR 1040 names them: **a1** every limit not stated is registered before the run; **a2** `picture`
written; **a3** `mesh_picture` written; **a4** a `field` panel naming a case written, for its newest run; **a5** the page's
pictures against the open Studio's within registered limits; **a6** no request beyond the page's own file; **a7** every
other panel's output unchanged; **a8** every default unchanged.

## What was read

AGENTS.md, the rules (version 6), the brief and ADR 1040, each in full, in this conversation. On the merged base:
`git diff bdc173b1c 53edc37ed -- crates/rcfd-workspace/src/view.rs docs/mcp-tools.md` in full; `export_view` (view.rs
2070 to 2178), the `field` arm of `panel_html` (2467 to about 2560), the view check of a `field` panel of a case (293 to
308), `PanelOutput` and `followed_run` (2882, 2927 to 2943); the B7 block of `canvas_picture_f984.rs` (lines 120 to 140)
and the B10 block of `canvas_follow_f986.rs` (125 to 153), each file's outline; `apps/studio-web/tests/e2e/quiet-f995.spec.ts`
(lines 1 to 60 and 360 to 417); the hooks of `FieldViewport.tsx` (lines 880 to 894) and the head of
`apps/studio-web/src/renderer/field/sharedChoices.ts`; the lists of `export_view` users under `crates/*/tests`,
`crates/*/src` and `apps/studio-web/tests`; ADR 1046 (the form of a registration on a moved base). Bytes read for this
registration beyond ADR 1040's: about 45 000.

## Findings on the merged base (before any code)

1. **The refusals moved, unchanged.** `export_view`'s two refusals (ADR 1040 finding 3) are base lines 2100 to 2129 (30
   lines, from `// ADR 0854 D1: the kinds of F-984 are shown in the Studio only` to the `}` after
   `return Err(refusal(&follows));`), the same text as ADR 1040's lines 2042 to 2071. The 58-line shift is F-994's
   (ADR 1037): the embedded fonts in `page_of`, `font-src data:` in `EXPORT_CSP`, and a collapsed fonts licence at the
   end of the page. B1's CSP limit is `EXPORT_CSP` as it now stands.
2. **The two tests are as ADR 1040 read them.** B7 is `canvas_picture_f984.rs` lines 127 to 137 (the comment, the
   `refused_at` call at `panels[0].kind`, the "nothing written" and journal assertions), in the file's only test
   `b5_b6_b7_picture_panels_are_shown_refused_at_their_key_and_not_exported`. B10's refusal is `canvas_follow_f986.rs`
   lines 135 to 142 (the comment, `refused_at` at `panels[0].case`, `exports(&root) == 0`, the journal assertion), in the
   file's only test `b8_b9_b10_follow_panels_are_shown_refused_at_their_key_and_exported_as_registered`; its plots part
   (lines 143 to 149) does not depend on the refusal. Neither file changed since bdc173b1.
3. **No other existing test asserts the refusal.** The `export_view` users added since ADR 1040 are
   `crates/rcfd-mcp/tests/export_fonts_f994.rs` (a `case` panel), `apps/studio-web/tests/e2e/export-fonts-f994.spec.ts`
   and `quiet-f995.spec.ts`. The last shows the picture view `v3-pictures` and does not export it (its `EXPORTED`
   filter skips the call, line 382); it makes no assertion about the refusal and holds with F-1006 unedited. Its
   comments (lines 11, 43, 381) say the picture kinds are shown in the Studio only; they are left as they are (no
   existing test is edited beyond B7 and B10) and named in the follow-up.
4. **The monitor line.** The lead's note says the page's monitor line changed recently (F-993's integer step text). At
   53edc37e no ADR 1032 file and no F-993 merge is on the branch: `view.rs` changed since bdc173b1 by F-994 only. F-1006
   does not draw or compare a monitor line (U1 to U3, B1 and E1 read the picture, mesh and field hooks only), so a later
   change of it touches no check here.
5. **The Studio's panels since ADR 1040.** A `picture` panel naming a run and no snapshot now follows the run (F-1146, ADR
   1043): it is a `RunFieldPanel` whose two field views take turns being shown (F-1148, ADR 1049), sharing camera and the
   user's choices (F-1150, F-1151). For a finished run, as every run of the registered set is, the shown view holds the
   last snapshot's picture, which is what D2 draws. E1 reads the hooks of each panel's shown field view (its
   `section.fv` with `data-ready`); no user choice is made in E1, so the shared choices are absent and each view draws the
   picture its panel names.
6. **The other registered paths hold.** `derive::derive`, `derive::derive_dir`, `rcfd_post::picture::{store_surface,
   mesh_layers, surface_bounds, read_primitives}`, `Workspace::build_case_mesh` (meshes.rs 277), `Case::from_json_in`, the
   runs `r-20261030T223519-0489` (axial fan), `r-20261028T152641-3900`, the case `cases/fan01-passage-upwind.toml`,
   `crates/rcfd-io/tests/data/hex_v2.2_ascii.msh`, the L1 test files and the two e2e specs exist as named, and
   `crates/rcfd-workspace/src/derive.rs`, `crates/rcfd-post/src/picture.rs` and `example-projects` are unchanged since
   bdc173b1. The show_view section's sentence "`export_view` refuses both (1003 at ..." is at `docs/mcp-tools.md` line
   302, unchanged.

7. **What the Studio's hooks count, read in its code (a correction of ADR 1040's wording, not of its meaning).** The
   Studio asks for a streamline picture with `direction: "both"` and `maxSteps: 2000` beside the rake
   (`FieldViewport.tsx` `streamArgs`; `rcfd post derive --direction both --max-steps 2000`), and its `data-streamlines`
   is the number of line-strip primitives of the GLB (`glb.ts` `linesOf`), which is the engine summary's `lines_drawn`
   (a line of fewer than 2 points is not written), not `lines`. `data-arrows` is the `arrows` extra of the GLB's line
   primitive (`cutOf`), the summary's `stats.vectors.arrows`; `data-iso` and `data-slice` are the triangles of the first
   triangle primitive (`isoOf`), the summary's `triangles`. The Studio's cut asks for no `field`; the engine's cut
   geometry and arrows do not depend on it (`derive.rs` `cut_surface`). ADR 1040 D2 meant the page's numbers to be what
   the Studio shows from the same request ("as the Studio's data port receives them"); D2 and U1 below say so exactly.

## Design

ADR 1040 D1 to D4, unchanged in meaning; the line numbers are those of the merged base, and D2 names the streamline
arguments and the hooks' counts as finding 7 reads them.

- **D1.** A child module `crates/rcfd-workspace/src/view/pictures.rs` (`mod pictures;` in `view.rs`) holds three methods
  of `Workspace`, each returning one panel's `PanelOutput`: `picture_html`, `mesh_picture_html`, `case_field_html`. The
  edit of `view.rs` is the dispatch only: the line `mod pictures;`; the 30 lines of the two refusals (base lines 2100 to
  2129) replaced by one comment line naming this ADR; three one-line arms of `panel_html` (`"picture"`, `"mesh_picture"`,
  and `"field" if p.get("case").is_some()` before the `"field"` arm). Five lines added, 30 removed, no other line of
  `view.rs` changed (check D).
- **D2. `picture`.** The panel's run store `runs/<run>/fields` is opened; the snapshot is the panel's or the last. The
  arguments of `derive::derive` are built from the panel as the Studio's data port receives them (ADR 0854 D2): `iso`
  `{kind, field, level}`; `slice` `{kind, field, axis, at}`; `cut_surface` `{kind, field, axis?, at? (as an f32, as the
  Studio's cut holds it), keep?, vectors?}`; `streamlines` `{kind, seeds: {rake: {p0, p1, n}}, direction: "both", max_steps: 2000}` with the Studio's rake
  (ADR 1040 finding 5: the middle of the surface's bounds, along the axis after the longest from `min + 0.02 span` to
  `max - 0.02 span`, `n` 15; the panel's `axis` and `seeds` override). The GLB is read back by `read_primitives` and
  drawn as one inline SVG (`class="xv-picture"`) over the store surface's outline (`xv-env-tri`, from `projected`):
  triangles as `<polygon>` coloured through `lut_hex` over the field's range at the snapshot, streamlines as
  `<polyline>`, arrows as `<path>` with `stroke="currentColor"`, in one orthographic projection of the surface's bounds
  fitted to the existing picture size; no new CSS file, no new colour literal. The wrapper `<div class="xv-derived"
  data-picture data-run data-field data-snapshot>` carries `data-iso`, `data-slice`, `data-cut`, `data-arrows`,
  `data-streamlines` with the engine's numbers counted from the GLB as the Studio counts them (finding 7: the first
  triangle primitive's triangles, the line primitive's `arrows` extra, the number of line-strip primitives), each only
  for its picture. The source is `runs/<run>/fields/store.rts`.
- **D3. `mesh_picture`.** The case `{mesh: {source: "file", file: <mesh>}}` (ADR 0854 amendment 1) is read with
  `Case::from_json_in` in the project root and built by `build_case_mesh`; the surface and its SVG are drawn as the
  `mesh {case}` arm draws them, in `<div class="xv-mesh" data-mesh="<mesh>" data-triangles data-cells>` with the text
  "<n> cells". Source: the mesh file.
- **D4. A field panel of a case.** The run is `followed_run(runs, case)`. With a run, the glance is `<div class="xv-follow"
  data-case="<case>" data-follow-run="<run>">`, then exactly the glance the `field` arm gives for `{kind: field, run: <run>,
  field}`, then `</div>`; audit facts and sources are that arm's. With no run of the case, the wrapper has
  `data-follow-run=""` and the text "no run yet", no picture, and the case file as the source.
- **D5. The approved edits of the two existing tests (the maintainer's answer).** In each file the test function as it
  stands at 53edc37e is kept whole, unchanged, under the name `<its name>_retired` with `#[ignore = "retired by ADR 1070
  (F-1006): <B7 or B10> asserted the refusal F-1006 removes"]`. In the live function only the refusal assertion is
  replaced: B7 (lines 127 to 137) becomes `export_view {view: P}` returning `exported` true and `panels` 5; B10's refusal
  (lines 135 to 142) becomes `export_view {view: F}` returning `exported` true. Every other line of both files, the
  functions' names and the files' head comments, stays as it is (check D).

## The registered set of cases

ADR 1040's, unchanged. The f1006 project: a copy of `example-projects/quick-start` with the axial fan's case
`cases/fan01-passage-upwind.toml` and run `r-20261030T223519-0489` (FAN) copied from `example-projects/axial-fan`,
`meshes/hex.msh` (a copy of `crates/rcfd-io/tests/data/hex_v2.2_ascii.msh`), and `cases/norun.toml` (a copy of
`cavity-re100.toml`, with no run). RE100 is `cases/cavity-re100.toml`, RUN the quick-start run `r-20261028T152641-3900`.

The view Y, two columns, eight panels: 0 `picture` {FAN, `p`, `iso`, level 0}; 1 `picture` {FAN, `p`, `slice`, axis `z`,
at 0.2}; 2 `picture` {FAN, `p`, `cut_surface`, axis `z`, at 0.2, keep `below`, vectors true}; 3 `picture` {FAN, `p`,
`streamlines`, seeds 10}; 4 `mesh_picture` {`meshes/hex.msh`}; 5 `field` {case RE100, `p`}; 6 `field` {case
`cases/fan01-passage-upwind.toml`, `p`}; 7 `picture` {RUN, `p`, `cut_surface`, vectors true} (a 2D store).

## Checks (rule 14)

Release profile, `CARGO_TARGET_DIR` in the scratch folder, `CARGO_BUILD_JOBS=8`. Set-up, each once: S1 `cargo build
--release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`; S2 `npm run build` and S3 `npm run package:dir` in
`apps/studio-web`, with the same `CARGO_TARGET_DIR`. New tests: unit tests in `crates/rcfd-workspace/src/view/pictures.rs`
(U1 to U3), `crates/rcfd-mcp/tests/export_view_f1006.rs` (B1, B2), `apps/studio-web/tests/e2e/export-view-f1006.spec.ts`
(E1 to E3). HEAD below is this work's last code commit, a fixed commit named in the addendum. The wait bounds of E3 are
bounds of the check on a shared, loaded machine, not limits of the acceptance.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R | a1 | this registration is the first commit of the work after the merge, alone, before any code or run | first and alone | rule 1; acceptance (first sentence) | as stated | exact | code verification |
| U1 | a2 | `pictures.rs` `u1_f1006_picture_panels_are_drawn`: the glance of panels 0 to 3 and 7 of Y on the f1006 project | each `data-iso`, `data-slice`, `data-arrows`, `data-streamlines` equal to `triangles`, `stats.vectors.arrows` and `lines_drawn` of the summary of `derive::derive_dir` with the same arguments; `data-cut` `2 <the f32 of 0.2 as f64> below`; one `<svg>` per panel; 5 of 5 | acceptance (a2); G3 (what is drawn is the engine's) | as stated | exact | code verification |
| U2 | a3 | `pictures.rs` `u2_f1006_a_mesh_picture_is_drawn`: the glance of panel 4 | `data-cells` 64, `data-triangles` equal to `store_surface` of the built mesh, text starts `64 cells` | ADR 0854 amendment 1 (64 cells) | 64 | exact | code verification |
| U3 | a4 | `pictures.rs` `u3_f1006_a_case_field_panel_is_the_newest_runs`: panels 5 and 6, and `field` {case `cases/norun.toml`, `p`} | `data-follow-run` equal to `followed_run`; the inner text byte for byte the `field` arm's glance of that run; for `norun` `data-follow-run=""` and no `<svg>` | acceptance (a4); ADR 0859 finding 2 | as stated | exact | code verification |
| B1 | a2, a3, a4, a6 | `export_view_f1006.rs` `b1_the_view_y_is_exported`: an `rcfd-mcp --project` process, `export_view {view: Y}` | `exported` true, `panels` 8; the page's `data-kind` in Y's order; `page_references` of the page empty; its CSP meta equal to `EXPORT_CSP`; one journal line `view_exported` | acceptance (a2 to a4, a6); ADR 0823 R3 | as stated | exact | code verification |
| B2 | a8 | `export_view_f1006.rs` `b2_an_invalid_picture_is_still_refused` (negative control): Y with panel 0's level 500 | 1003 at `panels[0].level`; no file under `exports/`; the journal byte-identical | ADR 0854 B6 (the view check unchanged) | as stated | exact | code verification |
| B3 | a2, a4 | the edited existing tests (D5): `cargo test --release -p rcfd-mcp --test canvas_picture_f984 --test canvas_follow_f986` | pass, each file 1 passed and 1 ignored (its `_retired` record) | the maintainer's answer (D5); rule 2 | pass | exact | code verification |
| E1 | a5 | `export-view-f1006.spec.ts` `E1: the page's pictures are the Studio's`: the packaged Studio has the f1006 project open; the test as MCP client calls `show_view` of Y, waits until every panel is drawn, reads the Studio's hooks (ADR 1040 finding 4; finding 5 above), calls `export_view {}`, opens the page offline as the f980 spec does and reads its hooks | equal: panels 0 to 3 and 7 `data-iso`, `data-slice`, `data-cut`, `data-arrows`, `data-streamlines`; panel 4 `data-triangles` and the cell count; panels 5 and 6 the follow run, `data-snapshot`, `data-step`; their `lo` and `hi` within 1e-12 relative of the Studio's `data-range` | acceptance (a5); tolerances.md "Same discrete problem by two routes" (1e-12 where only rounding separates); G3 | equal; 0 relative | exact | code verification |
| E2 | a6 | the same spec, `E2: the page asks for nothing`: requests of the offline window other than the page's own `file:` URL | 0 | acceptance (a6); ADR 0823 E1 to E5 | 0 | exact | code verification |
| E3 | a5 | the same spec: the waits | the canvas root holds Y's id and 8 panels within 30 s of `show_view`; each panel drawn within 300 s; the times recorded | bounds of the check under load (the f986 a1 spec waits 30 s for the root; ADR 0854 E2 120 s, here 300 s for a shared machine) | 1 s; 2 s | 30; 150 | code verification |
| D | a7 | `git diff --numstat 53edc37ed18da26c19975ddc4ec7da365bc39e5c HEAD -- crates/rcfd-workspace/src/view.rs` and the diff's removed lines; `git diff --name-only 53edc37ed18da26c19975ddc4ec7da365bc39e5c HEAD` | `5 30`; the removed lines are base lines 2100 to 2129; the changed files are view.rs, the new module, the new test, spec and patch files, the two test files of D5 (only D5's lines), this ADR and the proposal file | D1; D5; brief (the smallest dispatch edit); the maintainer's answer | `5 30` | exact | unchanged default output |
| L1 | a7, a8 | unedited existing tests: `export_view_f980`, `export_view_f996`, `export_fonts_f994`, `canvas_view_f976`, `canvas_live_f979`, `canvas_layout_f977`, `canvas_process_f978`, `show_view_section_f1007`, `show_view_description_f1005`, `project_list_f270`, `tool_list_f275`; `rcfd-workspace --lib`; `rcfd-mcp --lib`; the e2e specs `export-view-f980.spec.ts` and `export-view-f996.spec.ts` | pass (their ignored records as on the base) | rule 3; rule 7 | pass | exact | unchanged default output |
| L2 | a8 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| L3 | a1 | `python scripts/fmt_check.py rcfd-workspace rcfd-mcp`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1070-F-1006.json`; `git apply --check` of every committed patch under `crates/rcfd-mcp/tests` and of the new one; `python scripts/process_report.py --check` | clean; pass; only a generated file not current may fail | rule 7; rule 9; rule 16 | pass | exact | code verification |

`export_fonts_f994` joins L1 because it is the page writer's newest user on this base (finding 3); it is an existing test,
unedited. Each check is run once, after the code, in the order U, B, E, D, L.

## Negative controls and planned mutations (rule 16)

Controls: B2 (an invalid picture still refused, nothing written); U3's `norun` (a case with no run draws no picture);
L1's R6 of `export_view_f980` (the unknown kind `chart` still refused).

Mutations: ADR 1040's M1 to M5, each with one named catcher. Each is applied to a copy of HEAD made by `git archive HEAD`
in the scratch folder, by a script that first asserts that the text it replaces is present exactly once in that copy and,
after the replacement, that the mutated text is present (the guard); it is then compiled in a fresh target folder of its
own (`cargo test --release --no-run` of the catcher's crate and test target) and only then run, the catcher alone, once.

| Id | Mutation | Reach | Catcher |
| --- | --- | --- | --- |
| M1 | `picture_html` passes `level` plus 1 percent of the field's range to `derive` for `iso` | the iso panel's triangles | U1 |
| M2 | `mesh_picture_html` builds `{mesh: {file}}` without `source: "file"` (the default generator) | the mesh picture | U2 |
| M3 | `case_field_html` takes the oldest run of the case in place of `followed_run` | panels 5 and 6 | U3 |
| M4 | the two refusals restored in `export_view` (base lines 2100 to 2129) | every new kind | B1 |
| M5 | the cut's `at` passed as given (f64) in place of its f32 | panel 2's arrows and `data-cut` | U1 |

M4 is committed as `crates/rcfd-mcp/tests/export_view_f1006.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --test export_view_f1006 --target-dir target/mutation`.

## Decision rule

**done** for F-1006 if every check above (R, U1 to U3, B1 to B3, E1 to E3, D, L1 to L3) is met in its registered run with
no amendment of this ADR, and each of M1 to M5 is caught by its named catcher; **partial** otherwise, naming the check
that missed or the mutation not caught by its catcher. A missed limit is recorded with its number and held as a
`*_known_miss` record (rule 2).

## What is not covered

- Pixel agreement of the page's SVG with the Studio's WebGPU drawing: the comparison is of the engine's numbers each
  shows (G3), not of images.
- A field or picture panel of a live run: the page draws the newest run's last stored snapshot when it is written.
- The show_view section's sentence of `docs/mcp-tools.md` and the comments of `quiet-f995.spec.ts` (finding 3), left as
  they are under Q2 (b); the follow-up is proposed in the addendum.
- Linux and macOS, two Studios.

## Addendum 1: results (2026-12-05)

Written after the registered run; nothing above is changed. The code commit is
7dd53bed78d67b7d95245c88caea3ed3f461476e (HEAD of every check below), on the registration aeeb26f3. Each check was run
once, in the release profile, with `CARGO_TARGET_DIR` in the scratch folder; S1, S2 (`npm ci` first, the worktree had
no `node_modules`) and S3 each exit 0 (the package took `rcfd-mcp`, `rcfd`, `rcfd-runner` and `rcfd-solid-run` from the
scratch target).

A correction of the status line and the head: `git merge origin/main` was a fast-forward (ADR 1040's commits were already
on main), so 53edc37e is main's commit "Record F-1152 and F-1153 registrations (ADRs 1057, 1058)", not a merge commit.
The base of every comparison is that commit, as registered.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R | first and alone | aeeb26f3 adds this file only, after 53edc37e and before 7dd53bed | met |
| U1 | the engine's counts, 5 of 5 | panel 0 `data-iso` 16441 (engine 16441); 1 `data-slice` 4882 (4882); 2 `data-cut` `2 0.20000000298023224 below`, `data-arrows` 981 (981); 3 `data-streamlines` 12 (`lines_drawn` 12); 7 `data-arrows` 576 (576); one `<svg>` each | met |
| U2 | 64 cells, the surface's triangles | `data-cells` 64, `data-triangles` 192 (surface 192), text `64 cells` | met |
| U3 | `followed_run`, the field arm's glance byte for byte, `norun` empty | panel 5 `r-20261028T152641-f8c2`, panel 6 `r-20261030T223519-0489`, each equal byte for byte (153 282 and 920 662 bytes); `norun` `data-follow-run=""`, no `<svg>` | met |
| B1 | exported, 8 panels in order, no reference, the CSP, one journal line | exported, 8, kinds in Y's order, references none, CSP present, 1 `view_exported` line; page 4 232 219 bytes | met |
| B2 | 1003 at `panels[0].level`, nothing written | 1003 at `panels[0].level`, 0 files, journal unchanged | met |
| B3 | each file 1 passed, 1 ignored | `canvas_picture_f984` 1 passed 1 ignored (B7: exported, 5 panels); `canvas_follow_f986` 1 passed 1 ignored (B10: F exported, 4 panels) | met |
| E1 | equal; lo and hi within 1e-12 relative | 0 of 34 values differ: the five pictures' hooks as U1; the mesh 192 triangles, 64 cells; panel 5 run f8c2, snapshot 24, step 121, lo and hi equal; panel 6 run 0489, snapshot 9, step 1500, lo and hi equal | met |
| E2 | 0 | 0 (the one request was the page's own `file:` URL) | met |
| E3 | root within 30 s; each panel within 300 s | root 640 ms; panels drawn 1854 ms to 2205 ms after `show_view` | met |
| D | `5 30`, removed lines base 2100 to 2129, the listed files only | `5 30`; the removed lines are base 2100 to 2129 exactly; changed files: view.rs, pictures.rs, export_view_f1006.rs and its patch, the spec, the two D5 test files and this ADR; in each D5 file the live function differs from the base only in the B7 (11 lines out, 5 in) or B10 (8 out, 5 in) block and the `_retired` copy is the base function with its new name and `#[ignore]` | met |
| L1 | pass | `rcfd-mcp --lib` 18 passed 1 ignored; `canvas_layout_f977` 1; `canvas_live_f979` 2; `canvas_process_f978` 1 (1 ignored); `canvas_view_f976` 4; `export_fonts_f994` 1 (1 ignored); `export_view_f980` 4 (2 ignored); `export_view_f996` 2 (1 ignored); `project_list_f270` 1; `show_view_description_f1005` 4; `show_view_section_f1007` 7 (4 ignored); `tool_list_f275` 8; `rcfd-workspace --lib` 31 passed; e2e `export-view-f980.spec.ts` 6 and `export-view-f996.spec.ts` 4 passed | met |
| L2 | pass | `baseline_hashes` 3 passed, 1 ignored | met |
| L3 | clean; pass | fmt exit 0; clippy exit 0; 32 committed patches under `crates/rcfd-mcp/tests` apply (`git apply --check`); `docs_site` 2 passed; `roadmap_proposals.py check --start 1154` exit 0 (F-1006 todo to partial, F-1154 new); `process_report.py --check`: one failure, `docs/adr/index.md` not current (a generated file, the lead's) | met |

### Mutations

Each on a `git archive` copy of 7dd53bed in the scratch folder, the guard passed (the replaced text present once, the
mutated text present after), compiled in a fresh target folder (`cargo test --release --no-run`, exit 0), then the
catcher alone, once.

| Id | Catcher | Result |
| --- | --- | --- |
| M1 | U1 | caught: panel 0 `data-iso` 16525 against the engine's 16441 |
| M2 | U2 | caught: `data-cells` 400, `data-triangles` 1760 |
| M3 | U3 | **not caught**: U3 passed |
| M4 | B1 | caught: B1 refused with 1003 at `panels[0].kind` |
| M5 | U1 | caught: panel 2 `data-cut` `2 0.2 below` |

M3 is not caught, with a diagnosed cause: every case of the registered set has exactly one run (quick-start's four runs
are of four cases; FAN is the fan case's only run), so the oldest run of a case is its newest and U3 cannot tell them
apart. The set-up of ADR 1040 (carried here unchanged) cannot reach M3; the check is not defective for the implementation,
the mutation is unreachable on the set. No limit is changed and nothing is run again.

### Deviations

- The page draws a picture's surface outline in its own orthographic projection of the store's bounds (`Ortho` of
  pictures.rs: face-on along the thin axis in 2D, the `(1, -1.6, 1.1)` direction in 3D), not with `projected`'s
  coordinates: `projected` keeps its projection to itself and draws a periodic rotor as the whole 360 degrees, while a
  derived picture is of the stored sector. The outline is the surface's triangles facing the viewer, class `xv-env-tri`.
  No check reads the drawing (What is not covered).
- The page of Y is 4.2 MB (the fan's iso-surface of 16 441 triangles and the surface outlines as SVG polygons).

### Not run

Nothing registered was left out. `npm test` was not run (rule 7 and the lead: named spec files only).

### Size (actual)

Size (agent): partial; 1; 1; 0; 90000

### Decision

**partial** by the registered rule: every check R to L3 was met in its registered run with no amendment, and M1, M2, M4 and M5 were caught by their
named catchers, but M3 was not caught by U3. Clauses a1 to a8 hold as
measured.

## Open questions for the maintainer

None. ADR 1040 Q2 was taken on the standing instruction (above); its follow-up is proposed below.

## For the lead: roadmap entries

> F-1006 status: partial

> ADR 1070, 2026-12-05, partial: export_view now draws picture, mesh_picture and a field panel naming a case (its newest run) into its page instead of refusing them; on the registered view Y the page's hooks equal the open Studio's in 34 of 34 values (iso 16441, slice 4882, cut 981 arrows, 12 streamlines, the 64-cell mesh, both case panels' run, snapshot, step and range), the page asks for nothing, view.rs changed by 5 lines in and 30 out, B7 and B10 edited as the maintainer allowed; mutation M3 (oldest run) was not caught because every case of the set has one run.

> Gap: Mutation M3 of ADR 1070 (a case's field panel taking the oldest run of the case) was not caught: every case of the registered set has one run, so U3 cannot tell the oldest from the newest. A registration under F-1006 that adds a second, later run of cases/cavity-re100.toml to the set and runs U3 and M3 once would close it.

> Follow-up: The show_view section of docs/mcp-tools.md after F-1006. Deps F-1006. Acceptance: Every limit not stated here is registered in the ADR before the run. The sentence of the show_view section of docs/mcp-tools.md that says export_view refuses the picture kinds, and the comments of quiet-f995.spec.ts that say so, state that the exported page draws them (ADR 1070), with show_view_section_f1007.rs's pinned text and its other sections byte for byte unchanged as the maintainer allows, and docs_site passing.
