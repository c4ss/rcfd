# Brief: F-1141, The sources of the discrete-gradient and energy-momentum steps, read and recorded

Branch: f1141-discrete-gradient-sources
Items: F-1141
ADR: 0982
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 57119

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1141-discrete-gradient-sources`, on the branch `f1141-discrete-gradient-sources`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1141-discrete-gradient-sources-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1141-discrete-gradient-sources.md (F-1141, ADR 0982) is carried out on the branch f1141-discrete-gradient-sources, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1141-discrete-gradient-sources, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0982 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0523-f607-registration-energy-momentum-step-for-hyperelastic-materials.md 41719

Also in the repository, as needed: ADRs 0514, 0523, 0544, 0971 and 0973, the energy-momentum step and the discrete-gradient step in `crates/rcfd-fem/src/`, and docs/validation-data.md for the form of a source record.

## What the lead decided (2026-11-30)

F-1141 is todo: ADR 0971 (F-607) and ADR 0973 (F-570) found that the published sources ADR 0523 and ADR 0514 cite (the discrete gradient of Gonzalez, the energy-momentum step of Simo and Tarnow, and the neo-Hookean and Mooney-Rivlin energies) have not been read; F-1141 reads them and records, formula by formula, whether the code matches, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. The published sources ADR 0523 cites for the discrete gradient of Gonzalez, the energy-momentum step and the neo-Hookean and Mooney-Rivlin energies are read, each recorded with its title, edition, page and the date it was read; a Sources read addendum states for each formula of the step whether it matches the source, or where it differs, how; a source that could not be read is listed as not read with the reason. No code, test or limit changes unless a registered check shows a formula differs from its source.

## Task

One registration, `docs/adr/0982-f1141-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1141 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: a Sources read addendum in the ADR, one row per formula of the steps (source, edition, page, date read, matches or how it differs); only open published sources (papers, theses, lecture notes the authors published) are read, never vendor code or manuals under licence; no code or test change unless a registered check, written before it is run, shows a formula differs from its source, ADR 0982, `docs/roadmap/proposals/0982-F-1141.json`. No file another agent owns (other agents run
F-1023's re-run, F-1027 and F-1108 at once: F-1027 owns the MCP server crate's new tool, its goldens and `docs/mcp-tools.md`;
F-1108 owns the registry data file and its module; the re-run owns only its ADR and a mutation patch; agents on the branches
prune-dead-code and speedup-100x also run. Check free space on E: before builds and mutation runs). CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1141 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0982-F-1141.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
