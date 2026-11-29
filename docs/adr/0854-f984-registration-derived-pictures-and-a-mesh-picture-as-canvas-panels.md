# ADR 0854: F-984 registration: derived pictures and a mesh picture as panels of Claude's canvas

Status: **REGISTERED 2026-11-29, written before any code of F-984 and before any run of its checks.** Before this text no
library, Studio or test code of F-984 was written and no file of the repository was changed. What was done: reading
(below), searches of the source tree, and, on the unchanged tree, a release build of `rcfd`, `rcfd-mcp`, `rcfd-runner`,
`rcfd-workspace` and the example `f447_bench` into the scratch target, three `rcfd post derive` calls on the example
stores and one `rcfd serve --stdio --ui` session (findings 4 and 5; none is a check). Results go in addenda at the end;
nothing above them is changed afterwards. Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the
lead.

It answers the brief `docs/adr/briefs/f984-derived-and-mesh-picture-panels.md`
([the file](briefs/f984-derived-and-mesh-picture-panels.md)) and follows
[docs/process/agent-rules.md](../process/agent-rules.md), version 5. Branch `f984-derived-and-mesh-picture-panels` from
main 5f330d8a, scratch `w49i-work/f984-derived-and-mesh-picture-panels-scratch`. It builds on
[ADR 0805](0805-f976-registration-a-view-specification-and-show-view.md) (the view specification `rcfd-view` 1 and
`show_view`), [ADR 0807](0807-f979-registration-live-meshes-settings-and-monitors-on-the-canvas.md) (the live forms, the
`mesh {case}` picture) and [ADR 0738](0738-f809-proposal-derived-pictures-of-a-stored-field-iso-surfaces-streamlines-slices-and-the-length-unit.md)
(`derive_picture` and the Studio's derived pictures).

## What is asked

Roadmap item F-984 (deps F-979), the binding acceptance, read with a script:

> Every limit not stated here is registered in the ADR before the run. The view specification gains panel kinds for the derived pictures of derive_picture (ADR 0738) and a picture of a mesh, additive to version 1 or as a version 2 that still reads version 1; each is drawn in the open Studio by an existing view in its theme, refused with its key when invalid, and shown by an e2e test that drives the open Studio from the rcfd-mcp binary; every default unchanged.

Clauses: **a1** panel kinds for the derived pictures of `derive_picture` and a picture of a mesh, additive to version 1
or a version 2 that reads version 1; **a2** each drawn in the open Studio by an existing view in its theme; **a3** each
refused with its key when invalid; **a4** each shown by an e2e test that drives the open Studio from the `rcfd-mcp`
binary; **a5** every default unchanged.

## What was read

`AGENTS.md`, `docs/process/agent-rules.md` (version 5) and the brief, whole; ADR 0805 and ADR 0807 whole (with their
addenda and answers); ADR 0738 whole; of [ADR 0839](0839-f999-registration-canvas-tools-in-the-project-golden.md) the
head, the findings and D1; of `crates/rcfd-workspace/src/view.rs` lines 1 to 670 (the kinds, `view_errors`,
`panel_errors`, the references, `show_view`, `read_view`), `export_view` and `panel_html` (lines 1665 to 1700, 1843 to
2210), the module outline; of `crates/rcfd-workspace/src/derive.rs` lines 1 to 290 and 450 to 651 (the arguments, the
snapshot, the store's fields, `iso`'s range check, `slice_kind`, `derive_picture`); of `crates/rcfd-workspace/src/meshes.rs`
`build_case_mesh` and the reading part of `import_mesh`; of `crates/rcfd-post/src/picture.rs` `Layers` and `mesh_layers`;
of `crates/rcfd-mcp/src/project.rs` the entries of `show_view`, `read_view`, `export_view`; the heads of every committed
`*.mutation.patch` that touches `view.rs`; of the Studio `src/renderer/canvas/Canvas.tsx` and `canvas.css` whole, of
`src/renderer/field/FieldViewport.tsx` lines 1 to 250 and 680 to 830, of `DerivedControls.tsx` `useDerived`, of
`derived.ts` `availability`, `Rake`, `rakeEnds`, `startRake`, `Cut`, `middleCut`, of `glb.ts` `cutOf`, `isoOf`,
`linesOf`, of `FieldCanvas.tsx` the iso layer (lines 276 to 300, 655 to 692), the head of `case/MeshPreview.tsx`, of
`src/shared/data.ts` `DERIVE_KINDS` and `DeriveArgs`, of `src/main/data/bridge.ts` `parseDeriveArgs`, of
`src/main/data/derive.ts` `deriveFlags`, of `src/shared/project.ts` `CanvasKind` and `CanvasPanel`;
`tests/e2e/canvas-f979-a1.spec.ts` lines 1 to 220, the heads of `tests/support/runner.ts` and `tests/support/project.ts`;
of `tests/unit/derive-bridge.spec.ts` its refusal of an unknown kind (line 47); of
[docs/service-protocol.md](../service-protocol.md) `session.create` and `mesh.preview`; the run records of
`example-projects/axial-fan` (`run.json`). Bytes read: about 240 000.

## Findings of the reading (before any code)

1. **What the Studio already draws of `derive_picture`'s kinds.** `derive_picture` has four kinds, `iso`, `streamlines`,
   `slice` and `cut_surface` (`derive.rs` `KINDS`). The field view (`FieldViewport`) draws three of them from the engine's
   GLB (`rcfd post derive` through the data port, ADR 0738 "Built, Studio half"): the cut surface with its arrows
   (`cut_surface`), the iso-surface of the shown field (`iso`, coloured through the field's table, the stored surface
   hidden while it stands in), and streamlines from a rake through the middle of the domain (`streamlines`). It asks for
   them from its own state (`cutAsked`, `vectorsAsked`, `isoLevel`, `rakeAsked`), set by its controls only. Its hooks
   `data-cut`, `data-arrows`, `data-iso` and `data-streamlines` say what the engine gave once it is drawn on the GPU.
2. **`slice` is not drawn by the Studio.** The data port refuses it (`DERIVE_KINDS` is `cut_surface`, `iso`,
   `streamlines`; `parseDeriveArgs`). Its GLB is the same form as an iso-surface's (triangles with `POSITION`, `_CELL` and
   `_VALUE`, the cell value at each corner; `slice_kind`), which `isoOf` reads and the field canvas's iso layer draws
   coloured by `_VALUE` through the same table. The existing view for a slice is therefore the field view's iso layer,
   with the data port taking `slice` (`field`, `axis`, `at`). `deriveFlags` already passes `--field`, `--axis`, `--at`.
   The only test that pins the port's kinds, `derive-bridge.spec.ts` line 47, matches the refusal by the regular
   expression `/args.kind must be one of cut_surface, iso, streamlines/`, which a list with `slice` appended still matches.
