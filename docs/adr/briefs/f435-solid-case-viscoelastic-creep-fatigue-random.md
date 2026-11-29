# Brief: F-435, The solid case file, part 2 of F-435: viscoelastic and creep materials, fatigue, the Coriolis option and random vibration

Branch: f435-solid-case-viscoelastic-creep-fatigue-random
Items: F-435
ADR: 0872
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 81119

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f435-solid-case-viscoelastic-creep-fatigue-random`, on the branch `f435-solid-case-viscoelastic-creep-fatigue-random`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f435-solid-case-viscoelastic-creep-fatigue-random-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f435-solid-case-viscoelastic-creep-fatigue-random.md (F-435, ADR 0872) is carried out on the branch f435-solid-case-viscoelastic-creep-fatigue-random, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f435-solid-case-viscoelastic-creep-fatigue-random, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0872 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0869-f435-registration-solid-case-orthotropic-direct-harmonic-sound.md 33259
- docs/adr/0338-solid-case-file-advanced-analyses.md 3013
- docs/solid-case-file.md 29447

Also in the repository, as needed: `crates/rcfd-api/src/solid_case.rs` (read the parts you need: ADR 0869's section and
hooks), `crates/rcfd-api/tests/solid_case_advanced_f435.rs`, the library packages and ADRs this part's checks name (0313 the
relaxation curve, 0314 the rotating creeping bar, 0316 the cantilever life, 0318 the plane oscillator's split, 0320 the
single-mode mean square), and the roadmap gaps of F-415 (partial).

## What the lead decided (2026-11-29)

The maintainer's priority statement of 2026-11-29 makes the structural solver line 1, with F-405 fully featured first and
F-435 upstream of it. ADR 0869 registered and met part 1 of F-435 (orthotropic materials, direct harmonic response, radiated
sound), merged and pushed. On its questions the lead took the recommendations, on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always): Q1 (a), this further registration under F-435 (rule 13) for the rest;
Q3, register the checks on what the partial library items met; Q4 (b), run ADR 0869's MU5 and MU6 once each against an
active test here. The new tables go in `intermediate_schema()`; if F-973's S0 digest changes by added keys only, show the
diff and the new constant and leave it for the lead.

## Task

One registration, `docs/adr/0872-f435-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the rest of F-435's acceptance: viscoelastic (Prony) and creep materials, the fatigue
   request with mean and alternating cases, the Coriolis option of a rotating part, random vibration from force and
   base-acceleration spectra; each key with its default and its refusals (key and line: a material that lacks a required
   constant, a fatigue request without a mean or an alternating case, a table that is not increasing, an analysis that names
   a missing set); per analysis the file-versus-library bit test (limit 1e-12, expected identical) and the closed-form check
   the acceptance names (the relaxation curve, the rotating creeping bar, the cantilever life, the plane oscillator's split,
   the single-mode mean square), with its source and the library's registered limit, unchanged; ADR 0869's MU5 and MU6 run
   once each against an active test; every earlier solid case file byte-identical; no flow case key, CLI help, MCP tool list,
   hash table or golden changes; a case combining two analysis tables refused; negative controls and mutations (rule 16),
   one committed as a patch with `--target-dir target/mutation`; the numbers fixed in advance (rule 15).
2. **Build** in your own functions and tables of the reader and runner, and `docs/solid-case-file.md`.

Decision rule to register: done for F-435 if, with ADR 0869's part, every analysis and refusal of its acceptance reads and
runs as registered, each bit test and closed-form check holds, the existing files are byte-identical, nothing listed as
unchanged changes and each mutation (this ADR's, and ADR 0869's MU5 and MU6) is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope, and a check that a partial
library item blocks.

Files you own: `crates/rcfd-api/src/solid_case.rs` (new tables and functions; one-line hooks in the shared functions
only), `docs/solid-case-file.md` (your sections), new tests and case files under `crates/rcfd-api/tests/` (case files in
`crates/rcfd-api/tests/solid_cases_si/`), ADR 0872, `docs/roadmap/proposals/0872-F-435.json`. No flow-solver files, no Studio
files, no library crate, no golden file or digest constant. CARGO_BUILD_JOBS=8.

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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0872-F-435.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
