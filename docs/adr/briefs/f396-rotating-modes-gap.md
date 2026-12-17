# Brief: F-396, Modes of a rotating part: stress stiffening by the centrifugal pre-stress, spin softening, Campbell diagram (the gap as it stands today)

Branch: f396-rotating-modes-gap
Items: F-396
ADR: 1115
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f396-rotating-modes-gap`, on the branch `f396-rotating-modes-gap`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f396-rotating-modes-gap-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f396-rotating-modes-gap.md (F-396, ADR 1115) is carried out on the branch f396-rotating-modes-gap, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f396-rotating-modes-gap, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1115 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f396-rotating-modes-gap, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, as needed: the entry of F-396 in `docs/roadmap.json` (acceptance, gap and note, read with a script, never the whole file), the ADRs that name it (`git grep -l "F-396\b" -- docs/adr`), the modules of `crates/rcfd-fem` your part names (find them with `git grep -n` on the item's ADR numbers), ADRs 0403, 0407, 0408 and 0411, and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

The maintainer's instruction of 2026-12-16: "now also swarm F-1031 and fan-out its downstream and F-396 and fan-out its downstream"; the registered run is a full gate on GitHub, as the maintainer set for this wave that day. F-396 is partial, and is issued with the unmet prerequisites its entry lists, on that instruction. Your part is the gap as it stands today:

F-396's gap names the flap-lag identity missed as written (1.9e-3 against 1e-4 Omega^2 on the beam; met only as 1 - 2 f_x, F-498, ADR 0408), Coriolis coupling neglected (since added by F-499, ADR 0411) and three follow-ups that are now done (F-498, F-499, F-500). First state, clause by clause of the acceptance as written, what is met today and by which test, and what is missed with its number. Then, for the flap-lag clause: show from the element and the mesh whether the miss is one the code can close (an opt-in formulation on which the identity holds to 1e-4 as written) or one of the acceptance itself (a solid carries the 1 - 2 f_x term by its physics); do the first if it can be shown, and put the second to the maintainer as a question with options and a recommendation. No limit is changed, no existing test edited.

Running at once on other files: F-396's own gap (f396-rotating-modes-gap: `rotating.rs` of rcfd-fem), F-415 (f415-coriolis-zero-speed: the `gyro` module), F-420 (f420-shell3-twisted-strip: the beam and shell geometric stiffness and Shell3), F-406 (f406-fan-rotor-campbell: a demonstration, new files), F-971 (f971-published-rotating-blade: a published case, new files), F-1051 (f1051-mode-shapes-to-wall: the mode-shape transfer, new files), F-1073 (f1073-solid-speed-history: the solid case's transient rotating path), F-1031 (f1031-sliding-named-interface: `[mesh.sliding]` in rcfd-api), and the F-126 wave in rcfd-fv. Where your part needs a line in a file another of these owns, stop at that point and report the lines.

## Task

One registration, `docs/adr/1115-f396-registration-<slug>.md`, the first commit of this work, alone.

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
   `git push origin HEAD:refs/heads/gate/f396-rotating-modes-gap`, then
   `gh workflow run gate.yml --ref gate/f396-rotating-modes-gap -f os=windows-latest -f shards=4`, then wait for it in the background
   (`gh run watch <id> --interval 300`; a gate takes about two hours). Push to no other name, never to main, and dispatch
   nothing else. Read the run's jobs, its `gate-*` artifacts and its logs. Main's own gate is red (a fix is in work on another branch): the base is run
   49646095945 at c7260ba40 (three of four shards failed in the step tests). Register the rule beforehand: the run is met
   when every test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in
   the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. When the
   run is read, `git push origin --delete gate/f396-rotating-modes-gap`. If the push or the dispatch is denied, stop and report the
   commands.

Decision rule to register: done for the registered part if every clause holds in the registered run with no amendment,
the defaults are bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-396 still
lacks after this part; F-396 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: `crates/rcfd-fem/src/rotating.rs` and what it calls for this part; new tests; existing tests, goldens and hash tables not edited; ADR 1115; `docs/roadmap/proposals/1115-F-396.json`. No file another agent owns; if your part cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head). Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1115-F-396.json`, checked with
`python scripts/roadmap_proposals.py check --start 1185` (new item numbers start at F-1185; other agents propose items
at once, so the lead renumbers at the merge). Check every link of your ADR against the file it names before you commit:
an ADR is append-only and a wrong link cannot be corrected (the gate runs `docs_site`; check the links by a script
locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-396 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
