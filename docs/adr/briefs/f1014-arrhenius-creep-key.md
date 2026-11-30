# Brief: F-1014, Case-file key for Arrhenius creep

Branch: f1014-arrhenius-creep-key
Items: F-1014
ADR: 0922
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1014-arrhenius-creep-key`, on the branch `f1014-arrhenius-creep-key`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1014-arrhenius-creep-key-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1014-arrhenius-creep-key.md (F-1014, ADR 0922) is carried out on the branch f1014-arrhenius-creep-key, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1014-arrhenius-creep-key, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0922 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

## What the lead decided (2026-11-30)

F-1014 is todo: ADR 0896's question was answered (a): the temperature factor of creep (Arrhenius) is reachable only through the library, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. A case file key creep = { base, a, n, m, activation } builds Material::creep_arrhenius (and Material::creep without activation), refuses a non-positive or non-finite activation with the key activation, and a one-element case run by the quasi-static time study reproduces the library run of ADR 0558 A1e bit for bit; files without the key keep their bits.

## Task

One registration, `docs/adr/0922-f1014-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the acceptance clause by clause, each with the test (file and name) that checks it, its limit
   and the model it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`); negative controls and
   mutations (rule 16), one committed as a patch with `--target-dir target/mutation` (its `# expect-fail:` line names a test
   that exists and runs).
2. **Write the code and tests, then run** as registered, each check once. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1014 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the case-file reading of the creep material and the structural driver that builds it (named in the registration, lines given), the case-file reference page that documents creep, new tests, ADR 0922, `docs/roadmap/proposals/0922-F-1014.json`. The new key is opt-in: a case without it runs bit for bit as before (baseline_hashes and the case goldens unchanged). No flow-solver or Studio files. No file another agent owns (other agents run F-1013, F-1016, F-1019 and F-1014 at once, each with its own files).
CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1014 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0922-F-1014.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
