# Brief: F-403, The solid case file, part 2 of F-403: cyclic modes, harmonic response, linear transient, constraints, supports and properties

Branch: f403-solid-case-cyclic-harmonic-transient
Items: F-403
ADR: 0866
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 68260

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f403-solid-case-cyclic-harmonic-transient`, on the branch `f403-solid-case-cyclic-harmonic-transient`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f403-solid-case-cyclic-harmonic-transient-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f403-solid-case-cyclic-harmonic-transient.md (F-403, ADR 0866) is carried out on the branch f403-solid-case-cyclic-harmonic-transient, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f403-solid-case-cyclic-harmonic-transient, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0866 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0863-f403-registration-solid-case-buckling-prestress-rotating.md 32546
- docs/adr/0306-solid-case-file-intermediate-analyses.md 2968
- docs/solid-case-file.md 17346

Also in the repository, as needed: `crates/rcfd-api/src/solid_case.rs` (read the parts you need: `intermediate_schema`,
`run_solid_case_any`, `CaseRun::Intermediate`), `crates/rcfd-api/tests/si_solid_case.rs` and `tests/solid_cases_si/`, the library
packages and ADRs the acceptance names for this part: ADR 0296 (constraints, rigid sets, supports: the skew roller), ADR 0297
(cyclic symmetry: the ring at harmonic index 2), ADR 0301 (transient: the free vibration of the bar), ADR 0302 (harmonic
response: the resonance peak).

## What the lead decided (2026-11-29)

The maintainer's priority statement of 2026-11-29 makes the structural solver line 1, with F-405 (the solid solver's CLI subcommand and MCP tools) fully featured first and F-403, F-621, F-973 and F-435 upstream of it. ADR 0863 registered and met a first part of F-403 (buckling, pre-stressed modes, rotating modes and the Campbell
table), merged at ce4400b6 and pushed at d9420fc9. On its question 1 the lead took option (a), on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): a second registration under F-403
(rule 13) for the rest, so that F-405 starts on the whole file. On its question 2, option (a): the new tables keep
`intermediate_schema()` beside `schema()`, so no golden changes in this work. F-621's hyperelastic material (ADR 0864) is on
main too; its material keys are not this work's.

## Task

One registration, `docs/adr/0866-f403-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the tables and keys of the rest of F-403, as ADR 0863 question 1 names them: cyclic modes by
   harmonic index (with the sector map and the refusal of an index above N/2), the harmonic response (the resonance peak),
   the linear transient (an initial state and the free vibration of the bar), and the linear constraints, rigid sets, elastic
   supports, a skew direction and element properties (with the refusal of a property that names a missing set); each key with
   its default and its refusals (key and line); per analysis, the file-versus-library bit test (limit 1e-12, expected
   identical) and the closed-form check from a file the acceptance names, with its source and the library's registered limit,
   unchanged; that every solid case file of the tests (`tests/solid_cases/` and `tests/solid_cases_si/`) gives the same report
   and .vtu bytes as before; that no flow case key, CLI help, MCP tool list, hash table or golden changes (`schema()` and its
   digests untouched); negative controls and mutations (rule 16), one committed as a patch with `--target-dir
   target/mutation`; the numbers fixed in advance (rule 15). If even this is too large, register a whole part of it and name
   the rest in the open questions.
2. **Build** in the solid case file's reader and runner, beside ADR 0863's tables, and `docs/solid-case-file.md`.

Decision rule to register: done for F-403 if, with ADR 0863's part, every analysis and refusal of F-403's acceptance reads
and runs as registered, each bit test and closed-form check holds, the existing files are byte-identical, nothing listed as
unchanged changes and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: `crates/rcfd-api/src/solid_case.rs` (the new tables, beside ADR 0863's; another agent adds F-973's nonlinear
static analysis in the same file at the same time, so keep your code in your own functions and tables), `docs/solid-case-file.md`
(the sections of your tables), new tests and case files under `crates/rcfd-api/tests/` (new case files in `tests/solid_cases_si/`,
not `tests/solid_cases/`, ADR 0863 amendment 1), ADR 0866, `docs/roadmap/proposals/0866-F-403.json`. No flow-solver files, no
Studio files, no golden file. CARGO_BUILD_JOBS=8.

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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0866-F-403.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
