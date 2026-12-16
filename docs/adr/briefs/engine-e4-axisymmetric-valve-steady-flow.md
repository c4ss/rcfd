# Brief: E4 of ADR 1220, Steady axisymmetric valve flow against Thobois/Graftieaux

Branch: engine-e4-axisymmetric-valve-steady-flow
Items: none
ADR: 1224
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 1; 1; 56859

Prepared by the scoping agent of ADR 1220 for the lead; the lead issues it. The item has no F-number yet: it is candidate E4 of ADR 1220, section "For the lead: roadmap entries", and the lead assigns the number when it applies the entries (write the number into your ADR name and test header once given; until then cite "candidate E4 of ADR 1220").

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/engine-e4-axisymmetric-valve-steady-flow`, on the branch `engine-e4-axisymmetric-valve-steady-flow`, which the lead makes at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/engine-e4-axisymmetric-valve-steady-flow-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/engine-e4-axisymmetric-valve-steady-flow.md (candidate item E4 of ADR 1220, ADR 1224) is carried out on the branch engine-e4-axisymmetric-valve-steady-flow, checked out in E:/projects/cfd/rcfd/.claude/worktrees/engine-e4-axisymmetric-valve-steady-flow, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1224 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered runs are the local release runs that the brief describes, each made once: the axial mean velocity profile at 0.055 kg/s and the global loss against 1910 Pa at 0.015 kg/s, with the discharge coefficient reported and not checked (ADR 1221, answer 1(c) of the maintainer, 2026-12-16), shown by their commands and outputs, together with the local output of fmt and clippy of the crates touched and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in your ADR.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1220-engine-milestone-scoping-record.md 41459

Also, as needed: ADRs 1221, 1222 and 1223 and their code (this work starts from a main that holds all three: do not start before); F-043's ADRs and its gap (the SST misses); `crates/rcfd-turb/src/sst.rs`; how an existing steady SST test builds a solver from a mesh in a test (`crates/rcfd-api/tests/naca0012_sst_f043.rs`).

## What the scoping record decided

ADR 1220 (a scoping record, not a maintainer decision) puts this work first in the engine milestone, stage 1. The acceptance, in full, as restated by the maintainer's answer 1(c) to ADR 1221 (2026-12-16, "yes to all three valve-flow recommendations"): Steady incompressible SST flow through the E3 mesh gives (i) at the operating point of arXiv 2503.14977 (0.055 kg/s of air at 295 K) the axial mean velocity profile 20 mm below the head (x = 0.124 m, against arXiv 2503.14977 Fig. 8), and (ii) at the operating point of TR/CFD/05/92 (0.015 kg/s) the global pressure loss against the measured 1910 Pa (TR/CFD/05/92 p. 7), each within a band that this registration fixes from the measurement and LES scatter that ADR 1221 records, with its source; the discharge coefficient (by the E2 form the source uses) is reported at 0.015 kg/s and is not a checked clause; a mesh study of three levels states the discretisation error of the loss and of Cd. Nothing is digitised from TR/CFD/05/92 (answer 2(a)).

The lead's note, not the maintainer's word: the valve lift is not located (ADR 1221, "The geometry"). The registration fixes the lift as a stated assumption before any run, and reports the loss at two or more lifts. This is an open point for E4's registration, not a settled one.

Registered runs: local: the work adds only its own new test file, so its registered runs are local and release, two of them, each made once: the velocity profile at 0.055 kg/s and the loss at 0.015 kg/s (ADR 1221, answer 1(c)). Each fine-mesh run (estimated 12 to 25 minutes, ADR 1220) is an ignored heavy record run once by you; a fast test of about 2000 cells runs the same code path. Local runs are release, one at a time, CARGO_BUILD_JOBS=2, own CARGO_TARGET_DIR; the machine is shared and busy. New item numbers in a proposal start where the lead says at issue. Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Task

One registration, `docs/adr/1224-<item>-registration-<slug>.md` (the lead gives the F-number at issue; until then name it `1224-engine-e4-registration-<slug>.md`), the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its limit and the case it runs on, fixed in advance (rule 15) and each limit with its source; the defaults' bits (nothing that does not call the new code changes: `baseline_hashes` unchanged); negative controls and mutations (rule 16), with one mutation committed as a patch whose `# expect-fail:` line names a test that exists and runs. A refusal of bad input is tested where it happens (a library refusal by a library call; there are no case keys in this work). Sources are opened and read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests.** Everything new is opt-in: nothing existing calls it.
3. **This machine is not the gate.** Locally run only: `cargo check`, fmt and clippy of the crates you touch, your own new test file, and each registered mutation against the one test that should catch it, with CARGO_BUILD_JOBS=2 and your own CARGO_TARGET_DIR under your scratch folder.
4. **The registered runs are local**: local: the work adds only its own new test file, so its registered runs are local and release, two of them, each made once: the velocity profile at 0.055 kg/s and the loss at 0.015 kg/s (ADR 1221, answer 1(c)). Each fine-mesh run (estimated 12 to 25 minutes, ADR 1220) is an ignored heavy record run once by you; a fast test of about 2000 cells runs the same code path. No hosted gate: the work changes no shared source. Do not push anything.

Decision rule to register: done if every clause holds in the registered run with no amendment, the defaults are bit-identical and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs the maintainer's word (rule 6).

Files you own: `crates/rcfd-api/tests/valve_axisym_flow_e4.rs` and its `.mutation.patch`, `docs/adr/1224-*-registration-*.md`, `docs/reference-data.d/1224-engine-e4.part` if a new reference value is used. Existing tests, goldens and hash tables are not edited. No file another agent owns; if the work cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head).

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms and reference values only from published sources that were read and that a page of the repository records with their citation (rule 4); vendor documentation is never a source. No third-party data file is committed: name the source, its terms as stated there and what would be fetched. Delete nothing outside your worktree and your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and, once the lead has given the item its F-number, as the proposal file `docs/roadmap/proposals/1224-F-<n>.json`, checked with `python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit: an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

Your ADR's commit and the others; what was registered before the run; the registered run and its result against what was registered; mutations or negative controls; deviations; what was not run; every shared file or public signature changed; what the candidate item still lacks; open questions with options and a recommendation; the result of `python scripts/process_report.py --check`; the verdict done or partial by the registered rule.
