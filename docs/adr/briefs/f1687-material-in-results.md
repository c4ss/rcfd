# Brief: F-1687, a solid result says which material and which body a cell belongs to

Branch: f1687-material-in-results
Items: F-1687
ADR: 1771
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; -; -; -; 60000

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The points below, as a draft pull request.

1. The `.vtu` of a solid case has cell arrays with the material and with the body or element set, as integers. The names of the numbers can be read from the file and from the report. Sets that overlap have a stated rule.
2. The report has for each material, and for each body when bodies are named, the largest von Mises stress with its place and load state, and the smallest safety against yield and fatigue where the case has strengths. The smallest safety of the whole part names its material.
3. The same gap is looked for beside it: a nodal stress over a border of materials, samples and probes, the summary of the command, the windows of Studio. What is small is repaired, the rest is written down.
4. Arrays and numbers that are there today keep every bit. A test that breaks is not edited but named for the maintainer.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1699-f1616-registration-the-surfaces-of-a-solid-run-have-their-names.md 9400
- docs/adr/1333-f1256-registration-nodal-stress-per-material-in-a-static-solid-case.md 9000
- crates/rcfd-post/src/solid_output.rs 24000
