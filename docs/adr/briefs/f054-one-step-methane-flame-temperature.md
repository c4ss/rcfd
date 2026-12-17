# Brief: F-054, the one-step methane mechanism's adiabatic flame temperature

Branch: f054-one-step-methane-flame-temperature
Items: F-054
ADR: 1202
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 0; 0; 1; 25605

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f054-one-step-methane-flame-temperature`, on the branch `f054-one-step-methane-flame-temperature`, which the controller made at the finished head of part 1 (`f054-flame-reference-reading`, ADR 1201) with this brief added; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f054-one-step-methane-flame-temperature-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f054-one-step-methane-flame-temperature.md (F-054, ADR 1202) is carried out on the branch f054-one-step-methane-flame-temperature, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f054-one-step-methane-flame-temperature, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADR 1200, ADR 1201 and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1202 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f054-one-step-methane-flame-temperature, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. The controller who starts you is not the maintainer. Never push to main, never merge, never taskkill cargo, stop only your own processes, no commit trailers. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1200-f054-f129-combustion-scoping-record.md 10205
Also, in full: ADR 1201, part 1's record (`docs/adr/1201-f054-f129-record-published-flame-references.md`), above all its section "For part 2". As needed: the entry of F-054 in `docs/roadmap.json` (read with a script), ADR 0027 (D1, D2, K2, K5 and the results),
`crates/rcfd-reactor/src/mech.rs` (the CHEMKIN reader), `reactors.rs` (`run_batch`, `BatchKind`, `Energy`), `equil.rs`,
`crates/rcfd-reactor/tests/combustion.rs` (how a test loads `validation-data/data/gri-mech-30`), `docs/process/tolerances.md`
if it exists (the tolerance table of rule 15), `.github/workflows/gate.yml`.

## Task

The F-054 acceptance (a methane one-step JET flame temperature within a published band) cannot run on main: species and heat
release live only in the constant-density solver (ADR 1200). This part does what can proceed: the published one-step methane
mechanism in CHEMKIN form, read by the existing reader, and its adiabatic flame temperature against public thermodynamic data
and a published band. Expected verdict: partial (the jet clause stays unmet).

One registration, `docs/adr/1202-f054-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**, each check with its test (file and name), limit, source of the limit and kind (rule 14):
   (a) the one-step mechanism (parameters exactly as ADR 1201 records them, units converted in the registration by stated
   arithmetic) is read by the existing CHEMKIN reader with the expected species, orders and parameters (code verification);
   (b) a constant-pressure adiabatic batch reactor from stoichiometric CH4/air at the stated initial state, run to
   completion with that mechanism and the GRI-Mech 3.0 thermo, ends at the complete-combustion temperature that the test
   computes independently from the same NASA-7 polynomials (enthalpy balance, Newton), to a stated limit (code
   verification); (c) that temperature against the same quantity computed from the public table ADR 1201 read (NIST-JANAF
   or what it found) (verification against a public source); (d) against the published value or band ADR 1201 recorded,
   with what that value means (complete combustion or equilibrium) stated; if only an equilibrium value is published,
   compare the library's HP equilibrium with GRI-Mech species instead and say so (validation of a 0D property, not the jet
   clause); (e) element conservation and the sum of mass fractions. Add one or two lean equivalence ratios if ADR 1201 gives
   a published number for them. Negative controls and mutations (rule 16), one committed as
   `crates/rcfd-reactor/tests/f054_one_step_methane.mutation.patch` whose `# expect-fail:` line names a test that exists.
   If ADR 1201 records no readable one-step mechanism or no published band, register what can be checked, name the missing
   clause, and do not invent numbers.
2. **Write the tests.** No library change is expected. If one is needed, it is opt-in and every existing result stays
   bit-identical; say which lines and run `cargo test -p rcfd-api --release --test baseline_hashes` if it is a shared file.
3. **This machine is not the gate.** Locally run only: `cargo check`, fmt and clippy of the crates you touch, your new test
   file, and each registered mutation against the one test that should catch it, release, one at a time,
   `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch folder. Before any build check the free commit memory
   (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and
   look again. Registered run lengths: each batch reactor a few seconds, the whole new test file under 2 minutes after the
   build; a run that would exceed 30 minutes on 4 threads is not started but reported.
4. **The registered run is one full gate on GitHub**, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f054-one-step-methane-flame-temperature`, then
   `gh workflow run gate.yml --ref gate/f054-one-step-methane-flame-temperature -f os=windows-latest -f shards=4`. The base
   for its failed set is run 49802544622 at c7260ba40 (the latest completed Windows gate of main at or before this work's
   base; all four shards failed): read its failed tests and name them in the registration. Register the rule: the run is
   met when every test this work added is in its test log as ok and its failed set holds no test that is not failed in the
   base run. When the gate is dispatched, do not hold your slot: hand back an interim report whose first line is WAITING ON
   GATE with the run id, the gate branch, your head, `git status --short` and the exact steps you will take after the run;
   the controller resumes you with "run N finished". After reading the run, `git push origin --delete
   gate/f054-one-step-methane-flame-temperature`. If the push or the dispatch is denied, stop and report the commands.

Decision rule to register: the registered part is met if every check holds in the registered run with no amendment and each
mutation is caught; F-054 stays partial whatever the outcome, since the jet clause is not run.

Files you own: ADR 1202, `crates/rcfd-reactor/tests/f054_one_step_methane.rs` and its `.mutation.patch`, new files
`crates/rcfd-reactor/tests/data/f054_*`, `docs/reference-data.d/1202-F-054.part`, `docs/roadmap/proposals/1202-F-054.json`.
Existing tests, goldens, hash tables and `baseline_hashes.rs` are not edited; a step that needs one stops and is reported.
New item numbers in a proposal start at F-1209 (ADR 1200 proposes F-1209 to F-1212; the lead renumbers).

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read (ADR 1201 or read by you, with the place); nothing from
memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and your scratch folder.
Commit messages are plain: no agent marker, no trailers. Rule 9: you write your roadmap entries as quoted paragraphs and as
the proposal file, checked with `python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file
it names before you commit.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
changed; what F-054 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
