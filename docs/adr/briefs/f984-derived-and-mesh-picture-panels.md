# Brief: F-984, Claude's canvas: derived pictures and a mesh picture as panels

Branch: f984-derived-and-mesh-picture-panels
Items: F-984
ADR: 0854
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 102976

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f984-derived-and-mesh-picture-panels`, on the branch `f984-derived-and-mesh-picture-panels`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f984-derived-and-mesh-picture-panels-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f984-derived-and-mesh-picture-panels.md (F-984, ADR 0854) is carried out on the branch f984-derived-and-mesh-picture-panels, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f984-derived-and-mesh-picture-panels, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0854 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests and the named test files, and the Studio's `npm test`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0805-f976-registration-a-view-specification-and-show-view.md 29560
- docs/adr/0807-f979-registration-live-meshes-settings-and-monitors-on-the-canvas.md 34403
- docs/adr/0738-f809-proposal-derived-pictures-of-a-stored-field-iso-surfaces-streamlines-slices-and-the-length-unit.md 24324

Also in the repository, as needed: `crates/rcfd-workspace/src/view.rs` (the view specification, its panel kinds and their
refusals; 167 KB, read the parts you need), docs/adr/0839-f999-registration-canvas-tools-in-the-project-golden.md (the canvas tools in the project golden), `crates/rcfd-mcp/src/project.rs`
(show_view, derive_picture), the Studio's canvas in `apps/studio-web/src/renderer/` and its e2e test
`apps/studio-web/tests/e2e/canvas-f979.spec.ts`, ADR 0828 (the runner teardowns).

## What the lead decided (2026-11-29)

F-1000 is done and the `npm test` slot is free. F-984 is the next item of line 2 of the priority (the Studio as Claude's
canvas) whose dependencies are done (F-979), and F-986 waits on it; the lead issues it, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

## Task

One registration, `docs/adr/0854-f984-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the panel kinds added (one per derived picture of derive_picture, ADR 0738, or one kind with
   the picture named by a key, and a mesh picture), their keys, defaults and refusals, each refusal with the key in its
   diagnostic as the specification's other refusals; whether they are additive to version 1 (the recommendation, if no
   existing view changes meaning) or a version 2 that still reads version 1; the existing Studio view that draws each, in its
   theme; any change to the project golden of ADR 0839 (additive only, its diff shown in the ADR and left for the lead to
   re-record as an additive golden edit; you do not edit a golden file); the e2e test that drives the open Studio from the
   rcfd-mcp binary and shows each new panel; every existing panel's output and every default unchanged; negative controls and
   mutations (rule 16), one committed as a patch whose expect-fail command builds and packages the app first where it is an e2e
   mutation, else uses `--target-dir target/mutation`; the numbers fixed in advance (rule 15).
2. **Build** in the view specification and the Studio's canvas. No solver files.
3. Every test that starts a runner ends it (ADR 0828's helpers).

Decision rule to register: done for F-984 if each new panel kind is read, drawn and refused as registered, the e2e test
shows each from the rcfd-mcp binary, every other panel and default is unchanged, `npm test` passes and each mutation is
caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Build line for the Studio: `cargo build --release --bins -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace` and
`cargo build --release -p rcfd-api --example f447_bench`; RCFD_BIN is the path of `rcfd.exe` itself. `npm ci` first; main
skips 7 registered tests. Record the CPU load of each whole `npm test`.

Files you own: the panel kinds in `crates/rcfd-workspace/src/view.rs`, the canvas panels in `apps/studio-web/src/renderer/`
as the registration names them, new tests, ADR 0854, `docs/roadmap/proposals/0854-F-984.json`. No solver files, no golden
file (the lead re-records it). You are the one agent running the Studio's `npm test` now; a whole `npm test` takes about 30
minutes alone. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-984 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0854-F-984.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
