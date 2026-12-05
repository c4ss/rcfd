# ADR 1040: F-1006 registration: picture, mesh_picture and a case's field panel in an exported page

Status: **REGISTERED 2026-12-05, written before any code of F-1006 and before any run of its checks.** Before this text
no library, Studio or test code of F-1006 was written and no file of the repository was changed. What was done: the
reading below, searches of the source tree, and on the unchanged tree at the base `python scripts/fmt_check.py
rcfd-workspace rcfd-mcp` (exit 0) and `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` into the
scratch target (step 0; neither is a check of this item). Results go in addenda at the end; nothing above them is changed
after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1006-export-page-pictures.md` ([the brief](briefs/f1006-export-page-pictures.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1006-export-page-pictures`,
at the brief's commit bdc173b1c18fb16e2bcefdb2c538a44424e3bed1 (main plus the briefs; the fixed base of every comparison
below, never origin/main). Scratch folder `E:/projects/cfd/w49i-work/f1006-export-page-pictures-scratch`.

Size (agent): partial; 1; 1; 2; 150000

**This work stops after this registration (rule 2), before any code.** Two existing tests assert the refusal that
F-1006 removes and would fail (finding 1). Rule 2 does not let this work edit them; the question is put to the maintainer
below (Q1), with the design and checks registered here so that the work can go on under an amendment once it is answered.

## The item

The acceptance of F-1006 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. export_view writes the panel kinds picture and mesh_picture, and a field panel that names a case (drawn for its newest run), into its self-contained page instead of refusing them: the page's pictures against the open Studio's on a registered set of cases within registered limits, the page making no request beyond its own file, every other panel's output and every default unchanged.

Its note: entered on [ADR 0854](0854-f984-registration-derived-pictures-and-a-mesh-picture-as-canvas-panels.md)
question 2, option (b), and widened to a field panel of a case on
[ADR 0859](0859-f986-registration-plot-and-field-panels-that-follow-a-cases-newest-run.md) question 2, option (b), each
taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

Clauses: **a1** every limit not stated is registered here before the run; **a2** `export_view` writes a `picture` panel
into its page instead of refusing it; **a3** the same for `mesh_picture`; **a4** the same for a `field` panel that names a
case, drawn for the case's newest run; **a5** the page's pictures against the open Studio's on a registered set of cases
within registered limits; **a6** the page makes no request beyond its own file; **a7** every other panel's output
unchanged; **a8** every default unchanged.

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full and first. ADR 0854 in full (with amendment 1, the addenda
and the answers). Of ADR 0859 the head, the clauses, findings 2 and 6, the design row of `field {case}`, the checks B10
and L1, mutation M3, "Not covered" and question Q2. Of [ADR 0823](0823-f980-registration-a-view-exported-as-one-self-contained-html-page.md)
its use of the tolerance row (D3) as the f980 spec carries it. Of `crates/rcfd-workspace/src/view.rs` the outline, the
constants (lines 27 to 62), `export_view` (2012 to 2124), `page_of` (2125 to 2218), `panel_html` (2220 to 2590: the
`case`, `mesh {case}`, `mesh`, `setting`, `table`, `run`, `field` and `plot`/`monitor` arms and the last arm),
`ProjectedSurface` and the 2D branch of `projected` (1536 to 1700), `PanelOutput`, `fmt_glance`, `followed_run` (2810 to
2873). Of `crates/rcfd-workspace/src/derive.rs` lines 28 to 48 and 251 to 374 (`KINDS`, `Derived`, `derive`, `iso`,
`seeds`); of `crates/rcfd-post/src/picture.rs` its outline (`store_surface`, `mesh_layers`, `Triangles`,
`read_primitives`). Of `crates/rcfd-mcp/src/project.rs` the entry of `export_view` (its description). The existing tests
and specs that touch `export_view`, read for rule 2 (finding 1): `crates/rcfd-mcp/tests/canvas_picture_f984.rs` (head,
the outline, lines 85 to 140), `canvas_follow_f986.rs` (head, the outline, lines 84 to 160), `export_view_f980.rs` (head,
R6 lines 908 to 935), `show_view_section_f1007.rs` (lines 1 to 60), `show_view_description_f1005.rs` (head), the
`export_view` hits of `canvas_view_f976.rs`, `canvas_process_f978.rs`, `build_mesh_f1088.rs`,
`inspect_mesh_list_f1023.rs` and `export_view_f996.rs`, the first lines of the committed patches
`canvas_picture_f984.mutation.patch` and `canvas_follow_f986.mutation.patch`; the Studio's
`tests/e2e/export-view-f980.spec.ts` (lines 1 to 135, 180 to 195, the offline window at 236 to 272),
`tests/e2e/canvas-f984.spec.ts` (the drawn hooks, lines 116 to 174), `tests/e2e/canvas-f986-a1.spec.ts` (its hooks), and
the `export` hits of `export-view-f996.spec.ts`. Of the Studio's sources: `FieldViewport.tsx` lines 181 to 202 and 795 to
803 (the hooks `data-ready`, `data-arrows`, `data-cut`, `data-iso`, `data-streamlines`, `data-slice`, `data-range`),
`derived.ts` `rakeEnds`, `startRake`, `middleCut` (lines 149 to 199), `MeshPreview.tsx` line 128 and 155. Of
`docs/mcp-tools.md` the row of `export_view` (line 289) and the show_view section (line 302). The tolerance table
([tolerances.md](../process/tolerances.md)) row "Same discrete problem by two routes"; guardrail G3 of
[studio-guardrails.md](../studio-guardrails.md). The entry of F-1006 in `docs/roadmap.json` by a script. Bytes read:
about 150 000.

