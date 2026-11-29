# Brief: F-675, F-675: ADR 0598's checks run as registered, with no amendment

Branch: f675-beam-rotating-sector-unamended
Items: F-675
ADR: 0858
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 48169

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f675-beam-rotating-sector-unamended`, on the branch `f675-beam-rotating-sector-unamended`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f675-beam-rotating-sector-unamended-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f675-beam-rotating-sector-unamended.md (F-675, ADR 0858) is carried out on the branch f675-beam-rotating-sector-unamended, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f675-beam-rotating-sector-unamended, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0858 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0598-f675-registration-rotating-paths-on-a-cyclic-sector-of-beams.md 33480

Also in the repository, as needed: the tests ADR 0598 names (in `crates/rcfd-fem/tests/`), `crates/rcfd-fem/src/` (RotatingOptions::beams), ADR 0601 (F-674), ADR 0602 (F-679), ADR 0855 (F-683, the
same kind of work, done).

## What the lead decided (2026-11-29)

F-675 is partial by the registered rule only: the skew check of the assembled matrices compared +0 with -0 by their bits in its first run and was met after an amendment of the measure. Line 4 of the priority (the structural solver) closes partial items
first; the lead issues a registration that runs ADR 0598's checks again on main as written, with no amendment, as ADR 0855
did for F-683, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). The scope ADR 0598 names as not covered (full_rotor and the expanded modes with beams and the rest ADR 0598 names as not covered, F-674's and F-679's) is not this work's.

## Task

One registration, `docs/adr/0858-f675-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: F-675's acceptance clause by clause, each with the test and the assertion on main that
   checks it (file and line), its limit (ADR 0598's, unchanged, with the measure as its amendment fixed it, named here before
   any run) and the model it runs on; the defaults' bits (`baseline_hashes` and ADR 0598's bit-identity checks); negative
   controls and mutations (rule 16): ADR 0598's mutations run again, and one committed as a patch with `--target-dir
   target/mutation` if none is committed yet; the numbers fixed in advance (rule 15).
2. **Run** as registered, each check once. No library change; no test, limit or golden changed. A check that misses is
   recorded as a miss with its cause; it is not re-run to pass.

Decision rule to register: done for F-675 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: new tests in `crates/rcfd-fem/tests/` only if a clause has no test on main (registered as such), a committed
mutation patch, ADR 0858, `docs/roadmap/proposals/0858-F-675.json`. No flow-solver files, no Studio files, no file another
agent owns (three agents run the same kind of work on F-633, F-647 and F-675 at once, each with its own files).
CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-675 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0858-F-675.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
