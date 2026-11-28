# Brief: F-996, Claude's canvas: the process view in an exported page

Branch: f996-process-view-export
Items: F-996
ADR: 0848
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 102570

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f996-process-view-export`, on the branch `f996-process-view-export`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f996-process-view-export-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f996-process-view-export.md (F-996, ADR 0848) is carried out on the branch f996-process-view-export, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f996-process-view-export, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0848 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests and the named test files, and the Studio's `npm test`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0823-f980-registration-a-view-exported-as-one-self-contained-html-page.md 62145
- docs/adr/0826-f978-registration-the-process-view-of-a-case.md 25736

Also in the repository, as needed: `crates/rcfd-workspace/src/view.rs` (export_view's page writer; read the parts it names), docs/adr/0837-f273-registration-the-reason-of-a-change-on-the-canvas.md (the reason shown in the process view's rows), `crates/rcfd-mcp/src/project.rs`
(export_view), `crates/rcfd-mcp/tests/export_view_f980.rs`, the Studio's process panel in `apps/studio-web/src/renderer/` and its
e2e tests, ADR 0828 (the runner teardowns).

## What the lead decided (2026-11-28)

ADR 0823 (F-980) made export_view write a view as one self-contained HTML page, and refuses a process panel. F-996 draws it.
The `npm test` slot is free after F-1000's push; the lead issues it, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always), in line 2 of the priority (the Studio as Claude's
canvas).

## Task

One registration, `docs/adr/0848-f996-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: where export_view refuses a process panel today (file and line); what the exported panel
   writes (the case's steps in order, each with the values the open Studio's process view shows for it, and the reason of
   ADR 0837 where the Studio shows one); the registered comparison of ADR 0823 extended to the process panel (the page's
   values against the open Studio's, on a registered set of cases including one with no steps, one with a changed step and
   one with a step that failed); that the page still makes no request beyond its own file; every other panel's output and
   every other default unchanged; negative controls and mutations (rule 16), one committed as a patch whose expect-fail
   command builds and packages the app first where it is an e2e mutation, else uses `--target-dir target/mutation`; the
   numbers fixed in advance (rule 15).
2. **Build** in export_view's page writer. The Studio's renderer is changed only if the registration names the change and
   its check.
3. Every test that starts a runner ends it (ADR 0828's helpers).

Decision rule to register: done for F-996 if the exported process panel holds every value of the registered comparison on
every registered case, the page makes no other request, every other panel is unchanged, `npm test` passes and each mutation
is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: export_view's page writer in `crates/rcfd-workspace/src/view.rs` and `crates/rcfd-mcp/src/project.rs` as the
registration names, new tests, ADR 0848, `docs/roadmap/proposals/0848-F-996.json`. No solver files. You are the one agent
running the Studio's `npm test` now; a whole `npm test` takes about 30 minutes alone.

## Common to this work

The acceptance of F-996 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0848-F-996.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