No published source is needed: the work draws, as inline SVG, triangles, lines and arrows the engine already computes
(`derive_picture`, `build_case_mesh`), and checks them against the Studio's own hooks. No vendor document was read.

## Findings of the reading (before any code)

1. **Two existing tests assert today's refusal (the rule 2 stop).**
   - `crates/rcfd-mcp/tests/canvas_picture_f984.rs`, test `b5_b6_b7_picture_panels_are_shown_refused_at_their_key_and_not_exported`,
     lines 127 to 136 (ADR 0854 check B7): `export_view` of the picture view P must be refused with 1003 at
     `panels[0].kind`, with no file under `exports/`. With F-1006, P is exported and the test fails at its `refused_at`.
   - `crates/rcfd-mcp/tests/canvas_follow_f986.rs`, test `b8_b9_b10_follow_panels_are_shown_refused_at_their_key_and_exported_as_registered`,
     lines 135 to 142 (ADR 0859 check B10): `export_view` of the follow view F (panel 0 a `field {case}`) must be refused
     at `panels[0].case` with nothing written. With F-1006 it is exported and the test fails there.

   Their committed patches (`canvas_picture_f984.mutation.patch`, `canvas_follow_f986.mutation.patch`) mutate the view
   checks (the level range, `store_fields`), are caught before B7 and B10 are reached, and are not affected. No unit test
   of `view.rs`, no other binary test and no Studio spec asserts the refusal: `export_view_f980.rs` R6 refuses the kind
   `chart`, which stays refused by the last arm of `panel_html` and by `view_errors`; the Studio specs export only the
   earlier kinds. The brief names this case: "a test asserting today's refusal is a rule 2 stop".
2. **A sentence of `docs/mcp-tools.md` that F-1006 makes untrue, pinned by a test.** The show_view section says of the
   two kinds "`export_view` refuses both (1003 at `panels[i].kind`)". `show_view_section_f1007.rs` holds that section's
   text as at 343292c8 (`OLD`) and its check u1 requires the rest of the section byte for byte; changing the sentence
   fails u1, and the sentence is outside the brief's owned "export section". It is left as it is and put to the
   maintainer (Q2). The `export_view` and `show_view` descriptions of the tool list do not mention the refusal, so no
   golden is touched.
