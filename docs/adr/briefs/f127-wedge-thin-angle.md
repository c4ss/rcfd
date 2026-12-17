# Brief: F-127, diagnosis of the thin-angle divergence of the wedge pipe flow (W of ADR 1194)

Branch: f127-wedge-thin-angle
Items: F-127
ADR: 1195
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-17
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f127-wedge-thin-angle`, on the branch `f127-wedge-thin-angle`, which the controller made at ADR 1194's head 41bd69a33 (branch `f127-oblique-symmetry-pressure`) plus the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f127-wedge-thin-angle-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f127-wedge-thin-angle.md (F-127, ADR 1195) is carried out on the branch f127-wedge-thin-angle, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f127-wedge-thin-angle, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADRs 1192, 1193 and 1194 with their addenda and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1195 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation and negative control is listed with the test that caught it, or as not caught; (5) the local output of `rustfmt --check` over every tracked .rs file of each crate touched, clippy of those crates, every existing test file that exercises changed code, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` is shown, where only a generated file that is not current may fail, and, if this work changes Rust source outside its own new test file, the one full gate run on GitHub the brief describes is shown by its number with its failed tests against the base run's; (6) `git status --short` is empty, nothing is pushed but at most the one branch gate/f127-wedge-thin-angle, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens, hash tables and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, in full: ADR 1192 (`docs/adr/1192-f127-registration-venturi-sheet-length-trend.md`), ADR 1193
(`docs/adr/1193-f127-registration-wedge-diagnosis.md`) and ADR 1194 (`docs/adr/1194-f127-registration-*.md`) with
their addenda, and the test files `crates/rcfd-fv/tests/wedge_diagnosis_f127.rs` and
`crates/rcfd-fv/tests/oblique_symmetry_pressure_f127.rs` (the wedge builder, W, Qr, V2a). As needed: `reconstruct`
and `reconstruction_tensors` in `crates/rcfd-fv/src/vof.rs` (about lines 1636 and 1977 at 41bd69a33), the corrector
and face-flux code around them, `pressure_bc_with` in `crates/rcfd-fv/src/pressure.rs`, the single-phase solvers'
pressure-gradient code for the control (b) below, and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-17)

ADR 1194 made symmetry faces of any normal fixed-flux (opt-in `VofSettings::oblique_symmetry_flux`), and met Qr (a
rotated box) and V1c, but its wedge pipe flow W still diverges: on the 2-degree wedge it is non-finite at step 16, and
V2a was refused by the host (phase-fraction Courant 1051). Its unregistered scratch look found: the radial velocity of
the axis cell layer grows first, at the inlet and outlet columns, from step 2, with the pressure; the velocity normal to
the side planes stays at rounding until step 9; 2 and 10 degrees diverge, 30 degrees stays finite; neither dt 1e-3 nor
an axis strip at f = 0.1 removes it. The lead took the controller's recommended option on the standing instruction of
2026-11-11 (the lead's taking, not the maintainer's word): a registered diagnosis of this thin-angle divergence. The
cost diagnosis (F-1210, ADR 1196) waits on its result. Whether `oblique_symmetry_flux` becomes the default stays with
the maintainer: record it as open. No other agent owns `vof.rs` or `pressure.rs` now.

## Task

One registration, `docs/adr/1195-f127-registration-<slug>.md`, the first commit of this work, alone.

