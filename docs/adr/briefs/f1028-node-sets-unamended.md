# Brief: F-1028, Solid node sets by cylinder, radius band and surface: ADR 0949's checks run again unamended on main

Branch: f1028-node-sets-unamended
Items: F-1028
ADR: 1001
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 53588

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1028-node-sets-unamended`, on the branch `f1028-node-sets-unamended`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1028-node-sets-unamended-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1028-node-sets-unamended.md (F-1028, ADR 1001) is carried out on the branch f1028-node-sets-unamended, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1028-node-sets-unamended, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 1001 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0949-f1028-registration-solid-node-sets-by-cylinder-radius-band-and-surface.md 38188

Also in the repository, as needed: ADR 0949 with its addenda, the node-set selection code it names, and its tests.

## What the lead decided (2026-11-30)

F-1028 is partial: ADR 0949 met every acceptance clause and caught 7 of 7 mutations, but the box-by-default check K2 missed on its own set-up (inserted lines moved a refusal's line number) and its correction K2' moved lines in one file, so F-1028 is partial; the lead answers it with an unamended run under rule 13. It is on line 1 of the priority statement of 2026-11-30. The lead issues a registration that runs ADR 0949's checks again on main, with ADR 0949's checks registered from the start on main where F-1028 is merged, limits unchanged, with K2 defined so that it compares the reports of by = "box" and no by without depending on source line numbers (for example the error kind and message without the location, or line numbers read from the same build), each check run once and the mutations as registered; any check of the files changed is against fixed commits (base and head), never origin/main; no code or existing-test change and no
amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0949 names as not covered is not
this work's.

## Task

One registration, `docs/adr/1001-f1028-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: F-1028's acceptance clause by clause, each with the test and the assertion on main that
   checks it (file and line), its limit (ADR 0949's, unchanged) and the model it runs on; the defaults' bits
   (`baseline_hashes` and ADR 0949's bit-identity checks); negative controls and mutations (rule 16): ADR 0949's mutations
   run again, each with the registered check that should catch it, and one committed as a patch with `--target-dir
   target/mutation` if none is committed yet (its `# expect-fail:` line names a test that exists and runs); the numbers fixed
   in advance (rule 15).
2. **Run** as registered, each check once. No library change; no test, limit or golden changed. A check that misses is
   recorded as a miss with its cause; it is not re-run to pass.

Decision rule to register: done for F-1028 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: new tests in `crates/rcfd-fem/tests/` (or the crate the ADR's tests are in) only if a clause has no test on main (registered as such), a committed mutation patch,
ADR 1001, `docs/roadmap/proposals/1001-F-1028.json`. No flow-solver files, no Studio files, no file another agent owns
(the agents of F-1026, F-1143 and F-1090 run at the same time, in other crates; register any check of the files you changed against fixed commits, never origin/main; use your own CARGO_TARGET_DIR).CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1028 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/1001-F-1028.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