3. **The page writer.** `export_view` checks the view (`view_errors`), then refuses the kinds of `KINDS_F984` at
   `panels[i].kind` (view.rs lines 2042 to 2056) and a `field` panel with `case` at `panels[i].case` (lines 2057 to
   2071), before `page_of` draws each panel with `panel_html`. Taking out those 30 lines and adding three arms to
   `panel_html` is the whole dispatch; the drawing goes in a child module of `view` (D1), which reaches `projected`,
   `lut_hex`, `lut_index`, `esc`, `num`, `points`, `PanelOutput` and `followed_run` without making them public.
4. **What the Studio shows, to compare with.** The field view's hooks carry the engine's own counts: `data-iso` (the
   iso-surface's triangles), `data-slice` (the slice's triangles), `data-cut` (`<axis> <at> <keep>`, `at` an f32),
   `data-arrows` (the cut's arrows), `data-streamlines` (the engine's `lines`), `data-ready` and `data-range` (`lo hi`);
   the canvas's follow wrapper `.cv-follow` has `data-follow-run`, its field view `data-snapshot` and `data-step`;
   `MeshPreview`'s `.mp` has `data-triangles` and `data-drawn`, and its text starts with the cell count. ADR 0854's E2
   measured on the axial-fan run: iso 16 441 triangles, slice 4 882, 981 arrows, 12 streamlines, the hex mesh 64 cells.
5. **The rake of a streamlines picture.** The Studio seeds from `rakeEnds(layers, rake)`: the middle of the surface's
   bounds, along the rake's axis from `min + 0.02 span` to `max - 0.02 span`; `startRake` takes the in-plane axis after
   the longest (the longest's next in 3D), `n` 15; the panel's `axis` and `seeds` override (ADR 0854 D2). The page passes
   the same rake to `derive` so its lines are the engine's for the same seeds.
6. **A case's newest run.** `followed_run` of `view.rs` is the Studio's `followedRun` (the newest `created`, then the
   greatest id); the `plot {case}` arm already uses it. A field panel of a case shows the newest run's last snapshot (ADR
   0859 design row).

## Design

### D1. Where the code goes

A child module `crates/rcfd-workspace/src/view/pictures.rs` (`mod pictures;` in `view.rs`) holds three methods of
`Workspace`, each returning the `PanelOutput` of one panel: `picture_html`, `mesh_picture_html`, `case_field_html`. The
edit of `view.rs` is the dispatch only: one line `mod pictures;`; the 30 lines of the two refusals (base lines 2042 to
2071) replaced by one comment line naming this ADR; three arms of `panel_html` (`"picture"`, `"mesh_picture"`, and
`"field" if p.get("case").is_some()` before the `"field"` arm), one line each. Five lines added, 30 removed, no other line
of `view.rs` changed (check D). Every other arm, `page_of`, the styles and the CSP stay as they are.

### D2. `picture`

