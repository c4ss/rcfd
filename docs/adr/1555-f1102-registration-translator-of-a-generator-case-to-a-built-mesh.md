# ADR 1555: F-1102 registration: a generator case translated to a built mesh file and a mesh.file case

Status: **REGISTERED 2026-12-25, written before any code of F-1102 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-25 (given as text) and under [the rules](../process/agent-rules.md), version 8. Parent: ADR 0942 (key `legacy-case-translator`, checks E1 to E3). Base: main at 20f136a3b.

Size (agent): done; 0; 0; 1; 600000

## The generator families and their state

A family is enabled when the item that proved it equal to a built mesh is done. Read from `docs/roadmap.json` at the base.

| Case | `mesh.generator` | Equivalence item | State |
|---|---|---|---|
| flow | `cavity_2d` | F-1088, done (ADR 0994, ADR 0996) | enabled |
| flow | `box_2d`, `channel_2d`, `channel_2d_interface`, `wedge_2d`, `nozzle_2d` | F-1090, done (ADR 1257) | enabled |
| flow | `cylinder_ogrid`, `annulus_3d`, `annulus_3d_interface`, `annulus_3d_stage`, `annulus_3d_sector`, `pipe_sweep` | F-1091, done (ADR 1014) | enabled |
| flow | `box_3d` | F-1094, done (ADR 1361) | enabled |
| flow | `axial_fan_sector` | F-1096, done (ADR 1253) | enabled |
| flow | `annulus_3d_cylindrical_interface`, `annulus_3d_sector_cylindrical_interface` | F-1093, todo | refused, naming F-1093 |
| solid | `box`, `fan_blade` | F-1097, done (ADR 1019) | enabled |

So 14 of 16 flow generators and both solid ones are enabled. `build_mesh` has more families (`bladed_rotor_head` and those of the benchmark registry, F-1098); no case names them as `mesh.generator`, so there is nothing to translate.

## Design

- **D1, one call, three new files.** `migrate_case {case, name?, reason?}` reads a case of the project (`.toml` or `.json`; a solid case `.toml`) and writes `meshes/<name>.rcfdmesh`, `meshes/<name>.recipe.json` and the translated case `<name>.<ext>` **beside the original**, so that every relative path in it still leads to the same file. `name` is by default the case's name with `-built`. The original is never changed. The same from the command line: `rcfd project migrate-case <dir> <case> [--name <name>] [--reason <text>]`. The library function is `rcfd_workspace::build::migrate::translate`, which plans without writing in the project; `Workspace::migrate_case` writes.
- **D2, the family table** above is in the code. A generator that is not enabled is refused (1004) with the item that enables it. A test compares the table with the two schemas, so a new generator cannot be forgotten.
- **D3, the mesh.** The parameters are the case's own values of the keys that the family reads, given to the code of `build_mesh` unchanged, so the recipe holds them with every default filled in. `physics.nu`, which some families read, is given too and stays in the case.
- **D4, the text.** Cut out are `mesh.source`, `mesh.generator`, `mesh.file` and the keys of the family (`mesh.<parameter>`; the tables `mesh.fan`, `mesh.box_3d`; for a solid box the table `mesh_map`). `source = "file"` and `file = "<path>"` stand in the place of the first of them. Everything else is copied by its bytes. A comment that stands on a line that goes, or inside a value that goes, stays as a line of its own. A key under `mesh` that the family does not read is not in the recipe and stays. The keys are found by a reader of the statements of TOML and of the members of JSON, not by a rewrite of the parsed document.
- **D5, the guards**, all before the first write in the project. (a) The new text, parsed, equals the old document less the cut keys plus the two new ones; otherwise it is refused, "edit the file by hand" (for example `mesh = {...}` in one line). (b) The mesh file is written to a folder outside the project, the new case is read with it by the case's own reader with all its checks, and its mesh, after transform and exclusions, has 0 differences from the original's (`mesh_differences`, `solid_differences`). This also refuses a case whose feature works on a generator only (`dynamic_mesh.deformation = "remeshing"`), with the reader's own message. `mesh.scale` other than 1 is refused by name: a generator does not read it, a mesh file does.
- **D6, the writes.** Names are checked first, letter case ignored. Mesh, recipe and case are each created whole and never replace a file; if a later one fails, those written before it are removed. The point of no return for a cancel is the first write (ADR 1370), so a cancelled call leaves nothing. Journal: one `mesh_built` and one `case_created` line, kinds that exist.
- **D7, what stays.** Reading and running a generator case is not touched. `baseline_hashes.rs` and the hash tables are not edited. The golden of the project tools, the CLI help and the Studio inventory gain rows and change none.

