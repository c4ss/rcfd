# Brief: F-127 part B, sheet-cavity length trend of a cavitating venturi against a published experiment

Branch: f127-venturi-sheet-length
Items: F-127
ADR: 1192
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 1; 3; 77787

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f127-venturi-sheet-length`, on the branch `f127-venturi-sheet-length`, which the controller made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f127-venturi-sheet-length-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f127-venturi-sheet-length.md (F-127 part B, ADR 1192) is carried out on the branch f127-venturi-sheet-length, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f127-venturi-sheet-length, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADR 1190 and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1192 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f127-venturi-sheet-length, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1190-f127-bubble-column-and-sheet-cavity-scoping-record.md 13197
- docs/adr/0056-wave29b-mixture-cavitation.md 31283
- crates/rcfd-fv/src/cavitation.rs 3633
- crates/rcfd-fv/tests/cavitating_venturi.rs 14274

Also, as needed: the entry of F-127 in `docs/roadmap.json` (read with a script, never the whole file), ADR 0796 (the
Schnerr-Sauer source read and its finding), the cavitation and symmetry-wall parts of `crates/rcfd-fv/src/vof.rs`,
`warp` and `circular_duct_ogrid` in `crates/rcfd-mesh/src/gen.rs`, and `.github/workflows/gate.yml`. The source, which
you read yourself (rule 4): S. Jahangir, W. Hogendoorn, C. Poelma, "Dynamics of partial cavitation in an axisymmetric
converging-diverging nozzle", Int. J. Multiphase Flow 106 (2018) 34-45, DOI 10.1016/j.ijmultiphaseflow.2018.04.019,
green open-access copy at https://repository.tudelft.nl/record/uuid:3de122bf-786e-40c7-aa19-93f9b93a9618 (file
`/file/File_12723560-9756-4646-a24b-efc2f69b3cd7` on that host). Its reuse terms are personal use: keep no part of the
paper in the repository, transcribe numbers and equations in our notation with their place (as ADR 0796 did). Download
into its own new folder under your scratch folder.

## What the controller decided (2026-12-16)

The lead's instruction of 2026-12-16 to the controllers ("spin up subagent controllers ... allow them to spin up
subagents themselves", the maintainer's words to the lead). ADR 1190 scopes F-127 into two parts; this is part B,
clause 2 of the acceptance: "a cavitating hydrofoil/venturi sheet-length trend match[es] literature". Part A (ADR
1191, branch `f127-bubble-column-profile`) works at the same time and owns `crates/rcfd-fv/src/vof.rs` and
`crates/rcfd-fv/src/mixture.rs`: you do not edit them, nor `rcfd-mesh`. Values off Fig. 8 of the paper are ADR 1190
question 2 (open; register the reading as ADR 1190 says). The validation runs are expected above 30 min on 4 threads
and are for the lead to schedule (ADR 1190 question 3).

## Task

One registration, `docs/adr/1192-f127-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the geometry (Fig. 1 and section 2.1: angles, area ratio, throat diameter), the
   definition of sigma and the flow conditions, the l/d against sigma values read off Fig. 8 with the reading method
   and its resolution; the model: a thin axisymmetric wedge (a 3-D mesh made with `warp` in the test file, one cell in
   the azimuth, symmetry planes on its sides) if the library runs it correctly, or else the 3-D O-grid duct; the
   code-verification rows that decide this first (uniform flow and laminar pipe Poiseuille flow on the wedge against
   the closed form, limits from the tolerance table or the closed form); the sigma values to run (at least four, inside
   the paper's range), the mesh, the step, the simulated time per value (a number of shedding cycles) and the cavity
   length measure (the same definition as the paper's, at detachment, as far as the field allows; state the
   difference); the trend check (l/d grows as sigma falls over the values run) and a magnitude check against the values
   read, each limit with its source (rule 15), rows of kind validation (rule 14). The defaults' bits: `baseline_hashes`
   and every existing cavitation and VOF test unchanged. Negative controls and mutations (rule 16), one mutation
   committed as a patch whose `# expect-fail:` line names a test that exists and runs. Size line (rule 17). The laminar
   host at the paper's Reynolds number is a stated limitation.
2. **Write the code and fast tests**: the mesh, the code-verification rows, any opt-in addition to `cavitation.rs`
   (a case, mesh or call that does not ask for it keeps its bits, its output and its messages; if you change it, run
   `cargo test -p rcfd-api --release --test baseline_hashes` and the existing `cavitation` and `cavitating_venturi`
   test files). The validation runs are heavy `#[ignore]`d records (rule 7), with a fast non-ignored test on the same
   code path.
3. **The cost before the runs, then stop.** Measure 200 steps of the registered case at the lowest sigma on 4 threads
   (a probe, reported, not a check) and scale it to every registered run. Commit, and hand back to the controller with
   first line WAITING ON SCHEDULE: the probe's numbers, the expected wall time of each run and in total, the exact
   commands, `git status --short` and your head. Do not start a validation run before the controller resumes you with
   the lead's word. If every registered run together is expected at or under 30 min on 4 threads, run them instead,
   once each, one at a time.
4. **This machine is not the gate.** Some twenty agents share it. Locally run only: `cargo check`, fmt and clippy of
   the crates you touch, your own new test file, the files named in 2, and each registered mutation against the one
   test that should catch it; release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch
   folder.
5. **The registered run is one full gate on GitHub**, made once, on your final head after the validation runs:
   `git push origin HEAD:refs/heads/gate/f127-venturi-sheet-length`, then
   `gh workflow run gate.yml --ref gate/f127-venturi-sheet-length -f os=windows-latest -f shards=4`. Do not hold your slot while it runs:
   hand back to the controller with first line WAITING ON GATE, the run id, the gate branch, your head,
   `git status --short` and the exact steps you will take when it has finished; the controller resumes you. The base is
   run 49802544622 at c7260ba40 (all four shards failed; name its failed tests from its `gate-*` artifacts in the
   registration). Register the rule beforehand: the run is met when every test this work added is in its test log as ok
   and its set of failed tests holds no test that is not failed in the base run; a failed test outside the base's is
   this work's miss until shown otherwise, with the evidence. When the run is read,
   `git push origin --delete gate/f127-venturi-sheet-length`. If the push or the dispatch is denied, stop and report the commands.

Decision rule to register: done for this part if every clause holds with no amendment, the defaults are bit-identical
and each mutation is caught; partial otherwise. F-127 itself is done only when both clauses are met (part A is the
other); your proposal file says what F-127 still lacks after this part.

Open questions for the maintainer, with options and a recommendation: ADR 1190 questions 2 and 3, any question of
scope, and every step that needs the maintainer's word.

Files you own: `crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.rs` and its mutation patch; opt-in additions in
`crates/rcfd-fv/src/cavitation.rs`; `docs/reference-data.d/1192-F-127.part`; ADR 1192;
`docs/roadmap/proposals/1192-F-127.json`. Existing tests, goldens and hash tables not edited. No file another agent
owns; if your part cannot be done without a line in `vof.rs`, `mixture.rs` or `rcfd-mesh`, stop at that point and
report the lines you need. A new case key is out of scope (ADR 1190). Main may move while you work: register any check
of the files you changed against fixed commits (your base and your head). Before any build check the free commit
memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below
12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1192-F-127.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209` (new item numbers start at F-1209; the lead renumbers at the
merge). Check every link of your ADR against the file it names before you commit: an ADR is append-only and a wrong
link cannot be corrected (the gate runs `docs_site`; check the links by a script locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the runs; the probe's cost and the expected and
measured wall times; the gate run's number and the result with its numbers against what was registered; mutations or
negative controls; deviations; what was not run; every shared file or public signature changed; what F-127 still
lacks; open questions with options and a recommendation; the result of `python scripts/process_report.py --check`;
your verdict by the registered rule.
