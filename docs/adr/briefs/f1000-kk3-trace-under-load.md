# Brief: F-1000, KK3 in whole npm test runs under load L: the trace of ADR 0851 with the remedy RX registered again

Branch: f1000-kk3-trace-under-load
Items: F-1000
ADR: 0853
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 61693

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1000-kk3-trace-under-load`, on the branch `f1000-kk3-trace-under-load`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1000-kk3-trace-under-load-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1000-kk3-trace-under-load.md (F-1000, ADR 0853) is carried out on the branch f1000-kk3-trace-under-load, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1000-kk3-trace-under-load, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0853 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests and the named test files, and the Studio's `npm test`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0851-f1000-registration-kk3-whole-run-trace.md 26652
- apps/studio-web/tests/e2e/provenance-stall-f1000.spec.ts 4664
- apps/studio-web/src/renderer/provenance/registry.ts 15688

Also in the repository, as needed: docs/adr/0845-f1000-registration-escape-until-focus.md (load L, RD), docs/adr/0843-f1000-registration-kk2-under-load.md (load L's script), ADR 0851's scratch folder
`E:/projects/cfd/w49i-work/f1000-kk3-whole-run-trace-scratch` (its trace on the scratch copy, the classification script, `t-summary.txt`),
`apps/studio-web/src/renderer/provenance/Provenance.tsx`, ADR 0828 (the runner teardowns).

## What the lead decided (2026-11-29)

ADR 0851 traced KK3 of `provenance-stall-f1000.spec.ts` in 8 whole `npm test` runs on a machine without a registered load:
KK3 passed in all 8 (outcome T-0), so no remedy was written. Both recorded failures of KK3 came on a loaded machine. The traces
found, in 4 of 8 runs, the "iterations" dialog losing the focus to no element as k1 was pressed, a possible route to its class
C1. On its question the lead took option (a), on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): traced whole runs under ADR 0845's load L, with RX registered again for C1.

## Task

One registration, `docs/adr/0853-f1000-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: ADR 0851's trace and classification script, reused as they are (named by path), on whole
   `npm test` runs under ADR 0845's load L (its script named, the CPU recorded at each run's start and end); ADR 0851's
   hypotheses and classes, with the focus lost to no element as its own arm; outcomes as ADR 0851's (T-1 writes RX, an
   Escape with the focus outside the popover and no token closes the open popover, with its unit check KK7 and mutations MX1
   to MX3; T-X and T-0 write no code); runs: up to 8 whole runs under L, stopping once KK3 has failed twice (plan about
   1.3 hours each under L); on T-1, KK3 alone at least 10 under L, KK2 to KK7 alone at least 5 each, and at least 5 whole
   `npm test` runs under L, every one passing; one mutation committed as a patch; the numbers fixed in advance (rule 15). The
   case is not loosened: no wait lengthened past a limit an earlier ADR fixed, no assertion removed.
2. **Run** as registered. A defect found in the renderer is fixed only if the registration names the fix and its check.
3. Every test that starts a runner ends it (ADR 0828's helpers).

Decision rule to register: done for F-1000 if the cause is found in the trace, the remedy holds in every registered run and
each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: a failure the trace cannot show under L, and any
question of scope.

Build line for the Studio: `cargo build --release --bins -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace` and
`cargo build --release -p rcfd-api --example f447_bench`; RCFD_BIN is the path of `rcfd.exe` itself.

Files you own: `Provenance.tsx` and `registry.ts` only on T-1 as registered, a trace helper and new tests, ADR 0853,
`docs/roadmap/proposals/0853-F-1000.json`. No solver files. You are the one agent running the Studio's `npm test` now, and
your load L holds the machine: no other agent runs while it does.

## Common to this work

The acceptance of F-1000 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0853-F-1000.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
