# Brief: F-127, a fixed-flux pressure condition on oblique symmetry planes (the fault ADR 1193 located)

Branch: f127-oblique-symmetry-pressure
Items: F-127
ADR: 1194
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 1; 0; 2; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f127-oblique-symmetry-pressure`, on the branch `f127-oblique-symmetry-pressure`, which the controller made at the wedge diagnosis's head cb720058d (branch `f127-wedge-diagnosis`) plus the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f127-oblique-symmetry-pressure-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f127-oblique-symmetry-pressure.md (F-127, ADR 1194) is carried out on the branch f127-oblique-symmetry-pressure, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f127-oblique-symmetry-pressure, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADRs 1190, 1192 and 1193 with their addenda and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1194 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation and negative control is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `cargo test -p rcfd-api --release --test baseline_hashes`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f127-oblique-symmetry-pressure, which is deleted from origin after its run is read, nothing is merged but part A's finished head where the brief says so, docs/roadmap.json, the ledger, goldens and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, in full: `docs/adr/1190-f127-bubble-column-and-sheet-cavity-scoping-record.md`, ADR 1192
(`docs/adr/1192-f127-registration-venturi-sheet-length-trend.md`) and ADR 1193
(`docs/adr/1193-f127-registration-wedge-diagnosis.md`) with their addenda, and the test files
`crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.rs` and `crates/rcfd-fv/tests/wedge_diagnosis_f127.rs`. As
needed: `crates/rcfd-fv/src/pressure.rs` (`pressure_bc`, line 46, the axis test at lines 49 to 57), the `Symmetry`
condition and `boundary_coeffs` it reads, every caller of `pressure_bc`, and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

ADR 1193 found that ADR 1192's uniform-flow miss was an unsettled start-up (a set-up defect), that the axis-strip
slivers and the pressure solver are not causes, and located the fault: `pressure_bc` makes a boundary face fixed-flux
only when the velocity coefficient along the face normal's largest component is zero, which a `Symmetry` plane meets
only when its normal lies along a coordinate axis; on oblique planes (the wedge sides, a rotated box) the face is left
unfixed and pipe flow diverges. Its question 1 (a) and question 2 (b) are taken by the lead as recommended, on the
standing instruction of 2026-11-11; this is the lead's taking of the recommended option, not the maintainer's word:
build the fixed-flux condition on oblique symmetry planes as an opt-in, then re-run the wedge's V1 and V2 and the
probe; the cost diagnosis (ADR 1193's F-1210 proposal) waits until this is built and part A releases `vof.rs`.

Part A (ADR 1191, branch `f127-bubble-column-profile`) owns `crates/rcfd-fv/src/vof.rs` and
`crates/rcfd-fv/src/mixture.rs` until it finishes.

## Task

One registration, `docs/adr/1194-f127-registration-<slug>.md`, the first commit of this work, alone.

1. **Before any code, the width of the fault, by reading the code** (for the lead, who tells the maintainer): every
   caller of `pressure_bc` (file and line; `git grep -n "pressure_bc("`) and the solver each belongs to; and which
   existing tests and example cases have a `Symmetry` (or slip) face whose normal is not along a coordinate axis
   (grep the tests, `examples/` and any case files; say how you decided each, for example a warped or rotated mesh
   with a symmetry patch). This list goes in the registration as found, with the commands.
2. **Register the design**: a fixed-flux pressure condition for a symmetry face whatever its normal, opt-in, the
   defaults bit-identical (`pressure_bc` without the option gives the bytes it gives now, for every caller). Derive it
   from first principles (zero normal velocity on the plane implies zero face flux, hence a homogeneous Neumann
   pressure condition, `a = 1, b = c = d = 0` as the axis-aligned branch already sets). State how the option is reached
   (a new function or parameter in `pressure.rs`, and how the VOF solver would ask for it). The question whether it
   should later become the default, which changes results for oblique cases, is a question for the maintainer stated
   in the registration with options and a recommendation.
3. **Checks, each with its limit, source (rule 15) and a negative control**:
   - D0: an existing axis-aligned symmetry case bit-equal with the option off and with it on (name the case and test);
     `baseline_hashes` unedited and passing.
   - Qr: ADR 1193's rotated pipe flow, and W: the wedge pipe flow; with the option on, both stay finite and meet the
     Poiseuille limit as ADR 1192 and 1193 registered it; with it off (the negative control), the divergence ADR 1193
     recorded is reproduced.
   - A2-e of ADR 1193 (its miss): addressed by a registered row, or kept as a record and said so.
   - Then ADR 1192's V1 with the corrected set-up of ADR 1193 (uniform flow from the exact field) and V2 (V2a order,
     V2b reported) on the wedge, under new test names, limits as ADR 1192 registered them; and a 200-step probe of the
     venturi at the lowest sigma for its cost. If a step still costs more than 1 s, report the cost and stop there (the
     cost diagnosis is a later part).
   - Mutations (rule 16), one committed as a patch whose `# expect-fail:` line names a test that exists and runs.
