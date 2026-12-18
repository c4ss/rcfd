# ADR 1242: F-1232 registration: a .cgns mesh in the case tree, the command line and the project's mesh import

Status: **REGISTERED 2026-12-18, written before any code of F-1232 and before any run of its checks.** Before this text
nothing of F-1232 was written in the repository and nothing was run: the files under "What was read" were read. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1232-cgns-import-routes.md` ([the brief](briefs/f1232-cgns-import-routes.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1232-cgns-import-routes`, at
the brief's commit 43786fe4. Scratch folder `E:/projects/cfd/w49i-work/f1232-cgns-import-routes-scratch`. Parents:
[ADR 1210](1210-cgns-and-hdf5-reading-and-export-scoping-record.md) and
[ADR 1214](1214-f014-registration-cgns-unstructured-reader.md) (the reader).

Size (agent): done; 0; 0; 1; 150000

## The item

The acceptance of F-1232, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. A .cgns file (CGNS in HDF5 form) named as a case's mesh, given to the command line's mesh import and opened by the Studio's mesh import is read by rcfd_io::cgns into the same mesh, bit for bit, as read_file gives; a refusal of the reader reaches each route with its text; cases and meshes that do not use .cgns keep their bytes and hashes.

Clauses: **c1** a `.cgns` file named as a case's mesh is read into the mesh `rcfd_io::cgns::read_file` gives, bit for
bit; **c2** the same through the command line's mesh import; **c3** the same through the Studio's mesh import; **c4** a
refusal of the reader reaches each of the three routes with its text; **c5** cases and meshes that do not use `.cgns` keep
their bytes and hashes.

## What was read