A process that is killed between two writes can leave a whole mesh file without its case. That is no half-written file, and the next call names it.

## Steps compared per case, and the cost

- Flow: **60 iterations or time steps**, as in `baseline_hashes.rs` and in E3 of the family items, or to the case's end if that is earlier. `cases/cavity/adapt_re100.toml` runs to its end, because its mesh changes only on the way there.
- Solid: the **whole analysis**; every output file is compared by its bytes.
- Files: every case file of the inventory whose family is enabled: `cases/`, `example-projects/*/cases` and `/meshes`, the fixtures of the crates and the TOML blocks of `docs/` (the walk of `case_hashes_w48u.rs`), and for solid cases the walk of `build_mesh_solid_f1097.rs`.
- Cost: F-1096 measured 200 s for 24 runs of its 12 fan cases, F-1097 305 s for its solid cases, both on the maintainer's machine. Expected hosted, with the build: about 1 job hour; limit 6.

**What this does not show.** Bits after iteration 60 of a flow case are not compared. They follow only by argument: the mesh and all settings that a step reads are equal, and the steps are deterministic. A feature that starts later (a store, an average, a stop) is not seen. The inline cases of `baseline_hashes.rs` are no files and are not translated; the family items compared them.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | the family table against the enumerations of both schemas; a call for each refused family | 16 and 2 rows, none missing; 2 of 2 refused naming F-1093, no file changed | acceptance, "a disabled family is refused with the item that enables it" | as stated | none | code verification |
| C2 | every flow case file, original and translated run: `ux`, `uy`, `uz`, `p`, `T`, `k`, `omega`, `epsilon`, `nut`, `rho` where they exist, and the face flux; heavy record, with a fast test on 5 files | 0 values differ; a case that does not start gives the same diagnostics on both sides | acceptance; ADR 0942 E3 | 0 | none | code verification |
| C3 | every solid case file, all output files; heavy record, with a fast test on 3 files | 0 bytes differ | acceptance; ADR 0942 E3 | 0 | none | code verification |
| C4 | one case per enabled family with options off their defaults, translated by the tool; the mesh read from the project; `build_mesh` with `verify` | 0 differences and `equal: true`, 16 of 16 families | ADR 0942 E1 | 0 | none | code verification |
| C5 | texts with comments at each place, a list over several lines, dotted keys, quoted keys, CRLF, no final newline, JSON; the same on every file of C2 and C3 by the test's own reader | every comment and every byte of the other keys kept, in order | acceptance, "keeping comments and every other key byte for byte" | 0 lost | none | code verification |
| C6 | the case, the mesh or the recipe exists, also with other letter case; the call repeated | refused with 1004, every file of the project unchanged; the original has its bytes after every call of C1 to C9 | acceptance, "never replaces a file" | as stated | none | code verification |
| C7 | the last write fails (Linux: the folder of the case cannot be written) | no new file | the lead's task, point 3 | none left | none | code verification |
| C8 | a cancel at 60 moments over the time of a call | none of the three files or all three, whole; no other file | the lead's task, point 3; ADR 1370 | as stated | none | code verification |
| C9 | a case on a mesh file, `mesh.scale = 2`, remeshing, an invalid case, `mesh = {...}` in one line | refused at the key, nothing written | D5 | 5 of 5 | none | code verification |
| C10 | the command line against the tool | the same three files byte for byte | acceptance, "library function, an rcfd subcommand and a project tool" | equal | none | code verification |
| C11 | existing tests of both systems, `baseline_hashes.rs` and the hash tables unedited; the golden's other entries byte for byte | pass | acceptance, last sentence | pass | none | unchanged default output |
| C12 | the committed mutation: the files written before a failed write stay | C7 fails | rule 16 | caught | none | code verification |

Further mutations on a hosted copy: a comment on a cut line is dropped (C5); the check for an existing name is by exact letter case (C6); guard (b) is left out (C9).

Decision: `done` if C1 to C12 are met. The two families that wait for F-1093 do not keep the item open, because the acceptance asks for their refusal. A difference in C2 or C3 is a known miss with a diagnosis, its family is disabled, and the item is `partial`.

## Not covered

- The deprecation warning (F-1103), the shipped cases on built meshes (F-1104, F-1105) and the gate (F-1106).
- A design ledger, study or set-up file that names the original case: it still names the original.

## Addendum 1 (2026-12-25): results

Hosted run 51785392716 (Ubuntu 24.04, release). Two runs before it (51782579895, 51783994072) failed; what they showed is below. Together the three took 0.5 job hours of the 6 allowed.

