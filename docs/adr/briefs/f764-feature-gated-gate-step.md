# Brief: F-764, Check the first real run of the feature-gated gate step

Branch: f764-feature-gated-gate-step
Items: F-764
ADR: 1103
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 0; 0; 1; 35784

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f764-feature-gated-gate-step`, on the branch `f764-feature-gated-gate-step`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f764-feature-gated-gate-step-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f764-feature-gated-gate-step.md (F-764, ADR 1103) is carried out on the branch f764-feature-gated-gate-step, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f764-feature-gated-gate-step, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1103 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of the checks the registration names and rule 7 lists for the files touched, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed, dispatched or merged, nothing on GitHub is changed, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report (the brief's stop before a push or a dispatch is one), or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0681-f761-registration-the-daily-gate-runs-the-feature-gated-edit-lock-controls.md 20384

Also, as needed: `.github/workflows/gate.yml`, `scripts/gate_test.py`, `scripts/gate_attribute.py`, the ADR 0676 tests, and the runs of the workflow `Full gate` with their `gate-out` artifacts.

## What the lead decided (2026-12-16)

F-764 is todo and is issued on the maintainer's instruction of 2026-12-16 ("go ahead with all of those tickets"), beside the five performance items F-1129 to F-1134. Its acceptance: Every limit not stated here is registered in the ADR before the run. In the first daily gate on main after ADR 0681 is merged, the steps feature isolation and tests with the test-hooks feature pass with 7 of 7 tests ok, the workspace step's results equal those of the previous green gate (same test counts), the uploaded `gate-out/` holds test_hooks.log and times_hooks.tsv, and a registered mutation (an edit_lock_f755 test made to fail on a scratch branch, run by the maintainer or a dispatched gate) produces an attribution.md row with ADR 0676 in bold.

Its note: Follow-up of F-761 (ADR 0681, 2026-11-16).

The first daily gate on main after ADR 0681 was merged exists: find it by the merge commit of ADR 0681 and the run list, and name it by its number. The gate has been red since 2026-11-30; a clause that the newest runs cannot show is checked on the first run after the merge, as the acceptance says. F-736's agent reads the same runs at the same time and edits no file you own. **Nothing leaves this machine without the lead.** You do not push a branch, dispatch a workflow, open or comment on an issue or a pull request, or change anything on GitHub; reading with `gh` (runs, logs, artifacts) is allowed. The steps that need a push or a dispatch are registered with their exact commands (the branch, the workflow inputs, what is read from the run). When everything that needs neither is done and committed, end your turn with a message whose first line is `READY FOR DISPATCH`, then the head sha and those commands in order. The lead continues you with the run's number once the maintainer has allowed it and it has run. Start no Docker or WSL build on this machine: five other agents are building and the commit memory is short.

## Task

One registration, `docs/adr/1103-f764-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the check that decides it (a test by file and
   name, or a run by its workflow, inputs and what is read from it), its limit and its input, fixed in advance (rule 15);
   the defaults' bits (`baseline_hashes` and any golden or hash table the work could touch); negative controls and
   mutations (rule 16). Sources the work depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. A check that misses is recorded as a miss with
   its cause; it is not re-run to pass.

Decision rule to register: done for F-764 if every clause holds in its registered check with no amendment and the
defaults are bit-identical; partial otherwise. A clause whose run was not made is not met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: new files only; the registered mutation (an edit_lock_f755 test made to fail on a scratch branch) is registered with its diff and commands, not pushed by you; ADR 1103; `docs/roadmap/proposals/1103-F-764.json`. No file another agent owns (ten agents run at once; main may move while you work, so register any check of the files you changed against fixed commits, never against origin/main). Use your own CARGO_TARGET_DIR under the scratch folder, never one another worktree has used. Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. CARGO_BUILD_JOBS=2. Never end a cargo process you did not start.

## Common to this work

The acceptance of F-764 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A limit or a
decision rule is registered before the run and is not changed after it. No test is ignored, skipped, removed or
quarantined to make a run pass. Delete nothing outside your worktree and your scratch folder.

The lead merges with `scripts/push_main.py`. Do not push and do not merge. Commit messages are plain: no agent marker,
no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/1103-F-764.json`, checked with
`python scripts/roadmap_proposals.py check --start 1184` (new item numbers start at F-1184). Check every link of your
ADR against the file it names before you commit (`cargo test -p rcfd-cli --release --test docs_site`, with
CARGO_BUILD_JOBS=2): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; every step that waits for a push, a
dispatch or the maintainer's word, with its exact commands; open questions with options and a recommendation; the result
of `python scripts/process_report.py --check`; your verdict by the registered rule.
