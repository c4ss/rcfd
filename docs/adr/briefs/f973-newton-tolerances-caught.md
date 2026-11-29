# Brief: F-973, The nonlinear static analysis of the solid case file: a check that tells its two Newton tolerances apart

Branch: f973-newton-tolerances-caught
Items: F-973
ADR: 0870
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 84949

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f973-newton-tolerances-caught`, on the branch `f973-newton-tolerances-caught`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f973-newton-tolerances-caught-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f973-newton-tolerances-caught.md (F-973, ADR 0870) is carried out on the branch f973-newton-tolerances-caught, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f973-newton-tolerances-caught, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0870 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests and the named test files, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0867-f973-registration-solid-case-nonlinear-static-analysis.md 43864
- docs/solid-case-file.md 25685

Also in the repository, as needed: `crates/rcfd-api/tests/solid_case_nonlinear_f973.rs` and its case files in
`tests/solid_cases_si/`, the `[nonlinear]` section of `crates/rcfd-api/src/solid_case.rs`, `crates/rcfd-fem/src/` (NewtonOptions
and the driver's two stopping tests).

## What the lead decided (2026-11-29)

F-973 is partial: ADR 0867's mutation MU2 (the residual and energy tolerances swapped in the file's reading) was not caught,
because on its models Newton converges quadratically and both tolerances stop at the same iterate. On ADR 0867 question 3
the lead took option (b), on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): a
further registration under F-973 (rule 13) with a model where the two stop Newton at different iterates.

## Task

One registration, `docs/adr/0870-f973-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the case file(s) and tolerances chosen so that the residual test and the energy test stop
   at different iterates (shown first on the unchanged code, with the iterate each one stops at), and the check that the
   file's run gives the library's increments and bits with the tolerances as read (limit 1e-12, expected identical) and a
   different count when the two are swapped; MU2 of ADR 0867 again, which this check must catch, committed as a patch with
   `--target-dir target/mutation`; ADR 0867's other checks unchanged (every existing test passes unedited); the numbers
   fixed in advance (rule 15).
2. **Build** only the new test and its case files. No library or reader code changes: if one seems needed, stop at the
   registration and say so.

Decision rule to register: done for F-973 if the new check holds on the code and catches MU2, and every existing test
passes; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: a new test file under `crates/rcfd-api/tests/`, its case files in `tests/solid_cases_si/`, ADR 0870,
`docs/roadmap/proposals/0870-F-973.json`. No source file. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-973 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0870-F-973.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
