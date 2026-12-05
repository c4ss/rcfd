# Brief: F-1080, Diagnostic SD: free rigid-body motions of a solid model found before the solve, and declared free-free modal analyses

Branch: f1080-solid-rigid-modes-diagnostic
Items: F-1080
ADR: 1084
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 35657

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1080-solid-rigid-modes-diagnostic`, on the branch `f1080-solid-rigid-modes-diagnostic`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1080-solid-rigid-modes-diagnostic-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1080-solid-rigid-modes-diagnostic.md (F-1080, ADR 1084) is carried out on the branch f1080-solid-rigid-modes-diagnostic, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1080-solid-rigid-modes-diagnostic, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 1084 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1018-f1032-registration-validate-case-checks-with-corrected-seeds.md 20257

Also in the repository, as needed: ADR 0941, ADRs 1007 and 1018 (validate_case, in `crates/rcfd-api/src/validate_case.rs`, called from `crates/rcfd-mcp/src/project.rs`), `rcfd_fem::constraint` (check_rigid_body_motions, RigidBodyMotionFree), the solid case schema and its golden, the cantilever of F-386, solid_check and solid_run.

## What the lead decided (2026-12-04)

F-1080 is todo: ADR 0941 scoped the solid set-up diagnostics (key setup-diagnostics-solid-rigid-modes); validate_case (F-1032) and the solid case (F-386) are on main, and rcfd_fem::constraint::check_rigid_body_motions exists, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. validate_case on a solid case runs rcfd_fem::constraint::check_rigid_body_motions before any solve and reports SD001 (error) for a static, transient or harmonic model with a free rigid-body motion of a connected part, naming the part by a node and its node count and the free motions, SD101 (warning) for a modal analysis with free rigid modes that the case does not declare free-free, and SD102 (warning) for a part touched by no support, constraint, load or coupling surface; a solid case may declare free-free on its modal analysis by an optional key. Checks: a bar with no support, a bar with one pinned node (rotation about it free), a two-part mesh with one part supported and the cantilever of F-386 give SD001 with the expected count, SD001 on the free part only, and nothing respectively; the message equals the solver's RigidBodyMotionFree count on the same model; solid_check and solid_run keep their results. The schema golden gains only the new keys; that golden edit is additive and needs the maintainer's approval.

## Task

One registration, `docs/adr/1084-f1080-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1080 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: a new SD module beside crates/rcfd-api/src/validate_case.rs and the fewest lines needed to call it, the one optional free-free key in the solid case schema, the additive schema golden edit the acceptance names (approved by the maintainer at the merge), new tests and seeded cases; no other existing test, golden or hash table edited, ADR 1084, `docs/roadmap/proposals/1084-F-1080.json`. No file another agent owns (other agents run at once in other files; main may move while you work, so register any check of the files you changed against fixed commits (your base and your head), never against origin/main; if you edit docs/mcp-tools.md keep out of the show_view section and run show_view_section_f1007). Use your own CARGO_TARGET_DIR, never one another worktree has used. Check free space on E: before builds and mutation runs. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1080 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/1084-F-1080.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
