# Brief: F-1191, The Linux gate's failures against records taken on Windows (the classes of the Linux failures, and why three outcomes flip)

Branch: f1191-linux-classes-and-solid-results
Items: F-1191
ADR: 1143
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1191-linux-classes-and-solid-results`, on the branch `f1191-linux-classes-and-solid-results`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1191-linux-classes-and-solid-results-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1191-linux-classes-and-solid-results.md (F-1191, ADR 1143) is carried out on the branch f1191-linux-classes-and-solid-results, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1191-linux-classes-and-solid-results, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1143 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f1191-linux-classes-and-solid-results, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, as needed: the entry of F-1191 in `docs/roadmap.json` (acceptance, gap and note, read with a script, never the whole file), the ADRs that name it (`git grep -l "F-1191\b" -- docs/adr`), ADR 1141, `E:/projects/cfd/w49i-work/gatefix-linux/linux-failures-scoping.md`, ADR 0137 and ADR 0653, the ADRs of F-726, F-844 and of the test `si_eas_hg7` (from the files' headers), those three test files in full, and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

The maintainer's instruction of 2026-12-16: "yes to the Linux skip list, swarm F-1191's first part" (the item of the scoping record ADR 1141); the registered run is a full gate on GitHub, as the maintainer set for this wave that day. F-1191 is todo, and is issued with the unmet prerequisites its entry lists, on that instruction. Your part is the classes of the Linux failures, and why three outcomes flip:

First the classification of the item's acceptance, from the run on disk (49811006578: register that this is the dispatched Linux gate you use, with its commit): every failed test with its class (a recorded hash differs; a result differs beyond its tolerance; output bytes differ; a regenerated file differs; other), the classes adding up to the failed set, made by a script over the logs and the tests' sources that is committed, not by hand; where the log prints only a digest (the ten tests whose output bytes differ) say what one small Linux run would have to print to tell a number from a path separator or a line ending, and make that run if it is cheap. State for each of the 105 or so hash records whether its test already has a platform pattern (a pair of values, assert on Windows only) and whether its Linux value in the source is stale (`sa_beam_opt_ins_default_f672_bits` is). Then the three flips: `f726` names line 3 where line 1 is recorded (NC1); `si_eas_local_update_f844` (RB0, `setups::f844_setups_blocks`) and `si_eas_hg7` (NCB, `r_and_s_on_the_four_blocks`) expect a solve to fail and on Linux it converges. For each: what decides the outcome (a comparison of two nearly equal numbers, an iteration that sits at its tolerance, a pivot), shown by the values printed on both platforms from the same commit, and whether the Windows outcome flips under a registered perturbation of one unit in the last place (in a copy of the test that is a new file). An outcome that a last-bit change flips is a record of rounding, and that is a finding about the test on every platform. The report gives, per test, the options for the maintainer with a recommendation, the proposed rows of the Linux list for the hash records (not committed as a list: a table in the ADR), and edits nothing existing.

Two agents work on the first part of F-1191 at once, each on its own tests: f1191-linux-flow-results (the two `naca0012_17_degrees_steady_f884` tests and `f885_kept_gradient_lag`) and f1191-linux-classes-and-solid-results (the classification of all the Linux failures, and `f726`, `si_eas_local_update_f844` and `si_eas_hg7`). The first part changes no existing test, no record and no library code: it explains. The second part of the item (the list of tests the Linux gate does not run, which the maintainer has chosen) is not yours; say in your report which rows your findings would put on it and which they would not. Read the scoping record `docs/adr/1141-the-linux-gates-failures-against-windows-records-scoping-record.md` first, with the maintainer's answer at its end; its numbers come from a scout that ran nothing: measure your own. The scout's notes, with the table of the 122 failures, and the four shards' logs and times of the Linux run 49811006578 are in `E:/projects/cfd/w49i-work/gatefix-linux/` (read only). Windows is this machine; Linux is only the hosted runner: a Linux measurement is a run of a temporary job on your own gate branch (`gate/<your branch>`, ubuntu-24.04, building and running only the test binaries you name, with whatever the test prints captured: `cargo test -p <crate> --release --test <binary> -- --nocapture`), which opens no issue, moves no last green gate and is deleted with its branch after it is read; a temporary test or example that prints intermediate values lives on that gate branch only or in new files of your work. Runners are saturated today: plan few runs, each with all the prints you need, and register each before it is dispatched. A full gate run is registered as not needed: nothing an existing test runs is changed. Local runs on Windows are release, one at a time, CARGO_BUILD_JOBS=2; the machine is shared and busy. Before relying on what you remember of how a platform's maths library or thread pool behaves, open and read a source for it here. New item numbers in a proposal start at F-1196.

## Task

One registration, `docs/adr/1143-f1191-registration-<slug>.md`, the first commit of this work, alone.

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
   `git push origin HEAD:refs/heads/gate/f1191-linux-classes-and-solid-results`, then
   `gh workflow run gate.yml --ref gate/f1191-linux-classes-and-solid-results -f os=windows-latest -f shards=4`, then wait for it in the background
   (`gh run watch <id> --interval 300`; a gate takes about two hours). Push to no other name, never to main, and dispatch
   nothing else. Read the run's jobs, its `gate-*` artifacts and its logs. Main's own gate is red (a fix is in work on another branch): the base is run
   49646095945 at c7260ba40 (three of four shards failed in the step tests). Register the rule beforehand: the run is met
   when every test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in
   the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. When the
   run is read, `git push origin --delete gate/f1191-linux-classes-and-solid-results`. If the push or the dispatch is denied, stop and report the
   commands.

Decision rule to register: done for the registered part if every clause holds in the registered run with no amendment,
the defaults are bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-1191 still
lacks after this part; F-1191 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: new files only: an ADR, the classification script and its test, perturbed copies of tests under new names, a temporary job on your gate branch; existing tests, goldens and hash tables not edited; ADR 1143; `docs/roadmap/proposals/1143-F-1191.json`. No file another agent owns; if your part cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head). Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1143-F-1191.json`, checked with
`python scripts/roadmap_proposals.py check --start 1196` (new item numbers start at F-1185; other agents propose items
at once, so the lead renumbers at the merge). Check every link of your ADR against the file it names before you commit:
an ADR is append-only and a wrong link cannot be corrected (the gate runs `docs_site`; check the links by a script
locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-1191 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
