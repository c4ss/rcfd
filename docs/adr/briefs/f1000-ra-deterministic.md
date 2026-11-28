# Brief: F-1000, A deterministic check of RA (a key's record lives ten frames), with MA1 committed beside it

Branch: f1000-ra-deterministic
Items: F-1000
ADR: 0850
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 62806

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1000-ra-deterministic`, on the branch `f1000-ra-deterministic`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1000-ra-deterministic-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1000-ra-deterministic.md (F-1000, ADR 0850) is carried out on the branch f1000-ra-deterministic, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1000-ra-deterministic, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0850 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests and the named test files, and the Studio's `npm test`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0845-f1000-registration-escape-until-focus.md 26869
- apps/studio-web/src/renderer/provenance/registry.ts 15688
- apps/studio-web/tests/unit/provenance-focus-f1000.spec.ts 5560

Also in the repository, as needed: docs/adr/0843-f1000-registration-kk2-under-load.md (RA and MA1), `apps/studio-web/tests/e2e/provenance-stall-f1000.spec.ts` (KK3),
MA1's patch `apps/studio-web/tests/e2e/provenance-stall-f1000.spec.mutation.patch` as committed on branch
f1000-escape-until-focus (read it with `git show e6e09749:apps/studio-web/tests/e2e/provenance-stall-f1000.spec.mutation.patch`),
ADR 0828 (the runner teardowns).

## What the lead decided (2026-11-28)

ADR 0845 left F-1000 partial: ADR 0843's mutation MA1 (a key's record dropped by time alone) was caught by KK3 in 2 of 3
runs, and in the push of F-1000's merge KK3 passed with it applied, so the lead took MA1's patch out of the merge (pushed at
df7afa01); KK3 also failed once in that push's first whole `npm test`. On ADR 0845's question the lead took option (b), on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always):
a deterministic check of RA, as KK5 is for RD, with MA1 committed beside it.

## Task

One registration, `docs/adr/0850-f1000-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: RA's rule as the code holds it (file and line); a unit check (KK6, beside KK5) that drives
   the registry with a fake clock and frames, so that the order of the second key and the first request is fixed, and fails
   when a record is dropped by time alone; MA1 rewritten, if it must be, to apply to main's tree with the same mutation, and
   committed with an expect-fail command that runs KK6 (and builds and packages the app first only if KK6 needs the app);
   KK3's failure in the push recorded with what this work can and cannot say of it; the runs: KK6 at least 20 times with
   MA1 caught in every one and passing in every one without it, KK3 and KK4 at least 5 each, one whole `npm test`; negative
   controls and mutations (rule 16); the numbers fixed in advance (rule 15). The case is not loosened: no wait lengthened past
   a limit an earlier ADR fixed, no assertion removed.
2. **Run** as registered. A defect found in the renderer is fixed only if the registration names the fix and its check.
3. Every test that starts a runner ends it (ADR 0828's helpers).

Decision rule to register: done for F-1000 if KK6 catches MA1 in every run and passes in every run without it, KK2, KK3 and
KK4 pass in every registered run, `npm test` passes and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: new unit tests in `apps/studio-web/tests/unit/`, MA1's patch, `registry.ts` only if the registration names a
fix, ADR 0850, `docs/roadmap/proposals/0850-F-1000.json`. No solver files. You are the one agent running the Studio's `npm
test` now; a whole `npm test` takes about 15 minutes alone.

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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0850-F-1000.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