AGENTS.md, the rules (version 7), the brief and `docs/studio-guardrails.md`, in full, before any other work. The records of
F-1232, F-014 and F-103 in `docs/roadmap.json` (by script). `crates/rcfd-io/src/cgns.rs` in full (the reader: `read_file`,
`read_bytes`, its refusals of the form `cgns: <what> (CGNS SIDS section <n>)`); `crates/rcfd-io/src/cgns_write.rs` lines 1
to 80 and its function list (`write_bytes`; C1 data is written as the text's bytes, line 71); the header of
`crates/rcfd-io/src/hdf5/write.rs` (superblock version 0 and version 1 object headers: no checksum covers a data byte);
`crates/rcfd-io/src/lib.rs` in full (`read_msh_with_notes`: a file starting `\x89HDF` goes to the Fluent reader, which
refuses it); `crates/rcfd-io/src/exodus.rs` lines 20 to 80 (`HDF5_SIGNATURE`, `claims`). The three routes:
`crates/rcfd-api/src/sim.rs` lines 715 to 801 (`build_untransformed_mesh`); `crates/rcfd-cli/src/main.rs` lines 100 to 140
(help) and 810 to 980 (`read_mesh`, `cmd_convert`); `crates/rcfd-workspace/src/meshes.rs` lines 280 to 650 and 741 to 920
(`import_mesh`, `build_case_mesh`, `check_mesh_name`, `mesh_entries`) and `crates/rcfd-workspace/src/inventory.rs` lines
990 to 1098 (`inspect_path`). In the Studio, every place that names `import_mesh` (`apps/studio-web/src/main/case/server.ts`
line 4, `src/renderer/project/ProjectHome.tsx` line 589, `src/renderer/project/activity.ts` line 48,
`capabilities/inventory.json` line 135). The tests that are the pattern of the new ones:
`crates/rcfd-api/tests/exodus_hdf5_f1139.rs` lines 1 to 70, `crates/rcfd-cli/tests/exodus_hdf5_cli_f1139.rs` in full,
`crates/rcfd-cli/tests/exodus_cli_f1127.rs` lines 100 to 160, `crates/rcfd-workspace/tests/exodus_import_f1036.rs` lines 1
to 60, `crates/rcfd-io/tests/cgns_export_f103.rs` lines 1 to 140. ADR 0964 (headings, tables and design, as the newest
registration of a reader's route) and the search of `docs/adr` for "cgns" (ADRs 1210, 1214, 1216, 1218).

Sources: the HDF5 signature, 8 bytes `\211HDF\r\n\032\n` at byte 0, is the HDF5 File Format Specification section II.A,
read and located in ADR 0951 (source S6) and held in the repository as `rcfd_io::exodus::HDF5_SIGNATURE`. Nothing of the
CGNS standard is used here beyond what `rcfd_io::cgns` already holds (ADR 1214); no CGNS library source, vendor page or
public sample file was read or is committed.

## Findings of the reading (before any code)

- F1. A file named `.cgns` whose bytes start with the HDF5 signature is refused by every route today. Case tree: no
  branch of `build_untransformed_mesh` before the last takes it (not a folder, not `*.recipe.json`, no native magic, no
  `CDF`, not `.inp`, not `.exo`/`.e`), and the last, `read_msh_file`, sends `\x89HDF` to the Fluent reader, which refuses
  HDF5. Command line: `read_mesh` takes no file by the extension `cgns` and answers `cannot tell the mesh format`.
  `import_mesh` and `inspect_mesh`: `exodus::claims` and `calculix::claims` are false, and `read_msh_with_notes` refuses
  as above. So a rule that takes only such files changes no file that is read today.
- F2. A file named `.cgns` without the signature can be read today through a case and through `import_mesh` (the `.msh`
  family rule goes by content, not by name). It must keep its reader.
- F3. The Studio has no mesh import code of its own (guardrails G2, G16): its home says "ask Claude Code to bring it in
  with import_mesh", and the tool is `rcfd_workspace`'s `import_mesh`, served by the project server `rcfd-mcp --project`.
  "The Studio's mesh import" of the acceptance is read as that tool, with `inspect_mesh` of the imported file and a case
  that names it. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).
- F4. The unknown-format message of `read_mesh` is pinned word for word by the existing test
  `crates/rcfd-cli/tests/exodus_help_f1138.rs` (line 87) and its mutation patch. It is not changed (rule 2).
- F5. No golden holds the command line's help text (searched for the help line of `check-mesh` under `crates/*/tests` and
  `apps/studio-web/tests`: none); the Studio's inventory holds the usage `check-mesh <mesh|case>` only. Added help lines
  change no golden.

## Design

- **D1, the rule.** `rcfd_io::cgns::claims(path, head)`: true when the extension is `cgns` in any letter case and `head`
  starts with the 8 bytes of the HDF5 signature. `rcfd_io::cgns::claims_file(path)` reads the first 8 bytes and asks D1;
  false for a file that cannot be opened. By F1 every file D1 takes is refused today; by F2 the signature is part of the
  rule.
- **D2, the case tree.** In `build_untransformed_mesh`, one branch after the netCDF-4 Exodus branch and before
  `read_msh_file`: a file of D1 is read by `rcfd_io::cgns::read_file`. Its error is the diagnostic every other reader's
  is: path `mesh.file`, message `<path>: <the reader's text>`. Scale, periodic pairs and interfaces follow as for any file.
- **D3, the command line.** In `read_mesh` (the reader of `check-mesh`, `convert`, `partition` and `inflate`), one branch
  after the CalculiX branch: a file of D1 is read by `rcfd_io::cgns::read_file`; its error is printed as the others are.
  Two added help lines name the format under `check-mesh` and `convert`: "or a CGNS file in HDF5 form (.cgns)". The
  unknown-format message is unchanged (F4).
- **D4, the project's mesh import.** In `import_mesh`, one branch after the CalculiX branch and before the `.msh` family:
  a file of D1 is read by `rcfd_io::cgns::read_bytes`, copied to `meshes/` byte for byte as every other file is, with the
  format `cgns` in the answer, the sidecar and the journal line; a refusal is `import_mesh: <path>: <the reader's text>`
  with the code of the other readers' refusals, and nothing is written. In `inspect_mesh` of a path under `meshes/`, the
  same branch, format `cgns`. `cgns` is a new value of the existing `format` field; no key is added or changed.
