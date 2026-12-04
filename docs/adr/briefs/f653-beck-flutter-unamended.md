# Brief: F-653, Flutter of follower loads (Beck's column): ADR 0580's checks again on main, with the pair residual as a normwise backward error

Branch: f653-beck-flutter-unamended
Items: F-653
ADR: 0975
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 56904

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f653-beck-flutter-unamended`, on the branch `f653-beck-flutter-unamended`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f653-beck-flutter-unamended-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f653-beck-flutter-unamended.md (F-653, ADR 0975) is carried out on the branch f653-beck-flutter-unamended, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f653-beck-flutter-unamended, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0975 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0580-f653-registration-flutter-of-follower-loads-the-unsymmetric-eigenproblem.md 41504

Also in the repository, as needed: ADRs 0580, 0587 and 0589, the pencil eigensolver and the follower loads in `crates/rcfd-fem/src/`, and the tests ADRs 0580 and 0587 name.

## What the lead decided (2026-11-30)

F-653 is partial: ADR 0580 met every clause but its pair residual: the registered relative measure scales with the spread of the spectrum and missed 1e-8 (2.0e-8 and 7.3e-6), while the normwise backward errors of the same pairs are at most 3.8e-14 and 4.1e-13 (F-664, ADR 0587); the lead answers it with a re-run under rule 13 that registers the pair residual as the normwise backward error from the start. It is on line 1 of the priority statement of 2026-11-30. The lead issues a registration that runs ADR 0580's checks again on main, with ADR 0580's checks registered from the start, the pair residual measured as the normwise backward error of F-664 with ADR 0580's limit 1e-8, the others and the mutations as ADR 0580 registered them, limits unchanged; ADR 0580's known-miss records stay ignored and unedited; no code change and no
amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0580 names as not covered is not
this work's.

## Task

One registration, `docs/adr/0975-f653-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: F-653's acceptance clause by clause, each with the test and the assertion on main that
   checks it (file and line), its limit (ADR 0580's, unchanged) and the model it runs on; the defaults' bits
   (`baseline_hashes` and ADR 0580's bit-identity checks); negative controls and mutations (rule 16): ADR 0580's mutations
   run again, each with the registered check that should catch it, and one committed as a patch with `--target-dir
   target/mutation` if none is committed yet (its `# expect-fail:` line names a test that exists and runs); the numbers fixed
   in advance (rule 15).
2. **Run** as registered, each check once. No library change; no test, limit or golden changed. A check that misses is
   recorded as a miss with its cause; it is not re-run to pass.

Decision rule to register: done for F-653 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: new tests in `crates/rcfd-fem/tests/` (or the crate the ADR's tests are in) only if a clause has no test on main (registered as such), a committed mutation patch,
ADR 0975, `docs/roadmap/proposals/0975-F-653.json`. No flow-solver files, no Studio files, no file another agent owns
(other agents run the F-570, F-656 and F-653 re-runs at once, each in its own new test file; none changes library code).CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-653 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0975-F-653.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
