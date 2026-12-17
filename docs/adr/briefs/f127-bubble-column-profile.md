# Brief: F-127 part A, bubble-column void-fraction profile against a published data set

Branch: f127-bubble-column-profile
Items: F-127
ADR: 1191
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 1; 2; 86569

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f127-bubble-column-profile`, on the branch `f127-bubble-column-profile`, which the controller made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f127-bubble-column-profile-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f127-bubble-column-profile.md (F-127 part A, ADR 1191) is carried out on the branch f127-bubble-column-profile, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f127-bubble-column-profile, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADR 1190 and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1191 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f127-bubble-column-profile, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1190-f127-bubble-column-and-sheet-cavity-scoping-record.md 13197
- docs/adr/0056-wave29b-mixture-cavitation.md 31283
- crates/rcfd-fv/src/mixture.rs 5703
- crates/rcfd-fv/tests/mixture_drift.rs 20986

Also, as needed: the entry of F-127 in `docs/roadmap.json` (acceptance, gap and note, read with a script, never the
whole file), the mixture and slip parts of `crates/rcfd-fv/src/vof.rs`, and `.github/workflows/gate.yml`. The source,
which you read yourself (rule 4): the data set of M. M. Mandalahalli, E. C. Wagner, L. M. Portela, R. F. Mudde,
"Experimental data: electrolyte effects on hydrodynamics in an airlift bubble column", 4TU.ResearchData, DOI
10.4121/15087255.v1, licence CC0 (page https://data.4tu.nl/datasets/f000d5a7-b909-4e75-a0f2-5397dcfb85eb/1; ReadMe,
`Gas fraction profiles.xlsx`, `bubble size distribution-data.xlsx`); its paper, AIChE Journal, DOI 10.1002/aic.16696,
as far as it is open. Downloads go in their own new folder under your scratch folder; read spreadsheets with a script
kept outside that folder (`python -I`).

## What the controller decided (2026-12-16)

The lead's instruction of 2026-12-16 to the controllers ("spin up subagent controllers ... allow them to spin up
subagents themselves", the maintainer's words to the lead). ADR 1190 scopes F-127 into two parts; this is part A,
clause 1 of the acceptance: "Bubble-column void-fraction profile ... match[es] literature". Part B (ADR 1192, branch
`f127-venturi-sheet-length`) works on the cavitation clause at the same time and owns `crates/rcfd-fv/src/cavitation.rs`;
you do not touch it. Whether this airlift data set counts as a bubble column is ADR 1190 question 1, open for the
maintainer: register the work on it as ADR 1190 says, and carry that question into your open questions.

## Task

One registration, `docs/adr/1191-f127-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: one water case at one gas superficial velocity, with its reason; the planar 2-D model
   of the column (geometry from the ReadMe; the riser is 100 mm deep and the X-ray value a depth average, stated as an
   approximation); the sparger inflow and the top boundary; the bubble diameter from the data set; the drag law; the
   mesh, the step and the simulated time (spin-up and averaging window) with their derivation; the comparison of the
   time-averaged lateral gas-fraction profile with the data set's water column at the heights its sheets name, each
   limit with its source (the data set's or paper's stated uncertainty, or the acceptance; rule 15), and a row of kind
   validation (rule 14). Code-verification rows for any new library code. The defaults' bits: `baseline_hashes` and
   every existing mixture and VOF test unchanged. Negative controls and mutations (rule 16), one mutation committed as
   a patch whose `# expect-fail:` line names a test that exists and runs. Size line (rule 17).
2. **The run's cost before the run.** Register the mesh, run length and expected wall time. Measure 200 steps of the
   registered case on 4 threads (a probe, reported, not a check) and scale it. If the full run is expected to take more
   than 30 minutes on 4 threads, stop there: commit what you have, and hand back to the controller with first line
   WAITING ON SCHEDULE, the probe's numbers, the expected wall time and the exact command of the run. Do not start it.
3. **Write the code and tests.** Everything new is opt-in: a case, mesh or call that does not ask for it keeps its
   bits, its output and its messages. If you change `vof.rs` or `mixture.rs`, run
   `cargo test -p rcfd-api --release --test baseline_hashes` and the existing `mixture_drift`, `cavitation` and
   `cavitating_venturi` test files. The validation run is a heavy `#[ignore]`d record run once by you (rule 7), with a
   fast non-ignored test on the same code path.
4. **This machine is not the gate.** Some twenty agents share it. Locally run only: `cargo check`, fmt and clippy of
   the crates you touch, your own new test file, the files named in 3, and each registered mutation against the one
   test that should catch it; release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch
   folder.
5. **The registered run is one full gate on GitHub**, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f127-bubble-column-profile`, then
   `gh workflow run gate.yml --ref gate/f127-bubble-column-profile -f os=windows-latest -f shards=4`. Do not hold your slot while it runs:
   hand back to the controller with first line WAITING ON GATE, the run id, the gate branch, your head,
   `git status --short` and the exact steps you will take when it has finished; the controller resumes you. The base is
   run 49802544622 at c7260ba40 (all four shards failed; name its failed tests from its `gate-*` artifacts in the
   registration). Register the rule beforehand: the run is met when every test this work added is in its test log as ok
   and its set of failed tests holds no test that is not failed in the base run; a failed test outside the base's is
   this work's miss until shown otherwise, with the evidence. When the run is read,
   `git push origin --delete gate/f127-bubble-column-profile`. If the push or the dispatch is denied, stop and report the commands.

Decision rule to register: done for this part if every clause holds with no amendment, the defaults are bit-identical
and each mutation is caught; partial otherwise. F-127 itself is done only when both clauses are met (part B is the
other); your proposal file says what F-127 still lacks after this part.

Open questions for the maintainer, with options and a recommendation: ADR 1190 question 1, any question of scope, and
every step that needs the maintainer's word.

Files you own: `crates/rcfd-fv/tests/mixture_bubble_column_f127.rs` and its mutation patch; opt-in additions in
`crates/rcfd-fv/src/mixture.rs` and `crates/rcfd-fv/src/vof.rs`; `docs/reference-data.d/1191-F-127.part`; ADR 1191;
`docs/roadmap/proposals/1191-F-127.json`. Existing tests, goldens and hash tables not edited. No file another agent
owns (part B owns `crates/rcfd-fv/src/cavitation.rs`); if your part cannot be done without one, stop and report the
lines you need. A new case key is out of scope (ADR 1190). Main may move while you work: register any check of the
files you changed against fixed commits (your base and your head). Before any build check the free commit memory
(`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait
and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1191-F-127.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209` (new item numbers start at F-1209; the lead renumbers at the
merge). Check every link of your ADR against the file it names before you commit: an ADR is append-only and a wrong
link cannot be corrected (the gate runs `docs_site`; check the links by a script locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the probe's cost and the expected and
measured wall time; the gate run's number and the result with its numbers against what was registered; mutations or
negative controls; deviations; what was not run; every shared file or public signature changed; what F-127 still
lacks; open questions with options and a recommendation; the result of `python scripts/process_report.py --check`;
your verdict by the registered rule.
