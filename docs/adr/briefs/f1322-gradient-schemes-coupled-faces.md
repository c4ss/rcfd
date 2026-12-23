# Brief: F-1322 (lead, 2026-12-23)

Branch: f1322-gradient-schemes-coupled-faces
Items: F-1322
ADR: 1394
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 65655

The lead gave this work in a message; the agent filed it here word for word, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

The convection schemes with a gradient on the coupled faces of a sliding sector as on internal faces, so that `sector_as_annulus` holds with the default scheme.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1357-f1293-registration-case-key-of-a-sliding-sector-that-equals-the-annulus.md 28816
- docs/adr/1350-f1284-registration-the-velocity-excess-of-a-sector-at-the-interface-seam.md 18420

## Task

Next: F-1322, ADR 1394. It matters because linear_upwind is the default scheme, so today the key gains nothing for a user who leaves solver.convection out (2.8e-3 against 3.0e-3). Acceptance: with sector_as_annulus and linear_upwind (and the other gradient schemes, each named) the sector equals the annulus within your registered limit of F-1293, laminar and SST, order case and second mesh; SV304 then no longer fires for them; without the key every case keeps its bits, also cases with linear_upwind on sliding pairs; whatever is not reached is refused or warned by name. Look first whether the difference comes from the gradient at the interface cells, the limiter or the reconstruction to the face, by one-change runs, and register the cause before the remedy. State the change in accuracy against a solution that is not only sector against annulus (uniform flow, swirl, or the order case).

Set component_diagonal = "corrected" wherever your cases have symmetry planes; "averaged" brakes the flow there (F-1313, ADR 1382).

Base lead-batch18-1223, new branch f1322-gradient-schemes-coupled-faces; brief and registration alone before code; 2 jobs, 2 threads; no builds in a Studio phase that I announce. You may delete your f1293 build folder.
