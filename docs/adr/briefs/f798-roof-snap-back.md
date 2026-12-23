# Brief: F-798 (lead, 2026-12-23)

Branch: f798-roof-snap-back
Items: F-798
ADR: 1391
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 2; 0; 87682

## Goal

/goal The thin hinged cylindrical roof is traced through both limit points and its snap-back, and compared with the published table.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0716-f610-registration-hinged-cylindrical-roof-limit-load-against-a-published-reference.md 19881
- docs/adr/0522-f585-registration-corotated-shells-in-arc-length-and-nonlinear-transient.md 50482

Then, as needed, the code. The base is 90e3237ad, the tip of lead-batch18-1223. The brief named the arc-length work of
"ADR 0585"; that is item F-585, ADR 0522 (ADR 0585 is F-661, another subject).

## Task, as the lead gave it (shortened)

> F-798: "Hinged cylindrical roof of thickness 6.35 through its snap-back against the published table". The source is Sze, Liu and Lo (2004), saved by the maintainer on 2026-11-17 for this item. Table 9d is the isotropic roof of thickness 6.35; the text extraction scrambles the column order, so read the page images, transcribe twice independently and compare. Known discrepancy: 24x24 S4R with Riks in the table, 16x16 in the text; Pmax = 3000 is a shared caption (12.7 check: 0.7421*3000 = 2226.3, as in F-610). Record the numbers with citation only: no page image, no copied text, no PDF. No browser and no download.
>
> Clean room: the paper is published literature and its tabulated values are a reference; nothing else of any vendor program is used or copied.
>
> Acceptance as on the roadmap: Shell4 and Shell3 quarter models by arc length through both limit points and the snap-back, limit loads within 2 percent of the tabulated values, deflection of the rising branch within a limit registered before the run. Register also mesh convergence on three meshes, step-size independence, a negative control and at least three mutations. If the table's own mesh keeps it more than 2 percent from the converged value, that is reported as missed, not moved.

## Standing limits

Limits are fixed before the run; a missed one is reported as missed and never moved. No push, no merge, no commit trailers,
no edit of an existing test. Two build jobs, two test threads, an own target folder.
