# Brief: F-1039, Mixed surface and volume Gmsh import into a solid mesh, shells by named group

Branch: f1039-gmsh-shell-solid-import
Items: F-1039
ADR: 0991
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 51174

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1039-gmsh-shell-solid-import`, on the branch `f1039-gmsh-shell-solid-import`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1039-gmsh-shell-solid-import-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1039-gmsh-shell-solid-import.md (F-1039, ADR 0991) is carried out on the branch f1039-gmsh-shell-solid-import, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1039-gmsh-shell-solid-import, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0991 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md 35774

Also in the repository, as needed: ADR 0931, ADRs 0961 (F-1136, CalculiX surface groups) and 0957, the Gmsh reader in `crates/rcfd-io/src/gmsh.rs`, the solid case file in `crates/rcfd-api/src/solid_case.rs`, the shell elements in `crates/rcfd-fem/src/`, and docs/mesh-import.md.

## What the lead decided (2026-12-04)

F-1039 is todo: shell sections, ply stresses and wedge elements (F-1040 to F-1042) wait on it; its prerequisites are done, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. A Gmsh 2.x or 4.1 file whose physical groups mix volumes and surfaces is read into a SolidMesh: the volume elements become solid blocks (Tet4, Tet10, Hex8, Hex20; for Tet10 and Hex20 the file's mid-edge nodes kept, each matched to its edge by geometry), and the linear triangles and quadrilaterals of the surface groups the caller names become Shell3 and Shell4 blocks with an element set of the group's name; every other surface group gives surface and node sets as today. Checks: a Tet10 mesh and a Hex20 mesh written by a registered script with displaced (curved) mid-edge nodes read back with every node at the file's coordinates bit for bit; a straight-sided Tet10 file gives the bits of the Tet4 file read with quadratic = true; a plate of Shell4 and of Shell3 read from a file gives the displacement of the same plate built in the library within 1e-12; shells and solids that share a point share one node; a quadratic surface element on a shell group, an element outside every physical group of a named set and a name used in two dimensions are refused naming the group and the count; every file read today gives the same SolidMesh bit for bit, and the flow reader's Mesh is unchanged (baseline hashes unchanged).

## Task

One registration, `docs/adr/0991-f1039-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1039 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the mixed surface and volume path of the Gmsh reader for solid meshes, the solid case's shell-group keys, their tests and data files, and its section of docs/mesh-import.md, ADR 0991, `docs/roadmap/proposals/0991-F-1039.json`. No file another agent owns (the agents of F-1088, F-1026,
F-1024 and F-1039 run at once; F-1088, F-1026 and F-1024 each add entries to the MCP tool-list golden and docs/mcp-tools.md:
add only your own entries and the lead resolves the merge). Use your own CARGO_TARGET_DIR, never one another worktree has
used. Check free space on E: before builds and mutation runs. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1039 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0991-F-1039.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