| Check | Result | Verdict |
|---|---|---|
| C1 | 16 and 2 rows, none missing; 2 of 2 refused naming F-1093, no file changed | met |
| C2 | 41 case files, 0 values differ; 27 of them run, 14 do not start on either side, with the same diagnostics | met |
| C3 | 52 case files, 0 bytes differ; 46 run, 6 fail on both sides with the same message | met |
| C4 | 16 of 16 families: 0 differences, `equal: true` | met |
| C5 | every text exact (LF, CRLF, no final newline, lists over several lines, dotted and quoted keys, JSON); 0 comments and 0 lines lost in the files of C2 and C3 | met |
| C6 | 7 of 7 taken names refused with 1004, nothing changed; the repeated call refused; every original unchanged | met |
| C7 | no new file; the same call works once the folder can be written | met |
| C8 | 60 cancels: 49 left nothing, 11 came after the first write and left all three files whole | met |
| C9 | 5 of 5 refused at the key, nothing written | met |
| C10 | the three files equal byte for byte | met |
| C11 | the lists of the project tools and the counts pass; the rest in the checks of the pull request | met when those are green |
| C12 | caught; the three further mutations caught by C5, C6 and C9 | met |

**What C2 and C3 cover by family.** Case files that run exist for `cavity_2d`, `box_2d`, `channel_2d`, `wedge_2d`, `cylinder_ogrid`, `box_3d`, `axial_fan_sector` and the solid `box`. For `channel_2d_interface`, `nozzle_2d`, `pipe_sweep`, the four annulus families and `fan_blade` the inventory has no case file that runs, so here only the mesh was compared (C4); their runs were compared by F-1090, F-1091 and F-1097. The adaptive cavity does its whole adaptive loop in its first step.

**What the failed runs showed.**

- A fault of the code: a solid case whose only materials are orthotropic, viscoelastic or creep materials was read as a flow case and refused (4 files). `migrate_case` took the kind from `rcfd_runner::mesh::solid_case`, which looks for the table `materials` only. It now looks for all four tables, and the fast test of C3 has such a case.
- Faults of the new tests, no limit changed: two case texts that were not valid (C5, C9), one key expected at the wrong place (C9), and solid cases that switch their output files off, for which C3 now compares the report that the run returns.

**Found and not changed here:** the same function decides the kind of a case in `start_run`, `validate_case`, `inspect_mesh`, `set_feature` and the kept revisions. From the code, those four files are taken for flow cases there too. This was read, not run.

Existing tests and mutation patches edited: none. Additive golden edit: one entry, `migrate_case`, after `set_feature` in `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`; it waits for the maintainer's word at the merge, as the acceptance asks. The CLI help gains one command of two lines, the Studio inventory four rows. New F ids: none.

Size (actual): done; 0; 0; 1; about 450000

Decision by the registered rule: **done**, once the checks of the pull request are green.

## Open questions for the maintainer

1. May the additive golden entry of `migrate_case` go in? Options: (a) yes; (b) no, and the tool stays out. Recommendation: (a); no other entry changes.

## For the lead: roadmap entries

> F-1102 `done`; the entry is in `docs/roadmap/proposals/1555-F-1102.json`.
>
> Not entered, for the lead's decision: `rcfd_runner::mesh::solid_case` does not know a solid case without the table `materials`.

## Addendum 2 (2026-12-25): the committed mutation was not judged on Windows

In the first checks of the pull request (run 51788208063, job 160103403059) 40 of 41 mutations were caught; the one not caught was that of this item. The planted fault is a real one: on Linux it leaves the mesh and the recipe behind, and C7 fails. But the pull request judges it on Windows, and C7 was written for Unix only (`#[cfg(unix)]`), so there the command of the patch ran 0 tests and passed. C12 of addendum 1 was true on Linux only, and C7 proved nothing on Windows.

C7 now runs on both systems. On Windows the right to make files in the folder is taken away by an entry of its access list (`icacls`), on Unix by its mode as before. Limit, patch and code are unchanged.

| Check | Hosted run 51799827260 (Windows, release) | Verdict |
|---|---|---|
| C7 | the call is refused (access denied at the case file), no new file | met |
| C12 | with the patch the mesh and the recipe stay, C7 fails | met |
| the other fast checks C1 to C6, C8 to C10 | pass; C8: 28 cancels left nothing, 32 all three files whole | met |
| C11 | `baseline_hashes.rs` and `case_hashes_w48u.rs` pass, unedited | met |

In the same checks of the pull request the selected tests on Linux passed, 1261 of 1261, the two hash tables among them. The heavy records of C2 and C3 ran on Linux only.

The branch now stands on `f1423-one-clock`, because both change the lists of tools. Every golden entry of that branch is unchanged byte for byte; `migrate_case` is the one entry more.
