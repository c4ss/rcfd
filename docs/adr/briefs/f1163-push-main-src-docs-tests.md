# Brief: F-1163, push_main also runs the tests of a crate and its dependents when its src/ names a changed docs page

Branch: f1163-push-main-src-docs-tests
Items: F-1163
ADR: 1101
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 0; 0; 1; 41000

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1163-push-main-src-docs-tests`, on the branch `f1163-push-main-src-docs-tests`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1163-push-main-src-docs-tests-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1163-push-main-src-docs-tests.md (F-1163, ADR 1101) is carried out on the branch f1163-push-main-src-docs-tests, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1163-push-main-src-docs-tests, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1101 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of the checks the registration names and rule 7 lists for the files touched, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed, dispatched or merged, nothing on GitHub is changed, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report (the brief's stop before a push or a dispatch is one), or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1079-f1123-registration-analysis-setup-file.md 25600

Also, as needed: `scripts/push_main.py`, `scripts/test_push_main.py`, `scripts/test_push_main_docs.py` and its committed mutation patch, and the ADR of F-1156 (find it by `git grep -l F-1156 -- docs/adr`).

## What the lead decided (2026-12-16)

F-1163 is todo and is issued on the maintainer's instruction of 2026-12-16 ("go ahead with all of those tickets"), beside the five performance items F-1129 to F-1134. Its acceptance: Every limit not stated here is registered in the ADR before the run. When a merge changes a file under docs/ that a source under a crate's src/ names (as include_str! in rcfd-api's ui.rs), push_main also runs the integration tests of that crate and of the crates that depend on it; a merge that changes no such page plans as before; a negative control (a docs edit that breaks a help or schema golden of a dependent crate) is refused.

Its note: (none)

The work is in `scripts/` and is checked by the script tests; no cargo build is needed beyond what your registered checks name. Five other agents are building on this machine: keep to the script tests where you can.

## Task

One registration, `docs/adr/1101-f1163-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the check that decides it (a test by file and
   name, or a run by its workflow, inputs and what is read from it), its limit and its input, fixed in advance (rule 15);
   the defaults' bits (`baseline_hashes` and any golden or hash table the work could touch); negative controls and
   mutations (rule 16). Sources the work depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. A check that misses is recorded as a miss with
   its cause; it is not re-run to pass.

Decision rule to register: done for F-1163 if every clause holds in its registered check with no amendment and the
defaults are bit-identical; partial otherwise. A clause whose run was not made is not met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: `scripts/push_main.py` and new script tests beside the existing ones (existing tests not edited); a mutation patch of the new lines; ADR 1101; `docs/roadmap/proposals/1101-F-1163.json`. No file another agent owns (ten agents run at once; main may move while you work, so register any check of the files you changed against fixed commits, never against origin/main). Use your own CARGO_TARGET_DIR under the scratch folder, never one another worktree has used. Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. CARGO_BUILD_JOBS=2. Never end a cargo process you did not start.

## Common to this work

The acceptance of F-1163 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A limit or a
decision rule is registered before the run and is not changed after it. No test is ignored, skipped, removed or
quarantined to make a run pass. Delete nothing outside your worktree and your scratch folder.

The lead merges with `scripts/push_main.py`. Do not push and do not merge. Commit messages are plain: no agent marker,
no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/1101-F-1163.json`, checked with
`python scripts/roadmap_proposals.py check --start 1184` (new item numbers start at F-1184). Check every link of your
ADR against the file it names before you commit (`cargo test -p rcfd-cli --release --test docs_site`, with
CARGO_BUILD_JOBS=2): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; every step that waits for a push, a
dispatch or the maintainer's word, with its exact commands; open questions with options and a recommendation; the result
of `python scripts/process_report.py --check`; your verdict by the registered rule.
