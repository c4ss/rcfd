# Brief: F-1004, KK3 in whole npm test runs: the popover open after Escape, traced and remedied

Branch: f1004-kk3-whole-run
Items: F-1004
ADR: 0871
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 60981

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1004-kk3-whole-run`, on the branch `f1004-kk3-whole-run`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1004-kk3-whole-run-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1004-kk3-whole-run.md (F-1004, ADR 0871) is carried out on the branch f1004-kk3-whole-run, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1004-kk3-whole-run, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0871 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of the Studio's `npm run typecheck`, its unit tests, the named e2e specs, and the whole `npm test` runs the acceptance names (you hold the slot), `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/studio-guardrails.md 17551
- docs/adr/0850-f1000-registration-ra-deterministic.md 23366
- apps/studio-web/tests/e2e/provenance-stall-f1000.spec.ts 4664

Also in the repository, as needed: docs/adr/0853-f1000-registration-kk3-trace-under-load.md (the question that took KK3 out as F-1004), ADR 0845 (KK2's remedy and its load L),
the provenance popover's code under `apps/studio-web/src/` (the Ctrl+I handler and the popover's open state), and the push
logs that saw KK3 fail (`E:/projects/cfd/w49i-work/push-0868.log` and the other `push-*.log` there, read only).

## What the lead decided (2026-11-29)

KK3 (two Ctrl+I in flight on a Runs row, the renderer held 2500 ms at the first, then Escape: the popover must stay closed)
fails about one whole `npm test` run in three; it failed again in the first run of the push of F-1003 today (the rerun
passed). It is the flake that most often costs a push a rerun. You hold the Studio's `npm test` slot: no other agent runs it
while you work.

## Task

One registration, `docs/adr/0871-f1004-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the trace you will take (what is recorded, in which runs, how the failing order of events
   is told from the passing one), the hypothesis it tests, the remedy's place (product code or the spec's set-up, not the
   case: the assertion and its timing stay as written, rule 2), and the checks of the acceptance: KK3 alone in at least 10
   runs and in at least 5 whole `npm test` runs, every one passing; KK1 and KK2 and every other spec unchanged; a negative
   control (the remedy removed, the failure shown under the registered load); mutations (rule 16), one committed as a patch;
   the numbers fixed in advance (rule 15).
2. **Trace**, then **remedy** as registered. If the trace shows the cause is outside the Studio (the engine, the test host),
   stop and say so in the open questions.

Decision rule to register: done for F-1004 if the trace shows the cause, the remedy holds in every registered run, the
control shows the failure without it and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the provenance popover's code and its Ctrl+I handling under `apps/studio-web/src/`, new specs or set-up
helpers under `apps/studio-web/tests/` (not KK3's assertions), ADR 0871, `docs/roadmap/proposals/0871-F-1004.json`. No Rust
crate.

## Common to this work

The acceptance of F-1004 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0871-F-1004.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
