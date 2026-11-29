# Brief: F-1007, docs/mcp-tools.md's show_view section names every panel kind the description names

Branch: f1007-mcp-tools-show-view-section
Items: F-1007
ADR: 0862
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 91119

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1007-mcp-tools-show-view-section`, on the branch `f1007-mcp-tools-show-view-section`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1007-mcp-tools-show-view-section-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1007-mcp-tools-show-view-section.md (F-1007, ADR 0862) is carried out on the branch f1007-mcp-tools-show-view-section, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1007-mcp-tools-show-view-section, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0862 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests and the named test files, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0860-f1005-registration-show-view-description-names-picture-and-mesh-picture.md 25627
- docs/mcp-tools.md 50803

Also in the repository, as needed: `crates/rcfd-mcp/src/project.rs` (show_view and its description),
`crates/rcfd-mcp/tests/show_view_description_f1005.rs` (ADR 0860's test), `crates/rcfd-workspace/src/view.rs` (the panel kinds).

## What the lead decided (2026-11-29)

ADR 0860 (F-1005) found that the show_view section of `docs/mcp-tools.md` lacks panel kinds and forms the tool's description
names (mesh {case}, setting, monitor {case}, process and the run form). On its question 2 the lead took option (b), on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

## Task

One registration, `docs/adr/0862-f1007-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: each panel kind and form show_view's description names (from its text on main, file and line),
   and whether the section names it now; the text added for each, with its keys as the description gives them; a test that
   reads both and fails when a kind or form the description names is missing from the section; that no tool description, golden,
   behaviour or default changes; negative controls and mutations (rule 16), one committed as a patch with `--target-dir
   target/mutation`; the numbers fixed in advance (rule 15).
2. **Build**: `docs/mcp-tools.md` and the test only.

Decision rule to register: done for F-1007 if the section names every kind and form the description names, the test passes
and fails as registered, nothing else changes and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: `docs/mcp-tools.md`'s show_view section, a new test in `crates/rcfd-mcp/tests/`, ADR 0862,
`docs/roadmap/proposals/0862-F-1007.json`. No source file, no golden, no Studio files (another agent runs F-986 there). Do not run
the Studio's `npm test`. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1007 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0862-F-1007.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