- No Studio file, no golden, no hash table, no `Cargo.toml`, no registry row and no existing test is changed. The topic
  page `docs/mesh-import.md` gains a section.

## Checks

One fixture mesh, built in each test: `rcfd_mesh::gen::box_mesh([2, 2, 2], [1, 1, 1], uniform)` (8 hexahedra, 6 patches)
written by `rcfd_io::cgns_write::write_bytes`. "Equal" between meshes means `rcfd_io::native_mesh::mesh_differences` is
empty (content hash, coordinates, faces, owners, neighbours, patches, zones, derived geometry: ADR 0944 D7). The reference
is always `rcfd_io::cgns::read_file` of the same file. Refusal fixtures, each named `.cgns`: `structured` (the fixture
with the bytes `Unstructured` of the zone type replaced by `Structured` and two zero bytes; the test first asserts that
`read_file` refuses it with the words `a Structured zone`), `half` (the first half of the fixture's bytes) and `sig` (the
signature and 56 zero bytes); the reader's text is `read_file(..).unwrap_err().to_string()`. All estimates are the limit:
the rows count exact agreements, so the margin is 1.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1 | `rcfd-api` `cgns_route_f1232`, `r1_case_mesh_equals_read_file`: cases `[mesh] source = "file"` naming `m.cgns` (absolute), `M.CGNS` and `m.cgns` by a path relative to the case: `build_mesh` equals the reference, which has 8 cells | 3 of 3 | the acceptance (c1) | 3 of 3 | 1 | code verification |
| R2 | c2 | `rcfd-cli` `cgns_cli_f1232`, `r2_convert_equals_read_file`: the binary, `rcfd convert` of `m.cgns` and `M.CGNS` to `out.vtu` and to an OpenFOAM folder `foam`: exit 0 and every written file equal byte for byte to the same writer (`vtk::write_vtu`, `openfoam::write_dir`, whose coordinates are written in the shortest form that reads back to the same bits) called in the test on the reference | 4 of 4 | the acceptance (c2) | 4 of 4 | 1 | code verification |
| R3 | c3 | `rcfd-workspace` `cgns_import_f1232`, `r3_import_equals_read_file`: `import_mesh` of `incoming/m.cgns`: (1) format `cgns`, copied; (2) `meshes/m.cgns` holds the source's bytes; (3) cells, faces, internal faces, points and the number of patches of the answer are the reference's; (4) `read_file` of the imported file equals the reference; (5) `inspect_mesh` of `meshes/m.cgns` says format `cgns` and the reference's cells; (6) `check_case_mesh` of a case naming `../meshes/m.cgns` succeeds with the reference's number of patches | 6 of 6 | the acceptance (c3); F3 | 6 of 6 | 1 | code verification |
| X1 | c4 | `cgns_route_f1232`, `x1_case_refusals_carry_the_readers_text`: a case naming each refusal fixture gives exactly one diagnostic, path `mesh.file`, whose message contains the reader's text | 3 of 3 | the acceptance (c4) | 3 of 3 | 1 | code verification |
| X2 | c4 | `cgns_cli_f1232`, `x2_cli_refusals_carry_the_readers_text`: `check-mesh` and `convert <f> out.vtu` of each refusal fixture: exit 1, stderr contains the reader's text, no `out.vtu` | 6 of 6 | the acceptance (c4) | 6 of 6 | 1 | code verification |
| X3 | c4 | `cgns_import_f1232`, `x3_import_refusals_carry_the_readers_text`: `import_mesh` of each refusal fixture is an error whose message contains the reader's text, and no file appears under `meshes/`; `inspect_mesh` of each fixture placed in `meshes/` is an error whose message contains the reader's text | 6 of 6 | the acceptance (c4) | 6 of 6 | 1 | code verification |
| K1 | c5 | `cgns_route_f1232`, `k1_case_other_files_keep_their_reader`: cases naming `g.cgns` (the Gmsh file `exodus_cantilever_hex8.msh` of `crates/rcfd-io/tests/data` under that name), the fixture's bytes named `m.h5`, `m.msh`, `m` and `m.cgns.bak`, and `p4.cgns` (`\x89HDF` and 60 zero bytes): the outcome equals `read_msh_file`'s (a mesh equal to it, or its error as the diagnostic's message) | 6 of 6 | the acceptance (c5); F1, F2 | 6 of 6 | 1 | unchanged default output |
| K2 | c5 | `cgns_cli_f1232`, `k2_cli_other_files_keep_their_message`: `check-mesh` of `g.cgns`, `m.h5` and `p4.cgns` exits 1 with `cannot tell the mesh format of`; of `m.msh` exits 1 with `HDF5 (.cas.h5) files are not supported yet` | 4 of 4 | the acceptance (c5); today's messages, read in `main.rs` and pinned by `exodus_hdf5_cli_f1139` | 4 of 4 | 1 | unchanged default output |
| K3 | c5 | `cgns_import_f1232`, `k3_import_other_files_keep_their_reader`: `import_mesh` of `g.cgns` succeeds with format `gmsh`; of `m.msh` and of `p4.cgns` is refused with `no mesh reader reads it` | 3 of 3 | the acceptance (c5); F1, F2 | 3 of 3 | 1 | unchanged default output |
| H1 | c2 | `cgns_cli_f1232`, `h1_help_names_cgns`: `rcfd --help` holds the line `or a CGNS file in HDF5 form (.cgns)` twice (the help lines of Exodus are kept by `exodus_help_f1138`, unedited, in row DE) | 2 lines | D3 | 2 | 1 | code verification |
| DE | c5 | existing tests, unedited and passing, release: `--lib` of `rcfd-io`, `rcfd-api` and `rcfd-workspace`; `-p rcfd-cli --bins`; `rcfd-io` `cgns_reader_f014`, `cgns_export_f103`; `rcfd-api` `exodus_flow_f1127`, `exodus_hdf5_f1139`, `calculix_flow_f1137`, `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes`; `rcfd-cli` `exodus_cli_f1127`, `exodus_hdf5_cli_f1139`, `exodus_help_f1138`, `calculix_cli_f1137`, `cli`, `formats`, `docs_site`; `rcfd-workspace` `exodus_import_f1036`, `calculix_import_f1037`, `mesh_f272`, `import_units_f1024` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| B1 | c5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | c5 | `git diff --stat 43786fe4` names no golden, no hash table, no test file or patch that existed before, no `Cargo.toml` or `Cargo.lock`, no file under `apps/`, not `crates/rcfd-io/src/registry.rs`, not `w27c_registry.rs`, neither `docs/roadmap.json` nor `docs/adr/index.md` | none | rules 2, 3, 9; the brief | none | 1 | unchanged default output |

Also run and reported, without a limit of their own: `rustfmt --check` of every tracked `.rs` file of the four crates,
`cargo clippy -p rcfd-io -p rcfd-api -p rcfd-cli -p rcfd-workspace --all-targets -- -D warnings`, `git apply --check` of
every tracked `*.mutation.patch`, `python scripts/roadmap_proposals.py check`, `python scripts/process_report.py --check`,
and one hosted gate (`gate.yml`, 4 shards).

## Negative controls and mutations (rule 16)

Negative controls of D1 are K1's `g.cgns` (the name without the signature), `m.h5`, `m.msh`, `m`, `m.cgns.bak` (the
signature without the name) and `p4.cgns` (4 bytes of the signature only). Mutations, each on a scratch copy:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | D2's branch removed (condition `false`) | R1, X1 |
| M2 | D1 without the signature test (the name alone) | K1 (`g.cgns`, `p4.cgns`) |
| M3 | D1's extension compared with `==` (lower case only) | R1 (`M.CGNS`) |
| M4 | D1 without the extension test (the signature alone) | K1 (`m.h5`, `m.msh`, `m`, `m.cgns.bak`) |
| M5 | D3's branch removed | R2, X2 |
| M6 | D4's branch of `import_mesh` removed | R3, X3 |

