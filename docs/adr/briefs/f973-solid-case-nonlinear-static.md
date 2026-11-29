# Brief: F-973, The solid case file: a nonlinear static analysis with load steps, a hyperelastic material and the incompatible modes

Branch: f973-solid-case-nonlinear-static
Items: F-973
ADR: 0867
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 91409

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f973-solid-case-nonlinear-static`, on the branch `f973-solid-case-nonlinear-static`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f973-solid-case-nonlinear-static-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f973-solid-case-nonlinear-static.md (F-973, ADR 0867) is carried out on the branch f973-solid-case-nonlinear-static, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f973-solid-case-nonlinear-static, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0867 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0864-f621-registration-case-file-key-for-hyperelastic-materials.md 41950
- docs/adr/0780-f842-registration-inertia-and-retry-in-the-solid-case-output.md 16713
- docs/solid-case-file.md 17346

Also in the repository, as needed: `crates/rcfd-api/src/solid_case.rs` (read the parts you need: the material reading of ADR
0864, `run_solid_case_any`), `crates/rcfd-fem/src/` (NewtonOptions, the nonlinear static driver, the incompatible-mode Hex8 and
its stabilisation rule), docs/adr/0694-f774-registration-the-corner-element-of-rule-l-at-the-punch-corner-and-the-equilibrium-past-the-predictor.md (the 16^3 block the acceptance names), ADR 0863 (the pattern of an optional analysis table with
its own schema), the solid case file's schema digest tests (`f616_superelement_case_default_bits.rs`,
`solid_case_reduction_keys_f889.rs`, `solid_case_fan_blade_f593.rs`).

## What the lead decided (2026-11-29)

The maintainer's priority statement of 2026-11-29 makes the structural solver line 1, with F-405 (the solid solver's CLI subcommand and MCP tools) fully featured first and F-403, F-621, F-973 and F-435 upstream of it. F-621's hyperelastic material key (ADR 0864) is merged; F-973 waited on it and is issued now. If its keys go into
`schema()`, the schema digests change only by added keys: that is the additive class (agent rules rule 3), reported with the
diff and the new digest constants and re-recorded by the lead, as for ADR 0864. An optional table with its own schema, as ADR
0863 did, is also allowed; register which.

## Task

One registration, `docs/adr/0867-f973-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the opt-in nonlinear static analysis and its keys, as the acceptance names them: load steps
   and the tolerances of NewtonOptions, the hyperelastic (neo-Hookean) material of ADR 0864, the incompatible-mode formulation
   with its stabilisation rule, the factor, and the list of increments in the report; each key with its default and its
   refusals (key and line, an inconsistent combination among them); the file-versus-library bit test (limit 1e-12, expected
   identical) on registered cases, the 16^3 block of ADR 0694 among them; that a case without the new keys gives every result
   bit-identical (every existing solid case file's report and .vtu bytes); the schema's diff (additive only) and the digest
   constants, shown in the ADR and left for the lead; negative controls and mutations (rule 16), one committed as a patch with
   `--target-dir target/mutation`; the numbers fixed in advance (rule 15). Heavy runs (the 16^3 block) are registered with their
   expected time and run once in the background.
2. **Build** in the solid case file's reader and runner and `docs/solid-case-file.md`. No solver default changes.

Decision rule to register: done for F-973 if the analysis reads, runs and refuses as registered, each bit test holds, a case
without the keys is bit-identical, the schema's diff is additive only and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: `crates/rcfd-api/src/solid_case.rs` (the nonlinear static analysis; another agent adds the rest of F-403's
linear analyses in the same file at the same time, so keep your code in your own functions and tables), `docs/solid-case-file.md`
(its section), new tests and case files under `crates/rcfd-api/tests/` (case files in `tests/solid_cases_si/`, not
`tests/solid_cases/`), ADR 0867, `docs/roadmap/proposals/0867-F-973.json`. No flow-solver files, no Studio files, no golden file
or digest constant (the lead re-records them). CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-973 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0867-F-973.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
