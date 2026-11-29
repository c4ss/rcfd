# Brief: F-528, Direct harmonic solve on the transformation path and with pre-stress: ADR 0543's checks again, unamended

Branch: f528-direct-harmonic-transformation-unamended
Items: F-528
ADR: 0874
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 49321

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f528-direct-harmonic-transformation-unamended`, on the branch `f528-direct-harmonic-transformation-unamended`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f528-direct-harmonic-transformation-unamended-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f528-direct-harmonic-transformation-unamended.md (F-528, ADR 0874) is carried out on the branch f528-direct-harmonic-transformation-unamended, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f528-direct-harmonic-transformation-unamended, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0874 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0543-f528-registration-direct-harmonic-solve-on-the-transformation-path-and-with-pre-stress.md 33921

Also in the repository, as needed: the tests ADR 0543 names in `crates/rcfd-fem/tests/` (its RY2 among them), the direct
harmonic solve of ADR 0448, and F-619's ADR 0565 (base motion on the same path, done separately).

## What the lead decided (2026-11-29)

F-528 is partial: no measured clause is missing, but ADR 0543's mutation M2 (T^T F replaced) was caught only by RY2, a check
added by amendment 1 after the mutation runs. Line 1 of the priority statement of 2026-11-29 (the structural solver) closes
partial items after F-405, which is done. The lead issues a registration that runs ADR 0543's checks again on main, with RY2
registered from the start and no amendment, as ADRs 0855 and 0856 did for F-683 and F-633, on the maintainer's standing
instruction of 2026-11-26 (go with the recommended option always). The solid case file's direct harmonic table (F-435, ADR
0869) is on main; a case-file key for this path is not this work's.

## Task

One registration, `docs/adr/0874-f528-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: F-528's acceptance clause by clause, each with the test and the assertion on main that
   checks it (file and line), its limit (ADR 0543's, unchanged) and the model it runs on; RY2 among the registered checks;
   the defaults' bits (`baseline_hashes` and ADR 0543's bit-identity checks); negative controls and mutations (rule 16):
   ADR 0543's mutations run again, M2 among them, each with the registered check that should catch it, and one committed
   as a patch with `--target-dir target/mutation` if none is committed yet (its `# expect-fail:` line names a test that
   exists and runs); the numbers fixed in advance (rule 15).
2. **Run** as registered, each check once. No library change; no test, limit or golden changed. A check that misses is
   recorded as a miss with its cause; it is not re-run to pass.

Decision rule to register: done for F-528 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: new tests in `crates/rcfd-fem/tests/` only if a clause has no test on main (registered as such), a committed
mutation patch, ADR 0874, `docs/roadmap/proposals/0874-F-528.json`. No flow-solver files, no Studio files. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-528 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0874-F-528.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