M1 is committed as `crates/rcfd-api/tests/cgns_route_f1232.mutation.patch`.

## Decision rule

Done: every row R1 to G1 met and each mutation caught by a check named for it. Partial: a row missed with a diagnosed
cause, or a mutation not caught by a registered check, or a clause not run. Todo: R1, R2 or R3 cannot be run.

## Not covered

- CGNS in ADF form, and an HDF5 file with a user block (the signature at byte 512 or later): not files of D1; they keep
  today's path and message.
- No file written by the CGNS library is read here: the registry rows `cgns` and `hdf5` stay NotSupported with their
  note (ADR 1210 question 2, ADR 1218), and the gap of F-014 stands. The fixture is this crate's own writer's.
- The solid case (`solid_case.rs`) does not take `.cgns`.
- `rcfd-api`'s `mesh_preview` cell estimate gives none for an HDF5 file, as today.
- The command line's success is checked through `convert`; `check-mesh`, `partition` and `inflate` use the same
  `read_mesh` and are checked on the refusals only (`check-mesh`).
- Texts that list the formats and are not changed: the unknown-format message of the command line (F4), the description
  of the `import_mesh` tool (a golden), the Studio home's empty-meshes sentence. See the question below.

## Open questions for the maintainer

1. Should the texts that list mesh formats name CGNS (the command line's unknown-format message, pinned by
   `exodus_help_f1138.rs`; the `import_mesh` tool description in the tools-list golden; the Studio home's sentence
   "Gmsh, Fluent or OpenFOAM")? Options: (a) leave them until a CGNS-library file has built a mesh and the registry row
   changes; (b) edit them now, each test or golden edit as its own commit. Recommendation: (a), because the registry
   still says NotSupported and (b) edits an existing test and a golden.