1. **Separate the candidates by measurement before changing anything**, each with a registered check, its limit with
   its source (rule 15: a closed form, the tolerance table, or ADR 1192 to 1194's own limits) and a negative control
   that shows the check can fail:
   - (R) the VOF host's pressure-gradient reconstruction (`reconstruct`, `reconstruction_tensors`): for example the
     reconstructed gradient of an exact linear pressure field on the 2, 10 and 30-degree wedges against the exact
     gradient, and the conditioning of the per-cell tensor on the axis-layer cells, with and without the fixed-flux
     side faces counted;
   - (E) the axis-layer cells of the inlet and outlet columns: the same flow with those boundary conditions changed so
     the axis-layer end cells are not where it starts, or the measured growth located per cell;
   - (A) the wedge angle: W at 2, 10 and 30 degrees under one registered set-up (the scratch numbers of ADR 1194 are
     not results; they are re-run here as registered rows).
2. **(b) A single-phase control**, measure only: the same thin-sector pipe flow at 2 and 10 degrees in a single-phase
   solver of the library whose wall or slip treatment of the side planes needs no new wiring (name the solver and the
   treatment, and why it needs none), to show whether the thin-angle fault is the VOF host's alone. Do not wire
   `pressure_bc_with` into any single-phase solver in this part.
3. **The finding is the result.** Record the located cause (file and lines) with its numbers. A remedy inside
   `vof.rs` or `pressure.rs` is registered by an amendment before its run, opt-in, with the defaults bit-equal (a
   registered row that an existing VOF case is bit-equal with the option off and on, and `baseline_hashes` unedited and
   passing); then W, V2a (and V2b) and the 200-step venturi probe again under new test names, with the limits as ADR
   1192 and 1194 registered them. If a step still costs more than 1 s, report the cost and stop (that is ADR 1196's
   work). A remedy outside these files, or one needing a single-phase solver change, is proposed as a follow-up item,
   not built (follow-up numbers are assigned by the lead at apply; use the next free number the check script accepts,
   F-1219 or later).
4. **Locally**: release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch folder,
   `RAYON_NUM_THREADS=4`. Run your new test file, `--lib` of each crate touched, and every existing test file that
   exercises code you change (if you change `vof.rs`: at least `wedge_diagnosis_f127`,
   `oblique_symmetry_pressure_f127`, `mixture_bubble_column_f127` (fast tests), `cavitation_venturi_sheet_f127`,
   `mixture_drift`, `cavitation`, `cavitating_venturi`, the VOF test files, and `rcfd-api`'s `baseline_hashes` and VOF
   tree tests; list any you leave to the gate and why). No run above 30 minutes on 4 threads without handing back
   WAITING ON SCHEDULE, and none above about 2 hours ever without the controller's word. No venturi validation run
   (R runs of ADR 1192). If you receive "hold builds", start nothing new until it is lifted.
5. **Gate only if Rust source outside your new test file changed**, and only when no test is known to fail: before it,
   `rustfmt --check` over every tracked .rs file of each touched crate (`git ls-files 'crates/<crate>/**.rs'`), clippy
   `-D warnings`. Then one full gate on GitHub, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f127-wedge-thin-angle`, then
   `gh workflow run gate.yml --ref gate/f127-wedge-thin-angle -f os=windows-latest -f shards=4`; hand back WAITING ON
   GATE (run id, gate branch, head, `git status --short`, the exact steps after it) and do not hold your slot. Base run
   49802544622 at c7260ba40 (its failed tests from its `gate-*` artifacts). Rule: met when every test this work added is
   ok in its log and its failed set holds no test not failed in the base run. Delete the gate branch after reading it.
   If only the new test file changed, no gate: say so.

Decision rule to register: done for this diagnosis if each candidate is decided by its registered check with its
negative control behaving as registered (and, if a remedy is built, W and V2a meet their limits); partial otherwise.
F-127 stays partial (its clause 2 is not measured here).

Files you own: `crates/rcfd-fv/tests/wedge_thin_angle_f127.rs` and its mutation patch (rule 16: one committed patch
whose `# expect-fail:` line names a test that exists and runs); opt-in additions in `crates/rcfd-fv/src/vof.rs` and
`crates/rcfd-fv/src/pressure.rs`; ADR 1195; `docs/roadmap/proposals/1195-F-127.json`. Existing tests (the F-127 test
files of ADRs 1191 to 1194 included), goldens, hash tables and the tolerance table are not edited. Before any build
check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`,
in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: first
principles or published sources that were read (rule 4); vendor documentation is never a source. Delete nothing outside
your worktree and your scratch folder.

The lead merges. Do not merge. Commit messages are plain, cite ADR 1195 in the subject (rule 13), no agent marker, no
trailers. Rule 9: you do not edit `docs/roadmap.json` or a generated page; you write your roadmap entries as quoted
paragraphs and as `docs/roadmap/proposals/1195-F-127.json`, checked with `python scripts/roadmap_proposals.py check
--start 1219`. Check every link of your ADR against the file it names before you commit.

## Report (under 450 words)

The registration's commit and the others; each candidate (R, E, A) and the single-phase control with check, negative
control, limit, measured value and verdict; the cause located (file and lines) or not; any remedy with its rows (W,
V2a, V2b, the probe's cost); mutations; deviations; every shared file changed with line ranges; the gate run if made;
proposed follow-ups; open questions with options and a recommendation (the default of `oblique_symmetry_flux` among
them, open); the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