3. **A picture of a mesh: what is left after F-979.** F-979 draws the mesh of a case (`mesh {case}`, `MeshPreview` on a
   session made from the case file). A `mesh {mesh}` panel, an entry of `meshes/`, shows the project home's row; ADR 0807
   "Not covered" says a picture of a mesh file that no case names "would need a case to build it". The picture of F-984 is
   therefore the picture of a `meshes/` entry.
4. **A mesh file builds from a session with only its mesh.** On the unchanged tree `rcfd serve --stdio --ui` answered
   `session.create {settings: {mesh: {file: "crates/rcfd-io/tests/data/hex_v2.2_ascii.msh"}}, base_dir: <checkout>}` with
   a session, and `mesh.preview` of it with a store of 400 cells, 882 points and three patches (`two_d` true). So
   `MeshPreview`, the existing view of a mesh, draws a `meshes/` entry on a session made from `{settings: {mesh: {file:
   <entry>}}, base_dir: <project folder>}`, the same way the case editor's sessions are made (`session.create`), with no
   case file written. The engine reads such a case as `Case::from_json_in` does; `build_case_mesh` confines the file to
   the project and builds it with the solver's readers.
5. **The example store for the pictures.** `example-projects/axial-fan`, run `r-20261030T223519-0489`: a 3D store (ten
   snapshots, the last at step 1500), fields `ux`, `uy`, `uz`, `p`, `nut`, bounds z 0 to 0.4 m. On the unchanged tree
   `rcfd post derive` gave: `iso` of `p` at 0 (field range -441.357 to 403.389), 16 441 triangles; `slice` of `p` at z =
   0.2, a non-empty slice; at z = 0 (the boundary) 0 triangles; `cut_surface --vectors`, 981 arrows, `two_d` false. The
   quick-start cavity's store is 2D (`two_d` true), where the field view refuses an iso-surface and a cut (`availability`).
