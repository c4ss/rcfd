# Brief: F-593, The fan blade in the solid case file: the fan_blade mesh source and the centrifugal load

Branch: f593-fan-blade-case-file
Items: F-593
ADR: 0852
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 43176

The rules are `docs/process/agent-rules.md`, version 5, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f593-fan-blade-case-file`, on the branch `f593-fan-blade-case-file`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f593-fan-blade-case-file-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f593-fan-blade-case-file.md (F-593, ADR 0852) is carried out on the branch f593-fan-blade-case-file, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f593-fan-blade-case-file, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 5) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0852 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/adr/0505-f593-registration-library-fan-blade-mesher-in-rcfd-fem-builders.md 19791
- docs/solid-case-file.md 8696

Also in the repository, as needed: docs/adr/0438-f386-registration-solid-case-file.md (the solid case file, its schema, the file-versus-library bit tests),
`crates/rcfd-api/src/solid_case.rs`, `crates/rcfd-api/tests/sb_solid_case.rs`, `crates/rcfd-fem/src/builders.rs`
(`computer_fan_blade_tet10` and its sets), `crates/rcfd-fem/tests/sb_fan_blade.rs`, ADR 0500 (D1, the blade and its load),
the solid case file's schema golden and its test.

## What the lead decided (2026-11-29)

F-593 is partial: ADR 0505 built the library blade mesher, and the case-file half was left for the maintainer's approval of
its keys. The maintainer approved them on 2026-11-18 (ADR 0505's answers) under the class rule for additive golden edits
(agent rules, rule 3): an edit that only adds entries is reported by the agent as an "additive golden edit" with its diff and
re-recorded by the lead. Line 4 of the priority (the structural solver) closes partial items first; the lead issues it.

## Task

One registration, `docs/adr/0852-f593-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the keys as ADR 0505's open question 1 proposes them, word for word (`[mesh] generator =
   "fan_blade"` with `fan`, `blade`, `divisions`; `[loads.<name>] kind = "centrifugal"` with `axis`, `origin`, `speed`), each
   with its default and its refusals; the file-versus-library bit test (a blade case file run gives the bits of the same
   model built by library calls, limit 1e-12, expected identical, as ADR 0438's file runs); a centrifugal check against a
   closed form the repository already records (for example a rotating bar's stress, with its source); each refusal with the
   key and the line in its diagnostic; the keys in `docs/solid-case-file.md`; the schema golden's diff, additive only, shown
   in the ADR and left for the lead to re-record (you do not edit a golden file; the golden's test failing on that diff
   alone is expected on this branch and is recorded as such); negative controls and mutations (rule 16),
   one committed as a patch with `--target-dir target/mutation`; the numbers fixed in advance (rule 15).
2. **Build** in the solid case file's reader and runner. No flow case key, CLI help text or MCP tool list changes;
   `baseline_hashes` unchanged; no solver default changes.

Decision rule to register: done for F-593 if both keys read and run as registered, the bit test and the centrifugal check
hold, every refusal names its key and line, the golden's diff is additive only and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: a golden diff that is not additive, and any question
of scope.

Files you own: `crates/rcfd-api/src/solid_case.rs` (the new keys), `docs/solid-case-file.md` (their section), new tests, ADR
0852, `docs/roadmap/proposals/0852-F-593.json`. No flow-solver files, no Studio files, no golden file (the lead re-records it).
CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-593 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0852-F-593.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
