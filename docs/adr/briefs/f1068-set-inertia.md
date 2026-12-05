# Brief: F-1068, Mass, centre of mass and inertia tensor of a solid case's set, and a motion's inertia taken from it

Branch: f1068-set-inertia
Items: F-1068
ADR: 1028
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 69925

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1068-set-inertia`, on the branch `f1068-set-inertia`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1068-set-inertia-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1068-set-inertia.md (F-1068, ADR 1028) is carried out on the branch f1068-set-inertia, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1068-set-inertia, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 1028 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md 54525

Also in the repository, as needed: ADRs 0941 and 1005, the element quadrature and mass matrices in rcfd-fem (F-386), `crates/rcfd-api/src/solid_case.rs` and its sets, the flow case's motion keys, and both case schemas with their goldens.

## What the lead decided (2026-12-04)

F-1068 is todo: a rotor's solved motion (ADR 0941) needs its inertia about the axis; the solid case already holds the blade's or rotor's mesh, sets (F-1028) and densities, so the inertia can come from it instead of being typed by hand, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. rcfd-fem computes the mass, centre of mass and inertia tensor of the elements of a set with their materials' densities, by the element quadrature; a solid case reports them for a named set, and a flow case's motion takes inertia_from = {solid_case, set} as its inertia about its axis through its origin by the parallel-axis rule. Checks: a box, a solid cylinder and a hollow cylinder meshed with Hex8, Tet4 and Tet10 against their closed forms within 1e-12 relative where the quadrature integrates the moments exactly (the registration states where) and within a registered mesh limit elsewhere; the parallel-axis shift to 1e-12; inertia_from gives the number the solid case reports to 1e-12; a set without density is refused naming the material; solid cases without the request keep their bytes.

## Task

One registration, `docs/adr/1028-f1068-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1068 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the set mass and inertia function in rcfd-fem, the solid case's report request and output, the flow motion's inertia_from key (schema, parsing, resolution through the solid case), new test files and their data, the docs of both case files; the schema goldens are not edited on the branch (register the expected additive rows and measure them on a scratch copy; the lead brings them at merge with the maintainer's word), ADR 1028, `docs/roadmap/proposals/1028-F-1068.json`. No file another agent owns (the agents of F-970, F-966 and F-967 run at once, in validation tests and rcfd-post; F-1010 and F-1011 are paused with solid_case.rs edits on their branches and F-1029 (done, awaiting merge) adds mesh.periodic_pairs to the flow schema: keep your solid_case.rs and flow schema edits small and separate; main may move while you work, so register any check of the files you changed against fixed commits (your base and your head), never against origin/main). Use your own CARGO_TARGET_DIR, never one another worktree has used. Check free space on E: before builds and mutation runs. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1068 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/1028-F-1068.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
