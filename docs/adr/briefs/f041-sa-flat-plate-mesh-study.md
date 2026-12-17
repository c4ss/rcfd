# Brief: F-041, Spalart-Allmaras one-equation model (the flat-plate skin-friction miss against the power law (+5.29 % at x = 1.0 against 5 %): a mesh study and the two recorded deviations (plate turbulent from x = 0 with no upstream symmetry segment; upwind turbulence convection), each removed in a registered run; no model constant is tuned)

Branch: f041-sa-flat-plate-mesh-study
Items: F-041
ADR: 1167
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f041-sa-flat-plate-mesh-study`, on the branch `f041-sa-flat-plate-mesh-study`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f041-sa-flat-plate-mesh-study-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f041-sa-flat-plate-mesh-study.md (F-041, ADR 1167) is carried out on the branch f041-sa-flat-plate-mesh-study, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f041-sa-flat-plate-mesh-study, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1167 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f041-sa-flat-plate-mesh-study, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, as needed: the entry of F-041 in `docs/roadmap.json` (acceptance, gap and note, read with a script, never the whole file), the ADRs that name it (`git grep -l "F-041\b" -- docs/adr`), the ADRs of F-041 and the known-miss test of the power law, the flat-plate case and its mesh, the references already saved under validation-data, and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

The maintainer's instruction of 2026-12-16: "swarm a bunch of agents on open roadmap items" (the lead chose this item as open and ready); the registered run is a full gate on GitHub, as the maintainer set for this wave that day. F-041 is partial, and is issued with the unmet prerequisites its entry lists, on that instruction. Your part is the flat-plate skin-friction miss against the power law (+5.29 % at x = 1.0 against 5 %): a mesh study and the two recorded deviations (plate turbulent from x = 0 with no upstream symmetry segment; upwind turbulence convection), each removed in a registered run; no model constant is tuned:

The item's acceptance, in full: Flat plate Cf within 5 percent of correlation

You are the only agent on this item; five other single-item agents and many older ones work on other items at once, each in its own worktree. The scope is the item's acceptance in docs/roadmap.json, read in full with its note, and the ADRs it names. Local runs are release, one at a time, CARGO_BUILD_JOBS=2; the machine is shared and busy. New item numbers in a proposal start at F-1209. The registered run is one full gate on GitHub (`gate/<your branch>`, windows-latest, shards=4), dispatched only after the local runs are done; the base for its failed set is the latest completed Windows gate of main at or before your brief's commit, named in the registration with its failed tests (49811001639 had none). The queue is long: dispatch once, and delete the gate branch after the run is read. When you reach the wait for the hosted run, do not hold your slot: hand back an interim report whose first line is WAITING ON GATE with the run id, the gate branch, your head, `git status --short` and the exact steps you will take when the run has finished; the lead watches the run and resumes you. No limit is restated and no existing test is edited; the known-miss record stays as it is. The runs are new opt-in cases or tests: a finer mesh, an upstream symmetry segment, a second-order turbulence convection if the tree has one. Say plainly if the power law itself (0.0576 Re_x^-0.2) is the weaker reference against the three the model already passes (the two NASA Turbulence Modeling Resource values and White): that is a statement for the maintainer, not a reason to change the check.

## Task

One registration, `docs/adr/1167-f041-registration-<slug>.md`, the first commit of this work, alone.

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
   `git push origin HEAD:refs/heads/gate/f041-sa-flat-plate-mesh-study`, then
   `gh workflow run gate.yml --ref gate/f041-sa-flat-plate-mesh-study -f os=windows-latest -f shards=4`, then wait for it in the background
   (`gh run watch <id> --interval 300`; a gate takes about two hours). Push to no other name, never to main, and dispatch
   nothing else. Read the run's jobs, its `gate-*` artifacts and its logs. Main's own gate is red (a fix is in work on another branch): the base is run
   49646095945 at c7260ba40 (three of four shards failed in the step tests). Register the rule beforehand: the run is met
   when every test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in
   the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. When the
   run is read, `git push origin --delete gate/f041-sa-flat-plate-mesh-study`. If the push or the dispatch is denied, stop and report the
   commands.

Decision rule to register: done for the registered part if every clause holds in the registered run with no amendment,
the defaults are bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-041 still
lacks after this part; F-041 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: new tests or cases of the Spalart-Allmaras flat plate and their mutation patch, the model only where a registered run shows a defect (opt-in, defaults bit-identical), an ADR, a proposal file; existing tests, goldens and hash tables not edited; ADR 1167; `docs/roadmap/proposals/1167-F-041.json`. No file another agent owns; if your part cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head). Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1167-F-041.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209` (new item numbers start at F-1185; other agents propose items
at once, so the lead renumbers at the merge). Check every link of your ADR against the file it names before you commit:
an ADR is append-only and a wrong link cannot be corrected (the gate runs `docs_site`; check the links by a script
locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-041 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
