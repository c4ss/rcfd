# Brief: F-1003, The Studio's packaging and installers carry rcfd-solid-run

Branch: f1003-installers-carry-solid-run
Items: F-1003
ADR: 0868
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 65937

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1003-installers-carry-solid-run`, on the branch `f1003-installers-carry-solid-run`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1003-installers-carry-solid-run-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1003-installers-carry-solid-run.md (F-1003, ADR 0868) is carried out on the branch f1003-installers-carry-solid-run, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1003-installers-carry-solid-run, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0868 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of the Studio's `npm run typecheck`, its unit tests, the named e2e specs, and the whole `npm test` once (you hold the slot), `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/studio-guardrails.md 17551
- docs/adr/0840-f990-registration-structural-runs-in-a-project.md 27647
- apps/studio-web/scripts/package-installers.mjs 5339

Also in the repository, as needed: `apps/studio-web/scripts/package-dir.mjs`, `installer-config.mjs` and its `.d.mts`,
`tests/unit/installers.spec.ts`, `.github/workflows/studio-installers.yml`, docs/adr/0802-f823-registration-the-studio-web-job-builds-the-engine.md (the job that builds the engine), docs/adr/0801-studio-web-dependencies-and-layout.md
(the Studio's layout), how the Studio finds `rcfd-solid-run` today (ADR 0840's lookup beside `rcfd-runner`).

## What the lead decided (2026-11-29)

The maintainer asked on 2026-11-29 how much of the structural solver can be imported, inspected and viewed like the flow
modules; the installers' lack of `rcfd-solid-run` is one of the gaps named, and F-405 (line 1 of the priority) will expose
structural runs through the MCP. F-1003 is issued beside the structural chain. You hold the Studio's `npm test` slot: no
other agent runs it while you work.

## Task

One registration, `docs/adr/0868-f1003-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: where the packaging and installer scripts name the engine binaries, and that
   `rcfd-solid-run` joins them (the packaged folder, each installer's file list, the workflow's build line, the error text
   when one is missing); that the packaged Studio finds it the same way it finds `rcfd-runner`; the checks: the unit test of
   the installer config lists it; an e2e test on the packaged app (`package-dir.mjs` output) that opens a project, runs a
   solid case file of the repository as a project run and shows the structural layout, with its limits fixed in advance;
   that an unpackaged Studio and every other packaged binary are unchanged; negative controls and mutations (rule 16: the
   binary left out of the package, the lookup changed), one committed as a patch; the numbers fixed in advance (rule 15).
2. **Build** in the packaging scripts, the installer config, the workflow's build line and the tests.

Decision rule to register: done for F-1003 if the packaged app and the installers' file lists carry `rcfd-solid-run`, the
packaged e2e test runs the solid case and shows the structural layout within its limits, nothing else changes and each
mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope (signing, a platform you
cannot build here).

Files you own: `apps/studio-web/scripts/package-installers.mjs`, `package-dir.mjs`, `installer-config.mjs` and `.d.mts`, the
build line of `.github/workflows/studio-installers.yml`, new or extended tests under `apps/studio-web/tests/`, ADR 0868,
`docs/roadmap/proposals/0868-F-1003.json`. No Rust crate, no solver files. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1003 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0868-F-1003.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
