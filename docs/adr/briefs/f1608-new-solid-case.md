# Brief: F-1608, new_case makes a solid case (lead, 2026-12-27)

Branch: f1608-new-solid-case
Items: F-1608
ADR: 1695
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 87996

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

A project that uses rcfd reported: "new_case with toml reads the text as a flow case and refuses it (unknown setting 'constraints'). validate_case, start_run and migrate_case take solid cases, but no tool writes one into cases/."

Acceptance, from the message:

- `new_case` with `toml` that has materials writes a solid case into `cases/`, checked first by the same check as `validate_case`, confined to the project like the flow cases, never replacing a file, with the same journal line and answer shape plus the kind.
- `copy` of a solid case of the project works too. A solid case with errors is refused with its diagnostics at the keys and nothing is written.
- `start_run` with `new_case` makes it and runs it as a project run, which then stands in the run list.
- Flow cases behave as before, bit for bit in answer and file.
- A planted fault is caught.

`template`, `example` and `settings` (JSON) for solid cases are out unless one of them costs nothing. No existing test, golden or patch is edited. The description of `new_case` does not grow; a word there that is wrong afterwards is proposed, not changed. Smallest change that does it.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-workspace/src/create.rs 11002
- crates/rcfd-workspace/src/runs.rs 42848
- crates/rcfd-workspace/src/revisions.rs 10933
- crates/rcfd-runner/src/mesh.rs 6700