The panel's run store is opened (`runs/<run>/fields`), the snapshot is the panel's or the last. The arguments of
`derive::derive` are built from the panel as the Studio's data port receives them (ADR 0854 D2): `iso` `{kind, field,
level}`; `slice` `{kind, field, axis, at}`; `cut_surface` `{kind, field, axis?, at? (as an f32, as the Studio's cut holds
it), keep?, vectors?}`; `streamlines` `{kind, seeds: {rake: {p0, p1, n}}}` with the rake of finding 5 from `mesh_layers`
of the store's surface. The GLB is read back by `rcfd_post::picture::read_primitives` and drawn as one inline SVG
(`class="xv-picture"`) over the store surface's outline (`xv-env-tri`, from `projected`): triangles as `<polygon>`
coloured through `lut_hex` over the field's range at the snapshot, streamlines as `<polyline>` and arrows as `<path>` with
`stroke="currentColor"`, all in one orthographic projection of the surface's bounds fitted to the existing picture size;
no new CSS file and no new colour literal. The wrapper `<div class="xv-derived" data-picture data-run data-field
data-snapshot>` carries the Studio's hook names with the engine's numbers: `data-iso`, `data-slice`, `data-cut`,
`data-arrows`, `data-streamlines`, each only for its picture. The audit facts name the picture and its arguments; the
sources are `runs/<run>/fields/store.rts`.

### D3. `mesh_picture`

The case `{mesh: {source: "file", file: <mesh>}}` (ADR 0854 amendment 1) is read with `Case::from_json_in` in the project
root and built by `build_case_mesh`; the surface and its SVG are drawn as the `mesh {case}` arm draws them, in a wrapper
`<div class="xv-mesh" data-mesh="<mesh>" data-triangles data-cells>` with the text "<n> cells". Source: the mesh file.

### D4. A field panel of a case

The run is `followed_run(runs, case)`. With a run, the glance is `<div class="xv-follow" data-case="<case>"
data-follow-run="<run>">`, then exactly the glance the `field` arm gives for `{kind: field, run: <run>, field}` (its last
snapshot), then `</div>`; the audit facts and sources are that arm's. With no run of the case, the wrapper has
`data-follow-run=""` and the text "no run yet", no picture, and the case file as the source.

## The registered set of cases

The f1006 project: a copy of `example-projects/quick-start` (the cavity cases and their runs) with the axial fan's case
`cases/fan01-passage-upwind.toml` and run `r-20261030T223519-0489` (FAN) of `example-projects/axial-fan`, `meshes/hex.msh`
(a copy of `crates/rcfd-io/tests/data/hex_v2.2_ascii.msh`), and `cases/norun.toml` (a copy of `cavity-re100.toml`, with no
run). RE100 is `cases/cavity-re100.toml`, RUN the quick-start run `r-20261028T152641-3900`.

The view Y, two columns, eight panels: 0 `picture` {FAN, `p`, `iso`, level 0}; 1 `picture` {FAN, `p`, `slice`, axis `z`,
at 0.2}; 2 `picture` {FAN, `p`, `cut_surface`, axis `z`, at 0.2, keep `below`, vectors true}; 3 `picture` {FAN, `p`,
`streamlines`, seeds 10}; 4 `mesh_picture` {`meshes/hex.msh`}; 5 `field` {case RE100, `p`}; 6 `field` {case
`cases/fan01-passage-upwind.toml`, `p`}; 7 `picture` {RUN, `p`, `cut_surface`, vectors true} (a 2D store).

## Checks (rule 14)

Release profile, `CARGO_TARGET_DIR` in the scratch folder. New tests: unit tests in `crates/rcfd-workspace/src/view/pictures.rs`
(U1 to U3), `crates/rcfd-mcp/tests/export_view_f1006.rs` (B1, B2), `apps/studio-web/tests/e2e/export-view-f1006.spec.ts`
(E1 to E3). The wait bounds of E3 are bounds of the check for a shared, loaded machine, not limits of the acceptance.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R | a1 | this registration is the first commit of the work, alone, before any code or run | first and alone | rule 1; acceptance (first sentence) | as stated | exact | code verification |
| U1 | a2 | `pictures.rs` `u1_f1006_picture_panels_are_drawn`: the glance of panels 0 to 3 and 7 of Y on the f1006 project | each `data-iso`, `data-slice`, `data-arrows`, `data-streamlines` equal to `triangles`, `stats.vectors.arrows`, `lines` of `derive::derive_dir` with the same arguments; `data-cut` `2 <f32 of 0.2> below`; one `<svg>` per panel; 5 of 5 | acceptance (a2); G3 (what is drawn is the engine's) | as stated | exact | code verification |
| U2 | a3 | `pictures.rs` `u2_f1006_a_mesh_picture_is_drawn`: the glance of panel 4 | `data-cells` 64, `data-triangles` equal to `store_surface` of the built mesh, text starts `64 cells` | ADR 0854 amendment 1 (64 cells) | 64 | exact | code verification |
| U3 | a4 | `pictures.rs` `u3_f1006_a_case_field_panel_is_the_newest_runs`: panels 5 and 6, and `field` {case `cases/norun.toml`, `p`} | `data-follow-run` equal to `followed_run`; the inner text byte for byte the `field` arm's glance of that run; for `norun` `data-follow-run=""` and no `<svg>` | acceptance (a4); ADR 0859 finding 2 | as stated | exact | code verification |
| B1 | a2, a3, a4, a6 | `export_view_f1006.rs` `b1_the_view_y_is_exported`: an `rcfd-mcp --project` process, `export_view {view: Y}` | `exported` true, `panels` 8; the page's `data-kind` in Y's order; `page_references` of the page empty; its CSP meta equal to `EXPORT_CSP`; one journal line `view_exported` | acceptance (a2 to a4, a6); ADR 0823 R3 | as stated | exact | code verification |
| B2 | a8 | `export_view_f1006.rs` `b2_an_invalid_picture_is_still_refused` (negative control): Y with panel 0's level 500 | 1003 at `panels[0].level`; no file under `exports/`; the journal byte-identical | ADR 0854 B6 (the view check unchanged) | as stated | exact | code verification |
| E1 | a5 | `export-view-f1006.spec.ts` `E1: the page's pictures are the Studio's`: the packaged Studio has the f1006 project open; the test as MCP client calls `show_view` of Y, waits until every panel is drawn, reads the Studio's hooks (finding 4), calls `export_view {}`, opens the page offline as the f980 spec does and reads its hooks | equal: panels 0 to 3 and 7 `data-iso`, `data-slice`, `data-cut`, `data-arrows`, `data-streamlines`; panel 4 `data-triangles` and the cell count; panels 5 and 6 the follow run, `data-snapshot`, `data-step`; their `lo` and `hi` within 1e-12 relative of the Studio's `data-range` | acceptance (a5); tolerances.md "Same discrete problem by two routes" (1e-12 where only rounding separates); G3 | equal; 0 relative | exact | code verification |
| E2 | a6 | the same spec, `E2: the page asks for nothing`: requests of the offline window other than the page's own `file:` URL | 0 | acceptance (a6); ADR 0823 E1 to E5 | 0 | exact | code verification |
| E3 | a5 | the same spec: the waits | the canvas root holds Y's id and 8 panels within 30 s of `show_view`; each panel drawn within 300 s; the times recorded | bounds of the check under load (the f986 a1 spec waits 30 s for the root; ADR 0854 E2 120 s, here 300 s for a shared machine) | 1 s; 2 s | 30; 150 | code verification |
| D | a7 | `git diff --numstat bdc173b1c18fb16e2bcefdb2c538a44424e3bed1 <head> -- crates/rcfd-workspace/src/view.rs`, and the diff's removed lines | `5 30`; the removed lines are base lines 2042 to 2071; no other file of `crates/` changed but the new module and the new test file | D1; brief (the smallest dispatch edit) | `5 30` | exact | unchanged default output |
| L1 | a7, a8 | unedited existing tests: `export_view_f980`, `export_view_f996`, `canvas_view_f976`, `canvas_live_f979`, `canvas_layout_f977`, `canvas_process_f978`, `show_view_section_f1007`, `show_view_description_f1005`, `project_list_f270`, `tool_list_f275`; `rcfd-workspace --lib`; `rcfd-mcp --lib`; the e2e specs `export-view-f980.spec.ts` and `export-view-f996.spec.ts` | pass (their ignored records as on the base) | rule 3; rule 7 | pass | exact | unchanged default output |
| L2 | a8 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| L3 | a1 | `python scripts/fmt_check.py rcfd-workspace rcfd-mcp`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1148 docs/roadmap/proposals/1040-F-1006.json`; `git apply --check` of every committed patch; `python scripts/process_report.py --check` | clean; pass; only a generated file not current may fail | rule 7; rule 9; rule 16 | pass | exact | code verification |

