# Brief: F-1739, one end for every run whose moving mesh is pressed flat

Branch: f1739-end-of-a-flat-mesh
Items: F-1739
ADR: 1795
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; -; -; -; 112783

Given by the lead on 2026-12-31. A mesh that is pressed flat ends every solver the same way: state `failed`, exit code 1, `end_kind = "mesh_squeezed"` in `status.json`, with the place, the step and the time in the message.

- Register first, with a table of what each solver does today.
- List every existing test, golden and documented sentence that expects `diverged` or exit code 6 in this case, with the old and the new lines. No existing test is edited: the maintainer is asked with the list before the change goes in.
- New tests for each solver on general cases, and one planted fault.
- The build may follow on a local branch over the joint request of F-1685, F-1686, F-1688 and F-1690.

## Reading list

- docs/adr/1770-f1686-registration-a-run-that-ends-on-a-squeezed-mesh-says-so.md 10898
- crates/rcfd-api/src/runctl.rs 39643
- docs/run-control.md 62242
