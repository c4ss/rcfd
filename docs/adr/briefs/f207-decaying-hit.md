# Brief: F-207, decaying isotropic turbulence against the Comte-Bellot and Corrsin spectra (part P2)

Branch: f207-decaying-hit
Items: F-207
ADR: 1182
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 0; 1; 1; 23607

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f207-decaying-hit`, on the branch `f207-decaying-hit`, which the controller made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f207-decaying-hit-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f207-decaying-hit.md (F-207, ADR 1182) is carried out on the branch f207-decaying-hit, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f207-decaying-hit, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), docs/adr/1180-f207-les-catalogue-scoping-record.md and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1182 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f207-decaying-hit, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

The scoping record ADR 1180 names your part (P1, P2 or P3 as in the title).

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1180-f207-les-catalogue-scoping-record.md 8207

Also, as needed: the entry of F-207 in `docs/roadmap.json` (read with a script, never the whole file), ADR 0026 and
ADR 0032, `crates/rcfd-turb/src/les.rs`, `crates/rcfd-turb/tests/sgs_taylor_green.rs` (the library-level pattern:
`PimpleSolver` with the model updated every step), `rcfd_mesh::gen::box_mesh` and `Mesh::set_periodic`,
`crates/rcfd-fv/src/pimple.rs`, `crates/rcfd-core/src/rng.rs`, `docs/tolerances.md`, `.github/workflows/gate.yml`.
The published spectra: `https://torroja.dmt.upm.es/turbdata/agard/chapter3/HOM00/Hom00.dat` ("Table 3 from
Comte-Bellot and Corrsin (J.F.M. 1971)", E(k) at tU0/M = 42, 98, 171), which you fetch and read yourself and record in
`docs/reference-data.d/1182-F-207.part` with its citation; the experiment's scales (M, U0, the box size of the usual
simulations) only from a source you read. No vendor documentation.

## What the controller decided (2026-12-16)

The lead's controller rules of 2026-12-16 (the maintainer's request of that day to run controllers that start their
own subagents). Your part is the third clause of F-207's acceptance only:

"decaying isotropic turbulence follows the published spectrum decay".

Scope: a library-level test (no case-tree keys) on a triply periodic 3D box built with `box_mesh` and
`set_periodic` on its three pairs: an initial solenoidal field whose shell spectrum matches the tU0/M = 42 spectrum
(random phases from `rcfd_core::rng`, seeded; method from a source you read or first principles), advanced by
`PimpleSolver` (PISO, central convection, `viscous_stress` full where the library exposes it) with Smagorinsky
(and WALE if you register it) updated every step, to tU0/M = 98 and 171; the shell spectrum of the computed field is
compared with the published E(k) at the resolved wavenumbers below a cut-off fixed in the registration. The DFT or
FFT you need lives in the test file (rcfd-turb does not depend on rcfd-post; add no dependency edge). Register the
comparison quantity and its limit before any run, with a source for the limit (a row of `docs/tolerances.md`, or a
published comparison you read); a band where a 32^3 LES is known to be under-resolved is excluded by a cut-off
derived beforehand, not after seeing results. Also register a solution-quality check that is cheap (for example the
initial field's spectrum against the 42 data, divergence of the initial field) and the kinetic-energy decay against
the integral of the published spectra. Negative control: the same run without the subgrid model departs from the
data at the high resolved wavenumbers in the direction physics predicts (registered as a prediction).

Mesh, run length, expected wall time: the scoping record estimates 32^3 = 32 768 cells, about 500 steps, 2 to 5
min on 4 threads. Register mesh, step count, time step (with its Courant derivation) and expected wall time from a
timing probe of at most 20 steps before the registered run. A test above two minutes in release is an ignored heavy
record that you run once yourself, with a fast test on the same code path that the gate runs (rule 7). A 64^3 run is
estimated at 25 to 75 min: if you register it, it is an ignored heavy record for the lead to schedule, and you do
NOT start it; it is not part of your decision rule.

Not in your part: the synthetic inflow and the channel clauses (parts P1, P3), case keys, any change to library
source.

## Task

One registration, `docs/adr/1182-f207-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: your clause, with the test (file and name) that checks it, its limit and the case
   it runs on, fixed in advance (rule 15) and each limit with its source; the defaults' bits (no existing code path changes: a new test file only); negative controls and mutations (rule 16), with one mutation committed as a patch
   whose `# expect-fail:` line names a test that exists and runs. Sources are opened and read in this conversation
   (rule 4); none is a vendor's. A reference value you use goes in `docs/reference-data.d/1182-F-207.part`.
2. **Write the code and tests.** Everything new is opt-in.
3. **This machine is not the gate.** Some twenty agents share it. Locally run only: `cargo check`, fmt and clippy of
   the crates you touch, and your own new test file (and each registered mutation against the one test that should
   catch it), in release, one at a time, with `CARGO_BUILD_JOBS=2` and `CARGO_TARGET_DIR` under your scratch folder.
4. **The registered run is one full gate on GitHub**, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f207-decaying-hit`, then
   `gh workflow run gate.yml --ref gate/f207-decaying-hit -f os=windows-latest -f shards=4`. The base for its
   failed set is run 49811001639 at 0c0f3f895 (Windows, shards 4, no failed test), the latest completed Windows gate
   of main at or before the control branch's base 5e699d995. Register the rule beforehand: the run is met when every
   test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in the
   base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. Do not
   hold your slot while it runs: hand back an interim report whose first line is WAITING ON GATE with the run id, the
   gate branch, your head, `git status --short` and the exact steps you will take when the run has finished; the
   controller resumes you with "run N finished". When the run is read, `git push origin --delete
   gate/f207-decaying-hit`. If the push or the dispatch is denied, stop and report the commands.

Decision rule to register: done for P2 if the clause holds in the registered run with no amendment, the defaults are
bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-207 still lacks after
this part; F-207 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that
needs the maintainer's word.

Files you own: `crates/rcfd-turb/tests/f207_decaying_hit.rs` and its mutation patch (initial field, spectrum and any
DFT inside it), ADR 1182, `docs/reference-data.d/1182-F-207.part`, `docs/roadmap/proposals/1182-F-207.json`. No
library source file, no new dependency edge. Existing tests, goldens and hash tables are not edited. No file
another agent owns; if your part cannot be done without one, stop at that point and report the lines you need.
Before any build check the free commit memory (`powershell -NoProfile -c
"(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never
end a cargo process you did not start; never use taskkill on cargo.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded
as a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room:
algorithms and reference values only from published sources that were read and that a page of the repository records
with their citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your
worktree and your scratch folder.

The lead merges. Do not merge. Never push to main. Commit messages are plain: no agent marker, no trailers. Rule 9:
you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as
quoted paragraphs and as the proposal file `docs/roadmap/proposals/1182-F-207.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209` (new item numbers start at F-1209; the lead renumbers at the
merge). Check every link of your ADR against the file it names before you commit: an ADR is append-only and a wrong
link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result
with its numbers against what was registered; mutations or negative controls; deviations; what was not run; every
shared file or public signature changed; what F-207 still lacks; open questions with options and a recommendation;
the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
