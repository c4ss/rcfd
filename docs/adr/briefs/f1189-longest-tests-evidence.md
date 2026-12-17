# Brief: F-1189, The gate's longest tests: a schedule-only tier, a split from current times, and the candidates for it (the evidence for the 30 longest tests, the list's first rows and the three retirements)

Branch: f1189-longest-tests-evidence
Items: F-1189
ADR: 1139
Rules version: 6
Model: Claude Fable 5.2
Issued: 2026-12-16
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1189-longest-tests-evidence`, on the branch `f1189-longest-tests-evidence`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1189-longest-tests-evidence-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1189-longest-tests-evidence.md (F-1189, ADR 1139) is carried out on the branch f1189-longest-tests-evidence, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1189-longest-tests-evidence, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1139 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f1189-longest-tests-evidence, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, as needed: the entry of F-1189 in `docs/roadmap.json` (acceptance, gap and note, read with a script, never the whole file), the ADRs that name it (`git grep -l "F-1189\b" -- docs/adr`), ADR 1137 with the maintainer's three answers, `E:/projects/cfd/w49i-work/gate-time-scoping/1-longest-tests.md` (a scout's reading of the sources, nothing run), the times of run 49646095945 under `E:/projects/cfd/w49i-work/gate-red-diagnosis/`, ADR 1023 (its open question 1 on the ADR 0060 Blasius test), the ADRs each of the tests below was registered under, agent-rules rule 2, and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

The maintainer's instruction of 2026-12-16: "yes to all three recommendations, swarm F-1189 and F-1190" (the items and the three answered questions of the scoping record ADR 1137); the registered run is a full gate on GitHub, as the maintainer set for this wave that day. F-1189 is todo, and is issued with the unmet prerequisites its entry lists, on that instruction. Your part is the evidence for the 30 longest tests, the list's first rows and the three retirements:

The table of the item's acceptance for the 30 longest tests: what each checks, why it is long, whether another test covers it, what the longest shard would be without it. Then what the maintainer allowed on 2026-12-16, each quoted in the registration. (2) "the printed records and diagnoses that assert nothing go to that tier": for each such test (the scout names `m3_w_levels_16_32`, three other m3 tests that only check convergence, `t3d`, the `d1_to_d8` diagnosis), show from its source that it asserts nothing, or name what it asserts; only a test that asserts nothing beyond finishing or converging gets a row in `scripts/gate_schedule_only.tsv`; a test that asserts a value does not, and is reported. (3) each of `immersed_unsteady_force_f346::a2t_c1` (against `immersed_solid_f219::a3`), `wall_motion::d5c` (against `d5d`) and the ADR 0060 Blasius test (against `validation_blasius_plate_f970`) "is retired after an agent has shown by a run that the pair is the same computation": register beforehand what shows it (the same case and settings by a registered comparison of the inputs, the same printed digits or fields within a registered limit, and that every assertion of the test to retire is made by the test that stays, listed one by one), run each pair once in release (they are long: 44 and 34 minutes, 11, 8; one pair at a time, CARGO_BUILD_JOBS=2, not a timing), and retire only a test for which all of it holds, as its own commit that removes the test and records in its ADR where its checks now live; an assertion the stayer lacks is moved into the stayer only if that changes no limit, else the test is kept and reported. The ADR 0060 test is not the same computation as its successor by the scout's reading (a successor, not a twin): say plainly whether the maintainer's condition can be met for it, and if not, keep it and report. Anything else among the 30 that could move or shrink is a row of the table with its options for the maintainer, not an edit.

Three agents work on F-1189 and F-1190 at once, from main, each on its own files: f1189-schedule-only-tier (the list file `scripts/gate_schedule_only.tsv`, its reading in `scripts/gate_test.py`, a new workflow file for the weekly run, the split from current times), f1189-longest-tests-evidence (the table of the 30 longest tests, the runs that show a pair is the same computation, the rows of the list and the three retirements the maintainer allowed), f1190-gate-build-time (the build step of `.github/workflows/gate.yml`). Four more agents are at work on the same scripts for F-1186 and F-1187 (f1186-gate-selection-input owns `--only-file` in `gate_test.py` and two dispatch inputs of `gate.yml`; f1187-leftout-run and f1186-test-selector own parts of `push_main.py`): keep your change to a shared file to its own functions and its own step, touch no line you do not need, and the lead resolves the merges. The interface between you, fixed here: `scripts/gate_schedule_only.tsv` has a header line and the tab-separated columns crate, binary, test, reason, adr, approved (the maintainer's words and date); a test listed there is not run by a dispatched or daily gate and is run by the weekly run. Read the scoping record `docs/adr/1137-the-gates-longest-tests-and-its-build-time-scoping-record.md` first, with the maintainer's answers at its end; its numbers come from scouts and are not verified: measure your own. The scouts' notes are in `E:/projects/cfd/w49i-work/gate-time-scoping/` (read only). Where this work changes only scripts and a workflow, its registered run is the script tests (the existing ones unchanged and passing; an existing script test that would have to change is the maintainer's to allow: stop and report) and the dispatched run your part names, not a full gate: register the full gate run as not needed and say why. Runners are saturated today: dispatch only the run your part names, on `gate/<your branch>`, deleted after. No limit of an existing test changes, `baseline_hashes` is never touched, and a dispatched run of yours opens no issue. New item numbers in a proposal start at F-1195.

## Task

One registration, `docs/adr/1139-f1189-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: your part clause by clause, each with the test (file and name) that checks it, its limit
   and the case it runs on, fixed in advance (rule 15) and each limit with its source; the defaults' bits
   (`baseline_hashes` and any golden or hash table the work could touch: unchanged, unless the registration names an
   additive edit, which then waits for the maintainer's word at the merge); negative controls and mutations (rule 16), with
   one mutation committed as a patch whose `# expect-fail:` line names a test that exists and runs. Sources the work depends
   on are opened and read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests.** Everything new is opt-in: a case, mesh or call that does not ask for it keeps its bits,
   its output and its messages.
3. **This machine is not the gate.** More than ten agents share it. Locally run only: `cargo check`, fmt and clippy of the
   crates you touch, and your own new test files (and each registered mutation against the one test that should catch
   it), with CARGO_BUILD_JOBS=2 and your own CARGO_TARGET_DIR. Register no check that needs an ignored test or a timing.
4. **The registered run is one full gate on GitHub**, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f1189-longest-tests-evidence`, then
   `gh workflow run gate.yml --ref gate/f1189-longest-tests-evidence -f os=windows-latest -f shards=4`, then wait for it in the background
   (`gh run watch <id> --interval 300`; a gate takes about two hours). Push to no other name, never to main, and dispatch
   nothing else. Read the run's jobs, its `gate-*` artifacts and its logs. Main's own gate is red (a fix is in work on another branch): the base is run
   49646095945 at c7260ba40 (three of four shards failed in the step tests). Register the rule beforehand: the run is met
   when every test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in
   the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. When the
   run is read, `git push origin --delete gate/f1189-longest-tests-evidence`. If the push or the dispatch is denied, stop and report the
   commands.

Decision rule to register: done for the registered part if every clause holds in the registered run with no amendment,
the defaults are bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-1189 still
lacks after this part; F-1189 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: rows of `scripts/gate_schedule_only.tsv` (create it with the stated header if the other agent's is not merged; the lead merges the two); the test functions retired under the maintainer's answer (3) and their ADRs' addenda; nothing else under `crates/`; existing tests, goldens and hash tables not edited; ADR 1139; `docs/roadmap/proposals/1139-F-1189.json`. No file another agent owns; if your part cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head). Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1139-F-1189.json`, checked with
`python scripts/roadmap_proposals.py check --start 1195` (new item numbers start at F-1185; other agents propose items
at once, so the lead renumbers at the merge). Check every link of your ADR against the file it names before you commit:
an ADR is append-only and a wrong link cannot be corrected (the gate runs `docs_site`; check the links by a script
locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-1189 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
