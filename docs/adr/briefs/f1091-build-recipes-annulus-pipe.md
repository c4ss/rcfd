# Brief: F-1091, Build recipes of the annulus and pipe family for build_mesh

Branch: f1091-build-recipes-annulus-pipe
Items: F-1091
ADR: 1008
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 54180

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1091-build-recipes-annulus-pipe`, on the branch `f1091-build-recipes-annulus-pipe`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1091-build-recipes-annulus-pipe-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1091-build-recipes-annulus-pipe.md (F-1091, ADR 1008) is carried out on the branch f1091-build-recipes-annulus-pipe, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1091-build-recipes-annulus-pipe, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 1008 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md 38780

Also in the repository, as needed: ADRs 0942, 0988, 0994 and 0996, `crates/rcfd-workspace/src/build.rs`, the annulus, O-grid and pipe generators under `crates/rcfd-mesh/src/`, `rcfd_api::sim::build_mesh`, `crates/rcfd-mcp/tests/build_mesh_f1088.rs` and `build_mesh_same_transform_f1088.rs` for the form of the checks.

## What the lead decided (2026-12-04)

F-1091 is todo: the annulus and pipe meshes are the rotor and duct meshes of the wind turbine and fan projects, and build_mesh has only the cavity_2d family of F-1088 (ADRs 0988, 0994 and 0996), on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. build_mesh takes these six families with their options (grading, the _right counts, sector_angle, periodic_z, core_fraction); the rotational pair theta_min / theta_max of annulus_3d_sector and the zmin / zmax pair of pipe_sweep are carried in the file with their rotation or translation and need no case key; a mixing_plane case on the built annulus_3d_stage mesh names the same patches. Equivalence E1 to E3 of ADR 0942, for each generator of the family and each case of the inventory that uses it (the case files case_hashes_w48u.rs reads, the inline cases of baseline_hashes.rs, read and not edited, and cases of the registration that cover every option of the family): E1, the mesh written by the build tool and read back from its file equals the generator's mesh in memory (content_hash, the bits of every coordinate, every patch's kind, start, size, periodic partner and rotation, every zone); E2, its derived geometry (face centres, area vectors, cell centres, volumes) is equal bit for bit; E3, the case run with mesh.file naming the built file gives the field and face-flux bits of the generator path after the registered iterations, hashed as baseline_hashes.rs hashes them. A difference is a known miss with a diagnosis, never a tolerance, and the family stays disabled in the translator until E1 to E3 pass. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

## Task

One registration, `docs/adr/1008-f1091-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1091 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the six annulus and pipe recipes in the build_mesh recipe runner (calling the existing generators unchanged), a new test file and its data, the build_mesh section of docs/mcp-tools.md; no new tool; if build_mesh's description in the tool-list golden changes, that additive edit in a commit of its own, approved at merge, ADR 1008, `docs/roadmap/proposals/1008-F-1091.json`. No file another agent owns (the agents of F-1032, F-1091 and F-1060 run at once; F-1060 owns the Gmsh periodic reader in rcfd-io; F-1032 adds a tool and its golden entry, F-1091 owns build.rs; F-1089 (inspect_mesh, rcfd-workspace inventory.rs and meshes.rs) and F-1090 (build.rs, 2-D block recipes) are paused on their branches awaiting the maintainer, so F-1091 keeps its build.rs changes to its own families and does not touch the existing test build_mesh_f1088.rs; main may move while you work, so register any check of the files you changed against fixed commits (your base and your head), never against origin/main). Use your own CARGO_TARGET_DIR, never one another worktree has used. Check free space on E: before builds and mutation runs. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1091 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/1008-F-1091.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
