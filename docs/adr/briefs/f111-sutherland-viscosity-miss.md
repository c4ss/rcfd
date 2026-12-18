# Brief: F-111, Material property library: temperature-dependent polynomials, Sutherland, ideal-mixture rules and open real-gas EOS (ideal, Peng-Robinson, Redlich-Kwong, IAPWS-IF97 from public papers) (the air-viscosity miss of the Sutherland law at 400 K and 500 K (diagnosis and, if the acceptance allows it without restating a limit, a registered opt-in form that meets 1 percent); the other open points of the gap are stated as not covered)

Branch: f111-sutherland-viscosity-miss
Items: F-111
ADR: 1166
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f111-sutherland-viscosity-miss`, on the branch `f111-sutherland-viscosity-miss`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f111-sutherland-viscosity-miss-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f111-sutherland-viscosity-miss.md (F-111, ADR 1166) is carried out on the branch f111-sutherland-viscosity-miss, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f111-sutherland-viscosity-miss, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1166 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f111-sutherland-viscosity-miss, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, as needed: the entry of F-111 in `docs/roadmap.json` (acceptance, gap and note, read with a script, never the whole file), the ADRs that name it (`git grep -l "F-111\b" -- docs/adr`), the ADRs of F-111 (the miss -1.08 % at 400 K and -1.46 % at 500 K and where it is recorded as a known miss), the material library's viscosity laws and their tests, the note's scope lines, and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

The maintainer's instruction of 2026-12-16: "swarm a bunch of agents on open roadmap items" (the lead chose this item as open and ready); the registered run is a full gate on GitHub, as the maintainer set for this wave that day. F-111 is partial, and is issued with the unmet prerequisites its entry lists, on that instruction. Your part is the air-viscosity miss of the Sutherland law at 400 K and 500 K (diagnosis and, if the acceptance allows it without restating a limit, a registered opt-in form that meets 1 percent); the other open points of the gap are stated as not covered:

The item's acceptance, in full: Air/water properties within 1 percent of published tables; mixture rules unit-tested; no third-party licensed data (no REFPROP files) is shipped

You are the only agent on this item; five other single-item agents and many older ones work on other items at once, each in its own worktree. The scope is the item's acceptance in docs/roadmap.json, read in full with its note, and the ADRs it names. Local runs are release, one at a time, CARGO_BUILD_JOBS=2; the machine is shared and busy. New item numbers in a proposal start at F-1209. The registered run is one full gate on GitHub (`gate/<your branch>`, windows-latest, shards=4), dispatched only after the local runs are done; the base for its failed set is the latest completed Windows gate of main at or before your brief's commit, named in the registration with its failed tests (49811001639 had none). The queue is long: dispatch once, and delete the gate branch after the run is read. When you reach the wait for the hosted run, do not hold your slot: hand back an interim report whose first line is WAITING ON GATE with the run id, the gate branch, your head, `git status --short` and the exact steps you will take when the run has finished; the lead watches the run and resumes you. No limit is restated and no existing test is edited: the 1 percent criterion stands. First establish what the reference is: the published table the existing test compares against must be in the repository or a public, citable, licence-free source you read yourself (no REFPROP, no vendor data, no invented values); if the miss is the two-coefficient Sutherland law's own known error against that table, say so with the source, and register whether a three-coefficient or another public form is added as an opt-in material law (the default stays bit-identical).

## Task

One registration, `docs/adr/1166-f111-registration-<slug>.md`, the first commit of this work, alone.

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
   `git push origin HEAD:refs/heads/gate/f111-sutherland-viscosity-miss`, then
   `gh workflow run gate.yml --ref gate/f111-sutherland-viscosity-miss -f os=windows-latest -f shards=4`, then wait for it in the background
   (`gh run watch <id> --interval 300`; a gate takes about two hours). Push to no other name, never to main, and dispatch
   nothing else. Read the run's jobs, its `gate-*` artifacts and its logs. Main's own gate is red (a fix is in work on another branch): the base is run
   49646095945 at c7260ba40 (three of four shards failed in the step tests). Register the rule beforehand: the run is met
   when every test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in
   the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. When the
   run is read, `git push origin --delete gate/f111-sutherland-viscosity-miss`. If the push or the dispatch is denied, stop and report the
   commands.

Decision rule to register: done for the registered part if every clause holds in the registered run with no amendment,
the defaults are bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-111 still
lacks after this part; F-111 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: an additive viscosity law in the material library (opt-in), new tests and their mutation patch, an ADR, a proposal file; existing tests, goldens and hash tables not edited; ADR 1166; `docs/roadmap/proposals/1166-F-111.json`. No file another agent owns; if your part cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head). Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1166-F-111.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209` (new item numbers start at F-1185; other agents propose items
at once, so the lead renumbers at the merge). Check every link of your ADR against the file it names before you commit:
an ADR is append-only and a wrong link cannot be corrected (the gate runs `docs_site`; check the links by a script
locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-111 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
