# Brief: F-995, Studio and Canvas GUI compliance with G22 four-layer quiet architecture (Layers 1 to 4)

Branch: f995-studio-quiet-architecture
Items: F-995
ADR: 1056
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 30786

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f995-studio-quiet-architecture`, on the branch `f995-studio-quiet-architecture`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f995-studio-quiet-architecture-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f995-studio-quiet-architecture.md (F-995, ADR 1056) is carried out on the branch f995-studio-quiet-architecture, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f995-studio-quiet-architecture, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 1056 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0833-f998-registration-the-refused-replace-outside-temp-and-plainly-written.md 15386

Also in the repository, as needed: docs/DESIGN.md and docs/PRODUCT.md (G22 and the quiet rules), ADRs of F-833, F-976 and F-980, `apps/studio-web/src/renderer/` (Studio views, `canvas/`, `field/`), the exported page (`crates/rcfd-mcp` view export), and `apps/studio-web/tests/e2e/word-budget.spec.ts`.

## What the lead decided (2026-12-04)

F-995 is todo: the Studio's surfaces, Canvas panel kinds and exported HTML views were each held quiet by a per-surface word-budget allow-list; G22 asks for one universal quiet invariant, typed visual slots with one number formatter, and an image-only visual review, after which the allow-list retires, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. Every live Studio surface, Canvas panel kind and exported HTML view separates the visible glance layer from the audit/test layer (Layer 1), routes figure and panel chrome through typed visual-slot components and one shared 3 to 4 significant-digit number formatter with no free-form prose caption parameter (Layer 3), passes one universal DOM and HTML quiet-invariant test covering every rendered view without per-surface registration or a data-words=data escape hatch for machine strings (Layer 2: zero visible <p> paragraphs outside <details>/exceptions/disclaimers, zero raw hashes, run paths, JSON, PIDs, ISO timestamps or 6+-decimal floats, zero sentence punctuation in visible labels, and a registered data-ink text-area ceiling on data panels, with negative controls), and passes an image-only visual-critic review on rendered 1440x900 PNGs of every Canvas layout and Studio view (Layer 4); once green across all surfaces, retire the superseded per-surface word-budget allow-list in apps/studio-web/tests/e2e/word-budget.spec.ts.

## Task

One registration, `docs/adr/1056-f995-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-995 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: Studio renderer components (a typed visual-slot module and one number formatter), the exported page's renderer, a new universal quiet e2e and unit spec, a visual-review script and its PNG outputs under the scratch dir; the retirement of word-budget.spec.ts is an edit of an existing test and needs the maintainer's word (rule 2), so register it as the item's last step and stop before it, ADR 1056, `docs/roadmap/proposals/1056-F-995.json`. No file another agent owns (the agents of F-1114 and F-995 run at once: F-1114 in rcfd-api and rcfd-mcp, F-995 in apps/studio-web and the exported page's renderer; keep out of each other's files; main may move while you work, so register any check of the files you changed against fixed commits (your base and your head), never against origin/main; if you edit docs/mcp-tools.md keep out of the show_view section and run show_view_section_f1007). Use your own CARGO_TARGET_DIR, never one another worktree has used. Check free space on E: before builds and mutation runs. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-995 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/1056-F-995.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