6. **Where a new kind reaches other code.** `export_view` validates with `view_errors` and draws with `panel_html`, whose
   last arm answers an unknown kind with -32000 "'<kind>' is not a kind the page draws". A view with a new kind would
   reach that arm. The canvas's `Panel` switch renders nothing for an unknown kind. The `show_view` description lists the
   kinds and their keys (ADR 0838); the project golden of ADR 0839 holds that description, so naming the new kinds there
   is a changed entry, not an additive edit (rule 3). F-977's layouts make only existing kinds. No other code reads
   `KINDS`. The reason of an unknown kind lists every kind; the only test of its text, `canvas-f976.spec.ts` line 156,
   checks `toContain("'chart' is not a kind")`.
7. **Committed mutation patches on `view.rs`** (F-976, F-977, F-978, F-979, F-980, F-996 and `view.mutation.patch`) apply
   by their context lines; none of their hunks' lines is changed below.

## Design

### D1. Two kinds, additive to `rcfd-view` version 1

A specification `show_view` accepted before is accepted now with the same meaning; the version stays 1. Two kinds are
added after F-978's `process`, as `KINDS_F984 = ["picture", "mesh_picture"]`, and the reason of an unknown kind lists
them last. `KINDS` and every check of the earlier kinds are unchanged.

**`picture`**: one derived picture of `derive_picture` of a stored snapshot, named by the key `picture`.

