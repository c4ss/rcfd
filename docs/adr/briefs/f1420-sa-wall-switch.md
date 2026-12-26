# Brief: F-1420 (lead, 2026-12-25)

Branch: f1420-sa-wall-switch
Items: F-1420
ADR: 1541
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; 163169

The lead gave this work as a message, not as a file; the agent filed it here, shortened. The reading list is the agent's.

## Goal

/goal F-1420 meets its acceptance text in docs/roadmap.json, handed back as a draft pull request against main with green checks, or the rows it misses are stated with their causes.

## Reading list

- docs/process/agent-rules.md 15042
- docs/process/tolerances.md 2978
- docs/adr/1530-f1396-registration-the-nutilde-residual-that-stalls-at-15-degrees.md 19819
- docs/adr/1476-f1221-registration-sa-flat-plate-mesh-study-that-converges.md 19572
- docs/adr/0168-job49e-sa-wall-treatment-in-the-buffer-layer.md 40947
- docs/adr/1484-f1384-registration-sa-destruction-term-with-the-derivative-of-fw.md 20609
- crates/rcfd-turb/src/sa.rs 44202

In part: ADR 0760, the case SA-a15.

## Task

> An opt-in setting with which the Spalart-Allmaras wall mode auto passes continuously between the transport equation and the value of Spalding's law over a band of y+, instead of a step at y+ 5. Say first, from open literature with source, how others blend SA at the wall, and derive the band rather than fit it to the cases. Limits are fixed and committed before the first run. The default keeps its bits. If smoothing removes the step but worsens the wall friction in the buffer layer, say so with numbers. At least one planted fault is caught by its own test. Long runs go into a workflow file on a gate branch, at most 2 jobs at a time. Only additive edits of goldens are approved.
