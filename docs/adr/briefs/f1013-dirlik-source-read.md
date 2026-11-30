# Brief: F-1013, Dirlik's broadband fatigue formula checked against a published statement that was read

Branch: f1013-dirlik-source-read
Items: F-1013
ADR: 0919
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1013-dirlik-source-read`, on the branch `f1013-dirlik-source-read`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1013-dirlik-source-read-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1013-dirlik-source-read.md (F-1013, ADR 0919) is carried out on the branch f1013-dirlik-source-read, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1013-dirlik-source-read, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0919 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

## What the lead decided (2026-11-30)

F-1013 is todo: ADR 0882's question was answered (b): the formula of F-566 was written without a source that was read, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. A published statement of Dirlik's formula (the coefficients D1, D2, D3, Q and R and the density of ranges) is read, recorded in docs/reference-data.d/ with its source, and each coefficient of the broadband rate of F-566 is checked against it to 1e-12 on at least three spectra; a mismatch is a defect, fixed in its own commit with a test that fails before it; every default unchanged.

## Task

One registration, `docs/adr/0919-f1013-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the acceptance clause by clause, each with the test (file and name) that checks it, its limit
   and the model it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`); negative controls and
   mutations (rule 16), one committed as a patch with `--target-dir target/mutation` (its `# expect-fail:` line names a test
   that exists and runs).
2. **Write the code and tests, then run** as registered, each check once. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1013 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: `docs/reference-data.d/` (one new file), new test files in `crates/rcfd-fem/tests/` (or the crate F-566's rate is in), the library file of the broadband rate only for a defect fix (its own commit, after a test that fails before it), ADR 0919, `docs/roadmap/proposals/0919-F-1013.json`. The source must be one you fetch and read in this conversation (a paper, report or lecture notes that state the formula); record its address, what you read and the coefficients as stated; never fill a gap from recall. No flow-solver or Studio files. No file another agent owns (other agents run F-1018, F-1013 and F-1016 at once, each with its own files).
CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1013 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0919-F-1013.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
