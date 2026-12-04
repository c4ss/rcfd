# Brief: F-1090, Build recipes of the 2-D block family for build_mesh

Branch: f1090-build-recipes-2d-blocks
Items: F-1090
ADR: 0999
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 54180

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1090-build-recipes-2d-blocks`, on the branch `f1090-build-recipes-2d-blocks`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1090-build-recipes-2d-blocks-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1090-build-recipes-2d-blocks.md (F-1090, ADR 0999) is carried out on the branch f1090-build-recipes-2d-blocks, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1090-build-recipes-2d-blocks, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0999 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests, the named test files and `baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md 38780

Also in the repository, as needed: ADRs 0942, 0988, 0994 and 0996, `crates/rcfd-workspace/src/build.rs`, the generators under `crates/rcfd-mesh/src/` and `rcfd_api::sim::build_mesh`, `crates/rcfd-mcp/tests/build_mesh_f1088.rs` and `build_mesh_same_transform_f1088.rs` for the form of the checks.

## What the lead decided (2026-12-04)

F-1090 is todo: the recipe families of ADR 0942 grow from the cavity_2d family of F-1088 (ADRs 0988, 0994 and 0996), and F-1095, F-1099, F-1101 and F-1102 wait on this one, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Its acceptance: Every limit not stated here is registered in the ADR before the run. build_mesh takes the families box_2d, channel_2d, wedge_2d, nozzle_2d and channel_2d_interface with every option the generator takes today as a build parameter (grading, wall_layers with first_layer_height, target_y_plus, layer_growth, layer_walls and the layer reference values, periodic_x and periodic_y, ramp, throat and exit heights, the _right counts) and refuses with today's message text an option check_mesh_options (crates/rcfd-api/src/sim.rs:425-489) refuses. Equivalence E1 to E3 of ADR 0942, for each generator of the family and each case of the inventory that uses it (the case files case_hashes_w48u.rs reads, the inline cases of baseline_hashes.rs, read and not edited, and cases of the registration that cover every option of the family): E1, the mesh written by the build tool and read back from its file equals the generator's mesh in memory (content_hash, the bits of every coordinate, every patch's kind, start, size, periodic partner and rotation, every zone); E2, its derived geometry (face centres, area vectors, cell centres, volumes) is equal bit for bit; E3, the case run with mesh.file naming the built file gives the field and face-flux bits of the generator path after the registered iterations, hashed as baseline_hashes.rs hashes them. A difference is a known miss with a diagnosis, never a tolerance, and the family stays disabled in the translator until E1 to E3 pass. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

## Task

One registration, `docs/adr/0999-f1090-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the acceptance clause by clause, each with the test (file and name) that checks it, its
   limit and the model or input it runs on, fixed in advance (rule 15); the defaults' bits (`baseline_hashes`, and any
   golden the work could touch: it must stay unchanged unless the registration names an additive edit, which then waits for
   the maintainer's word at the merge); negative controls and mutations (rule 16), with one mutation committed as a patch run
   with `--target-dir target/mutation` (its `# expect-fail:` line names a test that exists and runs). Sources the work
   depends on are read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests, then run** as registered, each check once. Everything new is opt-in or additive: a case,
   mesh or tool call that does not use it keeps its bits and its output. A check that misses is recorded as a miss with its
   cause; it is not re-run to pass.

Decision rule to register: done for F-1090 if every clause holds in its registered run with no amendment, the defaults are
bit-identical and each mutation is caught by a registered check; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the 2-D block recipes in the build_mesh recipe runner (calling the existing generators unchanged), their tests and data, and the build_mesh section of docs/mcp-tools.md (no new tool, so no tool-list edit), ADR 0999, `docs/roadmap/proposals/0999-F-1090.json`. No file another agent owns (the agents of F-1143, F-1090 and F-1042 and the F-1026 re-run run at once; only F-1143 edits the tool-list tests, and F-1090 owns build.rs; main may move while you work, so register any check of the files you changed against fixed commits (your base and your head), never against origin/main). Use your own CARGO_TARGET_DIR, never one another worktree has used. Check free space on E: before builds and mutation runs. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-1090 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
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
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0999-F-1090.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
