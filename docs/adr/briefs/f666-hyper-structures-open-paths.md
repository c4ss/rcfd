# Brief: F-666, Hyperelastic structural elements on the paths opened by default and not yet checked

Branch: f666-hyper-structures-open-paths
Items: F-666
ADR: 0847
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 95860

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f666-hyper-structures-open-paths`, on the branch `f666-hyper-structures-open-paths`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f666-hyper-structures-open-paths-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f666-hyper-structures-open-paths.md (F-666, ADR 0847) is carried out on the branch f666-hyper-structures-open-paths, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f666-hyper-structures-open-paths, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0847 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0746-f666-registration-hyperelastic-structural-elements-by-default.md 32119
- docs/adr/0593-f666-registration-hyperelastic-structural-elements-on-the-cyclic-rotating-cms-and-mpc-paths.md 31741
- crates/rcfd-fem/tests/sa_hyper_structures.rs 17311

Also in the repository, as needed: `crates/rcfd-fem/src/model.rs` (`set_hyperelastic_structures`, now without effect),
`crates/rcfd-fem/src/rotating.rs` (line 346, the copy of the setting), `crates/rcfd-fem/src/mat_hyper.rs`, the whirl,
Campbell, full-rotor, cms-assembly and beam-warping entry points of `rcfd-fem` and their existing tests,
`crates/rcfd-fem/tests/sa_cyclic_beams_default_adr0744.rs`.

## What the lead decided (2026-11-28)

F-666 is partial: ADR 0746 lifted the refusal of hyperelastic structural elements by default, which opened paths that were
never run with such an element (whirl, Campbell, full rotor, cms assembly, beam warping), and `rotating.rs` still copies the
setting, now without effect, with a stale comment. Its gap names a check of each path against the isotropic twin as a further
registration of this item. Line 4 of the priority (the structural solver) closes partial items first; the lead issues it,
on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

## Task

One registration, `docs/adr/0847-f666-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: each of the five paths with its entry point (file and line) and the elements it takes
   (Beam2, Shell4, Shell3), and a case for each element the path takes; the check of each against the isotropic twin of the
   same small-strain moduli within 1e-10 (the limit of F-666's acceptance), and the twin with G (1 + 1e-6) seen above it, as
   ADR 0593 did; a path that refuses an element is recorded with its refusal, not changed; the removal of the copy and its
   comment in `rotating.rs` with the checks that show the defaults bit-identical (`baseline_hashes`, the rotating
   default-bits records); negative controls and mutations (rule 16), one committed as a patch with `--target-dir
   target/mutation`; the numbers fixed in advance (rule 15).
2. **Build** the tests and the `rotating.rs` cleanup. A defect found in a path is fixed only if the registration names the
   fix and its check. `baseline_hashes` unchanged; no solver default changes.

Decision rule to register: done for F-666 if every path gives the twin's results within 1e-10 for each element it takes (or
is recorded refusing it, with the refusal registered in advance), the `rotating.rs` copy is gone with defaults bit-identical
and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: a path whose result differs from the twin, and any
question of scope.

Files you own: new tests in `crates/rcfd-fem/tests/`, the copy of the setting and its comment in `crates/rcfd-fem/src/rotating.rs`,
ADR 0847, `docs/roadmap/proposals/0847-F-666.json`. No flow-solver files, no Studio files. CARGO_BUILD_JOBS=8 (a push runs its
tests on this machine at below-normal priority).

## Common to this work

The acceptance of F-666 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0847-F-666.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
