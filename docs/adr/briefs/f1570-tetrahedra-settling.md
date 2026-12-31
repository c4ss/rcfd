# Brief: F-1570, why steady flow on tetrahedra does not settle

Branch: tetrahedra-settling
Items: F-1570
ADR: 1670
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 118663

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite. The item is proposed in ADR 1665, which is not on main yet.

Acceptance, as proposed there:

> A sphere at Reynolds number 100 in a box it blocks by at most 1 percent, laminar, on three meshes of tetrahedra read from Gmsh files, the finest with at least 200 000 cells and at least one with a face above 60 degrees. The cause is named by runs that change one thing each: the velocity correction, the pressure relaxation, the non-orthogonal correctors, the implicit non-orthogonal pressure part of ADR 0198, the limiter and scheme of convection, the tolerance of the linear solver, the symmetry sides, and a run in time that shows whether the flow itself moves. With the settings that follow from it, reachable from a case file, both residuals fall below 1e-6 within 2000 iterations on all three meshes and the drag coefficient of the finest is within 5 percent of 1.092 (Schiller and Naumann). A set-up that will not settle for the cause found gets one message that names the setting to change. Existing cases keep every bit; a new default is a question to the maintainer.

Do: register the possible causes as competing hypotheses, each with the run that would refute it, before any run. A small general case with a known answer beside a mesh like that of the run that showed the fault. An ignored test or a study case, at most two hosted runs of at most 90 minutes each. Then: the cause in plain words, what the author of a case should set, a set-up rule that names it if one can tell, and a correction as an option only if it is needed. No default changes. No edit of existing tests, goldens, mutation patches or `baseline_hashes.rs`.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/0084-wave37a-sheared-mesh-simplec-linearisation.md 34245
- docs/adr/0198-f285-registration-default-steady-kernel-on-the-warped-mesh-w.md 39264
- docs/adr/1403-f1331-registration-the-velocity-residual-that-stands-still-beside-a-symmetry-plane.md 21706
- docs/mesh-quality.md 6935
