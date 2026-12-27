# Brief: F-1613, edit_case takes solid cases (lead, 2026-12-27)

Branch: f1613-edit-solid-case
Items: F-1613
ADR: 1696
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 68246

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

Acceptance, from the message:

- Every limit not stated here is registered in the ADR before the run.
- `edit_case` sets dotted settings in a solid `.toml` file of a project, also inside named tables such as `materials.<name>.youngs_modulus`.
- The edited case passes the check of `validate_case` before anything is written; a refused edit writes nothing and names key and line.
- `base_hash`, `dry_run`, comments kept, one journal line and one revision as for a flow case.
- A setting that does not exist is refused with the nearest names.
- A flow case keeps every byte of its replies.
- A planted fault is caught.

No new tool. Tool descriptions and existing tests stay as they are; a text that has to change is proposed, not changed. The work stands on the branch of F-1608 and stays local until that is in main.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-workspace/src/write.rs 9614
- crates/rcfd-workspace/src/revisions.rs 11340
- crates/rcfd-workspace/src/set_feature.rs 17084
- crates/rcfd-api/src/case_text.rs 13695
