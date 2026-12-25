# Brief: F-1430, the settled offset seam stays folded on fine meshes with many cells across the passage (lead, 2026-12-25)

Branch: f1430-offset-seam-fold
Items: F-1430
ADR: 1549
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): done; 0; 1; 0; 110332

Written down by the agent from the lead's message. The size line and the reading list are the agent's.

## Goal

/goal F-1430 (offset-seam-folds-on-fine-meshes) is met clause by clause in a draft pull request with green hosted checks, or each miss is recorded with its number.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1466-f1375-registration-an-offset-seam-mesh-and-the-last-digit.md 15426
- docs/adr/1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md 21693
- crates/rcfd-mesh/src/fan_offset.rs 58171

## Task, in the lead's words

> 1. ADR number 1549. Base origin/main, new worktree and branch f1430-offset-seam-fold. The acceptance is the text in docs/roadmap/proposals/1535-F-1412.json; add F2 and X of ADR 1546 to its list of meshes, since they are what F-1429 needs.
> 2. First the cause: are the fixed cells at the blade folded themselves, or does the minimiser get stuck? Decide it by a measurement on the refused layers before you write a repair.
> 3. Hours: 6 job hours of mesh building, no flow runs, at most 2 jobs at a time.
> 4. The repair as an opt-in value of c_grid_construction is right; every mesh built today keeps its bits. If one more setting of the present value (rounds, start) is enough, prefer that over a new construction.
> 5. Golden files: you may add entries to them yourself as long as no existing entry changes, and list them in the report. If an existing entry, a pinned digest or an existing test would have to change, stop that part and send me file, line, old and new text.
> 6. If no valid mesh exists for F2, say so with the evidence and propose the finest family that can be built, so that F-1429 can be registered on it.

The acceptance (that file is on the branch of F-1412, pull request 1342):

> Every limit not stated here is registered in the ADR before the run. The default fan with n_up 20, n_chord 42, n_down 28, n_nose 6, n_core 3, n_span 42, n_gap 17, n_bl 6, first cell 3.54e-5 m, growth 1.1376 and n_side 56, 57, 58 and 59 is refused by offset_seam_settled with folded layers at r = 0.024 and 0.031 m, while n_side 40 is built. The cause of the fold is named, and either these four meshes are built with every angle at or below 70 degrees and a skewness of at most 4, behind an opt-in, or the message says which counts would be built. Every mesh that is built today keeps its bits.
