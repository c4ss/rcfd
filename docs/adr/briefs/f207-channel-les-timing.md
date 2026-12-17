# Brief: F-207, where the time of a channel LES step goes (part P4, a diagnosis)

Branch: f207-channel-les-timing
Items: F-207
ADR: 1184
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-17
Size (lead): partial; 0; 0; 1; 28567

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f207-channel-les-timing`, on the branch `f207-channel-les-timing`, which the controller made at the head 43973e7a8 of part P3 (f207-channel-les) and to which it added this brief in one commit; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f207-channel-les-timing-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f207-channel-les-timing.md (F-207, ADR 1184) is carried out on the branch f207-channel-les-timing, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f207-channel-les-timing, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), docs/adr/1180-f207-les-catalogue-scoping-record.md and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1184 as the first commit of this work, alone, and every amendment before the measurement it covers; (3) every registered measurement is listed with what was registered for it and what came out, and every registered check with its limit, its measured result and met or missed, no limit or plan changed after a run and nothing run again to get a different answer; (4) no solver source, existing test, golden or hash table is changed (`git diff --name-only <the brief's commit>..HEAD` shows only the files the brief lets this work own); (5) if a test file was added, the one full gate run on GitHub that the brief describes is shown by its number with its failed tests against the base run's, together with fmt and clippy of the crates touched; in every case `python scripts/roadmap_proposals.py check --start 1209` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but at most the one branch gate/f207-channel-les-timing, deleted from origin after its run is read, nothing is merged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha, the ranked list of where the time goes, the one recommended change with its expected gain, and what was found on Cw. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1180-f207-les-catalogue-scoping-record.md 13167

Also, as needed: ADR 1183 in full with its addenda (the P3 case, the timing probe P1 and its miss, the H1
extrapolation), `crates/rcfd-turb/tests/f207_channel_les.rs`, `crates/rcfd-turb/src/synthetic_inflow.rs`,
`crates/rcfd-turb/src/les.rs` (the WALE update and `WallInfo`, its wall search), `crates/rcfd-fv/src/pimple.rs`
(`step`: momentum assembly, pressure solves and their iteration counts or residuals if the solver exposes them,
correctors), ADR 0363 (the 0.91 s per step for 53 136 cells that ADR 1180's estimate assumed), any timing that
ADRs 1096 to 1100 (the F-1128..F-1134 performance work) record for the same solver, and `docs/tolerances.md`. For
Cw: public literature only (for example the original WALE paper by Nicoud and Ducros, Flow Turbul. Combust. 62
(1999) 183, if it can be read, or a later open paper that states the constant and says where it comes from). No
vendor documentation.

## What the controller decided (2026-12-17)

The lead's instruction of 2026-12-17, taken on the maintainer's standing instruction (the recommended option of
ADR 1183's question 1): diagnose before the heavy run H1 is scheduled. ADR 1183 measured a mean step of 42.349 s
against an expected 17.8 s for 262 144 cells on 4 threads, which extrapolates H1 to about 35.3 h. ADR 1180's
estimate was 1.2 to 3.7 h.

Your part reads and measures only. It changes no solver code and no existing test. Register first, alone, what you
will measure, on which mesh, for how many steps, and how you will compute each number:
1. Time the parts of one step separately on the P3 case. Outside `s.step`: `next_bc`, `set_bc`, the WALE update
   with its wall search, and `nu_face`. Inside `s.step`, as far as you can without changing solver code: the
   momentum assembly, each pressure solve with its iteration count, and the corrector. Use what the solver already
   exposes, a profiler run on a scratch build, or a scratch copy that you instrument in your scratch folder and do
   not commit. Measure at a reduced mesh (fixed in the registration) and at the full 262 144 cells, for a few steps
   (at most 10 at full size).
2. Report the iteration counts of the pressure solver per step, and whether they grow from step to step.
3. Compare the cost per cell per step with ADR 1180's assumption (17 us per cell-step on one thread, a 1x to 3x
   speed-up on 4 threads). Say where the factor of 2.4 between the probe and its registered limit comes from, and
   where the factor of about 10 between the extrapolation and ADR 1180's upper estimate comes from.
4. Say how much of the time is due to the loaded machine. The machine is shared by about twenty agents and the lead's
   push checks, so absolute times are unreliable. The shares between parts and the iteration counts are what to
   trust. Record the machine's load (free memory, how many cargo or test processes ran) at each measurement. A
   repeat on a quiet machine is the lead's to schedule; name exactly what it should run.

Result: a ranked list of where the time of a step goes, with shares, and one recommended change with its expected
gain, as a proposal for a follow-up item (a quoted paragraph and the proposal file). It is not a code change. Also
record what you found for Cw 0.325: the source with its place (equation, table or page), or that none was read.

A registered check is possible only where a limit has a source (rule 15). For example, that the parts timed
separately add up to the measured step within a share fixed beforehand. Otherwise the registration names
measurements, not checks, and the decision rule says so.

No heavy run. Local runs are release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch
folder, `RAYON_NUM_THREADS=4` as P3 used. Before each build or run check the free commit memory
(`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB). Below 12 GB,
wait and look again. A single command of more than about 30 minutes is not started; stop and report it instead.

Hosted gate: only if you commit a new test file. In that case run it once on your final head:
`git push origin HEAD:refs/heads/gate/f207-channel-les-timing`, then
`gh workflow run gate.yml --ref gate/f207-channel-les-timing -f os=windows-latest -f shards=4`. The base for its
failed set is run 49811001639 at 0c0f3f895, which failed nothing. Do not hold your slot while it runs: hand back with
first line WAITING ON GATE and the run id, gate branch, head, `git status --short` and the steps after. When the run
is read, `git push origin --delete gate/f207-channel-les-timing`. Without a new test file, push nothing.

Decision rule: this part does not change F-207's status. Its outcome is "diagnosed" if the ranked list accounts for
the measured step within the share you registered, and "partial" otherwise. The proposal file keeps F-207 partial
and proposes the follow-up item.

Files you own: ADR 1184 (`docs/adr/1184-f207-diagnosis-<slug>.md`), `docs/roadmap/proposals/1184-F-207.json`, any
`docs/reference-data.d/1184-F-207.part` (for example for Cw), and at most one new test file
`crates/rcfd-turb/tests/f207_channel_les_timing.rs` with its mutation patch if you register a check in it. No
library source and no existing test or golden is changed. Instrumented copies stay in your scratch folder.

## Common to this work

A plan or a limit is registered before the measurement and is not changed after it. A result that misses is
recorded as a miss with its number. Clean-room: sources are public, read, and cited with their place; nothing from
memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and your scratch
folder. Never end a cargo process you did not start; never use taskkill on cargo.

The lead merges. Do not merge. Never push to main. Commit messages are plain: no agent marker, no trailers. Rule 9:
you do not edit `docs/roadmap.json` or a generated page. You write your roadmap entries as quoted paragraphs and as
the proposal file, checked with `python scripts/roadmap_proposals.py check --start 1209` (new item numbers start
at F-1209; P2 already proposed F-1209, so propose from F-1210; the lead renumbers at the merge). Check every link of
your ADR against the file it names before you commit.

## Report (under 450 words)

The registration's commit and the others. What was registered before the measurements. The ranked list with shares
and counts, at both mesh sizes, and the machine's load at each. The factors 2.4 and about 10 explained, or not. The
one recommended change with its expected gain. What a quiet-machine repeat should run. Cw: source and place, or none.
Any gate run with its numbers. What was not done. The result of `python scripts/process_report.py --check`. The
outcome by the registered rule.
