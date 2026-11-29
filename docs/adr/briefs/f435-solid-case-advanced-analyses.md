# Brief: F-435, The solid case file: the materials, analyses and results of the advanced tier

Branch: f435-solid-case-advanced-analyses
Items: F-435
ADR: 0869
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 78832

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f435-solid-case-advanced-analyses`, on the branch `f435-solid-case-advanced-analyses`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f435-solid-case-advanced-analyses-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f435-solid-case-advanced-analyses.md (F-435, ADR 0869) is carried out on the branch f435-solid-case-advanced-analyses, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f435-solid-case-advanced-analyses, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0869 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0338-solid-case-file-advanced-analyses.md 3013
- docs/adr/0866-f403-registration-solid-case-cyclic-harmonic-transient.md 34734
- docs/solid-case-file.md 25685

Also in the repository, as needed: docs/adr/0310-structural-solver-advanced-tier-plan.md (the advanced tier's plan), docs/adr/0863-f403-registration-solid-case-buckling-prestress-rotating.md and docs/adr/0867-f973-registration-solid-case-nonlinear-static-analysis.md (the pattern of optional tables with
their own schema), `crates/rcfd-api/src/solid_case.rs` (read the parts you need), the library packages and ADRs the acceptance
names (0312 orthotropic, 0313 viscoelastic, 0314 creep, 0315 direct harmonic, 0316 fatigue, 0318 Coriolis, 0320 random
vibration, 0321 radiated sound), and the roadmap entries of F-412, F-415 and F-418 (partial: read their gaps).

## What the lead decided (2026-11-29)

The maintainer's priority statement of 2026-11-29 makes the structural solver line 1, with F-405 (the solid solver's CLI subcommand and MCP tools) fully featured first and F-403, F-621, F-973 and F-435 upstream of it. F-403 is done (ADRs 0863 and 0866, on main) and F-973's `[nonlinear]` table is on main (ADR 0867); F-435 is issued
now. Three of its library dependencies are partial (F-412, F-415, F-418): their gaps name what the library lacks. Where a
closed-form check of the acceptance needs a part a gap names, register the check on what the library has, and say so in
the open questions; do not build library code (rule 6). No golden changes: the new tables go in `intermediate_schema()` (ADR
0863 answer 2); if its S0 digest of ADR 0867 changes by added keys only, show the diff and the new constant and leave it for
the lead (the additive class, as at the merge of ADR 0866).

## Task

One registration, `docs/adr/0869-f435-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: each material, analysis and result table of the acceptance (orthotropic with material axes,
   viscoelastic Prony series, creep, direct harmonic with structural damping, fatigue with mean and alternating cases, the
   Coriolis term of a rotating part, random vibration from spectra, radiated sound), each key with its default and its
   refusals (key and line: an unknown key, a material that lacks a required constant, a fatigue request without a mean or an
   alternating case, a table that is not increasing, an analysis that names a missing set); per analysis, the file-versus-
   library bit test (limit 1e-12, expected identical) and the closed-form check the acceptance names, with its source and the
   library's registered limit, unchanged; that every solid case file of the earlier tiers (`tests/solid_cases/` and
   `tests/solid_cases_si/`) gives the same report and .vtu bytes; that no flow case key, CLI help, MCP tool list, hash table
   or golden changes; that a case combining two analysis tables is refused, as ADR 0866 does; negative controls and
   mutations (rule 16), one committed as a patch with `--target-dir target/mutation`; the numbers fixed in advance (rule
   15). If the work is too large for one registration, register a first part that is whole by itself and name the rest.
2. **Build** in the solid case file's reader and runner, in your own functions and tables, and `docs/solid-case-file.md`.

Decision rule to register: done for F-435 if every analysis and refusal of its acceptance reads and runs as registered,
each bit test and closed-form check holds, the existing files are byte-identical, nothing listed as unchanged changes and
each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope, and a check that a partial
library item blocks.

Files you own: `crates/rcfd-api/src/solid_case.rs` (new tables and functions; one-line hooks in the shared functions only;
another agent works on F-973's tests at the same time, not on this file's code), `docs/solid-case-file.md` (your
sections), new tests and case files under `crates/rcfd-api/tests/` (case files in `tests/solid_cases_si/`), ADR 0869,
`docs/roadmap/proposals/0869-F-435.json`. No flow-solver files, no Studio files, no library crate, no golden file or digest
constant. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-435 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0869-F-435.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
