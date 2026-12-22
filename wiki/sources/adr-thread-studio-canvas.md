---
type: source
tags: [adr-thread, studio, canvas, mcp, export, quiet-architecture]
sources: [doc-studio-guardrails, doc-mcp-tools]
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: the Studio as Claude's canvas, live panels and the exported page (F-976 to F-1008, F-1146 to F-1153)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread: two records of the maintainer's direction (ADRs 0803 and 0825) and the registrations that follow from them.
**How read:** ADRs 0803 and 0825 in full; every other ADR only by digest (title, status, roadmap note, answers), so no measured number of theirs is repeated here.

On 2026-11-26 the maintainer changed what the Studio is for: Claude drives it and shows results in it, and a person reads and asks. The views stay, the navigation by hand goes. ADR 0803 records the direction; the items after it build a view as a small JSON specification that the engine checks and the open Studio draws.

## Current state

- **The direction (ADR 0803).** Guardrails G15 (a UI path for every engine capability) and G19 are retired, G16 is kept as a principle, and G23 "Claude drives the canvas" is new ([[studio-guardrails]]). The items F-151, F-264, F-266, F-293, F-448, F-813 and F-830 were retired with it.
- **A view (F-976, done).** `show_view` sends a specification `rcfd-view` version 1 and `read_view` reads the shown one back. An invalid view is refused at its key and the shown view stays.
- **Live panels (all done).** Meshes, settings and monitors (F-979), the layout chosen by the category of the case (F-977), derived pictures and mesh pictures (F-984), plot and field panels that follow the newest run of a case (F-986) or the new snapshots of a run (F-1008, F-1146). A panel finishes its picture before it moves on (F-1148, F-1149), and the two views behind it share one camera and the user's choices (F-1150, F-1151).
- **The process view of a case (F-978, done)** shows the steps of the work with actor and reason. It needed five registrations, because an edit of a case file was refused under load ([[adr-thread-studio-reliability]]).
- **The exported page (F-980, done).** `export_view` writes a view as one HTML file without a script. It now carries the Studio's fonts (F-994), whole-number steps (F-993) and the picture kinds (F-1006). The process panel in the page (F-996) is partial: no whole `npm test` has passed under an unamended registration.
- **The quiet rule (ADR 0825).** The word budget per surface is replaced by four layers: what is seen at a glance is separate from what is there for audit; one check forbids prose and machine strings everywhere; panels take typed slots and one number formatter; a review looks at the image alone.
- **The quiet rule is not yet met everywhere.** F-995 is partial and F-1152 (the Studio's own views through the slots) is not started; the Canvas panels are done (F-1153).
- **The retirement of the older screens** is partial (F-981). The case editor and the settings surface go in F-985, not started.
- **Structural runs in a project** work and have their layout (F-990, done).

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0803](../../docs/adr/0803-the-studio-as-claudes-canvas-record.md) | 2026-11-26 | record of the maintainer | F-976 to F-981 | The Studio as Claude's canvas | direction recorded; G15 and G19 retired, G23 new |  |
| [0805](../../docs/adr/0805-f976-registration-a-view-specification-and-show-view.md) | 2026-11-26 | registration | F-976 | View specification, `show_view`, `read_view` | done |  |
| [0807](../../docs/adr/0807-f979-registration-live-meshes-settings-and-monitors-on-the-canvas.md) | 2026-11-26 | registration | F-979 | Meshes, settings and monitors live | done |  |
| [0808](../../docs/adr/0808-f981-registration-retire-the-g15-coverage-map-and-the-first-path.md) | 2026-11-26 | registration | F-981 | Retire the coverage map of G15 and the first path | partial; case editor to F-985 |  |
| [0817](../../docs/adr/0817-f977-registration-layouts-chosen-by-the-case-category.md) | 2026-11-26 | registration | F-977 | Layout by the category of the case | done |  |
| [0823](../../docs/adr/0823-f980-registration-a-view-exported-as-one-self-contained-html-page.md) | 2026-11-27 | registration | F-980 | A view as one self-contained HTML page | done |  |
| [0825](../../docs/adr/0825-g22-four-layer-quiet-architecture-record.md) | 2026-11-27 | record of the maintainer | F-833, F-995 | G22 as a four-layer quiet architecture | recorded; applied to the exported page at once |  |
| [0826](../../docs/adr/0826-f978-registration-the-process-view-of-a-case.md) | 2026-11-27 | registration | F-978 | The process view of a case | partial | [0836](../../docs/adr/0836-f978-registration-b1-to-b3-under-load-after-f998.md) |
| [0828](../../docs/adr/0828-f978-registration-process-view-rows-and-runner-teardowns.md) | 2026-11-27 | registration | F-978 | Its rows, and the end of its runners | partial | [0836](../../docs/adr/0836-f978-registration-b1-to-b3-under-load-after-f998.md) |
| [0830](../../docs/adr/0830-f978-registration-the-refused-edit-case.md) | 2026-11-27 | registration | F-978 | The refused `edit_case` | partial | [0836](../../docs/adr/0836-f978-registration-b1-to-b3-under-load-after-f998.md) |
| [0832](../../docs/adr/0832-f978-registration-the-hold-of-a-refused-file.md) | 2026-11-27 | registration | F-978 | What holds the refused file | partial | [0836](../../docs/adr/0836-f978-registration-b1-to-b3-under-load-after-f998.md) |
| [0836](../../docs/adr/0836-f978-registration-b1-to-b3-under-load-after-f998.md) | 2026-11-27 | registration | F-978 | The checks under load after F-998 | done |  |
| [0837](../../docs/adr/0837-f273-registration-the-reason-of-a-change-on-the-canvas.md) | 2026-11-27 | registration | F-273 | The reason of a change shown on the canvas | done; F-273 is done with it |  |
| [0838](../../docs/adr/0838-f987-registration-show-view-description-names-every-form.md) | 2026-11-27 | registration | F-987 | `show_view` description names every form | done |  |
| [0839](../../docs/adr/0839-f999-registration-canvas-tools-in-the-project-golden.md) | 2026-11-27 | registration | F-999 | The canvas tools in the project golden | done |  |
| [0841](../../docs/adr/0841-f1001-registration-every-added-tool-in-the-project-golden.md) | 2026-11-27 | registration | F-1001 | Every added tool in the project golden | done |  |
| [0842](../../docs/adr/0842-f1002-registration-start-run-in-a-golden-of-its-own.md) | 2026-11-28 | registration | F-1002 | `start_run` in a golden of its own | done |  |
| [0840](../../docs/adr/0840-f990-registration-structural-runs-in-a-project.md) | 2026-11-27 | registration | F-990 | Structural runs in a project | done |  |
| [0844](../../docs/adr/0844-f989-registration-case-facts-estimate-for-mesh-files.md) | 2026-11-28 | registration | F-989 | `case.facts` estimates the cells of a mesh file | partial | [0846](../../docs/adr/0846-f989-registration-cgrid-over-limit-case-that-builds.md) |
| [0846](../../docs/adr/0846-f989-registration-cgrid-over-limit-case-that-builds.md) | 2026-11-28 | registration | F-989 | The same with a case over the limit that builds | done |  |
| [0848](../../docs/adr/0848-f996-registration-the-process-panel-in-an-exported-page.md) | 2026-11-28 | registration | F-996 | The process panel in the exported page | partial | [1090](../../docs/adr/1090-f996-registration-adr-0848-npm-test-run-again-unamended.md), [1094](../../docs/adr/1094-f996-registration-npm-test-with-every-binary-unamended.md) |
| [0854](../../docs/adr/0854-f984-registration-derived-pictures-and-a-mesh-picture-as-canvas-panels.md) | 2026-11-29 | registration | F-984 | Derived pictures and a mesh picture as panels | done |  |
| [0859](../../docs/adr/0859-f986-registration-plot-and-field-panels-that-follow-a-cases-newest-run.md) | 2026-11-29 | registration | F-986 | Panels that follow the newest run of a case | done |  |
| [0860](../../docs/adr/0860-f1005-registration-show-view-description-names-picture-and-mesh-picture.md) | 2026-11-29 | registration | F-1005 | Description names `picture` and `mesh_picture` | done |  |
| [0862](../../docs/adr/0862-f1007-registration-show-view-section-names-every-panel-form.md) | 2026-11-29 | registration | F-1007 | `docs/mcp-tools.md` names every panel form | done |  |
| [1031](../../docs/adr/1031-f1008-registration-a-field-panel-of-a-run-follows-its-new-snapshots.md) | 2026-12-05 | registration | F-1008 | A field panel follows new snapshots of its run | done |  |
| [1032](../../docs/adr/1032-f993-registration-export-page-integer-steps-and-the-whole-e2e.md) | 2026-12-05 | registration | F-993 | Whole-number steps in the exported page | partial | [1036](../../docs/adr/1036-f993-registration-adr-1032-checks-run-again-unamended.md) |
| [1036](../../docs/adr/1036-f993-registration-adr-1032-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-993 | The checks of 1032 unamended | done |  |
| [1037](../../docs/adr/1037-f994-registration-archivo-fonts-embedded-in-an-exported-page.md) | 2026-12-05 | registration | F-994 | The Archivo fonts embedded | partial | [1042](../../docs/adr/1042-f994-registration-adr-1037-checks-run-again-unamended.md) |
| [1042](../../docs/adr/1042-f994-registration-adr-1037-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-994 | The checks of 1037 unamended | done |  |
| [1040](../../docs/adr/1040-f1006-registration-pictures-mesh-pictures-and-case-field-panels-in-an-exported-page.md) | 2026-12-05 | registration | F-1006 | Pictures and field panels of a case in the page | see 1076 | [1070](../../docs/adr/1070-f1006-registration-adr-1040-on-the-current-base.md), [1076](../../docs/adr/1076-f1006-registration-adr-1075-checks-run-again-unamended.md) |
| [1070](../../docs/adr/1070-f1006-registration-adr-1040-on-the-current-base.md) | 2026-12-05 | registration | F-1006 | ADR 1040 on the then current base | see 1076 | [1076](../../docs/adr/1076-f1006-registration-adr-1075-checks-run-again-unamended.md) |
| [1075](../../docs/adr/1075-f1006-registration-u3-and-m3-with-a-second-run.md) | 2026-12-05 | registration | F-1006 | Two of its checks with a second run | see 1076 | [1076](../../docs/adr/1076-f1006-registration-adr-1075-checks-run-again-unamended.md) |
| [1076](../../docs/adr/1076-f1006-registration-adr-1075-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1006 | The checks of 1075 unamended | done |  |
| [1043](../../docs/adr/1043-f1146-registration-a-picture-panel-of-a-run-follows-its-new-snapshots.md) | 2026-12-05 | registration | F-1146 | A picture panel follows new snapshots | partial | [1046](../../docs/adr/1046-f1146-registration-adr-1043-checks-run-again-unamended.md) |
| [1046](../../docs/adr/1046-f1146-registration-adr-1043-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1146 | The checks of 1043 unamended | done |  |
| [1049](../../docs/adr/1049-f1148-registration-a-following-panel-finishes-its-picture-before-it-moves.md) | 2026-12-05 | registration | F-1148 | A panel finishes its picture before it moves | done |  |
| [1051](../../docs/adr/1051-f1149-registration-a-field-panel-naming-a-case-finishes-its-picture-before-it-moves.md) | 2026-12-05 | registration | F-1149 | The same for a field panel that names a case | done |  |
| [1052](../../docs/adr/1052-f1150-registration-following-views-share-one-camera.md) | 2026-12-05 | registration | F-1150 | The two views share one camera | done |  |
| [1053](../../docs/adr/1053-f1151-registration-following-views-share-choices.md) | 2026-12-05 | registration | F-1151 | The two views share the user's choices | done |  |
| [1054](../../docs/adr/1054-f1151-registration-m3-run-again-with-its-catcher-named.md) | 2026-12-05 | registration | F-1151 | One mutation again, with its catcher named | done |  |
| [1056](../../docs/adr/1056-f995-registration-one-universal-quiet-invariant.md) | 2026-12-05 | registration | F-995 | One quiet check over every view | partial |  |
| [1057](../../docs/adr/1057-f1152-registration-studio-views-through-the-quiet-slots.md) | 2026-12-05 | registration | F-1152 | Studio views through the quiet slots | registered; the item is not started in the roadmap |  |
| [1058](../../docs/adr/1058-f1153-registration-canvas-panels-through-the-quiet-slots.md) | 2026-12-05 | registration | F-1153 | Canvas panels through the quiet slots | partial | [1063](../../docs/adr/1063-f1153-registration-run-ids-out-of-sight-and-the-camera-spec.md) |
| [1063](../../docs/adr/1063-f1153-registration-run-ids-out-of-sight-and-the-camera-spec.md) | 2026-12-05 | registration | F-1153 | Run ids out of sight, and the camera spec | done |  |
| [1090](../../docs/adr/1090-f996-registration-adr-0848-npm-test-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-996 | The whole npm test of 0848 again | partial | [1094](../../docs/adr/1094-f996-registration-npm-test-with-every-binary-unamended.md) |
| [1094](../../docs/adr/1094-f996-registration-npm-test-with-every-binary-unamended.md) | 2026-12-05 | registration (re-run) | F-996 | The same with every binary built | partial: `runs.spec.ts:231` failed, a test F-996 does not touch |  |
| [1147](../../docs/adr/1147-f1009-registration-show-view-names-case-plot-and-field.md) | 2026-12-16 | registration | F-1009, F-1161 | Description and docs name `plot {case}` and `field {case, field}` | partial for the set-up of its run; nothing of the text is missing |  |

## Key numbers and limits

- A visible number has 3 to 4 significant digits; the exact value is in the page for audit (ADR 0825, layer 1).
- The check of layer 2 forbids, in what is visible: paragraphs at rest, hashes, run paths, JSON, process ids, ISO times and numbers with six or more decimals (ADR 0825).

## Open questions

- None with the maintainer in the ADRs read. F-985, F-995, F-996 and F-1152 are open work.

## Related

- [[adr-thread-studio-reliability]], [[adr-thread-studio-electron]], [[studio]], [[studio-guardrails]], [[doc-studio-guardrails]], [[doc-studio-coverage]], [[doc-mcp-tools]], [[adr-thread-mcp-tools]], [[claude-plugin]], [[rcfd-workspace]], [[roadmap-studio-desktop-app]], [[adr-thread-studio-engine-entry-points]], [[roadmap-claude-and-the-mcp-server]], [[adr-thread-studio-foundation-crates]]
