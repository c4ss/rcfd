# Brief: F-127, diagnosis of the axisymmetric wedge of ADR 1192 on small meshes

Branch: f127-wedge-diagnosis
Items: F-127
ADR: 1193
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f127-wedge-diagnosis`, on the branch `f127-wedge-diagnosis`, which the controller made at part B's head 462ee4f9f (branch `f127-venturi-sheet-length`) plus the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f127-wedge-diagnosis-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f127-wedge-diagnosis.md (F-127, ADR 1193) is carried out on the branch f127-wedge-diagnosis, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f127-wedge-diagnosis, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADR 1190, ADR 1192 with its addendum and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1193 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation and negative control is listed with the test that caught it, or as not caught; (5) the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` is shown, where only a generated file that is not current may fail, and, if this work changes Rust source outside its own new test file, the one full gate run on GitHub the brief describes is shown by its number with its failed tests against the base run's; (6) `git status --short` is empty, nothing is pushed but at most the one branch gate/f127-wedge-diagnosis, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, in full: `docs/adr/1190-f127-bubble-column-and-sheet-cavity-scoping-record.md`, the registration and addendum 1 of
ADR 1192 (`docs/adr/1192-f127-registration-venturi-sheet-length-trend.md`) and its test
`crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.rs` (the wedge builder, V1 and V2). As needed: the pressure
solve, the momentum assembly and the `Symmetry` treatment in `crates/rcfd-fv/src/vof.rs` and the boundary code they
call, the alpha sub-stepping and its Courant number, `warp` in `crates/rcfd-mesh/src/gen.rs`, and
`.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

ADR 1192 (part B) stopped: on its thin axisymmetric wedge, uniform flow was not kept (V1: 1.128e-2 in velocity and
5.343e-2 in pressure against 1e-6), the laminar pipe-flow set-up V2 was refused by the host (phase-fraction Courant
number 1541 at dt = 0.01 s for a creeping flow), and 20 venturi steps on 6900 cells took 1223 s (61 s per step, about
300 times ADR 0056's planar cost per cell). Its open question 1, option (a), is taken by the lead on the standing
instruction of 2026-11-11 (take the recommendation); this is the lead's taking of the recommended option, not the
maintainer's word: a diagnosis of the wedge on small meshes, registered under F-127 (rule 13) from the controller's
ADR range. No venturi validation run is scheduled until a model passes V1 and V2 and its probe gives a cost.

Part A (ADR 1191, branch `f127-bubble-column-profile`) is running a heavy run at the same time and owns
`crates/rcfd-fv/src/vof.rs` and `crates/rcfd-fv/src/mixture.rs`: you do not edit them.

## Task

One registration, `docs/adr/1193-f127-registration-<slug>.md`, the first commit of this work, alone.

1. **Separate the three candidates by measurement before changing anything.** ADR 1192 names them, unchecked:
   (C1) the sliver cells of the axis strip (`f = 0.01`, azimuthal width 1e-3 of their radial size); (C2) `Symmetry` on
   planes whose normals are not along a coordinate axis, its cross-component coupling taken explicitly; (C3) the
   pressure solver on these cells: iterations and final residual per step and per corrector, printed (61 s per step
   and the uniform-flow error may have one cause, for example a pressure solve that stops at its iteration cap). For
   each candidate register, before any run: the measurement on small meshes (a few hundred cells, uniform flow and the
   V2 pipe flow), the check that decides it with its limit and the limit's source (rule 15: the closed form, the
   tolerance table, or ADR 1192's own limits), and a negative control that shows the check can fail (for example the
   same flow on a planar box or a wedge with the axis strip at `f = 0.1`, the planes as slip walls, a tighter or looser
   solver tolerance). Also register what explains V2's phase-fraction Courant number of 1541 at 0.02 m/s.
2. **Measure through what the library already exposes**, in a new test file
   `crates/rcfd-fv/tests/wedge_diagnosis_f127.rs`. If a measurement needs a line in a shared solver file (for example
   printing the pressure solver's iterations), and the line cannot be an opt-in with defaults bit-identical in a file
   you may touch, stop at that point and report the lines you need. No library change to a shared solver file unless
   it is opt-in with defaults bit-identical (then `cargo test -p rcfd-api --release --test baseline_hashes` and the
   existing cavitation, cavitating_venturi and mixture_drift test files). Never `vof.rs` or `mixture.rs` while part A
   owns them.
3. **The finding is the result.** If the multiphase host does not hold uniform flow on a wedge, that is a result in
   itself: record the located cause with its numbers. Where the remedy lies outside F-127's files, propose it as a
   follow-up item (title, deps, acceptance; numbers from F-1209) instead of building it. Where a remedy is inside a
   file you may touch, register it by an amendment before its run, then re-run V1 and V2 of ADR 1192 under new names
   with their limits as ADR 1192 registered them, and a 200-step probe of the venturi at the lowest sigma for the cost.
4. **Runs stay under 30 minutes on 4 threads**; a run expected longer is not started: hand back with first line
   WAITING ON SCHEDULE, the expected time and the exact command. Locally: release, one at a time,
   `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch folder, `RAYON_NUM_THREADS=4`. Do not start a venturi
   validation run (R runs of ADR 1192).
5. **Gate only if Rust source outside your new test file changed**: then one full gate on GitHub, made once, on your
   final head: `git push origin HEAD:refs/heads/gate/f127-wedge-diagnosis`, then
   `gh workflow run gate.yml --ref gate/f127-wedge-diagnosis -f os=windows-latest -f shards=4`; hand back WAITING ON
   GATE (run id, gate branch, head, `git status --short`, the exact steps after it) and do not hold your slot. Base run
   49802544622 at c7260ba40 (all four shards failed; name its failed tests from its `gate-*` artifacts). Rule: met
   when every test this work added is ok in its log and its failed set holds no test not failed in the base run. Delete
   the gate branch after reading it. If only the new test file changed, no gate: say so.

Decision rule to register: done for this diagnosis if each candidate is decided by its registered check with its
negative control behaving as registered; partial otherwise. F-127 stays partial whatever this gives (its clause 2 is
not measured here).

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: `crates/rcfd-fv/tests/wedge_diagnosis_f127.rs` and its mutation patch; opt-in additions in
`crates/rcfd-fv/src/cavitation.rs`; amendments to nothing but your own ADR 1193 (ADR 1192 gets no addendum from you;
quote it); `docs/roadmap/proposals/1193-F-127.json`. Existing tests (ADR 1192's test file included), goldens, hash
tables and the tolerance table are not edited. Main may move while you work: register any check of the files you
changed against fixed commits. Before any build check the free commit memory
(`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait
and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read or from first principles (rule 4); vendor
documentation is never a source. Delete nothing outside your worktree and your scratch folder.

The lead merges. Do not merge. Commit messages are plain, cite ADR 1193 in the subject (rule 13), no agent marker, no
trailers. Rule 9: you do not edit `docs/roadmap.json` or a generated page; you write your roadmap entries as quoted
paragraphs and as the proposal file `docs/roadmap/proposals/1193-F-127.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209`. Check every link of your ADR against the file it names before
you commit.

## Report (under 450 words)

The registration's commit and the others; each candidate with its check, negative control, limit, measured value and
verdict; the cause located (file and lines) or not; what was run and its wall time; mutations; deviations; any shared
file changed; proposed follow-ups; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
