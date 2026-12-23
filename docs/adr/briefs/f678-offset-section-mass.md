# Brief: F-678 (lead, 2026-12-23)

Branch: f678-offset-section-mass
Items: F-678
ADR: 1389
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 115154

## Goal

/goal The mass of a warping beam element whose shear centre is not its centroid is consistent with the element's own fields.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/lead-process.md 19382
- docs/adr/0597-f673-registration-load-height-on-the-pre-stressed-modes-of-a-monosymmetric-warping-beam.md 33723
- docs/adr/0553-f627-registration-monosymmetric-thin-walled-sections-for-the-warping-element.md 47708

Then, as needed, the code. The base is e9a48524f, the tip of lead-batch18-1223.

## Task, as the lead gave it (shortened)

> F-678: "Consistent mass of warping sections with a shear-centre offset". The maintainer's decision, 2026-11-18: "the default change is approved; its registration lists the changed results case by case and the records it re-records." So the consistent mass becomes the default for sections with an offset. It covers records in existing tests that move only by this change, each listed with old and new value in the registration or a dated amendment before it is re-recorded. It does not cover `baseline_hashes.rs` (nothing there may move; if a row does, stop) nor loosening of any limit. Sections without an offset stay bit-identical. If a test would have to change in any other way, stop and give file, line, old and new text.
>
> Brief and registration alone before any code: derivation, element matrices, limits, predictions of which results move and by how much, convergence order over at least three meshes, rigid-body mass properties at round-off, symmetry and positive definiteness, frame invariance. Enumerate every use: modal, harmonic, transient, pre-stressed, cyclic, rotating, component mode synthesis, solid cases from files, checkpoints or stored reductions made with the old mass. Code, own new tests, at least four mutations as committed patch files, each caught by the row registered for it. Docs with a sentence for users on which results change and by how much.
>
> Acceptance has two numbers: the lowest unloaded frequency of the fork-supported section of ADR 0553 within 1e-4 of the coupled closed form at 16 elements; the pre-stressed frequencies of ADR 0597 within 1e-2 of their references.

## Standing limits

Clean room, open literature only. Limits are fixed before the run; a missed one is reported as missed and never moved. No push,
no merge, no commit trailers. Two build jobs, two test threads, an own target folder.