4. **Where the option needs `vof.rs`.** Build and check everything in `pressure.rs` and your new test file first. If the
   VOF path cannot ask for the option without a line in `vof.rs`, commit what you have and hand back with first line
   WAITING ON FILE: the exact lines you need in `vof.rs`, your head, `git status --short`. The controller resumes you
   when part A has finished; you then merge part A's finished head (the commit the controller names) into your branch
   and go on. Never edit `vof.rs` or `mixture.rs` before that.
5. **Locally**: release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch folder,
   `RAYON_NUM_THREADS=4`; run your new test file, `--lib` of `rcfd-fv`, `baseline_hashes`, and the existing test files
   that exercise `pressure_bc` with symmetry faces that you named in 1 (as many as stay under 30 minutes in total; list
   any you leave to the gate). No run above 30 minutes on 4 threads: hand back WAITING ON SCHEDULE with the command. No
   venturi validation run (R runs of ADR 1192). If you receive "hold builds", start nothing new until it is lifted.
6. **The registered run is one full gate on GitHub**, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f127-oblique-symmetry-pressure`, then
   `gh workflow run gate.yml --ref gate/f127-oblique-symmetry-pressure -f os=windows-latest -f shards=4`; hand back
   WAITING ON GATE (run id, gate branch, head, `git status --short`, the exact steps after it) and do not hold your
   slot. Base run 49802544622 at c7260ba40 (all four shards failed; name its failed tests from its `gate-*`
   artifacts). Rule: met when every test this work added is ok in its log and its failed set holds no test not failed
   in the base run; a failed test outside the base's is this work's miss until shown otherwise. Delete the gate branch
   after reading it. If the push or dispatch is denied, stop and report the commands.

Decision rule to register: done for this part if every row holds with no amendment, the defaults are bit-identical and
each mutation is caught; partial otherwise. F-127 stays partial (its clause 2 is not measured here).

Files you own: opt-in additions in `crates/rcfd-fv/src/pressure.rs`; `crates/rcfd-fv/tests/oblique_symmetry_pressure_f127.rs`
and its mutation patch; after the merge of part A's head only, the lines of `crates/rcfd-fv/src/vof.rs` you reported;
ADR 1194; `docs/roadmap/proposals/1194-F-127.json`. Existing tests (ADR 1192's and 1193's test files included),
goldens, hash tables and the tolerance table are not edited. Before any build check the free commit memory
(`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait
and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: first
principles or published sources that were read (rule 4); vendor documentation is never a source. Delete nothing outside
your worktree and your scratch folder.

The lead merges. Do not merge into main. Commit messages are plain, cite ADR 1194 in the subject (rule 13), no agent
marker, no trailers. Rule 9: you do not edit `docs/roadmap.json` or a generated page; you write your roadmap entries as
quoted paragraphs and as `docs/roadmap/proposals/1194-F-127.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209` (this part builds ADR 1193's proposed F-1209 under F-127, rule
13: say so in the proposal). Check every link of your ADR against the file it names before you commit.

## Report (under 450 words)

The registration's commit and the others; the list of callers and of oblique symmetry cases; every row with limit,
measured value and met or missed; the probe's cost; mutations and negative controls; deviations; every shared file
changed with line ranges; what F-127 still lacks; open questions with options and a recommendation (the default of the
option among them); the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
