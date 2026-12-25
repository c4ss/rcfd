# Brief: F-330 (lead, 2026-12-23)

Branch: f330-acoustic-boundary-keys
Items: F-330
ADR: 1429
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; 148485

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task", shortened where they only repeat the rules. The reading list is the agent's and holds the documents; it also read, beyond that total, `crates/rcfd-fv/src/sponge.rs`, `crates/rcfd-api/src/comp.rs` and parts of `crates/rcfd-fv/src/compressible.rs` (about 130000 bytes of code).

## Goal

/goal A case file can select the compressible impedance boundary, the sponge layer and the mass-spring-damper wall that the library already has, and the checks of ADRs 0233, 0237 and 0243 run from case files.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/0233-f243-registration-impedance-and-quiet-boundary.md 40249
- docs/adr/0237-f331-registration-sponge-layer-of-the-compressible-solver.md 50680
- docs/adr/0243-f332-registration-mass-spring-damper-wall.md 43215

## Task

> Read the entry F-330 in docs/roadmap.json: its acceptance and note are binding and contain the limits. The note says that the maintainer approved (2026-11-18) the golden, schema and hash-table edits of this item as long as they ONLY ADD entries. Then ADRs 0233, 0237 and 0243 and the library code they describe. Look first at whether some of it has been wired since the item was written; build only what is missing.
> Order of work: (1) file the brief and the registration ADR with all limits, test rows and at least two planted faults (mutations), committed alone before any code; (2) code; (3) tests, mutations; (4) ADR addendum with results including every miss, docs (case-schema and the page on compressible boundaries), and docs/roadmap/proposals/1429-F-330.json with a proposed status by the registered rule. If the three parts turn out too large for one item, finish them one after the other, impedance first, and report which are done.
> Hard rules: no edit of an existing test, mutation patch or recorded value beyond purely additive rows; if one is needed, stop on it and give me old and new text. A new key at its default leaves every existing case's settings hash, written text and results unchanged. baseline_hashes.rs is never re-recorded. Do not move a limit after a miss. New Studio inventory rows are allowed if additive. No push.
> Branch off lead-batch20-1223 (7dcfefaa8). At most 4 build jobs and 4 test threads.