| key | required | what is checked | error key |
|---|---|---|---|
| `kind`, `title` | as every panel | as every panel | |
| `run`, `field`, `snapshot` | `run`, `field` | as the `field` panel (`field_ref`: the run's store, the field stored at the snapshot, default the last) | `.run`, `.field`, `.snapshot` |
| `picture` | yes | one of `iso`, `streamlines`, `slice`, `cut_surface` | `.picture` |
| `level` | `iso` | a finite number strictly inside the field's range at the snapshot (the rule of `derive.rs` `iso`) | `.level` |
| `axis` | `slice`; optional for `cut_surface`, `streamlines` | `x`, `y` or `z` | `.axis` |
| `at` | `slice`; with `axis` for `cut_surface` | a finite number strictly inside the stored surface's bounds along `axis` | `.at` |
| `keep` | optional, `cut_surface` with `axis` | `below` or `above` (default `below`) | `.keep` |
| `vectors` | optional, `cut_surface` | a boolean (default false) | `.vectors` |
| `seeds` | optional, `streamlines` | an integer 1 to 1000 (the port's `MAX_RAKE_SEEDS`), default the field view's 15 | `.seeds` |

The keys allowed are those of the row's picture only (an `axis` on an `iso` panel is refused at `.axis` as a key that is
not allowed). Further checks, from what the field view would refuse (`availability`) and what the engine refuses
(`derive.rs`): `iso` and `slice` need a cell field (`.field`); `iso` on a 2D store (`mesh_layers` `two_d`) is refused at
`.picture`; a `cut_surface` with neither `axis` nor `vectors: true` at `.picture`; `axis` with no `at` at `.at`, `at`
with no `axis` at `.axis`, `keep` with no `axis` at `.keep`; a cut `axis` on a 2D store at `.axis`; `vectors: true` and
`streamlines` need the stored `ux` and `uy` at the snapshot (`.vectors`, `.picture`). Reasons name the problem in a
sentence, as the other refusals.

**`mesh_picture`**: the picture of a mesh of `meshes/`. Keys `kind`, `title`?, `mesh` (required). Checked: listed by
`list_meshes` (`mesh_ref`, as `mesh {mesh}`), and builds as a mesh: `Case::from_json_in({mesh: {file: <mesh>}}, root)`
then `build_case_mesh`; a file no reader reads is refused at `.mesh` with "does not read as a mesh" and the engine's
message.

`read_view` gives nothing new (no member for these kinds). `export_view` of a view with either kind is refused with 1003
at `panels[i].kind`, "is not a kind the exported page draws (F-984: shown in the Studio only)", before anything is
written (finding 6; question Q2).

### D2. The Studio (owned parts, named here)

- `src/shared/project.ts`: `CanvasKind` gains `picture` and `mesh_picture`; `CanvasPanel` gains `picture`, `level`,
  `axis`, `at`, `keep`, `vectors`, `seeds` (optional).
- `src/renderer/canvas/Canvas.tsx`: `picture` is drawn by `FieldViewport` on `runs/<id>/fields` at the panel's snapshot
  (default the last), with the panel's field, through the canvas's `FieldPanel`, which passes the new optional prop
  `picture`; `mesh_picture` by `MeshPreview` on a session made by `session.create {settings: {mesh: {file}}, base_dir:
  <folder>}` (finding 4), out of the undo history, closed when the panel goes (as F-979's `CaseMeshPanel`). No new
  CSS: the views are drawn in their own styles and the canvas's tokens.
- `src/renderer/field/FieldViewport.tsx`: an optional prop `picture` (absent: everything as before, byte for byte the same
  requests and hooks). Given, it seeds the view's own state once: `iso` the iso level (the level as given); `cut_surface`
  the cut (`axis`, `at` as an f32, `keep`) and the arrows; `streamlines` the rake (`axis`, default `startRake`'s; `n`
  the seeds, default 15) once the surface's layers are read; `slice` asks the engine for `{kind: "slice", field, axis,
  at}` of the shown snapshot (`useDerived`) and draws its triangles in the iso layer (`isoOf`), in place of the surface,
  where no iso-surface is asked. Its new hook `data-slice` (triangle count, once drawn) is written only for a slice. The
  controls stay usable.
- `src/shared/data.ts` and `src/main/data/bridge.ts`: `DERIVE_KINDS` gains `slice` (appended), and `parseDeriveArgs`
  takes `slice` with exactly `field`, `axis`, `at` (all three required). These two files are outside the brief's
  `src/renderer/` and are named here because the slice cannot be drawn without them (finding 2); taken on the
  maintainer's standing instruction of 2026-11-11 (take the recommendation).

The canvas computes nothing (G16, G23): every picture is the engine's GLB or mesh store, drawn by the existing views.

### D3. The project golden

None. No tool, description or schema changes; the golden of ADR 0839 and every tool-list test stay as they are. The
`show_view` description does not name the two kinds (question Q1).

## Checks (rule 14)

Release profile, `CARGO_TARGET_DIR` in the scratch folder. New tests: unit tests in `crates/rcfd-workspace/src/view.rs`
(V9, V10), `crates/rcfd-mcp/tests/canvas_picture_f984.rs` (B5 to B7), `apps/studio-web/tests/unit/canvas-f984.spec.ts`
(U3), `apps/studio-web/tests/e2e/canvas-f984.spec.ts` (E1 to E4). The test project: a copy of `example-projects/axial-fan`
with `meshes/hex.msh` (a copy of `crates/rcfd-io/tests/data/hex_v2.2_ascii.msh`) and `meshes/box.msh` (the text
`$MeshFormat\n2.2 0 8\n$EndMeshFormat\n`, as `canvas-f979-a1.spec.ts` writes it). Run `r-20261030T223519-0489` is R. The
picture view P has two columns and five panels: 0 `picture` {R, `p`, `iso`, level 0}; 1 `picture` {R, `p`, `slice`,
axis `z`, at 0.2}; 2 `picture` {R, `p`, `cut_surface`, axis `z`, at 0.2, keep `below`, vectors true}; 3 `picture` {R,
`p`, `streamlines`, seeds 10}; 4 `mesh_picture` {`meshes/hex.msh`}.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V9 | a1 | `view.rs` unit test: P, and P's panels with F-976's seven kinds in one view of 8 panels or fewer, on the test project | accepted, no error | F-984 acceptance; D1 | accepted | exact | code verification |
| V10 | a1, a3 | `view.rs` unit test, 18 invalid views on the test project (and the quick-start example for the 2D rows), each one panel: picture missing; picture `volume`; iso without level; iso level 500; iso field `nope`; iso on the quick-start 2D run; slice without axis; slice axis `w`; slice at 0.4; cut_surface axis without at; cut_surface with neither axis nor vectors; cut_surface keep `left`; cut_surface axis on the 2D run; streamlines seeds 0; iso with a key `axis`; snapshot 99; mesh_picture `meshes/box.msh`; mesh_picture `meshes/none.msh` | each refused with one error at the registered key (`.picture`, `.picture`, `.level`, `.level`, `.field`, `.picture`, `.axis`, `.axis`, `.at`, `.at`, `.picture`, `.keep`, `.axis`, `.seeds`, `.axis`, `.snapshot`, `.mesh`, `.mesh`, each under `panels[0]`) and a reason that names the problem; 18 of 18 | F-976 acceptance ("refused with the key and the reason"); F-984 acceptance ("refused with its key") | 18 of 18 | exact | code verification |
| B5 | a1 | binary: an `rcfd-mcp --project --canvas` process and a client process; `show_view` of P | shown, `studios` 1, `panels` 5; the canvas's `read_view` `view` equal to P as JSON; its keys exactly `exists`, `path`, `id`, `hash`, `shown`, `actor`, `reason`, `view` | F-984 acceptance; ADR 0805 D2 | as stated | exact | code verification |
| B6 | a3 | binary: after B5, `show_view` of P with panel 0's level 500, and of a `mesh_picture` of `meshes/box.msh` | each 1003 with `data.errors[0].key` `panels[0].level` and `panels[0].mesh`; `.rcfd/views/current.json` and the journal byte-identical after them | F-976 acceptance ("the shown view is unchanged") | as stated | exact | code verification |
| B7 | a5 | binary: `export_view` of P | 1003 at `panels[0].kind`; no `exports/` file written; the journal byte-identical | finding 6; rule 3 | as stated | exact | unchanged default output |
| U3 | a2 | Studio unit: `parseDeriveArgs` | `{kind: slice, field: p, axis: 2, at: 0.2}` accepted as given; slice without field, without axis, without at, and with `keep` refused; `deriveFlags` of it `--kind slice --snapshot 9 --field p --axis z --at 0.2 --keep below`; the refusal of kind `volume` names `slice` after the three | D2; finding 2 | as stated | exact | code verification |
| E1 | a1, a2, a4 | e2e: the packaged Studio has the test project open; the test, as MCP client, spawns `rcfd-mcp --project` and calls `show_view` of P | within 1.6 s of the tool's result the canvas root has P's id and 5 panels, panels 0 to 3 each holding a field view (`.fv`) and panel 4 the mesh preview's wrapper; the time is recorded | ADR 0805 D5 (4 periods of `FEED_POLL_MS` 400 ms, ADR 0188 C3-St) | 0.6 s | 2.7 | code verification |
| E2 | a2, a4 | e2e: then, waiting at most 120 s, each picture drawn | panel 0's frame `data-iso` equals the `triangles` of the client's `derive_picture {run R, kind iso, field p, level 0}`; panel 1's `data-slice` equals those of `derive_picture {run R, kind slice, field p, axis z, at 0.2}`; panel 2's `data-cut` is `2 ${Math.fround(0.2)} below` and `data-arrows` equals `stats.vectors.arrows` of `derive_picture {run R, kind cut_surface, axis z, at Math.fround(0.2), keep below, vectors true}`; panel 3's `data-streamlines` an integer 1 to 20 (10 seeds, both directions); panel 4's `.mp` `data-drawn` true and its counts start `400 cells`; each time recorded | G3 (what is drawn is the engine's); finding 5; E2's wait is the bound of the check, not a limit of the acceptance | as stated | exact | code verification |
| E3 | a2 | e2e: the theme | the computed `font-family` and `color` of panel 0's `.fv` and of panel 4's `.mp` each equal the canvas root's (`.cv`, whose equality to `.ph-open` E3 of `canvas-f976.spec.ts` holds); the change adds no CSS file and no colour literal to `Canvas.tsx` | F-984 acceptance ("in its theme"); G23 | equal | exact | code verification |
| E4 | a3, a4 | e2e: `show_view` of P with panel 0's level 500 | an error 1003 at `panels[0].level`; 1.6 s later the canvas still shows E1's id and its 5 panels | F-976 acceptance; ADR 0805 D5 for the wait | as stated | exact | code verification |
| L1 | a5 | unedited existing tests: `canvas_view_f976`, `canvas_live_f979`, `canvas_layout_f977`, `canvas_process_f978`, `export_view_f980`, `export_view_f996`, `derive_picture_adr0738`, `project_list_f270`, `tool_list_f275`; `rcfd-workspace --lib`; `rcfd-mcp --lib` | pass | rule 3; rule 7 | pass | exact | unchanged default output |
| L2 | a2, a5 | `npm ci`, `npm run typecheck` and `npm test` in `apps/studio-web` (every unit and e2e spec, unedited, against the branch's engine; main skips 7 registered tests) | pass (the 7 skipped as on main); the CPU load recorded | rule 7; G13 | pass | exact | unchanged default output |
| L3 | - | `cargo fmt -p rcfd-workspace -p rcfd-mcp --check`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check` on this item's file; every committed `*.mutation.patch` applies (`git apply --check`) | clean; pass | rule 7; rule 9; rule 16 | pass | exact | code verification |

No shared solver file is touched, so `baseline_hashes` is not run. `python scripts/process_report.py --check` is run last
and its result reported (rule 7).

### Negative controls and mutations (rule 16)

Controls inside the rows: B6 and E4 (a refused view leaves the shown view), V10's rows on the 2D store, B7. Mutations, on
a scratch copy of the final commit, each restored afterwards:

| Id | Mutation | Must fail |
|---|---|---|
| M1 | the range check of `level` removed from `view.rs` | B6 (and V10 row 4) |
| M2 | `mesh_picture`'s build check removed (only `mesh_ref`) | V10 row 17 (and B6) |
| M3 | `parseDeriveArgs` refuses `slice` (`DERIVE_KINDS` without it) | U3 |
| M4 | `FieldViewport` ignores the `slice` picture (no request) | E2 (panel 1's `data-slice`) |
| M5 | `export_view`'s refusal of the two kinds removed | B7 |

M1 is committed as `crates/rcfd-mcp/tests/canvas_picture_f984.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --test canvas_picture_f984 --target-dir target/mutation`. M3 is run with
the Studio's unit project only; M4 with a build and package of the scratch copy and `canvas-f984.spec.ts` alone.

## Size

Size (agent): done; 1; 2; 2; 240000

(Expected outcome done; one further registration, an amendment, expected; two heavy runs on the shared machine, the whole
`npm test` and the packaged build of M4; two questions for the maintainer; about 240 000 bytes read.)

## Decision rule

**done** for F-984 if each new panel kind is read, drawn and refused as registered (V9, V10, B5, B6, U3, E1, E2, E4),
the e2e test shows each from the `rcfd-mcp` binary (E1, E2), every other panel and default is unchanged (B7, E3, L1, L3),
`npm test` passes (L2) and each of M1 to M5 is caught; **partial** otherwise, naming the check that missed. A missed
limit is recorded with its number and held as a `*_known_miss` record (rule 2).

## Not covered

- The `speed` field of `derive_picture` and its `points` and `patch` seeds: the field view shows stored fields and a rake
  only (ADR 0738 "Built, Studio half").
- A picture panel that follows a case's newest run or a live run's snapshot (F-986).
- The exported page of the two kinds (Q2); the description of `show_view` (Q1).
- Two Studios, Linux and macOS, as in ADR 0805.

## Open questions for the maintainer

- **Q1. The description of `show_view`.** It names every form of the earlier kinds (ADR 0838) and not the two of D1.
  (a) the lead changes it and re-records the project golden (an entry changed, not the additive class), as F-987 did
  for F-979; (b) leave it, the kinds named in `docs/mcp-tools.md` and in the refusal's reason only. Recommendation: (a),
  as an item of its own, since the description is what Claude reads. Not taken here (rule 3).
- **Q2. The exported page of a picture panel (scope).** (a) `export_view` refuses the two kinds (D1); (b) an item that
  draws them in the page (the mesh as `mesh {case}` is drawn there, the pictures as inline SVG of the engine's GLB).
  Recommendation: (b), as an item of its own after F-984.

The deviation from the brief's list of files (D2: `src/shared/data.ts` and `src/main/data/bridge.ts`) is taken on the
maintainer's standing instruction of 2026-11-11 (take the recommendation), recommendation: accept it, since without it
the slice of `derive_picture` has no view.

## Amendment 1 (2026-11-29): finding 4 corrected, the mesh picture's session names its source

Written after the registration's commit and before any code or run of F-984's checks; nothing above is changed.

**What was wrong.** Finding 4 read the 400 cells of `mesh.preview` as the mesh of `hex_v2.2_ascii.msh`. A second
session on the unchanged tree, `{settings: {mesh: {file: "meshes/box.msh"}}}` with `box.msh` the three-line text of the
test project (no cells), also gave 400 cells and the same mesh hash `f706d550c5b4ea25`: without `mesh.source` the case
builds its default generator, and `mesh.file` is not read. With `{settings: {mesh: {source: "file", file:
"meshes/hex.msh"}}}` the preview is 64 cells, 240 faces, patches `inlet`, `outlet`, `walls`, bounds 0 to 2 by 0 to 1 by 0
to 1 (hash `81176da887c0f68b`); with `box.msh` it is refused, 1003 "gmsh: no 3D cells found" at `mesh.file`.

**Corrected design.** In D1 (the engine's check of `mesh_picture`) and D2 (the Studio's session), the case is
`{mesh: {source: "file", file: <mesh>}}`. Nothing else of D1, D2 or D3 changes.

**Corrected check.** E2's clause for panel 4 reads: its `.mp` `data-drawn` true and its counts start `64 cells` (not
`400 cells`). Every other row, limit, mutation and the decision rule are unchanged.

## Addendum 1: results (2026-11-29)

Written after the runs; nothing above is changed. Release profile, `CARGO_TARGET_DIR` in the scratch folder. Commits:
b6a3caf1 (this registration), e5cc9255 (amendment 1), 200df637 (engine and its tests), 9f93a345 (Studio and its
tests), f39e8b65 (`cargo fmt`, whitespace and trailing commas only), 76eb12ed (the committed mutation), then this
addendum and the proposal. Each registered run was made once, with these deviations: `npm run typecheck` was run once
before `npm test` (exit 0; L2 names it); after the registered `rcfd-workspace --lib` run, V9 and V10 were run a second
time with the filter `f984` only to print their names (both passed both times); the first attempts of M3 and M4 did not
decide (below).

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| V9 | P, and P with F-976's kinds, accepted | no error for either (`rcfd-workspace --lib`: 24 passed, 0 failed) | yes |
| V10 | 18 of 18 refused with one error at the registered key | 18 of 18 | yes |
| B5 | shown, `studios` 1, `panels` 5; `read_view` view equal to P; F-976's eight keys | as registered (`canvas_picture_f984`: 1 passed) | yes |
| B6 | 1003 at `panels[0].level` and `panels[0].mesh`; file and journal unchanged | 1003, "500 is not inside the range of 'p' at snapshot 9, -441.3572692871094 to 403.3893737792969"; 1003, "meshes/box.msh: does not read as a mesh (... gmsh: no 3D cells found ...)"; both byte-identical | yes |
| B7 | `export_view` of P 1003 at `panels[0].kind`; nothing written | 1003 at `panels[0].kind` (and panels 1 to 4); no `exports/` file; journal byte-identical | yes |
| U3 | the slice taken and refused as registered; its flags | 2 passed (in the whole `npm test`) | yes |
| E1 | 5 panels with their views within 1.6 s | 454 ms | yes |
| E2 | each picture as the engine gives it | iso 16 441 triangles, slice 4 882 (each equal to `derive_picture`'s), `data-cut` `2 0.20000000298023224 below`, 981 arrows (equal), 12 streamlines (1 to 20), the mesh drawn with 64 cells; drawn 349 ms to 1 185 ms after the `derive_picture` calls (recorded) | yes |
| E3 | font and ink of `.fv` and `.mp` equal the canvas root's; no colour literal in `Canvas.tsx` | Archivo, rgb(29, 58, 95) for all three; none | yes |
| E4 | 1003 at `panels[0].level`; E1's view shown 1.6 s later | as registered | yes |
| L1 | the named files and `--lib` pass unedited | `rcfd-mcp --lib` 18 passed (1 ignored, a known miss); `canvas_view_f976` 4, `canvas_live_f979` 2, `canvas_layout_f977` 1, `canvas_process_f978` 1 (1 ignored record), `export_view_f980` 4 (2 ignored records), `export_view_f996` 2 (1 ignored record), `derive_picture_adr0738` 2, `project_list_f270` 1, `tool_list_f275` 8 passed; `rcfd-workspace --lib` 24 passed | yes |
| L2 | `npm ci`, typecheck and `npm test` pass, 7 skipped as on main | `npm ci` exit 0; typecheck exit 0; `npm test` 927 passed, 7 skipped, 0 failed, 15.4 min (12:20:51 to 12:36:25); CPU load of the machine in that time, 30 samples at 30 s: mean 75 %, largest 100 % | yes |
| L3 | fmt clean; clippy clean; `docs_site`; proposal check; every committed patch applies | `cargo fmt -p rcfd-workspace -p rcfd-mcp --check` **failed**: line wrapping in `view.rs` (two calls of `e(..)` and `format!`, and the lines of the unit tests) and `canvas_picture_f984.rs` (five calls); clippy exit 0; 106 patches, all apply; `docs_site` and the proposal check below | **no** |

L3's miss has its cause in the code as committed in 200df637: it was not formatted. `cargo fmt` was then run and its
change committed alone (f39e8b65); with all whitespace and commas taken out, both files are the same text before and
after it, so no test result depends on it. The fmt check was not run again on this branch: the lead's push runs it.

### Mutations

| Id | Caught by |
|---|---|
| M1 (no range check of `level`; committed as `canvas_picture_f984.mutation.patch`) | B6 (`canvas_picture_f984.rs` line 77: the level-500 view was shown) |
| M2 (no build check of `mesh_picture`) | V10 (row 17: `meshes/box.msh` accepted) |
| M3 (`DERIVE_KINDS` without `slice`) | U3 (the slice refused: "args.kind must be one of cut_surface, iso, streamlines") |
| M4 (the field view asks for no slice) | E2 (panel 1's `data-slice` empty after 120 s; E1 passed, 549 ms) |
| M5 (no refusal of the two kinds in `export_view`) | B7 (-32000 "'picture' is not a kind the page draws") |

M3's first attempt ran no test (a wrong command line of Playwright); M4's first attempt did not compile (TypeScript
lost the narrowing of `picture` behind `false &&`) and its second did not package (the packager looks for the engine in
`CARGO_TARGET_DIR`, which the script had not set). Each was then run once and caught. M4 was run with the scratch
copy's own `npm ci`, build and package. No process of these runs was left.

Not run: `baseline_hashes` (no shared solver file). `python scripts/process_report.py --check`: below.

Actual size: partial; 1 further registration (amendment 1); 2 heavy runs (`npm test` 15.4 min; the M4 build, package
and spec, three attempts); 2 questions; about 250 000 bytes read.

Decision by the registered rule: **partial**, because L3 missed (the fmt check of the code commit). Every behaviour row
(V9, V10, B5 to B7, U3, E1 to E4), L1, L2 and every mutation hold.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0854, 2026-11-29, partial: the view specification gains the kinds picture (iso, streamlines, slice, cut_surface of derive_picture, drawn by the field view, the slice in its iso layer) and mesh_picture (a mesh of meshes/, drawn by MeshPreview), additive to version 1 and refused at their keys; the open Studio shows all five panels 454 ms after show_view and each picture as derive_picture gives it; npm test 927 passed; 5 of 5 mutations caught, one committed; L3 missed: the code commit was not formatted (fixed in a whitespace-only commit).

> Gap: Every behaviour row, the whole npm test (927 passed) and all five mutations hold. Missing: the registered fmt check of the code commit failed (line wrapping only; cargo fmt committed alone after it, the text otherwise the same) and was not run again. Also open: show_view's description does not name picture and mesh_picture (Q1), and export_view refuses them (Q2).

> Follow-ups: none.

The same entries are `docs/roadmap/proposals/0854-F-984.json`.

## Addendum 2: the last checks (2026-11-29)

Written after addendum 1 (e526de40); nothing above is changed. L3's remaining parts: `python scripts/roadmap_proposals.py
check docs/roadmap/proposals/0854-F-984.json` exit 0 ("F-984: todo -> partial; gap set; note + 546 characters");
`cargo test -p rcfd-cli --release --test docs_site` 2 passed, 0 failed. `python scripts/process_report.py --check`: one
failure, "generated file is not current: docs/adr/index.md", left to the lead (rule 7, rule 9). The decision stays
**partial** (L3's fmt check).

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Option (a), as its own item: F-1005 (show_view's description names the two kinds; the golden's changed entry re-recorded by
   the lead).
2. Option (b), after F-984: F-1006 (export_view draws picture and mesh_picture).
3. The two files outside `src/renderer/` (`src/shared/data.ts`, `src/main/data/bridge.ts`), named in the registration: accepted.

F-984 is written done, not the proposed partial, as F-979 was: L3's miss was the formatting of the code commit, fixed by a
whitespace-only commit (f39e8b65) before the merge; `rustfmt --check` of every Rust file the branch changes is clean at its
head, and every other row held. Merged at e28e9017 and pushed at 34ff6550: the push's whole `npm test` passed (927 passed, 0
failed), every selected Rust test passed (`rcfd_workspace` `view::tests::p1_f978` failed once with os error 32, a file held by
another process, and passed on its rerun; reported FLAKY by push_main), and the committed mutation failed as expected.
