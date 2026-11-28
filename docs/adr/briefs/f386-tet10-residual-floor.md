# Brief: F-386, The Tet10 file cantilever's CG residual: the floor measured, and the 1e-10 limit met or shown unattainable

Branch: f386-tet10-residual-floor
Items: F-386
ADR: 0849
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 74091

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f386-tet10-residual-floor`, on the branch `f386-tet10-residual-floor`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f386-tet10-residual-floor-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f386-tet10-residual-floor.md (F-386, ADR 0849) is carried out on the branch f386-tet10-residual-floor, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f386-tet10-residual-floor, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0849 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0438-f386-registration-solid-case-file.md 45504
- crates/rcfd-api/tests/sb_solid_case_iterative.rs 13898

Also in the repository, as needed: `crates/rcfd-fem/src/solve.rs` (the CG and its preconditioners), ADR 0282 (F-381, the CG's
tolerance and true residual), `crates/rcfd-api/src/solid_case.rs`, `docs/solid-case-file.md`, `docs/process/tolerances.md`.

## What the lead decided (2026-11-28)

F-386 is partial on one point: on the Tet10 file cantilever every CG preconditioner stops at a true residual of 5.7e-10 to
6.2e-10 of |b| against ADR 0438's registered 1e-10 (A14), which ADR 0438 called a rounding floor without measuring it. Line 4
of the priority closes partial items first; the lead issues it, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). The CLI subcommand and MCP tool are F-405's, not this
work's.

## Task

One registration, `docs/adr/0849-f386-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the floor measured, not assumed: the true residual `b - K u` of the direct solve's u on the
   same model, of u rounded to the nearest representable neighbours, and of that residual summed in compensated or higher
   precision; the hypotheses (H1: the floor is the evaluation of the residual in f64, so the direct solve sits at it too; H2:
   CG's recursive residual drifts from the true one and a true-residual replacement or a refinement step reaches 1e-10), each
   with what it predicts and the arm that decides it; the remedy each points to (for H2 an opt-in refinement of the CG's result,
   default off, defaults bit-identical; for H1 no code, and a recorded measurement for the maintainer's question on the
   limit); the numbers fixed in advance (rule 15); negative controls and mutations (rule 16), one committed as a patch with
   `--target-dir target/mutation`.
2. **Run** as registered, and build the opt-in only if H2 holds. No limit of ADR 0438 is changed by this work; no case-file
   key is added (a key would be a later registration), `baseline_hashes` and every golden unchanged.

Decision rule to register: done for F-386 if A14's 1e-10 is met on the Tet10 file cantilever for every preconditioner by the
opt-in, with defaults bit-identical and each mutation caught; partial otherwise, with the measured floor recorded.

Open questions for the maintainer, with options and a recommendation: the limit of A14 if H1 holds (for example amended to a
multiple of the measured floor, with the measurement as its source), and any question of scope.

Files you own: new tests in `crates/rcfd-api/tests/` and `crates/rcfd-fem/tests/`, an opt-in in `crates/rcfd-fem/src/solve.rs`
only if the registration names it, ADR 0849, `docs/roadmap/proposals/0849-F-386.json`. No flow-solver files, no Studio files.
CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-386 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0849-F-386.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