`canvas_picture_f984` and `canvas_follow_f986` are not in L1: finding 1 and Q1. Their runs, and the form of B7 and
B10 after F-1006, wait for the maintainer's answer and an amendment.

## Negative controls and planned mutations (rule 16)

Controls: B2 (an invalid picture is still refused, nothing written); U3's `norun` (a case with no run draws no picture);
L1's R6 of `export_view_f980` (the unknown kind `chart` still refused).

Mutations, each on a scratch copy of the final code commit, each from a fresh target folder, compiled before its run.
The code they change does not exist yet, so none could be compiled before this registration; each is compiled after the
code and before any registered run.

| Id | Mutation | Reach | Must fail |
| --- | --- | --- | --- |
| M1 | `picture_html` passes `level` plus 1 percent of the field's range to `derive` for `iso` | the iso panel's triangles | U1 (and E1) |
| M2 | `mesh_picture_html` builds `{mesh: {file}}` without `source: "file"` (the default generator, 400 cells) | the mesh picture | U2 |
| M3 | `case_field_html` takes the oldest run of the case in place of `followed_run` | panels 5 and 6 | U3 (and E1 panel 5) |
| M4 | the two refusals restored in `export_view` (the base's lines 2042 to 2071) | every new kind | B1 |
| M5 | the cut's `at` passed as given (f64) in place of its f32 | panel 2's arrows and `data-cut` | U1 (`data-cut`) |

M4 is committed as `crates/rcfd-mcp/tests/export_view_f1006.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --test export_view_f1006 --target-dir target/mutation`.

## Decision rule

**done** for F-1006 if every clause holds in its registered run with no amendment (U1 to U3, B1, B2, E1 to E3, D, L1 to
L3), the defaults are bit-identical (L2, D) and each of M1 to M5 is caught by a registered check; **partial** otherwise,
naming the check that missed. A missed limit is recorded with its number and held as a `*_known_miss` record (rule 2).
The amendment that Q1 needs makes the outcome by this rule partial at best.

## What is not covered

- Pixel agreement of the page's SVG with the Studio's WebGPU drawing: the comparison is of the engine's numbers each
  shows (G3), not of images.
- A field panel of a live run: the page draws the newest run's last stored snapshot when it is written.
- The sentence of the show_view section of `docs/mcp-tools.md` (finding 2, Q2).
- Linux and macOS, two Studios.

## Open questions for the maintainer

- **Q1. The two existing tests that assert the refusal (rule 2; scope).** `canvas_picture_f984.rs` B7 (lines 127 to 136)
  and `canvas_follow_f986.rs` B10 (lines 135 to 142) require `export_view` to refuse what F-1006 must write. Options:
  (a) the maintainer allows an amendment that edits only those two assertions: B7 becomes "P is exported, `panels` 5"
  and B10's first call "F is exported", each with the old assertion kept as an ignored `*_retired` record beside it,
  and the rest of both tests unchanged; (b) the new drawing is opt-in (an `export_view` argument), the default refusal
  stays, both tests hold unedited, at the price of a changed `export_view` description in the project golden (not the
  additive class) and against the acceptance's "instead of refusing them"; (c) F-1006 is closed as todo until a
  maintainer's review of the canvas tests. Recommendation: (a), the smallest edit, since the refusal was always marked
  as standing until this item (ADR 0854 Q2, ADR 0859 Q2). Not taken here: rule 2 and the brief make it a stop.
- **Q2. The show_view section of `docs/mcp-tools.md` (finding 2).** Options: (a) with Q1 (a), the sentence "`export_view`
  refuses both (1003 at `panels[i].kind`)" is changed to say the page draws them, with `show_view_section_f1007.rs`'s
  `OLD` text edited the same way (an existing test edit); (b) left as it is, and a follow-up item of the F-1007 kind
  brings the section in line. Recommendation: (b), since it keeps this item inside its owned files.