## Addendum 1: results (2026-12-18)

All runs in the release profile, `CARGO_BUILD_JOBS=4`, on Windows 11, target directory under the scratch folder. The
registered rows R1 to K3 and H1 were run once at commit bce1567c. A deviation followed (below), and the rows were run a
second time at 23db1612 as a confirmation, with the same numbers.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| R1 | 3 of 3 | 3 of 3: `m.cgns` (absolute), `M.CGNS`, `m.cgns` (relative): 8 cells each, 0 differences from `read_file` | met | code verification |
| R2 | 4 of 4 | 4 of 4: `convert` of `m.cgns` and `M.CGNS` to `out.vtu` (1 file) and `foam` (5 files), exit 0, every file equal byte for byte to the writer called on the reference | met | code verification |
| R3 | 6 of 6 | 6 of 6: format `cgns`, copied; 47832 bytes equal to the source; 8 cells, 36 faces, 12 internal, 27 points, 6 patches as the reference; `read_file` of the copy 0 differences; `inspect_mesh` format `cgns`, 8 cells; `check_case_mesh` 6 patches | met | code verification |
| X1 | 3 of 3 | 3 of 3: one diagnostic at `mesh.file` holding the reader's text (`cgns: a Structured zone: unstructured zones are read (CGNS SIDS section 6.3)`; `hdf5: the file has 23916 bytes, fewer than its end-of-file address 47832: truncated`; `hdf5: sizes of offsets 0 and lengths 0`) | met | code verification |
| X2 | 6 of 6 | 6 of 6: `check-mesh` and `convert` of the three fixtures exit 1 with the reader's text on stderr, no `out.vtu` | met | code verification |
| X3 | 6 of 6 | 6 of 6: `import_mesh` of the three refused with the reader's text and nothing under `meshes/`; `inspect_mesh` of the three refused with the reader's text | met | code verification |
| K1 | 6 of 6 | 6 of 6: `g.cgns` read as Gmsh, equal to `read_msh_file`'s mesh; `m.h5`, `m.msh`, `m`, `m.cgns.bak`, `p4.cgns` with the Fluent reader's HDF5 refusal, equal to the old path's | met | unchanged default output |
| K2 | 4 of 4 | 4 of 4: `g.cgns`, `m.h5`, `p4.cgns` `cannot tell the mesh format of`; `m.msh` the Fluent HDF5 message | met | unchanged default output |
| K3 | 3 of 3 | 3 of 3: `g.cgns` imported as `gmsh`; `m.msh` and `p4.cgns` `no mesh reader reads it` | met | unchanged default output |
| H1 | 2 lines | 2 | met | code verification |
| DE | 0 failed | 0 failed, at bce1567c: `rcfd-io --lib` 40, `cgns_reader_f014` 9, `cgns_export_f103` 6; `rcfd-api --lib` 161 (5 ignored before), `exodus_flow_f1127` 2, `exodus_hdf5_f1139` 4, `calculix_flow_f1137` 2, `native_mesh_f1087` 8, `case_hashes_w48u` 1, `w48v_case_hashes` 0 (1 ignored before); `rcfd-cli --bins` 1, `exodus_cli_f1127` 3, `exodus_hdf5_cli_f1139` 2, `exodus_help_f1138` 2, `calculix_cli_f1137` 3, `cli` 8, `formats` 2, `docs_site` 2; `rcfd-workspace --lib` 33, `exodus_import_f1036` 1, `calculix_import_f1037` 1, `mesh_f272` 7, `import_units_f1024` 8 (2 ignored before). At 23db1612 run again: `rcfd-api --lib` 161, `exodus_flow_f1127`, `exodus_hdf5_f1139`, `calculix_flow_f1137`, `native_mesh_f1087`, `case_hashes_w48u`, `exodus_cli_f1127`, `exodus_hdf5_cli_f1139`, `rcfd-workspace --lib`, `mesh_f272`: 0 failed | met | unchanged default output |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before), at bce1567c and at 23db1612 | met | unchanged default output |
| G1 | none | `git diff --stat 43786fe4`: `sim.rs` (+12 -1), `main.rs` (+5), `cgns.rs` (+19), `inventory.rs` (+11), `meshes.rs` (+10), the three new test files, the new mutation patch, this ADR, `docs/mesh-import.md` (+12) and the proposal; none of the named files | met | unchanged default output |

