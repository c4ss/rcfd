# Brief: F-621, Case-file key for hyperelastic materials

Branch: f621-hyperelastic-material-key
Items: F-621
ADR: 0864
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 123943

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f621-hyperelastic-material-key`, on the branch `f621-hyperelastic-material-key`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f621-hyperelastic-material-key-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f621-hyperelastic-material-key.md (F-621, ADR 0864) is carried out on the branch f621-hyperelastic-material-key, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f621-hyperelastic-material-key, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0864 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0541-f425-registration-hyperelastic-materials-with-the-mean-dilatation-hex8.md 52097
- docs/adr/0438-f386-registration-solid-case-file.md 46005
- docs/solid-case-file.md 11152

Also in the repository, as needed: `crates/rcfd-api/src/solid_case.rs` (the material table), `crates/rcfd-fem/src/` (the hyperelastic
materials of ADR 0541 and the B-bar block formulation), the solid case file's schema golden and its test, F-973's acceptance
(the nonlinear static analysis that comes after this work and uses the key).

## What the lead decided (2026-11-29)

The maintainer's priority statement of 2026-11-29 makes the structural solver line 1, with F-405 (the solid solver's CLI subcommand and MCP tools) fully featured first and F-403, F-621, F-973 and F-435 upstream of it. F-621 comes before F-973; the lead issues it now. The schema golden's edit is approved under the class rule for
additive golden edits (the maintainer's note of 2026-11-18 on this item, agent rules rule 3): you report the diff and the lead
re-records it.

## Task

One registration, `docs/adr/0864-f621-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the key `[material] kind = "hyperelastic"` with `energy`, `mu`, `kappa`, `c10`, `c01` and the
   block `formulation = "bbar"`, each with its default and its refusals (key and line in the diagnostic), as the acceptance
   names them; which analyses of the case file take the material today and which refuse it (a linear analysis refuses or takes
   the small-strain tangent, registered); a file-versus-library bit test of a hyperelastic model (limit 1e-12, expected
   identical); that a case without the key gives every result bit-identical (the existing solid case files' reports and .vtu
   bytes); the schema golden's diff, additive only, shown in the ADR and left for the lead (you do not edit a golden file; its
   test failing on that diff alone is expected on this branch and is recorded as such); negative controls and mutations (rule
   16), one committed as a patch with `--target-dir target/mutation`; the numbers fixed in advance (rule 15).
2. **Build** in the material reading of the solid case file and `docs/solid-case-file.md`. No solver default changes.

Decision rule to register: done for F-621 if the key reads and refuses as registered, the bit test holds, a case without the
key is bit-identical, the golden's diff is additive only and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the material table's code in `crates/rcfd-api/src/solid_case.rs` (another agent adds the analyses of F-403 in
the same file at the same time, so keep your change in the material reading), `docs/solid-case-file.md` (its materials section),
new tests and case files under `crates/rcfd-api/tests/`, ADR 0864, `docs/roadmap/proposals/0864-F-621.json`. No flow-solver
files, no Studio files, no golden file (the lead re-records it). CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-621 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
decision rule is registered before the run and is not changed after it; a result that misses is recorded as a miss with
its number; a run that does not decide is recorded as not deciding. No test is ignored, skipped, removed or quarantined
to make a run pass; a registered miss is held as the repository holds known misses (rule 2), with its limit intact.

Clean-room: reference values only from published sources that were read and that a page of the repository records with
their citation; nothing from memory (rule 4); vendor documentation is never a source.

Use your own target folder under the scratch folder for every cargo command (`CARGO_TARGET_DIR`). Other agents run on
this machine at the same time and own other files; a test that fails on a file refused by the operating system under
that load is reported, not retried until it passes. Delete nothing outside your worktree and your scratch folder.

The lead merges with `scripts/push_main.py`. Do not push and do not merge. Commit messages are plain: no agent marker,
no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0864-F-621.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
