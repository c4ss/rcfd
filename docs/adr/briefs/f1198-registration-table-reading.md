# Brief: F-1198, The process report reads a registration's table of checks: pipes in code spans, abbreviated kinds, kinds given by an amendment (the whole item)

Branch: f1198-registration-table-reading
Items: F-1198
ADR: 1145
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1198-registration-table-reading`, on the branch `f1198-registration-table-reading`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1198-registration-table-reading-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1198-registration-table-reading.md (F-1198, ADR 1145) is carried out on the branch f1198-registration-table-reading, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1198-registration-table-reading, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1145 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f1198-registration-table-reading, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, as needed: the entry of F-1198 in `docs/roadmap.json` (acceptance, gap and note, read with a script, never the whole file), the ADRs that name it (`git grep -l "F-1198\b" -- docs/adr`), ADR 1144, `docs/process/agent-rules.md` rule 14, `scripts/process_report.py` and its tests in full, `docs/process/exceptions/registration-kind.txt` with its dated reasons, and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

The maintainer's instruction of 2026-12-16: "yes, swarm F-1198" (the item of the scoping record ADR 1144, question 3); the registered run is a full gate on GitHub, as the maintainer set for this wave that day. F-1198 is todo, and is issued with the unmet prerequisites its entry lists, on that instruction. Your part is the whole item:

The three readings of the item's acceptance: a `|` inside a code span, escaped or not; a kind by a registered abbreviation; a kind given by an amendment to a row of a table that has a column "kind", the later statement winning. Script tests on rows copied from the waiting ADRs, a committed mutation, a negative control on a real row that is a check without a kind, the count of failures on each waiting branch before and after row by row, and main's report unchanged file for file (the report's output on main before and after, compared)

You are the only agent on F-1198. Read `docs/adr/1144-a-merge-request-process-scoping-record.md` first (its last two sections). The work is in `scripts/process_report.py` (the reading of a registration's table of checks, about lines 480 to 560, and `kinds_table`) and its script tests; no Rust, so a full gate run is registered as not needed and the script tests, `python -m unittest discover -s scripts -p "test_*.py"` and `process_report.py --check` are the run. Seven unmerged branches wait on it; they are local branches of this repository, read only for you: f125-validation-pack-open-data, f126-mixing-plane-compressible, f126-mrf-bladed-passage, f971-published-rotating-blade, f1073-solid-speed-history (its agent is still committing: read it at a commit you name), f1186-gate-selection-input, f1191-linux-classes-and-solid-results. To count a branch's failures before and after, run your `process_report.py` against a `git archive` copy of that branch in your scratch folder (or a detached scratch worktree you remove afterwards), never in the branch's own worktree; the generated-page failures (`docs/adr/index.md`, `docs/reference-data.md` not current) are not yours and are counted apart. The fix must not make a row pass that should fail: before registering, list from those branches every failing row with the reason the report gives and the reason you find, and register which of them the fix is meant to read and which must still fail. Where a branch's agent abbreviated kinds (CV, UD and the like), the abbreviations accepted are a closed list registered beforehand, each mapped to one of the four kinds of agent rule 14; an unknown abbreviation still fails. `docs/process/exceptions/registration-kind.txt` is not edited. The existing tests of `process_report.py` are not edited; a test that pins the old reading and would have to change is the maintainer's to allow: stop and report. New item numbers in a proposal start at F-1199.

## Task

One registration, `docs/adr/1145-f1198-registration-<slug>.md`, the first commit of this work, alone.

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
   `git push origin HEAD:refs/heads/gate/f1198-registration-table-reading`, then
   `gh workflow run gate.yml --ref gate/f1198-registration-table-reading -f os=windows-latest -f shards=4`, then wait for it in the background
   (`gh run watch <id> --interval 300`; a gate takes about two hours). Push to no other name, never to main, and dispatch
   nothing else. Read the run's jobs, its `gate-*` artifacts and its logs. Main's own gate is red (a fix is in work on another branch): the base is run
   49646095945 at c7260ba40 (three of four shards failed in the step tests). Register the rule beforehand: the run is met
   when every test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in
   the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. When the
   run is read, `git push origin --delete gate/f1198-registration-table-reading`. If the push or the dispatch is denied, stop and report the
   commands.

Decision rule to register: done for the registered part if every clause holds in the registered run with no amendment,
the defaults are bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-1198 still
lacks after this part; F-1198 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: `scripts/process_report.py`, new script tests and their mutation patch, an ADR, a proposal file; existing tests, goldens and hash tables not edited; ADR 1145; `docs/roadmap/proposals/1145-F-1198.json`. No file another agent owns; if your part cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head). Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1145-F-1198.json`, checked with
`python scripts/roadmap_proposals.py check --start 1199` (new item numbers start at F-1185; other agents propose items
at once, so the lead renumbers at the merge). Check every link of your ADR against the file it names before you commit:
an ADR is append-only and a wrong link cannot be corrected (the gate runs `docs_site`; check the links by a script
locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-1198 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
