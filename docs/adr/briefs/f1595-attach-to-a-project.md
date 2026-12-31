# Brief: F-1595, a session that is running attaches to a project (lead, 2026-12-27)

Branch: mesh-window
Items: F-1595
ADR: 1680
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 109100

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

From a complaint of a design session: Claude was started without the start script, so there were no project tools and nothing said why, and the Studio was open on another project.

- A session that is already running can attach to a project, or gets a plain sentence that says what to do.
- Two projects can have their windows open at once.
- The sandbox stays: attaching must not widen what a session may read or write without the person's yes. If a clean way needs a permission decision of the maintainer, the question is written and the work stops there.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-mcp/src/main.rs 8122
- crates/rcfd-mcp/src/lib.rs 66813
- crates/rcfd-mcp/src/edit_hook.rs 9137
- crates/rcfd-workspace/src/studio.rs 8515
