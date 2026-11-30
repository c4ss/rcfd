# Brief: F-1023, inspect_mesh: a read-only region inventory of a project mesh with suggested roles and their evidence

Branch: f1023-inspect-mesh-tool
Items: F-1023
ADR: 0938
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 41822

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1023-inspect-mesh-tool`, on the branch `f1023-inspect-mesh-tool`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1023-inspect-mesh-tool-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1023-inspect-mesh-tool.md (F-1023, ADR 0938) is carried out on the branch f1023-inspect-mesh-tool, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1023-inspect-mesh-tool, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0938 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md 26422

Also in the repository, as needed: ADR 0932, ADR 0935 (`crates/rcfd-io/src/region_roles.rs`, the evaluation data and the scorer), ADR 0934 (`crates/rcfd-mcp/tests/doc_counts_f1021.rs`), the MCP server crate and its goldens, `docs/mcp-tools.md`, the project folder of ADR 0187 (F-272).

## What the lead decided (2026-11-30)

F-1023 is todo: ADR 0932 makes a read-only region inventory the first tool of region set-up: the client gets the names that exist, their kind, size and geometry, and suggested roles with evidence, scored on the evaluation set of F-1022 (ADR 0935); it is on priority line 1 of 2026-11-30, and adding the tool is an additive edit of the MCP tool-list goldens and of the counts F-1021 keeps, which waits for the maintainer's word at the merge, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: A read tool inspect_mesh in project mode takes a case or a meshes/ path and returns, paged under the 36 000-byte budget, every cell zone, patch, face zone and node set with kind, name, integer tag where the format has one, dimension, counts, area or volume, centroid, bounding box, the normal of a planar patch, radial extent and the surface-of-revolution measure about a given axis and origin (the measure of the MRF check of crates/rcfd-api/src/sources.rs, exposed as a query), and adjacency (the zones a patch bounds, zone-to-zone interfaces); suggested roles each carry their evidence and are never applied; on the meshes of the evaluation set the counts, areas and volumes equal the mesh's own sums to 1e-12 relative and the suggestions' score is recorded; nothing is written to the project. The tools-list golden gains only this entry; that golden edit is additive and needs the maintainer's approval. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

## Task

One registration, `docs/adr/0938-f1023-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1023 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the inspect_mesh tool in the MCP server crate and the inventory code it calls, its tests, the additive golden and `docs/mcp-tools.md` edits it registers, ADR 0938, `docs/roadmap/proposals/0938-F-1023.json`. No file another agent owns (other agents run
F-1022's re-run, F-1023 and F-1038's re-run at once: F-1023 owns the MCP server crate, its goldens and `docs/mcp-tools.md`;
the two re-runs own only their ADRs and mutation patches; agents on the branches prune-dead-code and speedup-100x also run and stay off the MCP server crate). CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1023 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
decision rule is registered before the run and is not changed after it; a result that misses is recorded as a miss with
its number; a run that does not decide is recorded as not deciding. No test is ignored, skipped, removed or quarantined
to make a run pass; a registered miss is held as the repository holds known misses (rule 2), with its limit intact.

Clean-room: reference values only from published sources that were read and that a page of the repository records with
their citation; nothing from memory (rule 4); vendor documentation is never a source.

Use your own target folder under the scratch folder for every cargo command (`CARGO_TARGET_DIR`). Other agents run on
this machine at the same time and own other files; a test that fails on a file refused by the operating system under
that load is reported, not retried until it passes. Delete nothing outside your worktree and your scratch folder.

The lead merges with `scripts/push_main.py`. Do not push and do not merge. Commit messages are plain: no agent marker,
no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0938-F-1023.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
