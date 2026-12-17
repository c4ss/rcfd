# Brief: F-127, per-component pressure coupling in the VOF host (the remedy ADR 1195 recommended)

Branch: f127-per-component-rau
Items: F-127
ADR: 1196
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-17
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f127-per-component-rau`, on the branch `f127-per-component-rau`, which the controller made at ADR 1195's head 5cb7b706e (branch `f127-wedge-thin-angle`) plus the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f127-per-component-rau-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f127-per-component-rau.md (F-127, ADR 1196) is carried out on the branch f127-per-component-rau, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f127-per-component-rau, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADRs 1192 to 1195 with their addenda and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1196 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation and negative control is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of `rustfmt --check` over every tracked .rs file of each crate touched, clippy of those crates, `cargo test -p rcfd-api --release --test baseline_hashes`, every existing test file that exercises changed code, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f127-per-component-rau, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens, hash tables and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, in full: ADRs 1192 to 1195 (`docs/adr/1192-f127-*.md` to `docs/adr/1195-f127-*.md`) with their addenda, and the
test files `crates/rcfd-fv/tests/oblique_symmetry_pressure_f127.rs` and `crates/rcfd-fv/tests/wedge_thin_angle_f127.rs`.
As needed: `crates/rcfd-fv/src/vof.rs` (the momentum diagonals and `rAU` at about lines 1818-1830, their reuse at about
line 1896, `component_diagonal` at about line 1839), the face coefficient of the pressure equation, and
`.github/workflows/gate.yml`. Read and cite, not act on: ADR 1233 of F-1066 on the branch
`f1066-solved-rotation-sliding-explicit` at d4a008d0c (`git show d4a008d0c:docs/adr/1233-*.md`; read it with
`git show`, do not check out that branch), its Addendum 1, open question 1, and the single-phase transient solver's
`solver.component_diagonal` option (`"averaged"` and `"corrected"`) it names.

## What the lead decided (2026-12-17)

ADR 1195 located W's divergence: the VOF host builds the pressure coupling `rAU = V/a_p` from the mean of the three
momentum diagonals; on a thin wedge the `Symmetry` side planes add `mu|S|/d` to the azimuthal component only, so on the
2-degree axis cell `a_p` is about 1149 times the axial and radial diagonals and pressure acts on them through a `rAU`
about 1000 times too small. Its remedy (a) is taken by the lead on the standing instruction of 2026-11-11 (the lead's
taking of the recommended option, not the maintainer's word): an opt-in per-component `rAU_k = V/a_kk` with the face
coefficient `sum_k n_k^2 interp(V/a_kk)`. The cost diagnosis (F-1210) moves to ADR 1197 and waits on this result.
Whether `oblique_symmetry_flux` or the new option becomes a default stays with the maintainer: record it as open.

## Task

One registration, `docs/adr/1196-f127-registration-<slug>.md`, the first commit of this work, alone.

1. **Register the design before any code**: derive `rAU_k = V/a_kk` and the face coefficient
   `sum_k n_k^2 interp(V/a_kk)` from first principles (the semi-discrete momentum equation per component, its
   projection on the face normal), how the corrector's flux and the cell velocity correction use it consistently, and
   how it combines with the existing `component_diagonal` and `oblique_symmetry_flux`. Name the opt-in and its default
   (off: the averaged path is unchanged).
2. **Relation to F-1066 (read, cite, do not act on)**: say whether your remedy is the VOF counterpart of the
   single-phase `solver.component_diagonal = "corrected"` that ADR 1233 Addendum 1 question 1 describes (there, with
   `"averaged"`, symmetry planes act as a momentum sink, viscous torque 2.69 times the analytic value on an annulus with
   symmetry ends at lz 0.1, and `"corrected"` gives it within 1.6 %; `"corrected"` with non-orthogonal correctors
   diverges at a cell diffusion number of about 20), and name the code of both (file and lines). Give the follow-ups as
   one item per solver family, not two unrelated ones.
3. **Checks, each with its limit, its source (rule 15) and a negative control**:
   - D0: an existing VOF case bit-equal with the option off and on where it must be (name the case and test; on an
     axis-aligned box with equal diagonals the two paths may differ in rounding: register exactly what is compared);
     with the option off every existing path bit-equal; `baseline_hashes` unedited and passing.
   - W (2 degrees, and 10 degrees), V2a and V2b of ADR 1192/1194 under new test names, limits as registered there,
     with the option on; with it off, the divergence ADR 1195 recorded is reproduced (negative control).
   - The 200-step venturi probe at the lowest sigma for the cost. If a step still costs more than 1 s, report the cost
     and stop there (ADR 1197's work).
   - One measure-only row, if it costs minutes: the 2-degree thin-sector pipe flow with rotationally cyclic sides (no
     symmetry coefficient) in a single-phase solver of the library, to show whether cyclic sides avoid the fault (the
     engine valve mesh of ADR 1223 has cyclic sides and only its axis patch is an oblique symmetry patch). If it is not
     minutes (no cyclic set-up for a sector exists without new code), do not build it: record it for F-1219.
   - Mutations (rule 16), one committed as a patch whose `# expect-fail:` line names a test that exists and runs.