Deviation. The first code (bce1567c) put D2's branch as an `else if` after the netCDF-4 Exodus branch. That changed the
context lines of the existing patch `crates/rcfd-api/tests/exodus_hdf5_f1139.mutation.patch`, which then no longer
applied (found by `git apply --check`, after the registered run). The patch was not edited: at 23db1612 the branch is a
helper `read_cgns_or_msh` called in the unchanged last `else`, with the same order of tests (D2 holds), and the patch
applies again. The five formatting differences `rustfmt --check` named in the new code were fixed in the same commit.

Mutations, on a copy of 23db1612 in the scratch folder, every new test file run per mutation where named:

| Id | Caught by |
|---|---|
| M1 | R1 (0 of 3) and X1 (0 of 3) |
| M2 | K1 (4 of 6); also K2 (2 of 4) and K3 (1 of 3) |
| M3 | R1 (2 of 3: `M.CGNS`); also R2 (2 of 4); not by the workspace file, which has no upper-case name |
| M4 | K1 (3 of 6: `m.h5`, `m.msh`, `m.cgns.bak`; `m` has no extension and stays); also K2 (2 of 4) and K3 (2 of 3) |
| M5 | R2 (0 of 4) and X2 (0 of 6) |
| M6 | R3 (the import is refused) and X3 (3 of 6: the three imports) |

