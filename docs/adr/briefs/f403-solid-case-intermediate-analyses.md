# Brief: F-403, The solid case file: the analyses and model data of the intermediate tier

Branch: f403-solid-case-intermediate-analyses
Items: F-403
ADR: 0863
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 74814

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f403-solid-case-intermediate-analyses`, on the branch `f403-solid-case-intermediate-analyses`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f403-solid-case-intermediate-analyses-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f403-solid-case-intermediate-analyses.md (F-403, ADR 0863) is carried out on the branch f403-solid-case-intermediate-analyses, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f403-solid-case-intermediate-analyses, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0863 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0306-solid-case-file-intermediate-analyses.md 2968
- docs/adr/0438-f386-registration-solid-case-file.md 46005
- docs/solid-case-file.md 11152

Also in the repository, as needed: docs/adr/0308-solid-cli-subcommand-and-mcp-tools.md (F-405, which comes after this work and runs these files), `crates/rcfd-api/src/solid_case.rs`
(the reader and runner; read the parts you need), `crates/rcfd-api/tests/sb_solid_case.rs` and `crates/rcfd-api/tests/solid_cases/`,
the library packages and the ADRs the acceptance names (0296 to 0302: the skew roller, the ring at index 2, the Euler column, the
rotating bar and its Campbell table, the free vibration of the bar, the resonance peak), and the solid case file's schema golden
and its test.

## What the lead decided (2026-11-29)

The maintainer's priority statement of 2026-11-29 makes the structural solver line 1, with F-405 (the solid solver's CLI subcommand and MCP tools) fully featured first and F-403, F-621, F-973 and F-435 upstream of it. F-403 is the first of that chain; the lead issues it now. Its acceptance and stub ADR 0306 hold as written: no golden
changes in this work (if a schema golden must change, stop at the registration and say so in its open questions).

## Task

One registration, `docs/adr/0863-f403-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: each analysis and model table added (buckling, pre-stressed and rotating modes with a Campbell
   table, cyclic symmetry by harmonic index, harmonic response, linear transient, the skew support, as the stub and the
   acceptance name them), each key with its default and its refusals; per analysis, the file-versus-library bit test (limit
   1e-12, expected identical) and the closed-form check from a file the acceptance names, with its source and limit (the
   library's registered limit, unchanged); the five refusals of the acceptance, each with the key and the line in its
   diagnostic; that every existing solid case file in the tests gives the same report and the same .vtu bytes; that no flow case
   key, CLI help, MCP tool list, hash table or golden changes; negative controls and mutations (rule 16), one committed as a
   patch with `--target-dir target/mutation`; the numbers fixed in advance (rule 15). If the work is too large for one
   registration, register a first part that is whole by itself and name the rest as a follow-up in the open questions.
2. **Build** in the solid case file's reader and runner and `docs/solid-case-file.md`. No solver default changes.

Decision rule to register: done for F-403 if every analysis registered reads and runs as registered, each bit test and
closed-form check holds, every refusal names its key and line, the existing files are byte-identical, nothing listed as
unchanged changes and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope, and a golden that would change.

Files you own: `crates/rcfd-api/src/solid_case.rs` (the analyses and model tables; another agent adds a hyperelastic material
kind for F-621 in the material reading of the same file at the same time, so keep your change out of the material table's
code), `docs/solid-case-file.md` (its analyses sections), new tests and case files under `crates/rcfd-api/tests/`, ADR 0863,
`docs/roadmap/proposals/0863-F-403.json`. No flow-solver files, no Studio files, no golden file. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-403 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0863-F-403.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
