# Brief: F-1097, Build recipes of the solid case's meshes: the box and the fan blade

Branch: f1097-build-recipes-solid
Items: F-1097
ADR: 1012
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 54180

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1097-build-recipes-solid`, on the branch `f1097-build-recipes-solid`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1097-build-recipes-solid-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1097-build-recipes-solid.md (F-1097, ADR 1012) is carried out on the branch f1097-build-recipes-solid, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1097-build-recipes-solid, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 1012 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md 38780

Also in the repository, as needed: ADRs 0866, 0942, 0988, 0994 and 0996, `crates/rcfd-workspace/src/build.rs`, the solid box and fan-blade builders reached from `crates/rcfd-api/src/solid_case.rs`, the .rcfdmesh writer, `crates/rcfd-mcp/tests/build_mesh_f1088.rs` for the form of the checks.

## What the lead decided (2026-12-04)

F-1097 is todo: the solid case builds its box and fan-blade meshes inside the case reader; build_mesh (F-1088, ADRs 0988, 0994 and 0996) can write them as .rcfdmesh files a solid case names with mesh.source = file, the solid side of retiring the generator enumeration of ADR 0942, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. build_mesh takes the solid families box (element, origin, lengths, divisions, and the [mesh_map] of ADR 0866 as a build option) and fan_blade (the ComputerFan design, blade, divisions), writing a .rcfdmesh with the solid mesh and its sets (xmin to zmax, all, the blade's sets) with the mid-edge nodes as built; a solid case with mesh.source = file naming the built file gives, for every solid case file of the repository that uses the generator and for each analysis the registration lists, the displacement, stress, frequency and report bits of the generator path (expected identical; a difference is a known miss with a diagnosis); the solid generator path keeps its messages. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

## Task

One registration, `docs/adr/1012-f1097-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1097 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the box and fan_blade families in the build_mesh recipe runner (calling the existing solid builders unchanged), a new test file and its data, the build_mesh section of docs/mcp-tools.md; no new tool; any additive edit of build_mesh's description in the tool-list golden in a commit of its own, approved at merge, ADR 1012, `docs/roadmap/proposals/1012-F-1097.json`. No file another agent owns (the agents of F-1032, F-1091 and F-1011 run at once; F-1091 adds the annulus and pipe families to build.rs on its branch, so add your families in a separate block of build.rs and keep its shared code unchanged; F-1011 edits the nonlinear static output of solid_case.rs, so read solid_case.rs only; the existing test build_mesh_f1088.rs C6 (a) expects family box_2d refused, and your family is named box, not box_2d; main may move while you work, so register any check of the files you changed against fixed commits (your base and your head), never against origin/main). Use your own CARGO_TARGET_DIR, never one another worktree has used. Check free space on E: before builds and mutation runs. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1097 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/1012-F-1097.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
