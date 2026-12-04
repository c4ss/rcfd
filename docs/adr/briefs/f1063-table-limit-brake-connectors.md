# Brief: F-1063, Connectors that follow a table against speed or position, limits and brakes, and massless DOFs

Branch: f1063-table-limit-brake-connectors
Items: F-1063
ADR: 0950
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 69925

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1063-table-limit-brake-connectors`, on the branch `f1063-table-limit-brake-connectors`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1063-table-limit-brake-connectors-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1063-table-limit-brake-connectors.md (F-1063, ADR 0950) is carried out on the branch f1063-table-limit-brake-connectors, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1063-table-limit-brake-connectors, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0950 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md 54525

Also in the repository, as needed: ADR 0941 (the connector catalogue and the item table-limit-and-brake-connectors), ADR 0948 and `crates/rcfd-fv/src/region_dof.rs` with its tests.

## What the lead decided (2026-11-30)

F-1063 is todo: F-1062 (ADR 0948) gave solved region DOFs with named springs, dampers and constant loads; a resistance that follows a curve against speed (a generator or brake curve), end stops and brakes are the next connectors of ADR 0941, the general form of the maintainer's rotor spinning against a variable resistance; ADR 0948's question 1 was answered by moving massless DOFs (zero inertia named by a connector, by static condensation) into this item; it is on priority line 1 of 2026-11-30, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. Connector types table (a torque or force given by points against speed, position or time, piecewise linear, with extrapolation refuse or hold), limit (an end stop at a position or a speed with action stop or end_run, the event recorded) and brake (a friction torque with stick and slip, engaged at a speed or a time). Checks: a table torque a - b Omega on an inertia I spins up as Omega = a/b (1 - exp(-b t/I)) (the linear model of a cup rotor, Pedersen and Dahlberg 2024 Eq. 52 form, ADR 0941 D10) within a registered limit; a position stop holds the DOF at the stop with the registered restitution and records the time; a brake holds a DOF whose load is below its torque (speed zero to round-off) and lets it slip with the friction torque above it, against the closed form of a constant load and a Coulomb friction; a table whose argument leaves its range stops the step with refuse naming the connector and holds the end value with hold; a non-monotone argument column or fewer than two points is refused naming the connector; the connectors of region-dof-model-and-linear-connectors keep their results. (Lead, 2026-11-30, ADR 0948 Q1 (a): also a DOF with zero inertia that a connector names, solved by static condensation, checked against its closed form; MO001's floating check then lets it pass.)

## Task

One registration, `docs/adr/0950-f1063-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1063 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: `crates/rcfd-fv/src/region_dof.rs` (the connectors, limits, brakes and massless DOFs it adds) and new tests beside `crates/rcfd-fv/tests/region_dof_f1062.rs`; no case key (F-1069), no MCP tool; F-1062's tests and committed patch stay passing and applying, ADR 0950, `docs/roadmap/proposals/0950-F-1063.json`. No file another agent owns (other agents run
a dead-code pruning and a speed-up study on the branches prune-dead-code and speedup-100x at once, and F-1027's merge touches the
MCP server crate. Check free space on E: before builds and mutation runs). CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1063 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0950-F-1063.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
