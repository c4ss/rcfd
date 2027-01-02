# Brief: F-1768, the flow through each cut of a duct from the solver's face fluxes

Branch: f1768-flow-from-face-fluxes
Items: F-1768
ADR: 1824
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; -; -; -; 84417

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The points below, as a branch.

1. `rcfd post --along` takes the flow through each cut from the solver's face fluxes in `restart.rcfd` where that file lies beside the solution, else as today. The report says which of the two was used.
2. A cut follows cells, not faces: the registration says how one closed set of faces is found for a cut.
3. General cases only. Limits before the code.
4. Output without a restart file stays equal to the byte. With one there is a new field beside the old one, not in its place.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-post/src/duct_line.rs 17699
- crates/rcfd-post/src/section.rs 13649
- crates/rcfd-workspace/src/duct_line.rs 18849
- crates/rcfd-io/src/container.rs 14729
