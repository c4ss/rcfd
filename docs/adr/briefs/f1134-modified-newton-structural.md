# Brief: F-1134, Modified Newton for nonlinear structural solves, opt-in

Branch: f1134-modified-newton-structural
Items: F-1134
ADR: 1100
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): done; 0; 1; 0; 54864

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1134-modified-newton-structural`, on the branch `f1134-modified-newton-structural`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1134-modified-newton-structural-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1134-modified-newton-structural.md (F-1134, ADR 1100) is carried out on the branch f1134-modified-newton-structural, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1134-modified-newton-structural, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1100 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report (the brief's stop before the timing runs is one), or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0943-speedup-registration-benchmark-set-bit-identity-checks-and-opt-in-limits.md 39464

Also in the repository, as needed: the nonlinear driver and the factorisation calls of `crates/rcfd-fem/src/solve.rs` (and the driver it calls), `crates/rcfd-api/src/solid_case.rs`, and the case `crates/rcfd-api/tests/solid_cases_si/nonlinear_block16.toml` (S4).

## What the lead decided (2026-12-16)

F-1128 (ADR 0943, the speed-up of the default path) is done by the maintainer's call of 2026-12-16, with its limits P1 to P3 unmet as its gap states; its follow-ups F-1129, F-1130, F-1131, F-1132 and F-1134 are issued together on that day, each to one agent, on the maintainer's instruction ("call F-1128 done and swarm its five performance items"). F-1134 is todo. Its acceptance: Every limit not stated here is registered in the ADR before the run. S4 of ADR 0943 at most 0.6 of the head's 1-thread CPU time, displacements within 1e-8 relative of the default; the default stays bit-identical.

The method (when the tangent is kept, when it is refactored, the convergence test) comes from a published source that you open and read in this conversation and cite by equation (rule 4), with the refactoring rule fixed in the registration from it, not searched for after seeing S4's times.

## Task

One registration, `docs/adr/1100-f1134-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the case it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, the 34 digests of ADR
   0943 where the acceptance names them, and any golden the work could touch: it must stay unchanged unless the
   registration names an additive edit, which then waits for the maintainer's word at the merge); negative controls and
   mutations (rule 16), with one mutation committed as a patch run with `--target-dir target/mutation` (its
   `# expect-fail:` line names a test that exists and runs). Sources the work depends on are read in this conversation
   (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or bit-preserving: a
   case, mesh or call that does not ask for it keeps its bits and its output. A check that misses is recorded as a miss
   with its cause; it is not re-run to pass.
3. **Timing runs wait for the lead.** Five agents build on this machine at once, so a time measured now is not a
   measurement. Every registered check that reads a CPU or wall time is a heavy run: register it with its exact commands,
   the number of repeats, the statistic (as ADR 0943 took its times) and the base it is compared with, built in your
   scratch folder beforehand. When everything else is run and committed, end your turn with a message whose first line is
   `READY FOR TIMING`, then the head sha, the commands in order and the minutes they need. The lead continues you when no
   other agent is building; only then make the timing runs, once, the base and the head back to back, then write the
   results addendum and the report. Check that the machine is quiet before you start them and say what you saw.

Decision rule to register: done for F-1134 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the nonlinear structural driver in `crates/rcfd-fem` (an opt-in option; the default path takes no new line that changes its arithmetic) and the option that reaches it from `crates/rcfd-api` in code (a case key is a schema golden edit: report it as additive, do not make it); new tests; existing tests, goldens and hash tables not edited; ADR 1100; `docs/roadmap/proposals/1100-F-1134.json`. No file another agent owns (F-1129, F-1130, F-1131, F-1132 and F-1134 run at once; main may move while you work, so register any check of the files you changed against fixed commits (your base and your head), never against origin/main). Use your own CARGO_TARGET_DIR, never one another worktree has used. Before every build check free space on E: and the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again, and never retry a build that failed for memory while it is low. CARGO_BUILD_JOBS=3. Never end a cargo process you did not start.

## Common to this work

The acceptance of F-1134 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
decision rule is registered before the run and is not changed after it; a result that misses is recorded as a miss with
its number; a run that does not decide is recorded as not deciding. No test is ignored, skipped, removed or quarantined
to make a run pass; a registered miss is held as the repository holds known misses (rule 2), with its limit intact.

Clean-room: algorithms and reference values only from published sources that were read and that a page of the
repository records with their citation; nothing from memory (rule 4); vendor documentation is never a source.

Use your own target folder under the scratch folder for every cargo command (`CARGO_TARGET_DIR`). Other agents run on
this machine at the same time and own other files; a test that fails on a file refused by the operating system under
that load is reported, not retried until it passes. Delete nothing outside your worktree and your scratch folder.

The lead merges with `scripts/push_main.py`. Do not push and do not merge. Commit messages are plain: no agent marker,
no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/1100-F-1134.json`, checked with
`python scripts/roadmap_proposals.py check --start 1184` (new item numbers start at F-1184: the numbers to F-1183 are
taken by entries not yet on main). Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; every public signature or shared file
changed; open questions with options and a recommendation; the result of `python scripts/process_report.py --check`; your
verdict by the registered rule.
