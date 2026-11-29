# Brief: F-405, The solid solver's command-line subcommand and MCP tools: rcfd solid, solid_check and solid_run

Branch: f405-solid-cli-and-mcp-tools
Items: F-405
ADR: 0873
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 82189

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f405-solid-cli-and-mcp-tools`, on the branch `f405-solid-cli-and-mcp-tools`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f405-solid-cli-and-mcp-tools-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f405-solid-cli-and-mcp-tools.md (F-405, ADR 0873) is carried out on the branch f405-solid-cli-and-mcp-tools, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f405-solid-cli-and-mcp-tools, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0873 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files, `baseline_hashes`, the CLI and MCP golden tests, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0308-solid-cli-subcommand-and-mcp-tools.md 2772
- docs/adr/0840-f990-registration-structural-runs-in-a-project.md 27647
- docs/solid-case-file.md 36370

Also in the repository, as needed: docs/adr/0290-structural-solver-intermediate-tier-plan.md (decision N2, the two golden edits), docs/adr/0780-f842-registration-inertia-and-retry-in-the-solid-case-output.md (question 1 (c): the summary's inertia and
retry flag), the library entry `run_solid_case_any` in `crates/rcfd-api/src/solid_case.rs` and its report, `crates/rcfd-cli/src/`
(an existing subcommand with `--check`, its exit codes and located errors), `crates/rcfd-mcp/src/` (an existing check/run tool
pair, the tool list), the goldens `crates/rcfd-mcp/tests/golden/tools_list_default.json` and `tools_list_project_f270.json` and
the CLI help golden, `docs/mcp-tools.md`, and the exit-code catalogue test `crates/rcfd-api/tests/errors_catalogue_adr0730.rs`.

## What the lead decided (2026-11-29)

The maintainer's priority statement of 2026-11-29 puts F-405 first, fully featured, with F-403, F-621, F-973 and F-435
upstream of it; all four are done and on main (ADRs 0863/0866, 0864, 0867/0870, 0869/0872). The maintainer's instruction of
that day is the approval of the two golden edits that blocked F-405 (decision N2 of ADR 0290): the CLI help golden and the
MCP tool-list golden(s) change by exactly the added subcommand and the two added tools; you show each diff in the ADR and do
not edit a golden file, and the lead re-records them. The maintainer asked that a structural model can be imported, its
details checked and its results viewed through the MCP as the flow modules are; `start_run` of a solid case file in a project
(F-990) and `show_view`'s structural layout already exist and stay as they are.

## Task

One registration, `docs/adr/0873-f405-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: `rcfd solid <file>` (runs the file through `run_solid_case_any` and writes its files and
   report with the same bytes as the library entry; `--check` validates without solving), its exit codes and located errors
   as the existing subcommands give them (an unknown key exits non-zero with the key and the line), and every analysis table
   of the file reachable (static, modal, the intermediate and advanced tables, `[nonlinear]`); the summary of `rcfd solid`
   with the inertia and retry flag of every accepted increment and a warning when an accepted state has nu > 0 (ADR 0780
   question 1 (c)); the MCP tools `solid_check` (the validation result: ok, or each diagnostic with key and line) and
   `solid_run` (the JSON report of the same run, its files' paths), their input schemas, where they are listed (default and
   project tool lists, as the existing tools are); `docs/mcp-tools.md` and the CLI help text. Checks: CLI-versus-library bytes
   on registered case files of every analysis family (limit: identical); MCP-versus-library report equality; refusals with
   key and line through both; the exit-code catalogue lists every new code; the goldens' diffs are exactly the added
   subcommand and tools (shown in the ADR); every other golden, hash table and flow-case behaviour unchanged; the coupled run
   of ADR 0307 not reachable; negative controls and mutations (rule 16), one committed as a patch with `--target-dir
   target/mutation`; the numbers fixed in advance (rule 15).
2. **Build** the subcommand, the two tools and the page. No solver default changes.

Decision rule to register: done for F-405 if the subcommand and the tools run and refuse as registered with the library's
bytes and report, the goldens change by exactly the additions, nothing else changes and each mutation is caught; partial
otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope (for example a structural
results view beyond `show_view`'s layout, or `solid_run` inside a project as a run).

Files you own: the new subcommand in `crates/rcfd-cli/src/`, the two tools in `crates/rcfd-mcp/src/`, new tests under
`crates/rcfd-cli/tests/` and `crates/rcfd-mcp/tests/`, `docs/mcp-tools.md` (the two tools' sections), the CLI help text,
ADR 0873, `docs/roadmap/proposals/0873-F-405.json`. No golden file (the lead re-records them), no solver file, no Studio file.
Do not run the Studio's `npm test`. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-405 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0873-F-405.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
