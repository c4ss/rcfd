# Brief: E3 of ADR 1220, Axisymmetric valve-port mesh generator

Branch: engine-e3-axisymmetric-valve-mesh
Items: none
ADR: 1223
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): done; 0; 0; 1; 95965

Prepared by the scoping agent of ADR 1220 for the lead; the lead issues it. The item has no F-number yet: it is candidate E3 of ADR 1220, section "For the lead: roadmap entries", and the lead assigns the number when it applies the entries (write the number into your ADR name and test header once given; until then cite "candidate E3 of ADR 1220").

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/engine-e3-axisymmetric-valve-mesh`, on the branch `engine-e3-axisymmetric-valve-mesh`, which the lead makes at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/engine-e3-axisymmetric-valve-mesh-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/engine-e3-axisymmetric-valve-mesh.md (candidate item E3 of ADR 1220, ADR 1223) is carried out on the branch engine-e3-axisymmetric-valve-mesh, checked out in E:/projects/cfd/rcfd/.claude/worktrees/engine-e3-axisymmetric-valve-mesh, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1223 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/engine-e3-axisymmetric-valve-mesh, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in your ADR.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1220-engine-milestone-scoping-record.md 41459
- crates/rcfd-mesh/src/sweep.rs 20450
- docs/adr/0112-wave44b-cylindrical-interface-preflight-sizing-case-tree.md 18656

Also, as needed: ADR 0047 (sweeps), the `annulus_3d_sector` generator and its rotationally cyclic pair (ADR 0116), `crates/rcfd-mesh/src/quality.rs`, and ADR 1221's geometry when it is merged (until then, a parametric geometry with the dimensions as inputs).

## What the scoping record decided

ADR 1220 (a scoping record, not a maintainer decision) puts this work first in the engine milestone, stage 1. The acceptance, in full: A library generator of an axisymmetric poppet valve in a pipe and cylinder (inlet pipe, seat, valve head and stem, cylinder) at a given lift, built by revolving a quadrilateral base (the stem keeps the base off the axis) through a sector with a rotationally cyclic pair; its volume equals the analytic volume of the revolved region to 1e-10 relative at three lifts; its largest non-orthogonality is at most 70 deg (the ADR 0112 limit); its patches are named (inlet, outlet, valve, seat, stem, walls, the cyclic pair); a lift outside the valid range is refused with a located error.

Registered run: one full gate on GitHub, since the work adds a `pub mod` line to the shared `crates/rcfd-mesh/src/lib.rs`. Local runs are release, one at a time, CARGO_BUILD_JOBS=2, own CARGO_TARGET_DIR; the machine is shared and busy. New item numbers in a proposal start where the lead says at issue. Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Task

One registration, `docs/adr/1223-<item>-registration-<slug>.md` (the lead gives the F-number at issue; until then name it `1223-engine-e3-registration-<slug>.md`), the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its limit and the case it runs on, fixed in advance (rule 15) and each limit with its source; the defaults' bits (nothing that does not call the new code changes: `baseline_hashes` unchanged); negative controls and mutations (rule 16), with one mutation committed as a patch whose `# expect-fail:` line names a test that exists and runs. A refusal of bad input is tested where it happens (a library refusal by a library call; there are no case keys in this work). Sources are opened and read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests.** Everything new is opt-in: nothing existing calls it.
3. **This machine is not the gate.** Locally run only: `cargo check`, fmt and clippy of the crates you touch, your own new test file, and each registered mutation against the one test that should catch it, with CARGO_BUILD_JOBS=2 and your own CARGO_TARGET_DIR under your scratch folder.
4. **The registered run is one full gate on GitHub**, made once, on your final head, after the local runs: `git push origin HEAD:refs/heads/gate/engine-e3-axisymmetric-valve-mesh`, then `gh workflow run gate.yml --ref gate/engine-e3-axisymmetric-valve-mesh -f os=windows-latest -f shards=4`. The base for its failed set is the latest completed Windows gate of main at or before this brief's commit, named in the registration with its failed tests. Register the rule beforehand: the run is met when every test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in the base run. Do not hold your slot while it runs: hand back an interim report whose first line is WAITING ON GATE, with the run id, the gate branch, your head, `git status --short` and the exact steps you will take when it has finished; you are resumed with "run N finished". When the run is read, `git push origin --delete gate/engine-e3-axisymmetric-valve-mesh`. If the push or the dispatch is denied, stop and report the commands.

Decision rule to register: done if every clause holds in the registered run with no amendment, the defaults are bit-identical and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs the maintainer's word (rule 6).

Files you own: `crates/rcfd-mesh/src/valve_axisym.rs` (new), one `pub mod valve_axisym;` line in `crates/rcfd-mesh/src/lib.rs`, `crates/rcfd-mesh/tests/valve_axisym_e3.rs` and its `.mutation.patch`, `docs/adr/1223-*-registration-*.md`. Existing tests, goldens and hash tables are not edited. No file another agent owns; if the work cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head).

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms and reference values only from published sources that were read and that a page of the repository records with their citation (rule 4); vendor documentation is never a source. No third-party data file is committed: name the source, its terms as stated there and what would be fetched. Delete nothing outside your worktree and your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and, once the lead has given the item its F-number, as the proposal file `docs/roadmap/proposals/1223-F-<n>.json`, checked with `python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit: an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

Your ADR's commit and the others; what was registered before the run; the registered run and its result against what was registered; mutations or negative controls; deviations; what was not run; every shared file or public signature changed; what the candidate item still lacks; open questions with options and a recommendation; the result of `python scripts/process_report.py --check`; the verdict done or partial by the registered rule.