6 of 6 caught by a check named for them. M1 is committed as `crates/rcfd-api/tests/cgns_route_f1232.mutation.patch` and
applies at the tip. The `inspect_mesh` branch has no mutation of its own; R3 (5) and X3 reach it.

Other checks: `rustfmt --check` of the 683 tracked `.rs` files of the four crates: clean at 23db1612. `cargo clippy -p
rcfd-io -p rcfd-api -p rcfd-cli -p rcfd-workspace --all-targets -- -D warnings`: clean at both commits. `git apply --check`
of every tracked `*.mutation.patch`: all apply but the two the brief names as stale (`canvas-f1150.spec`,
`overset_fingerprints_adr0748`). `python scripts/roadmap_proposals.py check`: passes. `python scripts/process_report.py
--check`: one failure, the generated `docs/adr/index.md` is not current (left to the lead, rule 7). The hosted gate is
dispatched after this addendum; its run is in the report.

Not run: `npm test` in `apps/studio-web` (no file under `apps/` is changed). No heavy run.

Additive edit, for the lead: two help lines `or a CGNS file in HDF5 form (.cgns)` under `check-mesh` and `convert`; no
golden holds the help (F5), so nothing is re-recorded. `cgns` is a new value of the `format` field of `import_mesh`,
its sidecar and journal line and of `inspect_mesh`.

Size (agent), actual: done; 0; 0; 1; 160000

Decision by the registered rule: **done**. Every row is met and each mutation is caught by a check named for it. What the
item does not show stands under "Not covered": the fixture is this repository's own writer's, and no file written by the
CGNS library has been read through any route.

## Open questions for the maintainer

1. As registered above: should the texts that list mesh formats name CGNS (the command line's unknown-format message,
   pinned by `exodus_help_f1138.rs`; the `import_mesh` tool description in the tools-list golden; the Studio home's
   sentence "Gmsh, Fluent or OpenFOAM")? Options: (a) leave them until a CGNS-library file has built a mesh; (b) edit them
   now, each test or golden edit as its own commit. Recommendation: (a).

## For the lead: roadmap entries

Status proposed: done. The same entries are in `docs/roadmap/proposals/1242-F-1232.json`.

> ADR 1242, 2026-12-18, done: a file named .cgns (any letter case) that starts with the HDF5 signature is read by rcfd_io::cgns as a flow case's mesh.file, by rcfd check-mesh and convert, and by import_mesh and inspect_mesh (the mesh import the Studio uses); each route gives read_file's mesh bit for bit on a fixture written by rcfd_io::cgns_write (13 of 13 comparisons), three refusals of the reader reach each route with their text (15 of 15), and a Gmsh file named .cgns, an HDF5 file under another name and every existing test keep their reader and message; no file written by the CGNS library is read, and the registry rows stay NotSupported.

No follow-up items.

## Addendum 2: the hosted gate and the help lines' commit (2026-12-18)

Hosted gate: run 50281995275 (`gate.yml`, windows-latest, 4 shards) on branch `gate/f1232-cgns-import-routes` at
9fcf01bc025f8b5591fc02384edd3e0caa33daab: conclusion success; the jobs `decide`, shards 1/4 to 4/4 and `complete` each
success, `issues` skipped. Read from the run with `gh run view`. The gate branch was deleted after this.

At the lead's request the two help lines of D3 are in a commit of their own. They were first committed with the code
(bce1567c); history is not rewritten, since this record cites those commits: 68e7e0e2 takes the two lines out and
53bf3b82 puts them back, alone. Between the two, H1 does not hold. The tree at 53bf3b82 is the gated tree, byte for byte
(`git diff 9fcf01bc 53bf3b82` is empty); after it only this addendum is added. Nothing was run again.