4. **Locally**: release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch folder,
   `RAYON_NUM_THREADS=4`. Run your new test file, `--lib` of `rcfd-fv`, `baseline_hashes`, and every existing test file
   that exercises `vof.rs`: at least `wedge_thin_angle_f127`, `wedge_diagnosis_f127`, `oblique_symmetry_pressure_f127`,
   `mixture_bubble_column_f127` (fast tests), `cavitation_venturi_sheet_f127`, `mixture_drift`, `cavitation`,
   `cavitating_venturi`, the `vof_*` test files of `rcfd-fv` and the VOF tree tests of `rcfd-api`; list any you leave to
   the gate and why. No run above 30 minutes on 4 threads without handing back WAITING ON SCHEDULE, and none above
   about 2 hours ever without the controller's word. No venturi validation run (R runs of ADR 1192). If you receive
   "hold builds", start nothing new until it is lifted.
5. **The registered run is one full gate on GitHub**, made once, on your final head, only when no test is known to
   fail and after `rustfmt --check` over every tracked .rs file of each touched crate and clippy `-D warnings`:
   `git push origin HEAD:refs/heads/gate/f127-per-component-rau`, then
   `gh workflow run gate.yml --ref gate/f127-per-component-rau -f os=windows-latest -f shards=4`; hand back WAITING ON
   GATE (run id, gate branch, head, `git status --short`, the exact steps after it) and do not hold your slot. Base run
   49802544622 at c7260ba40 (its failed tests from its `gate-*` artifacts). Rule: met when every test this work added is
   ok in its log and its failed set holds no test not failed in the base run. Delete the gate branch after reading it.
   If the push or dispatch is denied, stop and report the commands.

Decision rule to register: done for this part if every row holds with no amendment, the defaults are bit-identical and
each mutation is caught; partial otherwise. F-127 stays partial (its clause 2 is not measured here).

Files you own: opt-in additions in `crates/rcfd-fv/src/vof.rs`; `crates/rcfd-fv/tests/per_component_rau_f127.rs` and
its mutation patch; ADR 1196; `docs/roadmap/proposals/1196-F-127.json`. Existing tests (the F-127 test files of ADRs
1191 to 1195 included), goldens, hash tables and the tolerance table are not edited; no file of F-1066's branch is
touched. Before any build check the free commit memory
(`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait
and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: first
principles or published sources that were read (rule 4); vendor documentation is never a source. Delete nothing outside
your worktree and your scratch folder.

The lead merges. Do not merge. Commit messages are plain, cite ADR 1196 in the subject (rule 13), no agent marker, no
trailers. Rule 9: you do not edit `docs/roadmap.json` or a generated page; you write your roadmap entries as quoted
paragraphs and as `docs/roadmap/proposals/1196-F-127.json`, checked with `python scripts/roadmap_proposals.py check
--start 1219`. Check every link of your ADR against the file it names before you commit.

## Report (under 450 words)

The registration's commit and the others; the design and its relation to F-1066's option (code of both); every row with
limit, measured value and met or missed; the probe's cost; the cyclic-sides row or why it went to F-1219; mutations and
negative controls; deviations; every shared file changed with line ranges; the gate run; proposed follow-ups (one per
solver family); open questions with options and a recommendation (the defaults among them, open); the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
